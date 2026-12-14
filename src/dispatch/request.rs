// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What a call knows about its request before the first attempt.

use std::borrow::Cow;

use serde_json::Value;

use super::body::RequestBody;
use crate::{
    call::RequestOptions,
    error::CallError,
    wire::{View, Wire},
};

/// The request of a call, from which each attempt builds an `Outgoing`.
#[allow(clippy::struct_excessive_bools, reason = "independent facts")]
pub(crate) struct RequestParts {
    pub(crate) method: http::Method,
    pub(crate) path: Cow<'static, str>,
    pub(crate) query: Vec<(Cow<'static, str>, String)>,
    pub(crate) headers: Vec<(Cow<'static, str>, String)>,
    pub(crate) body: Option<RequestBody>,
    pub(crate) options: RequestOptions,
    /// Whether the request is not idempotent. If so, it is retried only after a 429 or an error
    /// that occurred before it was sent, such as a failed connection.
    pub(crate) non_idempotent: bool,
    /// Whether this is a custom request, made with `Client::get` or a similar method.
    pub(crate) custom: bool,
    /// `Some` if the response is streamed.
    pub(crate) streaming: Option<StreamKind>,
    /// The body field that was set to `true` to request a stream.
    pub(crate) stream_field: Option<&'static str>,
    pub(crate) qualifiers: Qualifiers,
    /// The generated method that makes the request.
    pub(crate) operation: Option<&'static crate::telemetry::Operation>,
    /// The error from building the request, which is returned instead of sending the request.
    pub(crate) error: Option<CallError>,
    /// The pagination scheme of a list request.
    pub(crate) scheme: Option<&'static crate::pagination::Scheme>,
    /// Whether a body that can be sent only once has been consumed.
    pub(crate) body_is_spent: bool,
    /// Whether the page is fetched for the stream that `auto_pager()` or `pages()` returns. If so,
    /// an invalid item does not fail the call. The page records the error, so that the stream can
    /// yield it and continue.
    pub(crate) for_stream: bool,
    /// The deprecations to warn about when the call is sent.
    pub(crate) deprecations: crate::telemetry::warnings::Deprecations,
    /// How many requests a new message batch has. `None` if the caller replaced the body.
    pub(crate) batch_size: Option<i64>,
}

impl From<Result<Self, CallError>> for RequestParts {
    fn from(request: Result<Self, CallError>) -> Self {
        request.unwrap_or_else(|error| Self {
            error: Some(error),
            ..Self::new(http::Method::GET, "")
        })
    }
}

impl RequestParts {
    /// Creates the request for a generated method.
    pub(crate) fn for_operation(
        operation: &'static crate::telemetry::Operation,
        method: http::Method,
        path: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            operation: Some(operation),
            ..Self::new(method, path)
        }
    }

    pub(crate) fn new(method: http::Method, path: impl Into<Cow<'static, str>>) -> Self {
        Self {
            method,
            path: path.into(),
            query: Vec::new(),
            headers: Vec::new(),
            body: None,
            options: RequestOptions::new(),
            non_idempotent: false,
            custom: false,
            streaming: None,
            stream_field: None,
            qualifiers: Qualifiers::default(),
            operation: None,
            error: None,
            scheme: None,
            body_is_spent: false,
            for_stream: false,
            deprecations: crate::telemetry::warnings::Deprecations::default(),
            batch_size: None,
        }
    }

    /// Counts the requests of a new message batch. `extra_field` can replace the list of the params.
    pub(crate) fn batch_size(mut self, params: &impl Wire) -> Self {
        params.view().for_each_entry(|name, value| {
            let size = match value {
                View::List(list) if name == "requests" => list.len(),
                View::Json(Value::Array(list)) if name == "requests" => list.len(),
                _ => return,
            };
            self.batch_size = i64::try_from(size).ok();
        });
        self
    }

    /// Takes the body for sending. A list request keeps a copy for the next page if the body is
    /// `RequestBody::Bytes`.
    pub(super) fn take_body(&mut self) -> Option<RequestBody> {
        if self.scheme.is_some()
            && let Some(copy) = self.body.as_ref().and_then(RequestBody::try_clone)
        {
            return Some(copy);
        }
        self.body_is_spent = self.body.is_some();
        self.body.take()
    }

    /// Returns a copy from which the request for the next page is built.
    pub(crate) fn for_next_page(&self) -> Self {
        Self {
            method: self.method.clone(),
            path: self.path.clone(),
            query: self.query.clone(),
            headers: self.headers.clone(),
            body: self.body.as_ref().and_then(RequestBody::try_clone),
            options: self.options.clone(),
            error: None,
            for_stream: false,
            ..*self
        }
    }
}

/// The name-value pairs that distinguish two API methods with the same path. They are added to the
/// request's extensions for middleware, and are not sent.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Qualifiers(pub(crate) &'static [(&'static str, &'static str)]);

impl Qualifiers {
    #[allow(dead_code, reason = "only helpers use it")]
    pub(crate) fn get(extensions: &http::Extensions, name: &str) -> Option<&'static str> {
        let Self(pairs) = extensions.get()?;
        pairs
            .iter()
            .find(|(given, _)| *given == name)
            .map(|(_, value)| *value)
    }
}

/// The kind of response that a streaming request expects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StreamKind {
    Sse,
    Jsonl,
    /// A file download.
    Bytes,
    /// The response to a custom request, as a stream of bytes.
    Raw,
    /// A response that is normally buffered, but that `Call::raw` returns with its body unread.
    Response,
}

impl StreamKind {
    pub(super) fn accept(self) -> Option<&'static str> {
        match self {
            Self::Sse => Some("text/event-stream"),
            Self::Jsonl => Some("application/x-jsonl"),
            Self::Bytes => Some("application/binary"),
            Self::Raw => Some("*/*"),
            Self::Response => None,
        }
    }
}
