// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `MessageAccumulator`

use anthropic::{
    streaming::{AccumulateError, MessageAccumulator, MessageEvent},
    types::{
        beta::messages::BetaMessageStreamEvent,
        messages::{Message, MessageParam, MessageStreamEvent},
    },
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::messages::support::*;

fn accumulate<E: MessageEvent + DeserializeOwned>(events: &[Value]) -> MessageAccumulator<E> {
    let mut accumulator = MessageAccumulator::new();
    for event in events {
        accumulator.push(&read::<E>(event));
    }
    accumulator
}

#[track_caller]
fn finish(events: &[Value]) -> Message {
    accumulate::<MessageStreamEvent>(events).finish().unwrap()
}

/// Returns the JSON of the stable and of the beta message.
#[track_caller]
fn finish_both(events: &[Value]) -> [Value; 2] {
    let beta = accumulate::<BetaMessageStreamEvent>(events);
    [json!(finish(events)), json!(beta.finish().unwrap())]
}

#[test]
fn a_streamed_message_equals_the_one_from_create() {
    let citation = json!({
        "type": "web_search_result_location",
        "cited_text": "a",
        "encrypted_index": "e",
        "title": "t",
        "url": "u",
    });
    let content = [
        (
            json!({ "type": "thinking", "thinking": "", "signature": "" }),
            vec![
                json!({ "type": "thinking_delta", "thinking": "H" }),
                json!({ "type": "thinking_delta", "thinking": "m" }),
                json!({ "type": "signature_delta", "signature": "c2ln" }),
            ],
            json!({ "type": "thinking", "thinking": "Hm", "signature": "c2ln" }),
        ),
        (
            json!({ "type": "text", "text": "", "future": 1 }),
            vec![
                json!({ "type": "text_delta", "text": "Hello" }),
                json!({ "type": "citations_delta", "citation": citation }),
                json!({ "type": "future_delta", "text": "!" }),
                json!({ "type": "text_delta", "text": " world" }),
            ],
            json!({ "type": "text", "text": "Hello world", "citations": [citation], "future": 1 }),
        ),
        (
            json!({ "type": "server_tool_use", "id": "s", "name": "web_search", "input": {} }),
            vec![
                json!({ "type": "input_json_delta", "partial_json": "" }),
                json!({ "type": "input_json_delta", "partial_json": "{\"query\": \"cra" }),
                json!({ "type": "input_json_delta", "partial_json": "bs\", \"n\": 18446744073709551615}" }),
            ],
            json!({
                "type": "server_tool_use",
                "id": "s",
                "name": "web_search",
                "input": { "query": "crabs", "n": u64::MAX },
            }),
        ),
        // Blocks of a type that the SDK does not know stay as they came, but for their input.
        (
            json!({ "type": "future_tool_use", "input": {} }),
            vec![json!({ "type": "input_json_delta", "partial_json": "{\"a\": 1}" })],
            json!({ "type": "future_tool_use", "input": { "a": 1 } }),
        ),
        (
            json!({ "type": "future_block", "text": "", "payload": [1] }),
            vec![json!({ "type": "text_delta", "text": "!" })],
            json!({ "type": "future_block", "text": "", "payload": [1] }),
        ),
    ];
    let mut events = vec![start()];
    for (index, (block_json, deltas, _)) in (0..).zip(&content) {
        events.push(block(index, block_json.clone()));
        events.extend(deltas.iter().map(|json| delta(index, json.clone())));
        events.push(stop_block(index));
    }
    events.extend([json!({ "type": "future_event" }), end("end_turn"), stop()]);

    let mut expected = start()["message"].take();
    expected["content"] = content.into_iter().map(|(_, _, whole)| whole).collect();
    expected["stop_reason"] = "end_turn".into();
    expected["usage"]["output_tokens"] = 12.into();
    for message in finish_both(&events) {
        assert_eq!(message, expected);
    }
}

#[test]
fn only_a_complete_object_is_tool_input() {
    let invalid = |text: &str| json!({ "INVALID_JSON": text });
    let too_deep = format!("{}1{}", r#"{"a":"#.repeat(200), "}".repeat(200));
    let reserved = json!({ "a": { "$serde_json::private::RawValue": "1" } });
    for (text, has_stopped, expected) in [
        (r#"{"city": "Paris"}"#, true, json!({ "city": "Paris" })),
        (r#"{"city": "Paris"}"#, false, json!({ "city": "Paris" })),
        ("", true, json!({})),
        ("", false, invalid("")),
        (r#"{"city": "Par"#, true, invalid(r#"{"city": "Par"#)),
        (r#"{"city": "Par"#, false, invalid(r#"{"city": "Par"#)),
        (
            r#"{"city": "Paris"},"#,
            true,
            invalid(r#"{"city": "Paris"},"#),
        ),
        ("[]", true, invalid("[]")),
        (&too_deep, true, invalid(&too_deep)),
        (&reserved.to_string(), true, reserved),
    ] {
        let mut events = vec![start(), block(0, tool()), input(0, text)];
        events.extend(has_stopped.then(|| stop_block(0)));
        events.extend([end("max_tokens"), stop()]);
        for message in finish_both(&events) {
            assert_eq!(message["content"][0]["input"], expected, "{text}");
        }
    }
}

#[test]
fn a_tool_call_that_arrives_whole_keeps_its_input() {
    for whole in [json!({ "city": "Paris" }), json!({})] {
        let mut call = tool();
        call["input"] = whole;
        for message in finish_both(&[start(), block(0, call.clone()), stop_block(0), stop()]) {
            assert_eq!(message["content"], json!([call]));
        }
    }
}

#[test]
fn input_is_an_object_while_it_arrives() {
    let events = [start(), block(0, tool()), input(0, "{\"city\": \"Par")];
    let accumulator = accumulate::<MessageStreamEvent>(&events);
    let so_far = accumulator.message_so_far().unwrap().clone();
    let turn = json!(MessageParam::from(so_far));
    assert_eq!(turn["content"], json!([tool()]));
}

#[test]
fn input_that_was_cut_off_cannot_be_parsed() {
    let cut_off = "{\"city\": \"Paris\"";
    let events = [
        start(),
        block(0, tool()),
        input(0, cut_off),
        end("max_tokens"),
        stop(),
    ];
    let message = finish(&events);
    let call = message.tool_uses().next().unwrap();
    let error = call.parse_input::<Value>().unwrap_err();
    assert_eq!(error.raw_text(), cut_off);
}

#[test]
fn message_delta_replaces_the_fields_that_it_has() {
    let mut start = start();
    start["message"]["usage"]["cache_read_input_tokens"] = 5.into();
    start["message"]["future"] = "kept".into();
    let delta = |delta, usage| json!({ "type": "message_delta", "delta": delta, "usage": usage });
    let events = [
        start.clone(),
        // Bedrock sends one after each step of a server tool.
        delta(
            json!({ "stop_reason": null, "stop_sequence": null }),
            json!({ "output_tokens": 3 }),
        ),
        delta(
            json!({ "stop_reason": "stop_sequence", "stop_sequence": "END", "future_detail": [1] }),
            json!({ "input_tokens": 20, "output_tokens": 12, "cache_read_input_tokens": null }),
        ),
        stop(),
    ];
    let mut expected = start["message"].take();
    expected["stop_reason"] = "stop_sequence".into();
    expected["stop_sequence"] = "END".into();
    expected["future_detail"] = json!([1]);
    expected["usage"]["input_tokens"] = 20.into();
    expected["usage"]["output_tokens"] = 12.into();
    for message in finish_both(&events) {
        assert_eq!(message, expected);
    }
}

#[test]
fn message_start_begins_a_new_message() {
    // The last event is out of order.
    let broken = [start(), block(0, tool()), input(0, "{\"ci"), text(7, "")];
    let reply = [
        start(),
        block(0, tool()),
        input(0, "{}"),
        stop_block(0),
        stop(),
    ];
    for message in finish_both(&[&broken[..], &reply].concat()) {
        assert_eq!(message["content"], json!([tool()]));
    }
}

#[test]
fn null_in_message_delta_clears_only_the_stop_fields() {
    let container = json!({ "id": "container_1", "expires_at": "2026-01-01T00:00:00Z" });
    let set = json!({
        "stop_reason": "stop_sequence",
        "stop_sequence": "END",
        "stop_details": null,
        "container": container,
    });
    let cleared = json!({
        "stop_reason": null,
        "stop_sequence": null,
        "stop_details": null,
        "container": null,
    });
    for message in finish_both(&[start(), message_delta(set), message_delta(cleared), stop()]) {
        assert_eq!(message["stop_reason"], Value::Null);
        assert_eq!(message["stop_sequence"], Value::Null);
        assert_eq!(message["container"]["id"], "container_1");
    }
}

#[test]
fn beta_blocks() {
    let call = json!({
        "type": "mcp_tool_use",
        "id": "m",
        "name": "weather",
        "server_name": "s",
        "input": {},
    });
    let summary = json!({ "type": "compaction_delta", "content": "A", "encrypted_content": "e" });
    let events = [
        start(),
        block(0, json!({ "type": "compaction", "content": null })),
        delta(0, summary),
        block(1, fallback("claude-opus-5-5", "claude-sonnet-5")),
        block(2, call),
        input(2, "{\"a\": 1}"),
        stop_block(2),
        stop(),
    ];
    let message = accumulate::<BetaMessageStreamEvent>(&events).finish();
    let message = json!(message.unwrap());
    let compaction = json!({ "type": "compaction", "content": "A", "encrypted_content": "e" });
    assert_eq!(message["content"][0], compaction);
    assert_eq!(message["model"], "claude-sonnet-5");
    assert_eq!(message["content"][2]["input"], json!({ "a": 1 }));
}

#[test]
fn a_block_that_was_cut_off_is_incomplete_content_until_another_starts() {
    let cut = [start(), block(0, tool()), input(0, "{\"ci"), cut_block(0)];
    let call = json!({
        "type": "incomplete_tool_use",
        "tool_use_id": "toolu_1",
        "name": "weather",
        "toolset_name": null,
        "partial_json": "{\"ci",
    });
    let fallback = fallback("claude-opus-5-5", "claude-sonnet-5");
    let unknown = json!({ "type": "future_block" });
    for (rest, content, incomplete) in [
        (vec![], json!([]), json!([call])),
        (vec![block(0, unknown), cut_block(0)], json!([]), json!([])),
        (
            vec![block(0, fallback.clone()), stop_block(0)],
            json!([fallback]),
            json!([]),
        ),
    ] {
        let events = [&cut[..], &rest, &[end("max_tokens"), stop()]].concat();
        let message = accumulate::<BetaMessageStreamEvent>(&events).finish();
        let message = json!(message.unwrap());
        assert_eq!(message["content"], content);
        assert_eq!(message["incomplete_content"], incomplete);
    }
}

#[test]
fn events_before_message_start_are_skipped() {
    let early = [text(0, "early"), stop()];
    assert!(
        accumulate::<MessageStreamEvent>(&early)
            .message_so_far()
            .is_none()
    );

    let events = [vec![text(0, "early")], hello()].concat();
    assert_eq!(finish(&events).text(), "Hello world");
}

#[test]
fn a_message_is_finished_only_after_message_stop() {
    let accumulator = accumulate::<MessageStreamEvent>(&hello()[..3]);
    assert_eq!(accumulator.message_so_far().unwrap().text(), "Hello");
    assert_eq!(accumulator.finish(), Err(AccumulateError::Incomplete));
    let empty = MessageAccumulator::<MessageStreamEvent>::new();
    assert_eq!(empty.finish(), Err(AccumulateError::Incomplete));
}

#[test]
fn an_event_of_a_block_that_has_not_started_is_an_error() {
    for event in [text(1, "lost"), stop_block(1), text(-1, "lost")] {
        let mut events = hello();
        events.insert(3, event);
        let stable = accumulate::<MessageStreamEvent>(&events).finish();
        assert_eq!(stable, Err(AccumulateError::OutOfOrder));
        let beta = accumulate::<BetaMessageStreamEvent>(&events).finish();
        assert_eq!(beta, Err(AccumulateError::OutOfOrder));
    }
    let error = <anthropic::Error>::from(AccumulateError::OutOfOrder);
    assert!(error.downcast_ref::<AccumulateError>().is_some());
}

#[test]
fn stable_and_beta_agree_on_events_in_any_order() {
    let count = mixed().len();
    for from in 0..count {
        for to in 0..count {
            let mut events = mixed();
            let event = events.remove(from);
            events.insert(to, event);
            let stable = accumulate::<MessageStreamEvent>(&events).finish();
            let beta = accumulate::<BetaMessageStreamEvent>(&events).finish();
            assert_eq!(
                stable.map(|message| json!(message)),
                beta.map(|message| json!(message)),
                "event {from} moved to {to}"
            );
        }
    }
}
