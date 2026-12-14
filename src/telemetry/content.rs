// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The prompt and the reply of a message, as OpenTelemetry's GenAI conventions describe them. Only
//! [`ContentMode::Content`](super::ContentMode::Content) records them.

use opentelemetry::{Array, KeyValue, StringValue};
use serde_json::{Value, json};

use super::Request;
use crate::wire;

pub(super) struct MessageContent {
    /// In bytes.
    limit: usize,
    is_truncated: bool,
    stop_sequences: Vec<String>,
    /// The parts of the system prompt.
    system: Option<Vec<Value>>,
    /// The messages of the request.
    input: Vec<Value>,
    /// The reply, as a list of one message.
    output: Vec<Value>,
}

impl MessageContent {
    pub(super) fn new(request: &Request<'_>, limit: usize) -> Self {
        let body = request.first_fields(&["system", "messages", "stop_sequences"]);
        let stop_sequences = items(&body["stop_sequences"]).iter();
        let messages = items(&body["messages"]).iter();
        let mut content = Self {
            limit,
            is_truncated: false,
            stop_sequences: stop_sequences
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            system: body.get("system").map(parts),
            input: messages
                .map(|message| message_of(&message["role"], &message["content"]))
                .collect(),
            output: Vec::new(),
        };
        // Keeps no more in memory than the span can have.
        content.truncate();
        content
    }

    pub(super) fn reply(&mut self, body: &[u8]) {
        let body = wire::fields(body, |name| name == "content");
        self.set_output(&body["content"]);
    }

    pub(super) fn attributes(mut self) -> Vec<KeyValue> {
        self.truncate();
        let mut attributes = Vec::new();
        if !self.stop_sequences.is_empty() {
            let texts: Vec<StringValue> = self.stop_sequences.into_iter().map(Into::into).collect();
            let texts = opentelemetry::Value::Array(Array::String(texts));
            attributes.push(KeyValue::new("gen_ai.request.stop_sequences", texts));
        }
        if let Some(system) = self.system {
            let json = Value::from(system).to_string();
            attributes.push(KeyValue::new("gen_ai.system_instructions", json));
        }
        for (key, messages) in [
            ("gen_ai.input.messages", self.input),
            ("gen_ai.output.messages", self.output),
        ] {
            if !messages.is_empty() {
                attributes.push(KeyValue::new(key, Value::from(messages).to_string()));
            }
        }
        if self.is_truncated {
            attributes.push(KeyValue::new("anthropic.content.truncated", true));
        }
        attributes
    }

    /// Records the `content` of the reply.
    pub(super) fn set_output(&mut self, content: &Value) {
        if content.is_array() {
            self.output = vec![message_of(&"assistant".into(), content)];
        }
    }

    /// Removes the oldest parts until the rest is within the limit. If only a text is left, it is cut.
    fn truncate(&mut self) {
        let mut size: usize = self.stop_sequences.iter().map(String::len).sum();
        if size > self.limit {
            self.stop_sequences.clear();
            self.is_truncated = true;
            size = 0;
        }
        let messages = self.input.iter_mut().chain(&mut self.output);
        let lists = messages.filter_map(|message| message["parts"].as_array_mut());
        let mut lists: Vec<_> = self.system.iter_mut().chain(lists).collect();
        let mut left = 0;
        for part in lists.iter().flat_map(|parts| parts.iter()) {
            size += part.to_string().len();
            left += 1;
        }
        for parts in &mut lists {
            let mut removed = 0;
            while size > self.limit
                && let Some(part) = parts.get_mut(removed)
            {
                self.is_truncated = true;
                if left == 1
                    && part["type"] == "text"
                    && let Value::String(text) = &mut part["content"]
                {
                    let end = text.len().saturating_sub(size - self.limit);
                    text.truncate(text.floor_char_boundary(end));
                    break;
                }
                size -= part.to_string().len();
                left -= 1;
                removed += 1;
            }
            parts.drain(..removed);
        }
    }
}

fn message_of(role: &Value, content: &Value) -> Value {
    json!({ "role": role, "parts": parts(content) })
}

/// Converts the `content` of a message or the system prompt, which is a text or a list of blocks.
fn parts(content: &Value) -> Vec<Value> {
    if content.is_string() {
        return vec![json!({ "type": "text", "content": content })];
    }
    items(content).iter().map(part).collect()
}

/// Of images, documents and unknown blocks, only the type is recorded.
fn part(block: &Value) -> Value {
    let kind = block["type"].as_str().unwrap_or_default();
    match kind {
        "text" => json!({ "type": "text", "content": block["text"] }),
        "thinking" => json!({ "type": "reasoning", "content": block["thinking"] }),
        "tool_use" | "server_tool_use" | "mcp_tool_use" => {
            let mut call = json!({
                "type": "tool_call",
                "id": block["id"],
                "name": block["name"],
                "arguments": block["input"],
            });
            if kind == "tool_use" && block["toolset_name"].is_string() {
                call["anthropic_toolset_name"] = block["toolset_name"].clone();
            }
            if kind == "mcp_tool_use" {
                call["anthropic_mcp_server_name"] = block["server_name"].clone();
            }
            call
        }
        _ if kind.ends_with("tool_result") => json!({
            "type": "tool_call_response",
            "id": block["tool_use_id"],
            "response": result(&block["content"]),
        }),
        _ => json!({ "type": format!("anthropic_{kind}") }),
    }
}

fn result(content: &Value) -> Vec<Value> {
    match content {
        Value::String(text) => vec![json!({ "type": "text", "text": text })],
        Value::Object(_) => vec![readable(content)],
        _ => items(content)
            .iter()
            .map(|block| match block["type"].as_str() {
                Some("text" | "search_result" | "web_search_result") => readable(block),
                _ => json!({ "type": block["type"] }),
            })
            .collect(),
    }
}

/// Leaves out encrypted fields, and data that is not known to be text.
fn readable(value: &Value) -> Value {
    match value {
        Value::Array(items) => items.iter().map(readable).collect(),
        Value::Object(fields) => {
            let kind = &value["type"];
            if kind == "image" || kind == "document" {
                return json!({ "type": kind });
            }
            let is_data = |name: &str| match name {
                "data" => kind != "text",
                "content" => value["file_type"].is_string() && value["file_type"] != "text",
                _ => name.starts_with("encrypted_"),
            };
            let fields = fields.iter().filter(|(name, _)| !is_data(name));
            fields
                .map(|(name, field)| (name.clone(), readable(field)))
                .collect()
        }
        _ => value.clone(),
    }
}

fn items(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}
