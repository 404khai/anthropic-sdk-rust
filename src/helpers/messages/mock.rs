// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use serde::Serialize;
use serde_json::{Value, json};

use crate::{
    Client,
    transport::mock::{InstantSleep, MockHttpClient},
    types::{beta::messages as beta, messages as stable, shared::ErrorType},
};

impl stable::Message {
    /// Creates a reply for use in tests. The content can be a string or content blocks.
    ///
    /// The `stop_reason` is `tool_use` if the content has a `tool_use` block, and
    /// `end_turn` otherwise.
    ///
    /// ```
    /// use anthropic::types::messages::{Message, StopReason, ToolUseBlockParam};
    /// use serde_json::json;
    ///
    /// let mut answer = Message::mock("Sunny.");
    /// answer.usage.output_tokens = 3;
    ///
    /// let call = ToolUseBlockParam::builder()
    ///     .id("toolu_1")
    ///     .name("get_weather")
    ///     .input(json!({ "city": "Paris" }))
    ///     .build();
    /// assert_eq!(Message::mock([call]).stop_reason, Some(StopReason::ToolUse));
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if a block lacks what a reply needs to be [valid](crate::types#validation). A block
    /// that only requests have, such as an image, becomes `Unknown`.
    #[must_use]
    #[track_caller]
    pub fn mock(content: impl Into<stable::MessageContentParam>) -> Self {
        serde_json::from_value(message(json!(content.into()))).expect("a valid message")
    }
}

impl beta::BetaMessage {
    /// Creates a reply for use in tests. The content can be a string or content blocks.
    ///
    /// The `stop_reason` is `tool_use` if the content has a `tool_use` block, and
    /// `end_turn` otherwise.
    ///
    /// ```
    /// use anthropic::types::beta::messages::{BetaMessage, BetaStopReason, BetaToolUseBlockParam};
    /// use serde_json::json;
    ///
    /// let mut answer = BetaMessage::mock("Sunny.");
    /// answer.usage.output_tokens = 3;
    ///
    /// let call = BetaToolUseBlockParam::builder()
    ///     .id("toolu_1")
    ///     .name("get_weather")
    ///     .input(json!({ "city": "Paris" }))
    ///     .build();
    /// assert_eq!(BetaMessage::mock([call]).stop_reason, Some(BetaStopReason::ToolUse));
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if a block lacks what a reply needs to be [valid](crate::types#validation). A block
    /// that only requests have, such as an image, becomes `Unknown`.
    #[must_use]
    #[track_caller]
    pub fn mock(content: impl Into<beta::BetaMessageContentParam>) -> Self {
        serde_json::from_value(message(json!(content.into()))).expect("a valid message")
    }
}

#[expect(private_bounds, reason = "sealed")]
impl MockHttpClient {
    /// Creates a client that sends its requests to this mock, with a dummy API key. The client
    /// uses [`InstantSleep`], so it never waits: retries happen immediately, and a response that
    /// is not ready times out immediately.
    #[must_use]
    #[expect(clippy::missing_panics_doc, reason = "the settings are valid")]
    pub fn client(&self) -> Client {
        Client::builder()
            .api_key("test-key")
            .http_client(self.clone())
            .async_sleep(InstantSleep::new())
            .build()
            .expect("the mock client's settings are valid")
    }

    /// Queues a `Message` or `BetaMessage` as the response to a `messages().create(…)` call. To build
    /// one, use [`Message::mock`](crate::types::messages::Message::mock). To send other JSON, use
    /// [`push_json`](Self::push_json).
    pub fn push_message(&self, message: impl MockReply) -> &Self {
        self.push_json(200, json!(message))
    }

    /// Queues a `Message` or `BetaMessage` as the response to a `messages().create_stream(…)` call.
    /// The message is split into stream events. Its text arrives one word at a time, and the input of
    /// a tool call in pieces of JSON.
    pub fn push_message_stream(&self, message: impl MockReply) -> &Self {
        let events = events(json!(message));
        self.push_events(events.iter().map(|event| (text(&event["type"]), event)))
    }

    /// Queues an error response from the API with a status, an error type and a message, such as
    /// `(429, ErrorType::RateLimit, "Slow down")`.
    ///
    /// # Panics
    ///
    /// Panics if `status` is not a valid HTTP status code.
    #[track_caller]
    pub fn push_api_error<S>(
        &self,
        status: S,
        error_type: impl Into<ErrorType>,
        message: &str,
    ) -> &Self
    where
        http::StatusCode: TryFrom<S, Error: Into<http::Error>>,
    {
        let error = json!({ "type": error_type.into(), "message": message });
        self.push_json(status, json!({ "type": "error", "error": error }))
    }
}

trait MockReply: Serialize {}

impl MockReply for stable::Message {}
impl MockReply for beta::BetaMessage {}
impl<T: MockReply> MockReply for &T {}

fn message(content: Value) -> Value {
    let blocks = match content {
        Value::Array(blocks) => blocks,
        text => vec![json!({ "type": "text", "text": text })],
    };
    let calls = blocks.iter().any(|block| block["type"] == "tool_use");
    json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": stable::Model::ClaudeOpus5_5,
        "content": blocks,
        "stop_reason": if calls { "tool_use" } else { "end_turn" },
        "stop_sequence": null,
        "usage": { "input_tokens": 0, "output_tokens": 0 },
    })
}

