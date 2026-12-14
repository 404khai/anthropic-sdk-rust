// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Shared test support. Which parts are used depends on the test binary and its features.
#![allow(dead_code, deprecated, unused_imports, unused_macros)]

mod api;
#[cfg(feature = "test-util")]
mod leaks;
#[cfg(feature = "test-util")]
mod mock;
mod server;
#[cfg(all(feature = "test-util", feature = "opentelemetry-0_33"))]
pub mod spans;

use anthropic::{ApiError, Call, CallError, Client, ClientBuilder, error::RequestError};

#[cfg(feature = "test-util")]
pub use self::leaks::*;
#[cfg(feature = "test-util")]
pub use self::mock::*;
pub use self::{api::*, server::*};

pub const ERROR_BODY: &str =
    r#"{"type":"error","error":{"type":"invalid_request_error","message":"wire test boom"}}"#;

pub fn leak(text: String) -> &'static str {
    text.leak()
}

pub fn builder_with_key(key: &str) -> ClientBuilder {
    with_key(Client::builder(), key)
}

/// The value of `CREDENTIAL_HEADER` for a key.
pub fn as_sent(key: &str) -> &'static str {
    leak(format!("{CREDENTIAL_PREFIX}{key}"))
}

/// Formats a server-sent event that the client decodes.
pub fn event(name: &str, data: &str) -> String {
    format!("event: {name}\ndata: {data}\n\n")
}

/// The request that a method sends.
pub struct Expected {
    pub method: &'static str,
    pub target: Option<&'static str>,
    pub headers: &'static [(&'static str, &'static str)],
    pub json_body: bool,
}

impl Expected {
    pub fn assert_request_line(&self, request: &Recorded) {
        assert_eq!(request.method, self.method);
        if let Some(target) = self.target {
            assert_eq!(request.path(), target);
        }
        for (name, value) in self.headers {
            assert_eq!(request.header_values(name), [*value], "{name}");
        }
    }

    pub fn assert_sent(&self, request: &Recorded) {
        self.assert_request_line(request);
        if self.json_body {
            assert_eq!(request.header_values("content-type"), ["application/json"]);
            serde_json::from_str::<serde_json::Value>(&request.body).expect("a JSON body");
        } else {
            assert_eq!(request.body, "");
        }
    }
}

/// How a list method pages.
pub struct List {
    pub method: &'static str,
    pub path: &'static str,
    pub items_field: &'static str,
    pub has_more_field: Option<&'static str>,
    pub next_field: &'static str,
    pub next_param: &'static str,
    /// A param that the call sets, as the query has it.
    pub other_param: Option<(&'static str, &'static str)>,
    pub passes_over_empty_pages: bool,
    pub item: &'static str,
}

/// A failure that is worth a retry, at once.
pub fn busy(status: u16) -> Exchange {
    Exchange::new(status, ERROR_BODY).header("retry-after-ms", "1")
}

/// A client aimed at the scripted server, on the default transport.
#[cfg(feature = "reqwest")]
pub fn wire_client(base_url: &str, max_retries: u32) -> Client {
    builder_with_key("wire-test-key")
        .base_url(base_url)
        .max_retries(max_retries)
        .build()
        .expect("client")
}

/// Awaits a call and drops its reply.
pub async fn answered<T>(call: Call<T>) -> Result<(), CallError> {
    call.await.map(drop)
}

/// Whether the SDK refused to send the request, for this reason.
pub fn is_refused(err: &CallError, variant: &str) -> bool {
    matches!(err, CallError::Request(e) if variant_of(e) == variant)
}

/// The name of the variant of a `RequestError` or a `ConfigError`.
pub fn variant_of(error: &impl std::fmt::Debug) -> String {
    let shown = format!("{error:?}");
    shown.split(' ').next().unwrap_or_default().to_owned()
}

/// Like `is_refused`, and the error names its subject.
pub fn is_refused_for(err: &CallError, variant: &str, name: &str) -> bool {
    let named = match err {
        CallError::Request(
            RequestError::InvalidHeaderValue { name, .. }
            | RequestError::InvalidPathParam { name, .. }
            | RequestError::UploadRead { filename: name, .. },
        ) => name,
        _ => return false,
    };
    is_refused(err, variant) && named == name && err.to_string().contains(name)
}

/// Whether a connection broke off, rather than failing to open or timing out.
pub fn is_broken(err: &CallError) -> bool {
    matches!(err, CallError::Connection(e) if !e.is_connect())
}

/// The API error inside the SDK error, or a panic naming what arrived instead.
pub fn api_error(err: &CallError) -> &ApiError {
    match err {
        CallError::Api(api) => api,
        other => panic!("expected CallError::Api, got {other:?}"),
    }
}

/// The status of an API error.
pub fn status_of(err: &CallError) -> Option<u16> {
    err.status().map(|status| status.as_u16())
}
