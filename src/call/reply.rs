// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Cow, sync::Arc};

use bytes::Bytes;
use serde::de::DeserializeOwned;

use crate::{
    dispatch::{Target, header_str, request_id},
    error::{ApiError, CallError, DecodeError},
    streaming::{BodyChunks, ByteStream},
    telemetry::CallSpan,
    unvalidated::{Head, JsonSlice, Unvalidated},
    wire::{self, Decoded, InvalidField, View, Wire},
};

/// A successful response that has not been decoded yet.
pub(crate) struct RawReply {
    pub(crate) target: Arc<Target>,
    pub(crate) retries_taken: u32,
    pub(crate) head: http::response::Parts,
    pub(crate) body: ReplyBody,
    pub(crate) span: CallSpan,
    pub(crate) max_response_bytes: usize,
    /// The state needed to request the next page.
    pub(crate) listing: Option<Box<crate::pagination::Listing>>,
}

/// A response extension that marks the call as lenient (see `Call::lenient_responses`).
#[derive(Clone, Copy)]
pub(crate) struct LenientResponse;

/// A function that decodes a body, or one item of a stream.
pub(crate) type Decode<T> = fn(&str, &http::response::Parts) -> Result<T, DecodeError>;

/// Decodes a generated type (one that implements `Wire`).
pub(crate) fn decode_reply<T: Wire>(
    json: &str,
    head: &http::response::Parts,
) -> Result<T, DecodeError> {
    let mut value = T::empty();
    fill(&mut value, T::name(), json, head)?;
    Ok(value)
}

pub(crate) fn decode_unvalidated<T>(
    json: &str,
    head: &http::response::Parts,
) -> Result<Unvalidated<T>, DecodeError> {
    parse_slice(json, head).map(JsonSlice::unvalidated)
}

/// Decodes a type chosen by the caller.
pub(crate) fn decode_custom<T: DeserializeOwned>(
    json: &str,
    head: &http::response::Parts,
) -> Result<T, DecodeError> {
    wire::parse(json).map_err(|source| DecodeError::custom(source, json.to_owned(), Head::of(head)))
}

/// Whether the body of a successful response is an API error, such as one that a gateway sends
/// with status 200.
pub(crate) fn is_api_error(json: &str) -> bool {
    let body: serde_json::Value = wire::from_str(json).unwrap_or_default();
    body["type"] == "error" && body["error"].is_object()
}

fn fill(
    value: &mut dyn Wire,
    name: &'static str,
    json: &str,
    head: &http::response::Parts,
) -> Result<(), DecodeError> {
    let decoded = wire::fill_from_str(value, json)
        .map_err(|source| DecodeError::parse(source, json.to_owned(), Head::of(head)))?;
    check_fields(decoded, name, head).map_err(|invalid| {
        DecodeError::invalid(name, invalid, json.to_owned(), Head::of(head))
            .suggest_unvalidated(is_lenient(head))
    })
}

fn parse_slice(json: &str, head: &http::response::Parts) -> Result<JsonSlice, DecodeError> {
    let head = Head::of(head);
    JsonSlice::parse(json, Some(Arc::clone(&head))).map_err(|error| DecodeError::new(error, head))
}

/// Returns the invalid fields as an error, unless the call is lenient and accepts them.
fn check_fields(
    decoded: Decoded,
    name: &str,
    head: &http::response::Parts,
) -> Result<(), Vec<InvalidField>> {
    decoded.into_result(is_lenient(head), name, || {
        request_id(&head.headers).map(str::to_owned)
    })
}

pub(crate) fn is_lenient(head: &http::response::Parts) -> bool {
    head.extensions.get::<LenientResponse>().is_some()
}

/// The response headers that are stored in a decoded value.
#[derive(Clone, Debug)]
#[allow(clippy::struct_field_names, reason = "named after the accessors")]
pub(crate) struct ResponseIds {
    pub(crate) request_id: Option<Box<str>>,
    pub(crate) request_workspace_id: Option<Box<str>>,
}

impl ResponseIds {
    pub(crate) fn of(headers: &http::HeaderMap) -> Self {
        Self {
            request_id: request_id(headers).map(Into::into),
            request_workspace_id: crate::dispatch::header_str(headers, "anthropic-workspace-id")
                .map(Into::into),
        }
    }
}

pub(crate) enum ReplyBody {
    Buffered(Bytes),
    Streaming(BodyChunks),
}

impl RawReply {
    pub(crate) fn api_error_in(&self, json: &str) -> Option<ApiError> {
        is_api_error(json).then(|| {
            let sent = self.head.extensions.get().cloned();
            ApiError::from_response(
                Arc::clone(&self.target),
                &sent.unwrap_or_default(),
                self.head.status,
                self.head.headers.clone(),
                json.to_owned(),
            )
        })
    }

    /// Returns the body of a non-streaming call.
    pub(crate) fn bytes(&self) -> &Bytes {
        match &self.body {
            ReplyBody::Buffered(bytes) => bytes,
            ReplyBody::Streaming(_) => {
                unreachable!("the body of a non-streaming call is buffered")
            }
        }
    }

