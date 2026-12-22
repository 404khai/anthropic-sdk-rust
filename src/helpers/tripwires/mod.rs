// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Tests that compare the names in hand-written code with the generated types. When the API gains
//! a variant or a field, the library still builds, and a test here names the code to update.

use std::collections::BTreeSet;

use crate::{
    types::{beta::messages as beta, messages as stable},
    wire::{EmptyObject, Union, Wire},
};

mod conversions;

/// The names that a generated type has.
struct Generated<'a> {
    of: &'a str,
    names: BTreeSet<&'a str>,
}

fn fields<T: EmptyObject>() -> Generated<'static> {
    let names = <T as EmptyObject>::empty().shape().field_names().collect();
    let of = T::name();
    Generated { of, names }
}

fn kinds<T: Union>() -> Generated<'static> {
    let names = T::empty().shape().members.iter().copied().collect();
    let of = T::name();
    Generated { of, names }
}

#[track_caller]
fn check(generated: &Generated<'_>, known: &str, what_to_do: &str) {
    let known = known.split_whitespace().collect();
    let changed: Vec<_> = generated.names.symmetric_difference(&known).collect();
    let of = generated.of;
    assert!(
        changed.is_empty(),
        "{of} gained or lost {changed:?}: {what_to_do}, then correct the list in this test"
    );
}

#[test]
#[ignore = "a tripwire: ./scripts/tripwires runs it"]
fn known_events_and_deltas() {
    for (generated, known) in [
        (
            kinds::<stable::MessageStreamEvent>(),
            "message_start message_delta message_stop
             content_block_start content_block_delta content_block_stop",
        ),
        (
            kinds::<beta::BetaMessageStreamEvent>(),
            "message_start message_delta message_stop
             content_block_start content_block_delta content_block_stop",
        ),
        (
            kinds::<stable::ContentBlockDelta>(),
            "text_delta input_json_delta citations_delta thinking_delta signature_delta",
        ),
        (
            kinds::<beta::BetaContentBlockDelta>(),
            "text_delta input_json_delta citations_delta thinking_delta signature_delta
             compaction_delta",
        ),
    ] {
        check(
            &generated,
            known,
            "handle it in `apply` in helpers/messages/accumulator (mod.rs and beta.rs) and in `forward` in helpers/beta/auto_resume/stream.rs, and send it in `events` or `split` in helpers/messages/mock.rs",
        );
    }
}

#[test]
#[ignore = "a tripwire: ./scripts/tripwires runs it"]
fn known_event_fields() {
    for (generated, known) in [
        (fields::<stable::MessageStartEvent>(), "message"),
        (fields::<beta::BetaMessageStartEvent>(), "message"),
        (
            fields::<stable::ContentBlockStartEvent>(),
            "content_block index",
        ),
        (
            fields::<beta::BetaContentBlockStartEvent>(),
            "content_block index",
        ),
        (fields::<stable::ContentBlockDeltaEvent>(), "delta index"),
        (
            fields::<beta::BetaContentBlockDeltaEvent>(),
            "delta index replayed",
        ),
        (fields::<stable::ContentBlockStopEvent>(), "index"),
        (
            fields::<beta::BetaContentBlockStopEvent>(),
            "incomplete index",
        ),
        (fields::<stable::MessageStopEvent>(), ""),
        (fields::<beta::BetaMessageStopEvent>(), ""),
        (fields::<stable::TextDelta>(), "text"),
        (fields::<beta::BetaTextDelta>(), "text"),
        (fields::<stable::InputJsonDelta>(), "partial_json"),
        (fields::<beta::BetaInputJsonDelta>(), "partial_json"),
        (fields::<stable::CitationsDelta>(), "citation"),
        (fields::<beta::BetaCitationsDelta>(), "citation"),
        (fields::<stable::ThinkingDelta>(), "thinking"),
        (
            fields::<beta::BetaThinkingDelta>(),
            "thinking estimated_tokens",
        ),
        (fields::<stable::SignatureDelta>(), "signature"),
        (fields::<beta::BetaSignatureDelta>(), "signature"),
        (
            fields::<beta::BetaCompactionContentBlockDelta>(),
            "content encrypted_content",
        ),
    ] {
        check(
            &generated,
            known,
            "if the message has a field for it, copy it in `apply` in helpers/messages/accumulator (mod.rs and beta.rs), and send it in `events` or `split` in helpers/messages/mock.rs",
        );
    }
}

