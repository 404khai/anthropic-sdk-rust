// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The prompts and replies in spans.

use anthropic::{
    Client,
    telemetry::{ContentMode, Traces},
    types::beta::messages::MessageCreateParams,
};
use futures_util::StreamExt;
use opentelemetry_sdk::trace::SpanData;
use serde_json::{Value, json};

use crate::{
    common::{
        events::{event_stream, frames, hello},
        messages::{beta_params, message, reply, text_block, tool_use},
    },
    support::spans::{Traced, attribute},
};

fn client(traced: &Traced, limit: usize) -> Client {
    let traces = Traces::new()
        .content_mode(ContentMode::Content)
        .max_content_bytes(limit.try_into().unwrap());
    let builder = traced.builder();
    let builder = builder.open_telemetry(traced.options().traces(traces));
    builder.build().unwrap()
}

/// The JSON in an attribute, or null.
fn content(span: &SpanData, key: &str) -> Value {
    let text = attribute(span, key);
    text.as_str()
        .map_or(Value::Null, |text| serde_json::from_str(text).unwrap())
}

fn prompt(system: &str, content: Value) -> MessageCreateParams {
    serde_json::from_value(json!({
        "model": "claude-opus-5-5",
        "max_tokens": 1024,
        "system": system,
        "messages": [{ "role": "user", "content": content }],
    }))
    .unwrap()
}

#[tokio::test]
async fn the_span_has_the_prompt_and_the_reply() {
    let traced = Traced::new();
    let image = json!({ "type": "base64", "media_type": "image/png", "data": "iVBO" });
    let image = json!({ "type": "image", "source": image });
    let answer = json!({
        "type": "tool_result",
        "tool_use_id": "toolu_1",
        "content": [text_block("Sunny"), image],
    });
    let found = json!({
        "type": "web_search_result",
        "url": "https://example.com",
        "title": "Crabs",
        "encrypted_content": "c2VjcmV0",
        "page_age": null,
    });
    let found = json!({
        "type": "web_search_tool_result",
        "tool_use_id": "srvtoolu_1",
        "content": [found],
    });
    let content_of_reply = [
        json!({ "type": "thinking", "thinking": "Hm", "signature": "c2ln" }),
        found,
        tool_use("toolu_2", "weather", json!({ "city": "Paris" })),
    ];
    let replied = reply("msg_1", "tool_use", content_of_reply);
    traced.mock.push_json(200, replied.to_string());
    let params = prompt("Be brief.", json!([text_block("Hi"), image, answer]));

    let beta = client(&traced, 10_000).beta().messages();
    let params = params.stop_sequences(["END"]);
    beta.create(params).await.unwrap();

    let span = traced.only_span();
    let stop = attribute(&span, "gen_ai.request.stop_sequences");
    assert!(stop.as_str().unwrap().contains("END"));
    let system = content(&span, "gen_ai.system_instructions");
    assert_eq!(system, json!([{ "type": "text", "content": "Be brief." }]));
    let parts = json!([
        { "type": "text", "content": "Hi" },
        { "type": "anthropic_image" },
        {
            "type": "tool_call_response",
            "id": "toolu_1",
            "response": [{ "type": "text", "text": "Sunny" }, { "type": "image" }],
        },
    ]);
    let asked = json!([{ "role": "user", "parts": parts }]);
    assert_eq!(content(&span, "gen_ai.input.messages"), asked);
    let page = json!({
        "type": "web_search_result",
        "url": "https://example.com",
        "title": "Crabs",
        "page_age": null,
    });
    let parts = json!([
        { "type": "reasoning", "content": "Hm" },
        { "type": "tool_call_response", "id": "srvtoolu_1", "response": [page] },
        {
            "type": "tool_call",
            "id": "toolu_2",
            "name": "weather",
            "arguments": { "city": "Paris" },
        },
    ]);
    let replied = json!([{ "role": "assistant", "parts": parts }]);
    assert_eq!(content(&span, "gen_ai.output.messages"), replied);
    assert_eq!(attribute(&span, "anthropic.content.truncated"), Value::Null);
}

