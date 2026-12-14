// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Transcodes AWS's binary event streams into the server-sent events of the Claude API.

use std::{ops::ControlFlow, sync::Arc};

use aws_smithy_eventstream::frame::read_message_from;
use aws_smithy_types::event_stream::Message;
use base64::Engine;
use bytes::{Bytes, BytesMut};
use futures_util::StreamExt;
use serde::de::IgnoredAny;
use serde_json::{Value, json};

use crate::{
    dispatch::lossy_string,
    error::DecodeError,
    host::JsonObject,
    platforms::aws_auth::redaction::Secrets,
    streaming::ServerSentEvent,
    transport::{Body, BoxError},
    unvalidated::Head,
};

/// An AWS event stream message has up to 24 MiB of payload, up to 128 KiB of headers and 16 bytes
/// of framing.
const MAX_MESSAGE_LEN: usize = 24 * 1024 * 1024 + 128 * 1024 + 16;

pub(super) fn is_event_stream(response: &http::Response<Body>) -> bool {
    crate::dispatch::header_str(response.headers(), http::header::CONTENT_TYPE)
        .and_then(|content_type| content_type.split(';').next())
        .is_some_and(|media_type| {
            let media_type = media_type.trim();
            media_type.eq_ignore_ascii_case("application/vnd.amazon.eventstream")
        })
}

pub(super) fn into_sse(
    response: http::Response<Body>,
    max_event_bytes: usize,
    secrets: Secrets,
) -> http::Response<Body> {
    let (mut head, body) = response.into_parts();
    head.headers.insert(
        http::header::CONTENT_TYPE,
        http::HeaderValue::from_static("text/event-stream; charset=utf-8"),
    );
    head.headers.remove(http::header::CONTENT_LENGTH);
    let transcoder = Transcoder {
        head: Head::of(&head),
        max_event_bytes,
        secrets,
        buffer: BytesMut::new(),
        end: None,
    };
    let state = (Box::pin(body.into_stream()), transcoder);
    let events = futures_util::stream::unfold(Some(state), |state| async move {
        let (mut chunks, mut transcoder) = state?;
        if let Some(end) = transcoder.end.take() {
            return end.err().map(|error| (Err(error), None));
        }
        match chunks.next().await {
            // An empty chunk is yielded too, because it resets the read timeout.
            Some(Ok(chunk)) => Some((Ok(transcoder.push(&chunk)), Some((chunks, transcoder)))),
            Some(Err(error)) => Some((Err(error), None)),
            None if transcoder.buffer.is_empty() => None,
            None => Some((Err(crate::CallError::truncated_event("").into()), None)),
        }
    });
    http::Response::from_parts(head, Body::from_stream(events.fuse()))
}

struct Transcoder {
    head: Arc<Head>,
    max_event_bytes: usize,
    secrets: Secrets,
    buffer: BytesMut,
    /// The result that ends the stream, held until the events before it have been yielded.
    end: Option<Result<(), BoxError>>,
}

impl Transcoder {
    /// Buffers `chunk` and returns the server-sent events of all messages that are now complete.
    fn push(&mut self, chunk: &[u8]) -> Bytes {
        self.buffer.extend_from_slice(chunk);
        let mut events = Vec::new();
        match self.drain(&mut events) {
            Ok(ControlFlow::Continue(())) => {}
            Ok(ControlFlow::Break(())) => self.end = Some(Ok(())),
            Err(error) => self.end = Some(Err(error)),
        }
        events.into()
    }

    fn drain(&mut self, events: &mut Vec<u8>) -> Result<ControlFlow<()>, BoxError> {
        while let Some(message) = self.next_message()? {
            if write_event(&message, &self.head, &self.secrets, events)?.is_break() {
                return Ok(ControlFlow::Break(()));
            }
        }
        Ok(ControlFlow::Continue(()))
    }