/// The accumulator copies every field of `message_delta`, but a null only replaces some of them.
#[test]
#[ignore = "a tripwire: ./scripts/tripwires runs it"]
fn known_message_delta_fields() {
    for (generated, known) in [
        (fields::<stable::MessageDeltaEvent>(), "delta usage"),
        (
            fields::<beta::BetaMessageDeltaEvent>(),
            "context_management delta input_transformations usage",
        ),
        (
            fields::<stable::MessageDeltaEventDelta>(),
            "container stop_details stop_reason stop_sequence",
        ),
        (
            fields::<beta::BetaMessageDeltaEventDelta>(),
            "container stop_details stop_reason stop_sequence",
        ),
    ] {
        check(
            &generated,
            known,
            "check what a null means in `copy_fields` in helpers/messages/accumulator/mod.rs, and send it in `events` in helpers/messages/mock.rs and `forward_whole_message` in helpers/beta/auto_resume/stream.rs",
        );
    }
}

#[test]
#[ignore = "a tripwire: ./scripts/tripwires runs it"]
fn known_usage_fields() {
    for (generated, known) in [
        (
            fields::<stable::Usage>(),
            "input_tokens cache_read_input_tokens cache_creation_input_tokens cache_creation
             output_tokens output_tokens_details server_tool_use service_tier speed inference_geo",
        ),
        (
            fields::<beta::BetaUsage>(),
            "input_tokens cache_read_input_tokens cache_creation_input_tokens cache_creation
             output_tokens output_tokens_details server_tool_use service_tier speed inference_geo
             iterations fallback_credit",
        ),
    ] {
        check(
            &generated,
            known,
            "if it counts input tokens, or `message_start` has a placeholder for it, add it to the list in telemetry/message.rs. If an iteration has it too, copy it in `to_iteration` in helpers/beta/auto_resume/usage.rs",
        );
    }
}

#[test]
#[ignore = "a tripwire: ./scripts/tripwires runs it"]
fn known_blocks() {
    for (generated, known) in [
        (
            kinds::<stable::ContentBlock>(),
            "text thinking redacted_thinking tool_use server_tool_use web_search_tool_result
             web_fetch_tool_result code_execution_tool_result bash_code_execution_tool_result
             text_editor_code_execution_tool_result tool_search_tool_result container_upload",
        ),
        (
            kinds::<beta::BetaContentBlock>(),
            "text thinking redacted_thinking tool_use server_tool_use mcp_tool_use
             web_search_tool_result web_fetch_tool_result advisor_tool_result
             code_execution_tool_result bash_code_execution_tool_result
             text_editor_code_execution_tool_result tool_search_tool_result mcp_tool_result
             mcp_tool_listing container_upload compaction fallback",
        ),
    ] {
        check(
            &generated,
            known,
            "check what `part` in telemetry/content.rs records of it. If it has deltas, handle it in `apply` in helpers/messages/accumulator (mod.rs and beta.rs), and in `split` in helpers/messages/mock.rs",
        );
    }
}

#[test]
#[ignore = "a tripwire: ./scripts/tripwires runs it"]
fn known_incomplete_blocks() {
    check(
        &kinds::<beta::BetaIncompleteContentBlock>(),
        "incomplete_text incomplete_thinking
         incomplete_tool_use incomplete_server_tool_use incomplete_mcp_tool_use",
        "build it in `to_incomplete` in helpers/messages/accumulator/beta.rs, and send it in `split_incomplete` in helpers/messages/mock.rs",
    );
}

#[test]
#[ignore = "a tripwire: ./scripts/tripwires runs it"]
fn known_names_in_the_refusal_fallback() {
    for (generated, known, what_to_do) in [
        (
            kinds::<beta::BetaContentBlockParam>(),
            "text image document search_result thinking redacted_thinking tool_use tool_result
             server_tool_use web_search_tool_result web_fetch_tool_result advisor_tool_result
             code_execution_tool_result bash_code_execution_tool_result
             text_editor_code_execution_tool_result tool_search_tool_result mcp_tool_use
             mcp_tool_result mcp_tool_listing container_upload compaction tool_addition
             tool_removal fallback",
            "if the API rejects it before a `fallback` block, remove it in `trim_history` in helpers/beta/refusal_fallback/chain.rs",
        ),
        (
            fields::<beta::BetaMessageIterationUsage>(),
            "cache_creation cache_creation_input_tokens cache_read_input_tokens input_tokens model
             output_tokens",
            "set it in `usage` in helpers/beta/refusal_fallback/splice.rs",
        ),
        (
            fields::<beta::BetaMessageDeltaUsage>(),
            "cache_creation_input_tokens cache_read_input_tokens fallback_credit input_tokens
             iterations output_tokens output_tokens_details server_tool_use",
            "if it counts input, set it in `finish` in helpers/beta/refusal_fallback/splice.rs",
        ),
    ] {
        check(&generated, known, what_to_do);
    }
}
