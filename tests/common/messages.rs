// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Params, and messages and errors as JSON.

use anthropic::types::{
    beta::messages as beta,
    messages::{MessageCreateParams, MessageParam},
};
use serde_json::{Value, json};

pub const MODEL: &str = "claude-opus-5-5";

pub fn params() -> MessageCreateParams {
    MessageCreateParams::builder()
        .model(MODEL)
        .messages([MessageParam::user("Hi")])
        .max_tokens(1024)
        .build()
}

pub fn beta_params() -> beta::MessageCreateParams {
    beta::MessageCreateParams::builder()
        .model(MODEL)
        .messages([beta::BetaMessageParam::user("Hi")])
        .max_tokens(1024)
        .build()
}

/// Returns a message that the API replies with.
pub fn reply(id: &str, stop_reason: &str, content: impl IntoIterator<Item = Value>) -> Value {
    json!({
        "id": id,
        "type": "message",
        "role": "assistant",
        "model": MODEL,
        "content": content.into_iter().collect::<Value>(),
        "stop_reason": stop_reason,
        "stop_sequence": null,
        "usage": { "input_tokens": 5, "output_tokens": 2 },
    })
}

/// Returns a message that says "Hi!" and ends its turn.
pub fn message() -> Value {
    reply("msg_1", "end_turn", [text_block("Hi!")])
}

pub fn paused(reason: &str, token: &str, content: impl IntoIterator<Item = Value>) -> Value {
    let mut message = reply("msg_1", reason, content);
    let resumption = json!({ "type": "available", "token": token });
    message["stop_details"] = json!({ "type": reason, "resumption": resumption });
    message
}

pub fn text_block(text: &str) -> Value {
    json!({ "type": "text", "text": text })
}

pub fn tool_use(id: &str, name: &str, input: impl Into<Value>) -> Value {
    json!({ "type": "tool_use", "id": id, "name": name, "input": input.into() })
}

/// Returns the block that separates the output of two models.
pub fn fallback(from: &str, to: &str) -> Value {
    json!({
        "type": "fallback",
        "from": { "model": from },
        "to": { "model": to },
        "trigger": { "type": "refusal", "category": null },
    })
}

/// Returns the body of an error response.
pub fn api_error(error_type: &str, message: &str) -> Value {
    json!({ "type": "error", "error": { "type": error_type, "message": message } })
}