    /// Returns the response of a streaming call.
    pub(crate) fn into_chunks(mut self) -> http::Response<BodyChunks> {
        self.span.reading();
        if self.span.is_recording() {
            self.head.extensions.insert(self.span);
        }
        match self.body {
            ReplyBody::Streaming(chunks) => http::Response::from_parts(self.head, chunks),
            ReplyBody::Buffered(_) => {
                unreachable!("the body of a streaming call is not buffered")
            }
        }
    }

    pub(super) async fn buffered(self) -> Result<Self, CallError> {
        let ReplyBody::Streaming(chunks) = self.body else {
            return Ok(self);
        };
        self.span.reading();
        let mut stream = ByteStream::from_response(http::Response::from_parts(self.head, chunks));
        let body = ReplyBody::Buffered(
            stream
                .rest(self.max_response_bytes)
                .await
                .inspect_err(|error| self.span.fail(error))?,
        );
        Ok(Self {
            head: stream.head,
            body,
            ..self
        })
    }

    pub(crate) fn json<T: Wire>(self) -> Result<T, CallError> {
        let mut value = T::empty();
        self.fill(&mut value, T::name())?;
        Ok(value)
    }

    fn fill(&self, value: &mut dyn Wire, name: &'static str) -> Result<(), CallError> {
        let text = self.json_text();
        let json = match (text.trim(), value.view()) {
            ("", View::Unset) => "null",
            ("", View::Object(_)) if self.head.status == 204 => "{}",
            _ => &text,
        };
        let filled = fill(value, name, json, &self.head).and_then(|()| {
            if wire::is_error_envelope(value.view()) {
                let invalid = vec![InvalidField::error_body()];
                return Err(DecodeError::invalid(
                    name,
                    invalid,
                    json.to_owned(),
                    Head::of(&self.head),
                ));
            }
            Ok(())
        });
        if let Err(error) = filled {
            let is_error_body = error.invalid_fields() == [InvalidField::error_body()];
            let api = is_error_body.then(|| self.api_error_in(json));
            return Err(api.flatten().map_or(error.into(), Into::into));
        }
        wire::set_response_ids(value, || ResponseIds::of(&self.head.headers));
        Ok(())
    }

    pub(super) fn unvalidated<T>(self) -> Result<Unvalidated<T>, CallError> {
        let text = self.json_text();
        let is_empty = self.head.status == 204 && text.trim().is_empty();
        let json = if is_empty { "{}" } else { &text };
        let json = parse_slice(json, &self.head)?;
        Ok(json.body().unvalidated())
    }

    pub(super) fn optional_unvalidated<T>(self) -> Result<Option<Unvalidated<T>>, CallError> {
        let is_none = matches!(self.json_text().trim(), "" | "null");
        (!is_none).then(|| self.unvalidated()).transpose()
    }

    /// Decodes a type chosen by the caller. An empty body is treated as `null`.
    pub(crate) fn json_or_empty<T: DeserializeOwned>(self) -> Result<T, CallError> {
        if is_zero_sized::<T>()
            && let Ok(unit) = serde_json::from_str("null")
        {
            return Ok(unit);
        }
        let text = self.json_text();
        if text.trim().is_empty() {
            return self.decode(|_| {
                serde_json::from_str("null").map_err(|_| {
                    serde::de::Error::custom(
                        "the response body is empty; to accept an empty body, use `()`, `Option<T>` or `serde_json::Value` as the response type",
                    )
                })
            });
        }
        decode_custom(&text, &self.head)
            .map_err(|error| self.api_error_in(&text).map_or(error.into(), Into::into))
    }

    /// Like `json_or_empty`, but decodes a `text/*` body as a string if `T` accepts one.
    pub(crate) fn json_or_text<T: DeserializeOwned>(self) -> Result<T, CallError> {
        if (self.head.status == 204 || is_zero_sized::<T>())
            && let Ok(nothing) = serde_json::from_str("null")
        {
            return Ok(nothing);
        }
        let content_type = header_str(&self.head.headers, http::header::CONTENT_TYPE);
        if content_type.is_some_and(|kind| kind.to_ascii_lowercase().starts_with("text/"))
            && let Ok(value) = self.decode(|text| serde_json::from_value(text.into()))
        {
            return Ok(value);
        }
        self.json_or_empty()
    }

    /// Returns the body as text. Invalid UTF-8 is replaced with U+FFFD, so that a few bad bytes,
    /// for example from a proxy, do not fail the whole response.
    pub(crate) fn json_text(&self) -> Cow<'_, str> {
        crate::dispatch::json_text(self.bytes())
    }

    pub(crate) fn decode<T>(
        &self,
        decode: impl Fn(&str) -> serde_json::Result<T>,
    ) -> Result<T, CallError> {
        let text = self.json_text();
        wire::with_lone_surrogates_replaced(&text, decode).map_err(|source| {
            DecodeError::parse(source, text.to_string(), Head::of(&self.head)).into()
        })
    }
}

/// `()`, `IgnoredAny` and unit structs contain no data, so they accept any body.
fn is_zero_sized<T>() -> bool {
    size_of::<T>() == 0
}