#[tokio::test]
async fn results_of_server_tools_leave_out_data_that_is_not_text() {
    let traced = Traced::new();
    let file = |kind: &str| json!({ "type": "view", "file_type": kind, "content": "abc" });
    let source = |kind: &str| json!({ "type": kind, "data": "abc" });
    let results = [
        (json!("Sunny"), json!({ "type": "text", "text": "Sunny" })),
        (file("text"), file("text")),
        (file("pdf"), json!({ "type": "view", "file_type": "pdf" })),
        (file("new"), json!({ "type": "view", "file_type": "new" })),
        (source("text"), source("text")),
        (source("base64"), json!({ "type": "base64" })),
        (
            json!({ "type": "page", "content": { "type": "document", "title": "Crabs" } }),
            json!({ "type": "page", "content": { "type": "document" } }),
        ),
    ];
    let sent = results.each_ref().map(|(content, _)| {
        json!({ "type": "tool_result", "tool_use_id": "toolu_1", "content": content })
    });
    traced.mock.push_json(200, message().to_string());

    let request = json!({ "messages": [{ "role": "user", "content": sent }] });
    let messages = client(&traced, 10_000).beta().messages();
    let call = messages.create(beta_params()).json_body(&request);
    call.await.unwrap();

    let asked = content(&traced.only_span(), "gen_ai.input.messages");
    for (index, (_, recorded)) in results.iter().enumerate() {
        let part = &asked[0]["parts"][index];
        assert_eq!(part["response"], json!([recorded]));
    }
}

#[tokio::test]
async fn stop_sequences_over_the_limit_are_left_out() {
    let traced = Traced::new();
    traced.mock.push_json(200, message().to_string());

    let messages = client(&traced, 2).beta().messages();
    let params = beta_params().stop_sequences(["END"]);
    messages.create(params).await.unwrap();

    let span = traced.only_span();
    let stop = attribute(&span, "gen_ai.request.stop_sequences");
    assert_eq!(stop, Value::Null);
    assert!(attribute(&span, "anthropic.content.truncated").is_string());
}

#[tokio::test]
async fn spans_have_no_content_by_default() {
    let traced = Traced::new();
    traced.mock.push_json(200, message().to_string());

    let messages = traced.client().beta().messages();
    messages
        .create(prompt("Be brief.", json!("Hi")))
        .await
        .unwrap();

    let span = format!("{:?}", traced.only_span());
    assert!(!span.contains("brief") && !span.contains("Hi"), "{span}");
}

#[tokio::test]
async fn a_streamed_reply_is_recorded_if_it_is_accumulated() {
    let traced = Traced::new();
    for events in [7, 7, 3] {
        let events = frames(&hello()[..events]);
        traced.mock.push_response(event_stream(events));
    }
    let beta = client(&traced, 10_000).beta().messages();

    let plain = beta.create_stream(beta_params());
    plain.await.unwrap().count().await;
    let whole = beta.create_stream(beta_params()).accumulate();
    whole.await.unwrap().final_message().await.unwrap();
    let cut_off = beta.create_stream(beta_params()).accumulate();
    cut_off.await.unwrap().count().await;

    let spans = traced.spans();
    let text = |span| content(span, "gen_ai.output.messages")[0]["parts"][0]["content"].clone();
    let texts: Value = spans.iter().map(text).collect();
    assert_eq!(texts, json!([null, "Hello world", "Hello"]));
}

#[tokio::test]
async fn the_oldest_content_makes_room_for_the_newest() {
    let text = |text: &str| json!({ "type": "text", "content": text });
    let asked = |parts: Value| json!([{ "role": "user", "parts": parts }]);
    let question = [text_block("First"), text_block("Second")];
    // A part is 28 bytes and its text.
    for (limit, system, input, output) in [
        (
            10_000,
            json!([text("Brief")]),
            asked(json!([text("First"), text("Second")])),
            json!([text("Hi!")]),
        ),
        (
            110,
            json!([]),
            asked(json!([text("First"), text("Second")])),
            json!([text("Hi!")]),
        ),
        (
            75,
            json!([]),
            asked(json!([text("Second")])),
            json!([text("Hi!")]),
        ),
        (30, json!([]), asked(json!([])), json!([text("Hi")])),
    ] {
        let traced = Traced::new();
        traced.mock.push_json(200, message().to_string());

        let messages = client(&traced, limit).beta().messages();
        messages
            .create(prompt("Brief", json!(question)))
            .await
            .unwrap();

        let span = traced.only_span();
        assert_eq!(
            content(&span, "gen_ai.system_instructions"),
            system,
            "{limit}"
        );
        assert_eq!(content(&span, "gen_ai.input.messages"), input, "{limit}");
        let replied = content(&span, "gen_ai.output.messages");
        assert_eq!(replied[0]["parts"], output, "{limit}");
        let is_truncated = attribute(&span, "anthropic.content.truncated");
        assert_eq!(is_truncated.is_string(), limit < 10_000);
    }
}
