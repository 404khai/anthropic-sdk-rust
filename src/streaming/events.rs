// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Deserializes the events that `sse` or `lines` splits off.

use std::{
    fmt,
    pin::Pin,
    task::{Context, Poll, ready},
};

use bytes::Bytes;
use futures_util::{Stream, StreamExt, stream::FusedStream};
use serde::de::DeserializeOwned;

use super::{
    BodyChunks, ByteStream,
    lines::{Lines, decode_line},
    sse::{Fields, Frames, size},
};
use crate::{
    Unvalidated,
    call::{Decode, decode_custom, decode_reply, decode_unvalidated, is_lenient},
    error::{CallError, DecodeError, ErrorEvent, ParseJsonError, StreamError},
    telemetry::CallSpan,
    transport::{Body, BoxError},
    unvalidated::Head,
    wire::{InvalidField, View, Wire},
};

/// A stream of server-sent events, each deserialized as an `E`. Dropping it cancels the request.
///
/// ```no_run
/// # async fn run(mut events: anthropic::streaming::EventStream<serde_json::Value>) -> anthropic::Result<()> {
/// while let Some(event) = events.try_next().await? {
///     println!("{event}");
/// }
/// # Ok(())
/// # }
/// ```
///
/// The stream handles each event as follows:
///
/// - `ping` and events without an `event` field: skipped
/// - `error`: yields a [`StreamError::Event`]
/// - other events without data: skipped
/// - any other event: deserialized and yielded
///
/// If the data cannot be deserialized and is an object with neither a `type` nor an `error`, such
/// as a keep-alive from a proxy, it is read again with the name of the event as its `type`.
///
/// If an event cannot be deserialized, the stream yields a [`StreamError::Decode`] and continues. Any
/// other error ends the stream, including a `StreamError::Decode` for an event larger than
/// [`max_event_bytes`](crate::ClientBuilder::max_event_bytes). The event that failed can be the
/// one that your loop waits for. To read it anyway, call
/// [`DecodeError::unvalidated`](crate::error::DecodeError::unvalidated).
///
/// If the server or a proxy ends the response cleanly between two events, the stream ends without
/// an error (a lost connection is an error). Check that the last event you expect has arrived.
#[must_use = "dropping it cancels the request"]
pub struct EventStream<E> {
    bytes: ByteStream,
    format: Format,
    span: CallSpan,
    decode: Decode<E>,
}

enum Format {
    Sse(Frames),
    Jsonl(Lines),
}

impl<E: DeserializeOwned> EventStream<E> {
    /// Creates a stream from a body of server-sent events. Each event ends with a blank line, the
    /// last one too.
    ///
    /// Since the stream has no HTTP response, its `status()` always returns 200 and its
    /// `headers()` returns an empty map.
    pub fn from_sse(body: impl Into<Body>) -> Self {
        let format = Format::Sse(Frames::unconfirmed());
        Self::new(ByteStream::from_body(body), format, decode_custom)
    }

    /// Creates a stream from JSON Lines with one event per line, such as those that
    /// [`into_jsonl`](Self::into_jsonl) writes.
    ///
    /// Since the stream has no HTTP response, its `status()` always returns 200 and its
    /// `headers()` returns an empty map.
    pub fn from_jsonl(lines: impl Into<Body>) -> Self {
        let format = Format::Jsonl(Lines::default());
        Self::new(ByteStream::from_body(lines), format, decode_custom)
    }

    pub(crate) fn from_response(response: http::Response<BodyChunks>) -> Self {
        let format = Format::Sse(Frames::unconfirmed());
        Self::new(ByteStream::from_response(response), format, decode_custom)
    }
}

impl<E> EventStream<E> {
    /// Returns the next event, or `None` at the end.
    ///
    /// This method is cancel safe: if its future is dropped, no event is lost.
    ///
    /// # Errors
    ///
    /// Fails in the same cases as [`ByteStream::try_next`]. Also returns:
    ///
    /// - [`StreamError::Event`] for an error event, or for an API error in place of the event stream,
    /// - [`StreamError::Connection`] if the body ends in the middle of an event, and
    /// - [`StreamError::Decode`] for an event that cannot be deserialized or is too large, or if the
    ///   response has another content type, such as HTML, and is not an event stream.
    pub async fn try_next(&mut self) -> Result<Option<E>, StreamError> {
        futures_util::TryStreamExt::try_next(self).await
    }

    /// Collects the remaining events into a `Vec` or another collection.
    ///
    /// # Errors
    ///
    /// Returns the first error that [`try_next`](Self::try_next) returns.
    pub async fn try_collect<C: Default + Extend<E>>(self) -> Result<C, StreamError> {
        futures_util::TryStreamExt::try_collect(self).await
    }

    /// Returns the status of the response. It can be compared with a number: `status() == 200`.
    #[must_use]
    pub fn status(&self) -> http::StatusCode {
        self.bytes.status()
    }

