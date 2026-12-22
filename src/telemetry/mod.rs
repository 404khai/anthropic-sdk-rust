// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Logging and tracing.
//!
//! # Logging
//!
//! The SDK logs through [`tracing`](https://docs.rs/tracing). Each event has a target (a name to
//! filter by), and the SDK's targets start with `anthropic`. Install a subscriber and set a level
//! for `anthropic`:
//!
//! ```no_run
//! // RUST_LOG=anthropic=debug cargo run
//! tracing_subscriber::fmt::init();
//! ```
//!
//! | Level | Events with targets under `anthropic::http` |
//! |---|---|
//! | `warn` | a 401 response (rejected access token) that is not retried with a new token because the request body is a stream that cannot be sent again; logged once per process |
//! | `info` | retries, with the reason, the delay and the retries left |
//! | `debug` | requests, responses and failed calls: method, URL without the query, status, request id and headers |
//! | `trace` | bodies that are not streamed, under the target `anthropic::http::body` |
//!
//! The events of one call have the same number in their `call` field. Request header values are
//! redacted unless they are known to be safe. JSON bodies are logged with secret fields such as
//! `access_token` redacted. A response that is text but not JSON, such as HTML or form data, is
//! logged unredacted, and so is a binary body of an error status. For other bodies, and for bodies
//! of 1 MiB or more, only the size is logged.
//!
//! Under the target `anthropic`, the SDK logs deprecation warnings, each once per client. It also
//! reports invalid response fields that did not fail the call, such as a constant that is null.
//! Authentication uses the target `anthropic::credentials`.
//!
//! The SDK installs no subscriber and reads no environment variable for logging. If the program
//! never sets a subscriber, events are forwarded to the [`log`](https://docs.rs/log) crate. This
//! needs the SDK's `log` feature, which is enabled by default.
//!
//! # Tracing
//!
//! With the `opentelemetry-0_33` feature, each call of an API method creates a span through
//! the [OpenTelemetry API](https://docs.rs/opentelemetry). Set a global tracer provider and a
//! global propagator. The propagator adds the `traceparent` header to requests.
//!
//! ```
//! # #[cfg(feature = "opentelemetry-0_33")] {
//! use opentelemetry::global;
//! use opentelemetry_sdk::{propagation::TraceContextPropagator, trace::SdkTracerProvider};
//!
//! let provider = SdkTracerProvider::builder()
//!     // .with_batch_exporter(exporter)
//!     .build();
//! global::set_tracer_provider(provider.clone());
//! global::set_text_map_propagator(TraceContextPropagator::new());
//! # }
//! ```
//!
//! A span covers the retries of a call and the stream that it returns. Its parent is the span
//! that is current when the call is awaited.
//!
//! If a call [resumes the model's turn](crate::ClientBuilder::beta_max_resumes), each request that
//! resumes the turn has its own span. If the reply is streamed, the parent of that span is the span
//! that is current when the stream is read.
//!
//! | Status | Meaning |
//! |---|---|
//! | `Ok` | the call succeeded, or the [raw response](crate::Call::raw) of a non-streaming call was dropped unread |
//! | `Error` | the call failed |
//! | unset | the call or its stream was dropped early, or the stream closed and success is unknown (the streams of some API methods have no event that marks their end) |
//!
//! If you read a raw response as bytes or raw events, the status is `Ok` when the body ends, even
//! if the body is an error or is not an event stream.
//!
//! A call with an invalid path parameter, such as an empty id, has no span. Custom requests such
//! as [`Client::get`](crate::Client::get) and requests for access tokens have none either.
//!
//! By default, spans do not include the content of requests and responses.
#![cfg_attr(
    feature = "opentelemetry-0_33",
    doc = "See [`OpenTelemetry`] for the settings and [`OpenTelemetry::from_env`] for their environment variables."
)]
//!
//! ## With tracing-opentelemetry
//!
//! The [`tracing-opentelemetry`](https://docs.rs/tracing-opentelemetry) layer exports `tracing`
//! spans, such as those of `#[tracing::instrument]`. If you create its tracer from the provider
//! that you set as global, these spans and the SDK's spans form one trace, in which each
//! new span is a child of the current span. Use its release for the same `opentelemetry` version,
//! and `#[tracing::instrument(skip_all)]`, which keeps arguments such as request params out of spans.
//!
//! The layer exports log events as span events. These never include bodies, but can include error
//! messages. To exclude the SDK's log events, filter the layer with
//! `EnvFilter::new("info,anthropic=off")`.
//!
//! ## If no spans arrive
//!
//! The global provider is specific to one version of the `opentelemetry` crate, and this feature
//! uses 0.33. `cargo tree -d` shows whether your program uses another version. Passing the
//! provider to `OpenTelemetry::tracer_provider` turns a version mismatch into a compile error.
//!
//! Spans end inside the async runtime. A simple exporter with a blocking HTTP client is not
//! supported there, so use a batch exporter.
#![doc(alias("logging", "opentelemetry", "otel", "tracing"))]

