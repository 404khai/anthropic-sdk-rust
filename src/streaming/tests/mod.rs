// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

mod bytes;
mod events;
mod lines;
mod sse;

use std::time::Duration;

use ::bytes::Bytes;
use futures_util::{StreamExt, stream::FusedStream};

use super::*;
use crate::{
    error::{Sent, StreamError},
    transport::{Body, SharedAsyncSleep},
};

const DEFAULT_MAX_EVENT_BYTES: usize = crate::Client::DEFAULT_MAX_EVENT_BYTES;
const REQUEST_ID: &str = "request-id";

fn answering(chunks: BodyChunks, request_id: &'static str) -> http::Response<BodyChunks> {
    let response = http::Response::builder().header(REQUEST_ID, request_id);
    response.body(chunks).expect("a response")
}

#[derive(Debug, serde::Deserialize, PartialEq)]
#[serde(tag = "type")]
enum ProbeEvent {
    #[serde(rename = "known")]
    Known { value: i64 },
    #[serde(untagged)]
    Unknown(serde_json::Value),
}

/// A timer that never fires.
fn no_timer() -> SharedAsyncSleep {
    SharedAsyncSleep::new(crate::transport::sleep_fn(|_| std::future::pending::<()>()))
}

fn test_bytes(body: Body) -> BodyChunks {
    BodyChunks::new(body, no_timer(), Duration::from_secs(60))
}

fn response_from(body: impl Into<Body>) -> BodyChunks {
    test_bytes(body.into())
}

/// A body that breaks off after `first`, whatever would follow.
fn broken_after(first: &'static [u8]) -> Body {
    let reset = std::io::Error::new(std::io::ErrorKind::ConnectionReset, "peer went away");
    let parts = [Ok(first), Err(reset), Ok(&b"never"[..])];
    Body::from_stream(futures_util::stream::iter(parts))
}

/// An SSE frame with the given event name and data.
fn sse(event: &str, data: &str) -> String {
    format!("event: {event}\ndata: {data}\n\n")
}

/// The name of an event that the client decodes.
const PROBE_EVENT: &str = "known";

/// A response whose body arrives in the given network chunks.
fn chunked_response(chunks: Vec<&'static [u8]>) -> BodyChunks {
    let stream = futures_util::stream::iter(
        chunks
            .into_iter()
            .map(|c| Ok::<_, std::io::Error>(c.to_vec())),
    );
    test_bytes(Body::from_stream(stream))
}

fn event_stream(
    chunks: BodyChunks,
    request_id: &'static str,
    max_event_bytes: usize,
) -> EventStream<ProbeEvent> {
    let mut response = answering(chunks, request_id);
    response
        .extensions_mut()
        .insert(MaxEventSize(max_event_bytes));
    EventStream::from_response(response)
}

fn jsonl_stream(
    chunks: BodyChunks,
    request_id: &'static str,
    max_event_bytes: usize,
) -> JsonlStream<serde_json::Value> {
    let mut response = answering(chunks, request_id);
    response
        .extensions_mut()
        .insert(MaxEventSize(max_event_bytes));
    JsonlStream::from_response(response)
}

async fn collect_probe(response: BodyChunks) -> Vec<Result<ProbeEvent, StreamError>> {
    event_stream(response, "req_sse", DEFAULT_MAX_EVENT_BYTES)
        .collect()
        .await
}