fn events(mut message: Value) -> Vec<Value> {
    let blocks = std::mem::replace(&mut message["content"], json!([]));
    let incomplete = message.get_mut("incomplete_content");
    let incomplete = incomplete.and_then(Value::as_array_mut).and_then(Vec::pop);
    let mut end = json!({});
    for field in ["stop_reason", "stop_sequence", "stop_details"] {
        end[field] = message[field].take();
    }
    let usage = json!({ "output_tokens": message["usage"]["output_tokens"] });
    // As from the API, the count comes at the end.
    if let Some(tokens) = message.pointer_mut("/usage/output_tokens") {
        *tokens = json!(1);
    }
    let mut end = json!({ "type": "message_delta", "delta": end, "usage": usage });
    if let Some(container) = message.get_mut("container") {
        end["delta"]["container"] = container.take();
    }
    if let Some(edits) = message.get_mut("context_management") {
        end["context_management"] = edits.take();
    }

    let mut events = vec![json!({ "type": "message_start", "message": message })];
    let blocks = blocks.as_array().into_iter().flatten().chain(&incomplete);
    for (index, block) in blocks.enumerate() {
        let mut stop = json!({ "type": "content_block_stop", "index": index });
        let (start, deltas) = match text(&block["type"]).strip_prefix("incomplete_") {
            Some(kind) => {
                stop["incomplete"] = true.into();
                split_incomplete(block.clone(), kind)
            }
            None => split(block.clone()),
        };
        events
            .push(json!({ "type": "content_block_start", "index": index, "content_block": start }));
        events.extend(
            deltas.into_iter().map(
                |delta| json!({ "type": "content_block_delta", "index": index, "delta": delta }),
            ),
        );
        events.push(stop);
    }
    events.extend([end, json!({ "type": "message_stop" })]);
    events
}

/// Splits a block into the part that is sent in `content_block_start` and the deltas that follow.
fn split(mut block: Value) -> (Value, Vec<Value>) {
    let kind = text(&block["type"]).to_owned();
    let is_signed = block["signature"].is_string();
    let citations = block.get_mut("citations").filter(|_| kind == "text");
    let citations = citations.and_then(Value::as_array_mut);
    let citations = citations.map(std::mem::take).unwrap_or_default();
    let mut take = |field: &str, empty: Value| std::mem::replace(&mut block[field], empty);
    let words = |whole: Value, kind: &str, field: &str| -> Vec<Value> {
        let words = text(&whole).split_inclusive(' ');
        words
            .map(|word| json!({ "type": kind, field: word }))
            .collect()
    };
    let deltas = match kind.as_str() {
        "text" => {
            let mut deltas = words(take("text", json!("")), "text_delta", "text");
            deltas.extend(
                citations
                    .into_iter()
                    .map(|citation| json!({ "type": "citations_delta", "citation": citation })),
            );
            deltas
        }
        "thinking" => {
            let mut deltas = words(take("thinking", json!("")), "thinking_delta", "thinking");
            let signature = take("signature", json!(""));
            deltas.push(json!({ "type": "signature_delta", "signature": signature }));
            deltas
        }
        "tool_use" | "server_tool_use" | "mcp_tool_use" => {
            let input = take("input", json!({})).to_string();
            let pieces = input.split_inclusive([' ', '"']);
            pieces
                .map(|piece| json!({ "type": "input_json_delta", "partial_json": piece }))
                .collect()
        }
        // A compaction block with a `signature` has no delta: it arrives whole in
        // `content_block_start`.
        "compaction" if !is_signed => {
            let summary = take("content", Value::Null);
            let mut delta = json!({ "type": "compaction_delta", "content": summary });
            if let Some(encrypted) = block.get_mut("encrypted_content") {
                delta["encrypted_content"] = encrypted.take();
            }
            vec![delta]
        }
        _ => Vec::new(),
    };
    (block, deltas)
}

fn split_incomplete(mut block: Value, kind: &str) -> (Value, Vec<Value>) {
    block["type"] = kind.into();
    let mut remove = |field| block.as_object_mut()?.remove(field);
    if let (Some(id), Some(json)) = (remove("tool_use_id"), remove("partial_json")) {
        block["id"] = id;
        block["input"] = json!({});
        let delta = json!({ "type": "input_json_delta", "partial_json": json });
        return (block, vec![delta]);
    }
    let (start, mut deltas) = split(block);
    deltas.retain(|delta| delta["type"] != "signature_delta");
    (start, deltas)
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}
