// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use serde_json::Value;

use super::{Apply, MessageAccumulator, MessageEvent, apply_message_delta, block_at, parse_input};
use crate::{
    helpers::internal::json::retype,
    types::beta::messages::{
        BetaContentBlock as Block, BetaContentBlockDelta as Delta, BetaMessage,
        BetaMessageStreamEvent,
    },
};

impl MessageEvent for BetaMessageStreamEvent {
    type Message = BetaMessage;
}

impl Apply for BetaMessageStreamEvent {
    const RESOURCE: &str = "beta.messages";

    fn apply(&self, to: &mut MessageAccumulator<Self>) -> Option<()> {
        if let Self::MessageStart(event) = self {
            *to = MessageAccumulator::new();
            to.message = Some(event.message.clone());
        }
        let Some(message) = &mut to.message else {
            return Some(());
        };
        match self {
            Self::ContentBlockStart(event) => {
                let block = retype(&event.content_block);
                // Another model continues the reply.
                if let Block::Fallback(block) = &block {
                    message.model.clone_from(&block.to.model);
                }
                message.content.push(block);
            }
            Self::ContentBlockDelta(event) => {
                match (block_at(&mut message.content, event.index)?, &event.delta) {
                    (Block::Text(block), Delta::Text(delta)) => block.text.push_str(&delta.text),
                    (Block::Text(block), Delta::Citations(delta)) => {
                        let citations = block.citations.get_or_insert_default();
                        citations.push(retype(&delta.citation));
                    }
                    (Block::Thinking(block), Delta::Thinking(delta)) => {
                        block.thinking.push_str(&delta.thinking);
                    }
                    (Block::Thinking(block), Delta::Signature(delta)) => {
                        block.signature.clone_from(&delta.signature);
                    }
                    (Block::Compaction(block), Delta::Compaction(delta)) => {
                        block.content.clone_from(&delta.content);
                        block.encrypted_content.clone_from(&delta.encrypted_content);
                    }
                    (_, Delta::InputJson(delta)) => {
                        let input = to.inputs.entry(event.index).or_default();
                        input.push_str(&delta.partial_json);
                    }
                    _ => {}
                }
            }
            Self::ContentBlockStop(event) => {
                let block = block_at(&mut message.content, event.index)?;
                if let Some(json) = to.inputs.remove(&event.index) {
                    set_input(block, parse_input(json, true));
                }
            }
            Self::MessageDelta(event) => apply_message_delta(message, event),
            Self::MessageStop(_) => {
                for (index, json) in std::mem::take(&mut to.inputs) {
                    let block = block_at(&mut message.content, index)?;
                    set_input(block, parse_input(json, false));
                }
                to.is_complete = true;
            }
            _ => {}
        }
        Some(())
    }
}

fn set_input(block: &mut Block, input: Value) {
    match block {
        Block::ToolUse(block) => block.input = input,
        Block::ServerToolUse(block) => block.input = input,
        Block::McpToolUse(block) => block.input = input,
        _ => {}
    }
}