    /// Returns the headers of the response.
    #[must_use]
    pub fn headers(&self) -> &http::HeaderMap {
        self.bytes.headers()
    }

    /// Returns the first value of a header, if it is present and valid UTF-8. The name is a
    /// `&str` or a constant from [`header`](crate::header).
    #[must_use]
    pub fn header(&self, name: impl http::header::AsHeaderName) -> Option<&str> {
        crate::dispatch::header_str(self.headers(), name)
    }

    /// Returns the id that the API assigned to the request. Include it when you report a
    /// problem with the request.
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::dispatch::request_id(self.headers())
    }

    /// Returns the `anthropic-workspace-id` header of the response.
    #[doc(alias = "workspace_id")]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        self.header("anthropic-workspace-id")
    }

    pub(crate) fn of_wire(response: http::Response<BodyChunks>) -> Self
    where
        E: Wire,
    {
        let bytes = ByteStream::from_response(response);
        Self::new(bytes, Format::Sse(Frames::unconfirmed()), decode_reply)
    }

    /// Validates each event while deserializing it, as the streams returned by API methods do.
    pub(crate) fn into_wire(self) -> Self
    where
        E: Wire,
    {
        Self {
            decode: decode_reply,
            ..self
        }
    }

    pub(crate) fn unvalidated(self) -> EventStream<Unvalidated<E>> {
        EventStream {
            bytes: self.bytes.with_shared_head(),
            format: self.format,
            span: self.span,
            decode: decode_unvalidated,
        }
    }

    fn new(mut bytes: ByteStream, format: Format, decode: Decode<E>) -> Self {
        let span = std::mem::take(&mut bytes.span);
        Self {
            bytes,
            format,
            span,
            decode,
        }
    }

    /// Returns the error for a stream that ended early.
    pub(crate) fn incomplete(&self, reason: impl Into<BoxError>) -> CallError {
        self.bytes
            .body_error(|host| CallError::from_body(host, reason.into()))
    }

    /// Returns the error for an invalid value that was built from the events, such as a value
    /// accumulated from the whole stream.
    pub(crate) fn invalid<T: Wire>(
        &self,
        value: View<'_>,
        fields: Vec<InvalidField>,
    ) -> DecodeError {
        let json = serde_json::to_string(&value).expect("object keys are strings");
        DecodeError::invalid(T::name(), fields, json, Head::of(&self.bytes.head))
            .suggest_unvalidated(self.is_lenient())
    }

    /// Returns the error for events that are valid one by one, but do not fit together.
    pub(crate) fn undecodable(&self, error: ParseJsonError) -> DecodeError {
        DecodeError::new(error, Head::of(&self.bytes.head))
    }

    pub(crate) fn is_lenient(&self) -> bool {
        is_lenient(&self.bytes.head)
    }

    /// Makes the call's span record the reply, if spans capture content.
    pub(crate) fn record_reply(&self) {
        self.span.accumulate();
    }

    /// Keeps the call's span open until `release` is called on the returned handle, or every handle
    /// is dropped.
    pub(crate) fn hold_span(&self) -> CallSpan {
        self.span.hold()
    }
}

impl<E: serde::Serialize + 'static> EventStream<E> {
    /// Serializes the remaining events as JSON Lines, to save or forward them.
    ///
    /// The returned stream yields the errors of this stream, and continues after an invalid event.
    ///
    /// [`Body::from_stream`] turns the lines into a body. Send the body, save it with
    /// [`ByteStream::from_body`] and `save_to`, or read it back with
    /// [`from_jsonl`](Self::from_jsonl). All three stop at the first error.
    pub fn into_jsonl(
        self,
    ) -> impl FusedStream<Item = Result<Bytes, StreamError>> + Send + Sync + Unpin + 'static {
        self.map(|event| json_line(&event?))
    }
}

pub(crate) fn json_line(value: &impl serde::Serialize) -> Result<Bytes, StreamError> {
    let mut line =
        serde_json::to_vec(value).map_err(|error| CallError::other(error).in_stream())?;
    line.push(b'\n');
    Ok(line.into())
}

impl<E> Stream for EventStream<E> {
    type Item = Result<E, StreamError>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.get_mut().poll_item(cx).map_err(CallError::in_stream)
    }
}

impl<E> EventStream<E> {
    pub(crate) fn poll_item(&mut self, cx: &mut Context<'_>) -> Poll<Option<Result<E, CallError>>> {
        let polled = self.poll_event(cx);
        self.span.read_events(&polled);
        polled
    }

