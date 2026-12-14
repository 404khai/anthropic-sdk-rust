// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What the span of a call that creates a message records besides single fields of the reply.

use opentelemetry::KeyValue;
use serde_json::Value;

use super::{Operation, attributes};
use crate::{
    streaming::MessageAccumulator, time::Instant,
    types::beta::messages::BetaMessageStreamEvent as Event,
};

/// What the span records of a message that arrives as a stream.
pub(super) struct StreamedMessage {
    /// When the first request of the call was sent.
    pub(super) sent: Instant,
    time_to_first_chunk: Option<f64>,
    has_message_delta: bool,
    pub(super) keeps_content: bool,
    /// The beta types have all that the stable ones have.
    accumulator: MessageAccumulator<Event>,
}

impl StreamedMessage {
    pub(super) fn new() -> Self {
        Self {
            sent: Instant::now(),
            time_to_first_chunk: None,
            has_message_delta: false,
            keeps_content: false,
            accumulator: MessageAccumulator::new(),
        }
    }

    pub(super) fn event(&mut self, name: &str, data: &str) {
        // Without the content, the span needs only the time of the first delta.
        if name == "content_block_delta"
            && self.time_to_first_chunk.is_some()
            && !self.keeps_content
        {
            return;
        }
        let Ok(event) = crate::wire::from_str(data) else {
            return;
        };
        if let Event::ContentBlockDelta(_) = event {
            self.time_to_first_chunk
                .get_or_insert_with(|| self.sent.elapsed().as_secs_f64());
            if !self.keeps_content {
                return;
            }
        }
        if let Event::MessageDelta(_) = event {
            self.has_message_delta = true;
        }
        self.accumulator.push(&event);
    }

    pub(super) fn is_complete(&self) -> bool {
        self.accumulator.is_complete()
    }

    pub(super) fn content(&self) -> Option<Value> {
        if !self.keeps_content {
            return None;
        }
        let message = self.accumulator.message_so_far()?;
        serde_json::to_value(&message.content).ok()
    }

    pub(super) fn attributes(self, operation: &Operation) -> Vec<KeyValue> {
        let message = self.accumulator.message_so_far();
        let mut message = serde_json::to_value(message).unwrap_or_default();
        if !self.has_message_delta
            && let Some(Value::Object(usage)) = message.get_mut("usage")
        {
            // These are placeholders until `message_delta` arrives.
            for name in ["output_tokens", "output_tokens_details", "iterations"] {
                usage.remove(name);
            }
        }
        let mut attributes = attributes::of_reply(operation, &message);
        if let Some(seconds) = self.time_to_first_chunk {
            attributes.push(KeyValue::new(
                "gen_ai.response.time_to_first_chunk",
                seconds,
            ));
        }
        attributes
    }
}

/// Adds up the tokens in the `usage` of a message. Those of compactions, in which the API summarizes
/// a long conversation, are only in `iterations`.
pub(super) fn token_sums(usage: &Value) -> Vec<KeyValue> {
    let mut sums = Vec::new();
    if usage["input_tokens"].is_number() {
        let input = sum([usage], &INPUT_TOKENS);
        sums.push(KeyValue::new("gen_ai.usage.input_tokens", input));
    }
    let iterations = usage["iterations"].as_array().into_iter().flatten();
    let compactions: Vec<_> = iterations
        .filter(|iteration| iteration["type"] == "compaction")
        .collect();
    if !compactions.is_empty() {
        let input = sum(compactions.iter().copied(), &INPUT_TOKENS);
        let output = sum(compactions.iter().copied(), &["output_tokens"]);
        sums.push(KeyValue::new(
            "anthropic.usage.compaction.input_tokens",
            input,
        ));
        sums.push(KeyValue::new(
            "anthropic.usage.compaction.output_tokens",
            output,
        ));
    }
    sums
}

const INPUT_TOKENS: [&str; 3] = [
    "input_tokens",
    "cache_read_input_tokens",
    "cache_creation_input_tokens",
];

fn sum<'a>(usages: impl IntoIterator<Item = &'a Value>, names: &[&str]) -> i64 {
    let mut sum = 0_i64;
    for usage in usages {
        for name in names {
            sum = sum.saturating_add(usage[*name].as_i64().unwrap_or_default());
        }
    }
    sum
}
