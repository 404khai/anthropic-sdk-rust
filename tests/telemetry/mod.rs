// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What the spans of messages, batches and sessions record.
#![cfg(feature = "opentelemetry-0_33")]

mod content;

use anthropic::types::{
    beta::{
        self,
        messages::BetaJsonOutputFormat,
        sessions::{SessionCreateParams, threads::ThreadRetrieveParams},
    },
    messages::{JsonOutputFormat, OutputConfig, batches::BatchCreateParams},
};
use futures_util::StreamExt;
use serde_json::{Value, json};

use crate::{
    common::{
        events::{block, event_stream, events_of, frames, hello, paused_events},
        messages::{beta_params, fallback, params, paused, reply, text_block},
    },
    support::spans::{Traced, assert_attributes, attribute, outcome},
};

fn message() -> Value {
    let mut message = reply("msg_1", "end_turn", [text_block("Hello world")]);
    let compaction = json!({
        "type": "compaction",
        "input_tokens": 20,
        "cache_read_input_tokens": 1,
        "output_tokens": 5,
    });
    message["usage"] = json!({
        "input_tokens": 10,
        "cache_creation_input_tokens": 3,
        "cache_read_input_tokens": 2,
        "output_tokens": 12,
        "output_tokens_details": { "thinking_tokens": 4 },
        "iterations": [
            compaction,
            {
                "type": "message",
                "input_tokens": 10,
                "cache_creation_input_tokens": 3,
                "cache_read_input_tokens": 2,
                "output_tokens": 12,
            },
            compaction,
        ],
    });
    message
}

#[tokio::test]
async fn every_method_that_returns_a_message_records_it() {
    let traced = Traced::new();
    let (messages, beta) = (
        traced.client().messages(),
        traced.client().beta().messages(),
    );
    for _ in 0..2 {
        traced.mock.push_json(200, message().to_string());
    }
    let mut events = events_of(&message());
    // `message_delta` keeps the fields of `message_start` that it does not have.
    let delta = events
        .iter_mut()
        .find(|event| event["type"] == "message_delta");
    let usage = delta.unwrap()["usage"].as_object_mut().unwrap();
    let details = usage.remove("output_tokens_details").unwrap();
    events[0]["message"]["usage"]["output_tokens_details"] = details;
    for _ in 0..4 {
        let events = frames(&events);
        traced.mock.push_response(event_stream(events));
    }

    messages.create(params()).await.unwrap();
    beta.create(beta_params()).await.unwrap();
    let stream = messages.create_stream(params());
    stream.await.unwrap().count().await;
    let stream = beta.create_stream(beta_params());
    stream.await.unwrap().count().await;
    let stream = messages.create_stream(params()).accumulate();
    stream.await.unwrap().final_message().await.unwrap();
    let stream = beta.create_stream(beta_params()).accumulate();
    stream.await.unwrap().final_message().await.unwrap();

    let spans = traced.spans();
    assert_eq!(spans.len(), 6);
    for (index, span) in spans.iter().enumerate() {
        assert_eq!(outcome(span), "ok");
        let expected = json!({
            "anthropic.message.stop_reason": "end_turn",
            "anthropic.usage.compaction.input_tokens": 42,
            "anthropic.usage.compaction.output_tokens": 10,
            "gen_ai.response.id": "msg_1",
            "gen_ai.usage.cache_read.input_tokens": 2,
            "gen_ai.usage.input_tokens": 15,
            "gen_ai.usage.output_tokens": 12,
            "gen_ai.usage.reasoning.output_tokens": 4,
        });
        assert_attributes(span, &expected);
        let first_chunk = attribute(span, "gen_ai.response.time_to_first_chunk");
        assert_eq!(first_chunk.is_string(), index >= 2);
    }
}

#[tokio::test]
async fn each_request_of_a_resumed_turn_has_its_own_span() {
    let traced = Traced::new();
    let client = traced.builder().beta_max_resumes(1).build().unwrap();
    (traced.mock)
        .push_json(200, paused("max_tokens", "a", []))
        .push_json(200, message())
        .push_response(event_stream(frames(&paused_events())))
        .push_response(event_stream(frames(&hello())));

    let messages = client.beta().messages();
    messages.create(beta_params()).await.unwrap();
    let stream = messages.create_stream(beta_params());
    stream.await.unwrap().count().await;

    let spans = traced.spans();
    assert_eq!(spans.len(), 4);
    for (span, tokens) in spans.iter().zip([2, 12, 12, 12]) {
        assert_eq!(outcome(span), "ok");
        assert_eq!(attribute(span, "gen_ai.usage.output_tokens"), tokens);
    }
}

#[tokio::test]
async fn a_stream_that_ends_early_records_what_arrived() {
    // `message_delta` is the sixth of the seven events.
    for (events, output_tokens, stop_reason) in [(5, None, None), (6, Some(12), Some("end_turn"))] {
        let traced = Traced::new();
        let messages = traced.client().messages();
        let body = frames(&hello()[..events]);
        traced.mock.push_response(event_stream(body.clone()));
        traced.mock.push_response(event_stream(body));

        let mut dropped = messages.create_stream(params()).await.unwrap();
        for _ in 0..events {
            dropped.try_next().await.unwrap();
        }
        drop(dropped);
        let cut_off = messages.create_stream(params());
        cut_off.await.unwrap().count().await;

        let spans = traced.spans();
        assert_eq!(
            [outcome(&spans[0]), outcome(&spans[1])],
            ["unset", "api_error"]
        );
        for span in spans {
            let expected = json!({
                "anthropic.message.stop_reason": stop_reason,
                "gen_ai.usage.input_tokens": 9,
                "gen_ai.usage.output_tokens": output_tokens,
            });
            assert_attributes(&span, &expected);
        }
    }
}