    fn poll_event(&mut self, cx: &mut Context<'_>) -> Poll<Option<Result<E, CallError>>> {
        let Self {
            bytes,
            format,
            span,
            decode,
        } = self;
        let frames = match format {
            Format::Sse(frames) => frames,
            Format::Jsonl(lines) => {
                let line = ready!(lines.poll_next(bytes, cx)?);
                return Poll::Ready(line.map(|line| decode_line(&line, *decode, bytes)));
            }
        };
        let mut truncated = None;
        while let Some(frame) = ready!(frames.poll_next(bytes, cx)) {
            let frame = match frame {
                Ok(frame) => frame,
                Err(error) if !frames.is_confirmed() && error.is_truncated_event() => {
                    truncated = Some(error);
                    break;
                }
                Err(error) => {
                    frames.confirm();
                    return Poll::Ready(Some(Err(error)));
                }
            };
            let frame = crate::dispatch::lossy_str(&frame);
            let Some(Fields { event, data }) = Fields::parse(&frame) else {
                continue;
            };
            match action(event, &data) {
                Action::Decode => {
                    frames.confirm();
                    span.event(event, &data);
                    let event = decode(&data, &bytes.head).or_else(|error| {
                        let named = with_type(event, &data);
                        let decoded = named.and_then(|named| {
                            span.event(event, &named);
                            decode(&named, &bytes.head).ok()
                        });
                        decoded.ok_or(error)
                    });
                    let event = event.map_err(|error| error.with_subject("an event").into());
                    return Poll::Ready(Some(event));
                }
                Action::Error => {
                    frames.confirm();
                    let headers = bytes.headers().clone();
                    let error = ErrorEvent::new(&bytes.sent(), headers, data.into_owned());
                    frames.close(bytes);
                    return Poll::Ready(Some(Err(CallError::event(error))));
                }
                Action::Skip => {}
            }
        }
        Poll::Ready(frames.not_event_stream(bytes).or(truncated).map(Err))
    }
}

impl<E> FusedStream for EventStream<E> {
    fn is_terminated(&self) -> bool {
        self.bytes.is_terminated()
            && match &self.format {
                Format::Sse(frames) => frames.has_ended && frames.is_confirmed(),
                Format::Jsonl(lines) => lines.has_ended,
            }
    }
}

impl<E> fmt::Debug for EventStream<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EventStream")
            .field("status", &self.status())
            .field("request_id", &self.request_id())
            .finish_non_exhaustive()
    }
}

enum Action {
    Decode,
    Skip,
    Error,
}

/// Adds `name` as the `type` of `data`, if that is a JSON object without one and is no error.
fn with_type(name: &str, data: &str) -> Option<String> {
    let members = crate::wire::members(data).ok()?;
    let has_type = members.iter().any(|(key, _)| key == "type");
    let is_error = members
        .iter()
        .any(|(key, value)| key == "error" && *value != "null");
    if name.is_empty() || has_type || is_error {
        return None;
    }
    let rest = data.trim_start().strip_prefix('{')?;
    let comma = if members.is_empty() { "" } else { "," };
    let name = serde_json::Value::from(name);
    Some(format!(r#"{{"type":{name}{comma}{rest}"#))
}

fn action(name: &str, data: &str) -> Action {
    match name {
        "ping" | "" => Action::Skip,
        "error" => Action::Error,
        _ if data.is_empty() => Action::Skip,
        _ => Action::Decode,
    }
}

/// Wraps `body` so that `inspect` is called with each event while the body is read.
pub(crate) fn inspect_events<E, F>(body: Body, max_event_bytes: usize, mut inspect: F) -> Body
where
    E: DeserializeOwned,
    F: FnMut(E) + Send + 'static,
{
    let mut parser = Some(Frames::default());
    let mut feed = move |bytes: &Bytes, at_end| {
        let Some(frames) = &mut parser else { return };
        frames.push(bytes);
        while let Some(frame) = frames.next(at_end) {
            if size(&frame) > max_event_bytes {
                parser = None;
                return;
            }
            let frame = crate::dispatch::lossy_str(&frame);
            let Some(Fields { event, data }) = Fields::parse(&frame) else {
                continue;
            };
            let action = action(event, &data);
            if matches!(action, Action::Decode) {
                let named = || crate::wire::parse(&with_type(event, &data)?).ok();
                if let Some(event) = crate::wire::parse(&data).ok().or_else(named) {
                    inspect(event);
                }
            } else if !matches!(action, Action::Skip) {
                parser = None;
                return;
            }
        }
        if size(&frames.buffer) > max_event_bytes {
            parser = None;
        }
    };
    let mut chunks = body.into_stream();
    let mut failed = false;
    Body::from_stream(futures_util::stream::poll_fn(move |cx| {
        let chunk = ready!(chunks.poll_next_unpin(cx));
        match &chunk {
            Some(Ok(chunk)) => feed(chunk, false),
            Some(Err(_)) => failed = true,
            None if failed => {}
            None => feed(&Bytes::new(), true),
        }
        Poll::Ready(chunk)
    }))
}
