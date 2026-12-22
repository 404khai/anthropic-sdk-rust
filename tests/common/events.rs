// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Stream events as the API sends them, and responses that carry them.

use anthropic::transport::{Body, Bytes, TransportError, http};
use futures_util::{StreamExt, stream};
use serde_json::{Value, json};

use super::messages::{paused, text_block};

/// Frames one event.
pub fn frame(event: &Value) -> String {
    let name = event["type"].as_str().expect("an event's type");
    format!("event: {name}\ndata: {event}\n\n")
}

/// Frames events, one after the other.
pub fn frames(events: &[Value]) -> String {
    events.iter().map(frame).collect()
}

/// Returns a response with an event stream as its body.
pub fn event_stream(body: impl Into<Body>) -> http::Response<Body> {
    http::Response::builder()
        .header(http::header::CONTENT_TYPE, "text/event-stream")
        .header("request-id", "req_1")
        .body(body.into())
        .unwrap()
}

/// Returns a body that sends `first` and then stalls.
pub fn then_stall(first: impl Into<Bytes>) -> Body {
    let first = stream::iter([Ok::<_, TransportError>(first.into())]);
    Body::from_stream(first.chain(stream::pending()))
}

/// Returns a body that sends `first` and then fails.
pub fn then_reset(first: impl Into<Bytes>) -> Body {
    Body::from_stream(stream::iter([
        Ok(first.into()),
        Err(TransportError::io("reset")),
    ]))
}

/// Splits a message into its events: one delta for each word of a text, and one for an input.
pub fn events_of(message: &Value) -> Vec<Value> {
    let mut start = message.clone();
    start["content"] = json!([]);
    start["stop_reason"] = Value::Null;
    start["usage"] = json!({
        "input_tokens": message["usage"]["input_tokens"],
        "output_tokens": 1,
    });
    let mut events = vec![json!({ "type": "message_start", "message": start })];
    for (index, content) in (0..).zip(message["content"].as_array().expect("content")) {
        let mut empty = content.clone();
        let deltas = match content["type"].as_str() {
            Some("text") => {
                empty["text"] = json!("");
                let words = content["text"].as_str().unwrap().split_inclusive(' ');
                words.map(|word| text(index, word)).collect()
            }
            Some("tool_use" | "server_tool_use" | "mcp_tool_use") => {
                empty["input"] = json!({});
                vec![input(index, &content["input"].to_string())]
            }
            _ => Vec::new(),
        };
        events.push(block(index, empty));
        events.extend(deltas);
        events.push(stop_block(index));
    }
    events.push(json!({
        "type": "message_delta",
        "delta": { "stop_reason": message["stop_reason"], "stop_sequence": null },
        "usage": message["usage"],
    }));
    events.push(stop());
    events
}

pub fn start() -> Value {
    json!({
        "type": "message_start",
        "message": {
            "id": "msg_1",
            "type": "message",
            "role": "assistant",
            "model": "claude-opus-5-5",
            "content": [],
            "stop_reason": null,
            "stop_sequence": null,
            "usage": { "input_tokens": 9, "output_tokens": 1 },
        },
    })
}

pub fn block(index: impl Into<Value>, block: Value) -> Value {
    json!({ "type": "content_block_start", "index": index.into(), "content_block": block })
}

pub fn delta(index: impl Into<Value>, delta: Value) -> Value {
    json!({ "type": "content_block_delta", "index": index.into(), "delta": delta })
}

pub fn text(index: impl Into<Value>, text: &str) -> Value {
    delta(index, json!({ "type": "text_delta", "text": text }))
}

pub fn input(index: impl Into<Value>, piece: &str) -> Value {
    delta(
        index,
        json!({ "type": "input_json_delta", "partial_json": piece }),
    )
}

pub fn stop_block(index: impl Into<Value>) -> Value {
    json!({ "type": "content_block_stop", "index": index.into() })
}

pub fn cut_block(index: impl Into<Value>) -> Value {
    json!({ "type": "content_block_stop", "index": index.into(), "incomplete": true })
}

pub fn end(reason: &str) -> Value {
    message_delta(json!({ "stop_reason": reason, "stop_sequence": null }))
}

pub fn message_delta(delta: Value) -> Value {
    json!({ "type": "message_delta", "delta": delta, "usage": { "output_tokens": 12 } })
}

pub fn stop() -> Value {
    json!({ "type": "message_stop" })
}

/// Returns the events of a reply with the text "Hello world".
pub fn hello() -> Vec<Value> {
    vec![
        start(),
        block(0, json!({ "type": "text", "text": "" })),
        text(0, "Hello"),
        text(0, " world"),
        stop_block(0),
        end("end_turn"),
        stop(),
    ]
}

pub fn paused_events() -> Vec<Value> {
    let details = paused("max_tokens", "a", [])["stop_details"].take();
    vec![
        start(),
        block(0, text_block("Hi.")),
        stop_block(0),
        block(1, text_block("")),
        text(1, "Hel"),
        cut_block(1),
        message_delta(json!({ "stop_reason": "max_tokens", "stop_details": details })),
        stop(),
    ]
}

pub fn tool() -> Value {
    json!({ "type": "tool_use", "id": "toolu_1", "name": "weather", "input": {} })
}

/// Returns the events of a reply with thinking, and a text and a tool call whose deltas interleave.
pub fn mixed() -> Vec<Value> {
    let citation = json!({
        "type": "char_location",
        "cited_text": "green",
        "document_index": 0,
        "document_title": null,
        "start_char_index": 0,
        "end_char_index": 5,
        "file_id": null,
    });
    vec![
        start(),
        block(
            0,
            json!({ "type": "thinking", "thinking": "", "signature": "" }),
        ),
        delta(0, json!({ "type": "thinking_delta", "thinking": "Hm" })),
        delta(0, json!({ "type": "thinking_delta", "thinking": "m" })),
        delta(0, json!({ "type": "signature_delta", "signature": "c2ln" })),
        stop_block(0),
        block(1, json!({ "type": "text", "text": "" })),
        block(2, tool()),
        text(1, "It is "),
        input(2, ""),
        input(2, "{\"city\": \"Pa"),
        delta(
            1,
            json!({ "type": "citations_delta", "citation": citation }),
        ),
        text(1, "green"),
        input(2, "ris\", \"days\": 2"),
        input(2, "}"),
        delta(1, json!({ "type": "future_delta" })),
        stop_block(1),
        stop_block(2),
        end("tool_use"),
        stop(),
    ]
}