    fn next_message(&mut self) -> Result<Option<Message>, BoxError> {
        let Some(length) = self.buffer.first_chunk() else {
            return Ok(None);
        };
        let length = u32::from_be_bytes(*length) as usize;
        if length > MAX_MESSAGE_LEN {
            return Err(
                "the event stream has a message that is larger than the format allows".into(),
            );
        }
        // Base64 makes an event a third longer, and headers and padding add to that. Twice the
        // limit plus 2 KiB leaves room for both.
        if length / 2 > self.max_event_bytes.saturating_add(1024) {
            let error = DecodeError::too_large(Arc::clone(&self.head));
            return Err(crate::StreamError::from(error).into());
        }
        if self.buffer.len() < length {
            return Ok(None);
        }
        Ok(Some(read_message_from(self.buffer.split_to(length))?))
    }
}

/// Writes a `chunk` event, an `exception` or an `error` as a server-sent event, and skips messages
/// of other types. Fails if the message has no type. Returns `Break` after an `exception` or
/// `error`, which ends the stream.
fn write_event(
    message: &Message,
    head: &Arc<Head>,
    secrets: &Secrets,
    events: &mut Vec<u8>,
) -> Result<ControlFlow<()>, BoxError> {
    let header = |name: &str| {
        let header = message
            .headers()
            .iter()
            .find(|header| header.name().as_str() == name)?;
        Some(header.value().as_string().ok()?.as_str())
    };
    let payload: Value;
    let (error_type, error_message) = match header(":message-type") {
        Some("event") if header(":event-type") == Some("chunk") => {
            let mut text = message.payload().clone();
            write_chunk(&mut text, secrets, events).map_err(|error| {
                let hide = |text| lossy_string(secrets.hide_in(text));
                let source = serde::de::Error::custom(hide(error.to_string().into()));
                let error = DecodeError::parse(source, hide(text), Arc::clone(head));
                crate::StreamError::from(error.with_subject("an event"))
            })?;
            return Ok(ControlFlow::Continue(()));
        }
        Some("exception") => {
            payload = crate::wire::from_slice(message.payload()).unwrap_or_default();
            let text = payload["message"].as_str().or(payload["Message"].as_str());
            (header(":exception-type"), text)
        }
        Some("error") => (header(":error-code"), header(":error-message")),
        Some(_) => return Ok(ControlFlow::Continue(())),
        None => return Err("the event stream has a message without a type".into()),
    };
    let error_type = error_type.unwrap_or("UnknownError");
    let error_message = error_message.unwrap_or(error_type);
    let error = json!({
        "type": "error",
        "error": { "type": error_type, "message": error_message },
    });
    write_sse("error", error.to_string().into(), secrets, events);
    Ok(ControlFlow::Break(()))
}

/// Writes the event in a `chunk`. `text` is the payload, and becomes the event once it is decoded.
fn write_chunk(text: &mut Bytes, secrets: &Secrets, events: &mut Vec<u8>) -> Result<(), BoxError> {
    #[derive(serde::Deserialize)]
    struct Chunk {
        bytes: Option<String>,
    }

    let chunk: Chunk = serde_json::from_slice(text)?;
    let Some(bytes) = chunk.bytes.filter(|bytes| !bytes.is_empty()) else {
        return Ok(());
    };
    *text = base64::engine::general_purpose::STANDARD
        .decode(bytes)?
        .into();
    serde_json::from_str::<IgnoredAny>(std::str::from_utf8(text)?)?;
    let event = JsonObject::parse(text);
    // An event without a `type` field, such as a keep-alive from a proxy, is dropped.
    if let Some(name) = event.and_then(|event| event.get::<String>("type")) {
        write_sse(&name, std::mem::take(text), secrets, events);
    }
    Ok(())
}

/// Writes a server-sent event. An error could repeat the request's credentials, so they are hidden.
fn write_sse(name: &str, data: Bytes, secrets: &Secrets, events: &mut Vec<u8>) {
    let data = if name == "error" {
        secrets.hide_in(data)
    } else {
        data
    };
    events.extend(ServerSentEvent::new(name, &lossy_string(data)).as_bytes());
}