#[tokio::test]
async fn events_without_a_type_are_recorded_by_their_name() {
    let traced = Traced::new();
    let events = hello().into_iter().map(|mut event| {
        let name = event.as_object_mut().unwrap().remove("type").unwrap();
        format!("event: {}\ndata: {event}\n\n", name.as_str().unwrap())
    });
    let body: String = events.collect();
    traced.mock.push_response(event_stream(body));

    let stream = traced.client().messages().create_stream(params());
    stream.await.unwrap().count().await;

    let span = traced.only_span();
    assert_eq!(outcome(&span), "ok");
    assert_attributes(&span, &json!({ "gen_ai.usage.output_tokens": 12 }));
}

#[tokio::test]
async fn a_fallback_names_the_model_that_replied() {
    let traced = Traced::new();
    let mut events = hello();
    events.insert(1, block(0, fallback("claude-opus-5-5", "claude-other")));
    traced.mock.push_response(event_stream(frames(&events)));

    let stream = traced
        .client()
        .beta()
        .messages()
        .create_stream(beta_params());
    stream.await.unwrap().count().await;

    let expected = json!({ "gen_ai.response.model": "claude-other" });
    assert_attributes(&traced.only_span(), &expected);
}

#[tokio::test]
async fn a_json_schema_makes_the_output_json() {
    let traced = Traced::new();
    for _ in 0..3 {
        traced.mock.push_json(200, message().to_string());
    }
    let client = traced.client();

    client.messages().create(params()).await.unwrap();
    let config = OutputConfig::new().format(JsonOutputFormat::new(json!({})));
    let with_config = params().output_config(config);
    client.messages().create(with_config).await.unwrap();
    #[expect(deprecated)]
    let with_format = beta_params().output_format(BetaJsonOutputFormat::new(json!({})));
    client.beta().messages().create(with_format).await.unwrap();

    let types = traced.spans();
    let types = types
        .iter()
        .map(|span| attribute(span, "gen_ai.output.type"));
    assert_eq!(types.collect::<Value>(), json!([null, "json", "json"]));
}

#[tokio::test]
async fn a_new_batch_records_how_many_requests_it_has() {
    let traced = Traced::new();
    for _ in 0..4 {
        traced.mock.push_json(200, "{}");
    }
    let requests = json!({ "requests": [
        { "custom_id": "a", "params": { "model": "m", "max_tokens": 1, "messages": [] } },
        { "custom_id": "b", "params": { "model": "m", "max_tokens": 1, "messages": [] } },
    ] });
    let batch: BatchCreateParams = serde_json::from_value(requests.clone()).unwrap();
    let beta_batch: beta::messages::batches::BatchCreateParams =
        serde_json::from_value(requests).unwrap();
    let batches = traced.client().messages().batches();

    drop(batches.create(&batch).raw().await.unwrap());
    let beta_batches = traced.client().beta().messages().batches();
    drop(beta_batches.create(beta_batch).raw().await.unwrap());
    let by_name = batch.clone().extra_field("requests", json!([1, 2, 3]));
    drop(batches.create(by_name).raw().await.unwrap());
    let replaced = batches.create(&batch).json_body(&json!({}));
    drop(replaced.raw().await.unwrap());

    let counts = traced.spans();
    let counts = counts
        .iter()
        .map(|span| attribute(span, "anthropic.message.batch.request_count"));
    assert_eq!(counts.collect::<Value>(), json!([2, 2, 3, null]));
}

#[tokio::test]
async fn a_new_session_records_its_agent() {
    let traced = Traced::new();
    let sessions = traced.client().beta().sessions();

    for agent in [
        json!("agent_1"),
        json!({ "type": "agent", "id": "agent_1", "version": 1 }),
    ] {
        let params = json!({ "agent": agent, "environment_id": "env_1" });
        let params: SessionCreateParams = serde_json::from_value(params).unwrap();
        traced.mock.push_json(200, "{}");
        drop(sessions.create(params).raw().await.unwrap());
    }

    for span in traced.spans() {
        assert_attributes(&span, &json!({ "gen_ai.agent.id": "agent_1" }));
    }
}

#[tokio::test]
async fn a_thread_is_the_conversation_unless_the_caller_names_one() {
    let traced = Traced::new();
    traced.mock.push_json(200, "{}").push_json(200, "{}");
    let threads = traced.client().beta().sessions().threads();

    let retrieve = || {
        threads.retrieve(
            ThreadRetrieveParams::builder()
                .session_id("sesn_1")
                .thread_id("thr_1")
                .build(),
        )
    };
    drop(retrieve().raw().await.unwrap());
    drop(retrieve().conversation_id("conv_1").raw().await.unwrap());

    let spans = traced.spans();
    let ids = spans
        .iter()
        .map(|span| attribute(span, "gen_ai.conversation.id"));
    assert_eq!(ids.collect::<Value>(), json!(["thr_1", "conv_1"]));
}