use std::{
    cell::OnceCell,
    collections::HashSet,
    sync::{Mutex, PoisonError},
};

use serde_json::Value;

#[cfg(feature = "opentelemetry-0_33")]
mod attributes;
#[cfg(feature = "opentelemetry-0_33")]
mod call;
#[cfg(feature = "opentelemetry-0_33")]
mod content;
pub(crate) mod log;
#[cfg(feature = "opentelemetry-0_33")]
mod message;
#[cfg(not(feature = "opentelemetry-0_33"))]
mod noop;
mod operation;
#[cfg(feature = "opentelemetry-0_33")]
mod options;
#[cfg(feature = "opentelemetry-0_33")]
mod span;
pub(crate) mod warnings;

#[cfg(feature = "opentelemetry-0_33")]
use attributes::reads_request_field;
#[cfg(feature = "opentelemetry-0_33")]
pub(crate) use call::{CallSpan, is_trace_header};
#[cfg(not(feature = "opentelemetry-0_33"))]
use noop::reads_request_field;
#[cfg(not(feature = "opentelemetry-0_33"))]
pub(crate) use noop::{CallSpan, Span, Tracer, is_trace_header};
pub(crate) use operation::{Operation, Reply};
#[cfg(feature = "opentelemetry-0_33")]
pub use options::{ContentMode, OpenTelemetry, Traces};
#[cfg(feature = "opentelemetry-0_33")]
pub(crate) use span::{Span, Tracer};

/// A call of a generated API method, before its first attempt.
#[cfg_attr(not(feature = "opentelemetry-0_33"), allow(dead_code))]
pub(crate) struct Request<'a> {
    pub(crate) operation: &'static Operation,
    pub(crate) method: &'a http::Method,
    pub(crate) path: &'a str,
    pub(crate) headers: &'a dyn Fn() -> http::HeaderMap,
    /// The body. Empty for a form or a stream.
    pub(crate) bytes: &'a [u8],
    pub(crate) parsed: OnceCell<Value>,
    pub(crate) warned: &'a Warned,
    pub(crate) event_stream: bool,
    pub(crate) conversation_id: Option<&'a str>,
    pub(crate) batch_size: Option<i64>,
}

impl Request<'_> {
    /// The body, reduced to the fields that logs and spans use.
    pub(crate) fn body(&self) -> &Value {
        self.parsed.get_or_init(|| {
            crate::wire::fields(self.bytes, |name| reads_request_field(self.operation, name))
        })
    }

    /// Returns the body fields in `names`. Parsing stops once all are found, so this is
    /// cheapest for fields that are serialized first.
    pub(crate) fn first_fields(&self, names: &[&str]) -> Value {
        crate::wire::fields_up_to(names.len(), self.bytes, |name| names.contains(&name))
    }
}

/// The span and the log events of one call.
#[derive(Clone)]
pub(crate) struct Observer {
    pub(crate) span: CallSpan,
    pub(crate) log: log::CallLog,
}

/// The warnings that a client has logged, as pairs of a kind and a subject, such as a deprecation
/// and the deprecated name.
#[derive(Default)]
pub(crate) struct Warned(Mutex<HashSet<(WarningKind, &'static str)>>);

impl Warned {
    pub(crate) fn contains(&self, kind: WarningKind, subject: &'static str) -> bool {
        let warned = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        warned.contains(&(kind, subject))
    }

    /// Records the warning and returns `subject`. Pass `mark(…)` as a field value of `warn!`,
    /// which evaluates it only if the event is logged. `enabled!` cannot tell whether the event
    /// will be logged, because it does not see loggers of the `log` crate.
    pub(crate) fn mark(&self, kind: WarningKind, subject: &'static str) -> &'static str {
        let mut warned = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        warned.insert((kind, subject));
        subject
    }
}

#[derive(PartialEq, Eq, Hash)]
pub(crate) enum WarningKind {
    DeprecatedModel,
    ThinkingEnabled,
}

pub(crate) fn remove_trace_headers(headers: &mut http::HeaderMap) {
    let names = headers.keys().filter(|name| is_trace_header(name.as_str()));
    for name in names.cloned().collect::<Vec<_>>() {
        headers.remove(name);
    }
}

fn is_w3c_trace_header(name: &str) -> bool {
    ["traceparent", "tracestate", "baggage"]
        .iter()
        .any(|known| known.eq_ignore_ascii_case(name))
}
