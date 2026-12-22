// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `Message::mock`, and the methods of `MockHttpClient` for messages.

use std::time::Duration;

use anthropic::{
    ApiErrorKind, ErrorType, Unvalidated,
    transport::mock::MockHttpClient,
    types::{
        beta::messages as beta,
        messages::{ContentBlockParam, Message, Model, StopReason, ToolUseBlockParam},
    },
};
use serde_json::{Value, json};

use crate::messages::support::*;

fn weather_call(input: Value) -> ContentBlockParam {
    let call = ToolUseBlockParam::builder().id("toolu_1").name("weather");
    call.input(input).build().into()
}

#[test]
fn a_mock_message_from_a_string_ends_its_turn() {
    let message = Message::mock("Hello");
    assert_eq!(Unvalidated::from(&message).invalid_fields(), []);
    assert_eq!(message.text(), "Hello");
    assert_eq!(message.stop_reason, Some(StopReason::EndTurn));
    let beta = beta::BetaMessage::mock("Hello");
    assert_eq!(Unvalidated::from(&beta).invalid_fields(), []);
}

#[tokio::test(start_paused = true)]
async fn an_api_error_is_retried_without_a_wait() {
    let api = MockHttpClient::new();
    api.push_api_error(529, ErrorType::Overloaded, "Overloaded")
        .push_api_error(400, ErrorType::InvalidRequest, "Too long");
    let started = tokio::time::Instant::now();
    let error = api.client().messages().create(params()).await.unwrap_err();
    let error = error.downcast_ref::<anthropic::ApiError>().unwrap();
    assert_eq!(error.kind(), ApiErrorKind::BadRequest);
    assert_eq!(error.message(), Some("Too long"));
    assert_eq!(api.requests().len(), 2);
    assert_eq!(started.elapsed(), Duration::ZERO);
}

#[test]
fn a_mock_message_serializes_as_the_api_sends_one() {
    let call = weather_call(json!({}));
    let expected = json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": Model::ClaudeOpus5_5,
        "content": [
            { "type": "text", "text": "Hi" },
            { "type": "tool_use", "id": "toolu_1", "name": "weather", "input": {} },
        ],
        "stop_reason": "tool_use",
        "stop_sequence": null,
        "usage": { "input_tokens": 0, "output_tokens": 0 },
    });
    let content = || [ContentBlockParam::text("Hi"), call.clone()];
    assert_eq!(json!(Message::mock(content())), expected);
    let beta_content: Vec<beta::BetaContentBlockParam> = read(&json!(content()));
    assert_eq!(json!(beta::BetaMessage::mock(beta_content)), expected);
}

#[tokio::test]
async fn a_pushed_message_is_streamed() {
    let citation = json!({ "type": "future_location", "cited_text": "Ten legs." });
    let mut message = json!(beta::BetaMessage::mock("Hi"));
    message["container"] = json!({ "id": "c_1", "expires_at": "2026-01-01T00:00:00Z" });
    message["stop_details"] = Value::Null;
    message["content"] = json!([
        { "type": "thinking", "thinking": "Let me see", "signature": "c2ln" },
        { "type": "text", "text": "Ten legs.", "citations": [citation] },
        { "type": "compaction", "content": "Sum", "encrypted_content": "e" },
        tool_use("toolu_1", "weather", json!({ "city": "Paris" })),
        tool_use("toolu_2", "weather", json!({})),
    ]);
    message["usage"]["output_tokens"] = 12.into();
    let api = MockHttpClient::new();
    api.push_message_stream(read::<beta::BetaMessage>(&message));
    let call = api.client().beta().messages().create_stream(beta_params());
    let streamed = call.accumulate().await.unwrap().final_message().await;
    assert_eq!(json!(streamed.unwrap()), message);
}

#[tokio::test]
async fn a_mock_stream_cuts_off_incomplete_content() {
    let call = |kind| {
        json!({
            "type": kind,
            "tool_use_id": "toolu_1",
            "name": "web_search",
            "server_name": "search",
            "toolset_name": "web",
            "partial_json": "{\"qu",
        })
    };
    for block in [
        json!({ "type": "incomplete_text", "text": "Ten le", "citations": null }),
        json!({ "type": "incomplete_thinking", "thinking": "Let me" }),
        call("incomplete_tool_use"),
        call("incomplete_server_tool_use"),
        call("incomplete_mcp_tool_use"),
    ] {
        let mut message = json!(beta::BetaMessage::mock("Hi"));
        message["stop_details"] = Value::Null;
        message["incomplete_content"] = json!([block]);
        let api = MockHttpClient::new();
        api.push_message_stream(read::<beta::BetaMessage>(&message));
        let call = api.client().beta().messages().create_stream(beta_params());
        let streamed = call.accumulate().await.unwrap().final_message().await;
        assert_eq!(json!(streamed.unwrap()), message);
    }
}

#[tokio::test]
async fn a_mock_stream_sends_a_tool_input_in_pieces() {
    for kind in ["tool_use", "server_tool_use", "mcp_tool_use"] {
        let input = json!({ "query": "Zürich 🌧️" });
        let block = beta::BetaContentBlockParam::from_raw(json!({
            "type": kind,
            "id": "toolu_1",
            "name": "web_search",
            "server_name": "search",
            "input": input,
        }));
        let api = MockHttpClient::new();
        api.push_message_stream(beta::BetaMessage::mock([block]));
        let call = api.client().beta().messages().create_stream(beta_params());
        let mut stream = call.await.unwrap();

        let mut pieces = Vec::new();
        while let Some(event) = stream.try_next().await.unwrap() {
            if let Some(piece) = json!(event)["delta"]["partial_json"].as_str() {
                pieces.push(piece.to_owned());
            }
        }

        assert!(pieces.len() > 1, "{kind}: {pieces:?}");
        assert_eq!(pieces.concat(), input.to_string());
    }
}

#[tokio::test]
async fn a_mock_stream_sends_a_signed_compaction_whole() {
    let summary = json!({ "type": "compaction", "content": "Sum", "signature": "s" });
    let block = beta::BetaContentBlockParam::from_raw(summary.clone());
    let api = MockHttpClient::new();
    api.push_message_stream(beta::BetaMessage::mock([block]));
    let call = api.client().beta().messages().create_stream(beta_params());
    let mut stream = call.await.unwrap();

    let mut events = Vec::new();
    while let Some(event) = stream.try_next().await.unwrap() {
        events.push(json!(event));
    }

    assert_eq!(events[1]["content_block"], summary);
    assert_eq!(events[2]["type"], "content_block_stop");
}

#[tokio::test]
async fn push_api_error_sends_the_api_error_body() {
    let api = MockHttpClient::new();
    api.push_api_error(400, ErrorType::InvalidRequest, "Too long");
    let error = api.client().messages().create(params()).await.unwrap_err();
    let body: Value = serde_json::from_str(
        error
            .downcast_ref::<anthropic::ApiError>()
            .unwrap()
            .raw_body(),
    )
    .unwrap();
    assert_eq!(body, api_error("invalid_request_error", "Too long"));
}
