// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Messages that are streamed.

use anthropic::{
    Client, Nullable,
    transport::{Body, TransportError, http},
    types::beta::{
        AnthropicBeta,
        messages::{BetaFallbackParam, BetaMessageParam, MessageCreateParams},
    },
};
use serde_json::{Value, json};
use tracing::Level;

use super::*;
use crate::common::{events::*, logs::logged};

/// Returns the `message_start` of a reply from `model`.
fn start_of(model: &str) -> Value {
    let mut event = start();
    event["message"]["id"] = format!("msg_{model}").into();
    event["message"]["model"] = model.into();
    event
}

/// Returns the events of a text block.
fn text_at(index: i64, content: &str) -> [Value; 3] {
    let opened = block(index, json!({ "type": "text", "text": "" }));
    [opened, text(index, content), stop_block(index)]
}

/// Returns the events of the block that marks a change of model.
fn change_at(index: i64, from: &str, to: &str) -> [Value; 2] {
    [block(index, change(from, to)), stop_block(index)]
}

/// Returns the last events of a reply.
fn done() -> [Value; 2] {
    [end("end_turn"), stop()]
}

/// Returns the last events of a refusal.
fn refused(token: &str, has_claim: bool) -> [Value; 2] {
    let mut details = stop_details(token);
    details["fallback_has_prefill_claim"] = has_claim.into();
    let delta = json!({ "stop_reason": "refusal", "stop_sequence": null, "stop_details": details });
    [message_delta(delta), stop()]
}

/// Adds the usage of each model to the last events of a reply.
fn with_usage<const N: usize>(mut last: [Value; 2], models: [(&str, &str); N]) -> [Value; 2] {
    last[0]["usage"]["input_tokens"] = 9.into();
    last[0]["usage"]["iterations"] = models.map(|(model, kind)| usage_of(model, kind)).into();
    last
}

/// Returns the usage that the fixtures add up to for one model.
fn usage_of(model: &str, kind: &str) -> Value {
    json!({
        "type": kind,
        "model": model,
        "input_tokens": 9,
        "output_tokens": 12,
        "cache_creation": null,
        "cache_creation_input_tokens": 0,
        "cache_read_input_tokens": 0,
    })
}

/// Queues a reply from `model`.
fn push(mock: &MockHttpClient, model: &str, output: &[Value], last: [Value; 2]) {
    let events = [&[start_of(model)], output, &last].concat();
    mock.push_response(event_stream(frames(&events)));
}

/// Sends a request, and returns the events of the stream.
async fn events(client: &Client, params: MessageCreateParams) -> Vec<Value> {
    let call = client.beta().messages().create_stream(params);
    let call = call.extension(state_at(None)).raw();
    let mut stream = call.await.unwrap().into_events();
    let mut events = Vec::new();
    while let Some(event) = stream.try_next().await.unwrap() {
        let data: Value = serde_json::from_str(event.data()).unwrap();
        assert_eq!(event.event(), data["type"]);
        events.push(data);
    }
    events
}

const ALL: [(&str, &str); 3] = [
    (MODEL, "message"),
    (FIRST, "message"),
    (SECOND, "fallback_message"),
];

#[tokio::test]
async fn a_refusal_before_any_output_is_not_seen() {
    let (client, mock) = client();
    let ping = [json!({ "type": "ping" })];
    push(&mock, MODEL, &ping, refused("tok_1", false));
    push(&mock, FIRST, &[], refused("tok_2", false));
    push(
        &mock,
        SECOND,
        &[&text_at(0, "Hi!"), &ping[..]].concat(),
        done(),
    );

    let mut message_start = start_of(SECOND);
    message_start["message"]["id"] = format!("msg_{MODEL}").into();
    let expected = [
        &[message_start],
        &change_at(0, MODEL, FIRST)[..],
        &change_at(1, FIRST, SECOND),
        &text_at(2, "Hi!"),
        &ping,
        &with_usage(done(), ALL),
    ];
    assert_eq!(events(&client, beta_params()).await, expected.concat());
    let streamed = |mut body: Value| {
        body["stream"] = true.into();
        body
    };
    let later = [asking(FIRST, "tok_1"), asking(SECOND, "tok_2")].map(streamed);
    assert_eq!(bodies(&mock)[1..], later);
}

#[tokio::test]
async fn the_next_model_continues_partial_output() {
    let (client, mock) = client();
    let empty = json!({ "type": "thinking", "thinking": "", "signature": "" });
    let first = [
        block(0, empty),
        delta(0, json!({ "type": "thinking_delta", "thinking": "Hm" })),
        delta(0, json!({ "type": "signature_delta", "signature": "c2ln" })),
        stop_block(0),
        block(1, json!({ "type": "text", "text": "" })),
        text(1, "Let me"),
    ];
    let (paris, cut_off) = (r#"{"city": "Paris"}"#, r#"{"city": "#);
    let second = |index: i64| {
        let calls = [
            block(index + 1, tool()),
            input(index + 1, paris),
            stop_block(index + 1),
            block(index + 2, tool()),
            input(index + 2, cut_off),
        ];
        [&text_at(index, " look")[..], &calls].concat()
    };
    push(&mock, MODEL, &first, refused("tok_1", true));
    push(&mock, FIRST, &second(0), refused("tok_2", true));
    push(&mock, SECOND, &text_at(0, "."), done());

    let expected = [
        &[start_of(MODEL)],
        &first[..],
        &[stop_block(1)],
        &change_at(2, MODEL, FIRST),
        &second(3),
        &[stop_block(5)],
        &change_at(6, FIRST, SECOND),
        &text_at(7, "."),
        &with_usage(done(), ALL),
    ];
    assert_eq!(events(&client, beta_params()).await, expected.concat());

    let partial = [
        json!({ "type": "thinking", "thinking": "Hm", "signature": "c2ln" }),
        text_block("Let me"),
        text_block(" look"),
    ];
    let expected = [&[][..], &partial[..2], &partial].map(continuing);
    assert_eq!(sent(&mock, "messages"), expected);
}

/// Returns the `messages` of a request to continue `partial`.
fn continuing(partial: &[Value]) -> Option<Value> {
    let mut messages = vec![json!({ "role": "user", "content": "Hi" })];
    if !partial.is_empty() {
        messages.push(json!({ "role": "assistant", "content": partial }));
    }
    Some(messages.into())
}

#[tokio::test]
async fn partial_output_that_the_api_rejects_is_left_out() {
    let strict = |token: &str| json!(token);
    for (beta, token, stays) in [
        (
            AnthropicBeta::FallbackCredit2026_07_01,
            credit as fn(&str) -> Value,
            true,
        ),
        // The API may also have rejected the token.
        (AnthropicBeta::FallbackCredit2026_06_01, strict, false),
    ] {
        let fallbacks = [FIRST, SECOND].map(BetaFallbackParam::new);
        let (client, mock) =
            client_with(BetaRefusalFallbackMiddleware::new(fallbacks).betas([beta]));
        push(&mock, MODEL, &text_at(0, "Let me"), refused("tok_1", true));
        mock.push_json(400, api_error("invalid_request_error", "no prefill"));
        push(&mock, FIRST, &text_at(0, "Well"), refused("tok_2", true));
        push(&mock, SECOND, &text_at(0, "Hi!"), done());

        events(&client, beta_params()).await;

        assert_eq!(models(&mock), [MODEL, FIRST, FIRST, SECOND]);
        let (first, second) = (text_block("Let me"), text_block("Well"));
        let expected = [&[][..], &[first], &[], &[second]].map(continuing);
        assert_eq!(sent(&mock, "messages"), expected);
        let first = Some(token("tok_1"));
        let again = first.clone().filter(|_| stays);
        let expected = [None, first, again, Some(token("tok_2"))];
        assert_eq!(sent(&mock, "fallback_credit_token"), expected);
    }
}

#[tokio::test]
async fn partial_output_of_an_earlier_model_is_left_out_too() {
    let first = [text_block("Let me")];
    for (token, expected) in [
        (json!("tok_2"), vec![&[][..], &first, &first, &[]]),
        // Without a token, the API would reject the partial output.
        (Value::Null, vec![&[], &first, &[]]),
    ] {
        let (client, mock) = client();
        push(&mock, MODEL, &text_at(0, "Let me"), refused("tok_1", true));
        let mut last = refused("", false);
        last[0]["delta"]["stop_details"]["fallback_credit_token"] = token;
        push(&mock, FIRST, &[], last);
        if expected.len() == 4 {
            mock.push_json(400, api_error("invalid_request_error", "no prefill"));
        }
        push(&mock, SECOND, &text_at(0, "Hi!"), done());

        let events = events(&client, beta_params()).await;

        assert_eq!(events.last(), Some(&stop()));
        assert_eq!(events[events.len() - 2]["delta"]["stop_reason"], "end_turn");
        let expected: Vec<_> = expected.into_iter().map(continuing).collect();
        assert_eq!(sent(&mock, "messages"), expected);
    }
}

#[tokio::test]
async fn a_refusal_after_output_needs_a_token() {
    let (client, mock) = client();
    let mut last = refused("", false);
    last[0]["delta"]["stop_details"]["fallback_credit_token"] = Value::Null;
    let output = text_at(0, "Let me");
    push(&mock, MODEL, &output, last.clone());
    let expected = [&[start_of(MODEL)], &output[..], &last].concat();
    assert_eq!(events(&client, beta_params()).await, expected);

    last[0]["delta"]["stop_details"] = Value::Null;
    push(&mock, MODEL, &[], last);
    push(&mock, FIRST, &text_at(0, "Hi!"), done());
    let events = events(&client, beta_params()).await;
    assert_eq!(events[1], block(0, fallback(MODEL, FIRST)));
    assert_eq!(models(&mock), [MODEL, MODEL, FIRST]);
}

#[tokio::test]
async fn a_fallback_that_fails_is_skipped() {
    for (failure, reason) in [
        ("status", "status=422"),
        ("connection", "error=\"connection to"),
        ("content type", "status=200"),
        ("error event", "Overloaded"),
        ("reset", "error=\"connection"),
        ("end", "status=200"),
    ] {
        let (client, mock) = client();
        push(&mock, MODEL, &text_at(0, "Let me"), refused("tok_1", true));
        match failure {
            "status" => mock.push_json(422, json!({})),
            "connection" => mock.push_error(TransportError::connect("refused")),
            "content type" => mock.push_response(http::Response::new("<html>")),
            "error event" => {
                let error = api_error("overloaded_error", "quoted text");
                let events = [json!({ "type": "ping" }), start(), error];
                mock.push_response(event_stream(frames(&events)))
            }
            "reset" => mock.push_response(event_stream(then_reset(frames(&[start()])))),
            _ => mock.push_response(event_stream(frames(&[start()]))),
        };
        push(&mock, SECOND, &text_at(0, "Hi!"), done());

        let (events, log) = logged(Level::WARN, events(&client, beta_params())).await;

        assert_eq!(events[4..6], change_at(1, MODEL, SECOND), "{failure}");
        assert!(log.contains(FIRST) && log.contains(reason), "{log}");
        assert!(!log.contains("quoted text"), "{log}");
        let token = Some(credit("tok_1"));
        let tokens = [None, token.clone(), token];
        assert_eq!(sent(&mock, "fallback_credit_token"), tokens);
        let partial = [text_block("Let me")];
        let expected = [&[][..], &partial, &partial].map(continuing);
        assert_eq!(sent(&mock, "messages"), expected);
    }
}

#[tokio::test]
async fn the_refusal_is_returned_if_no_fallback_can_be_reached() {
    for (first, second, recommended) in [
        (400, 429, Some(SECOND)),
        (400, 529, Some(SECOND)),
        (429, 500, None),
    ] {
        for output in [&text_at(0, "Let me")[..], &[]] {
            let (client, mock) = client();
            push(&mock, MODEL, output, refused("tok_1", false));
            mock.push_json(first, json!({}));
            mock.push_json(second, json!({}));

            let mut last = with_usage(refused("tok_1", false), [(MODEL, "message")]);
            if let Some(model) = recommended {
                last[0]["delta"]["stop_details"]["recommended_model"] = model.into();
            }
            let expected = [&[start_of(MODEL)], output, &last].concat();
            assert_eq!(events(&client, beta_params()).await, expected, "{second}");
        }
    }
}

#[tokio::test]
async fn the_message_starts_with_the_last_model_that_replied() {
    let (client, mock) = client();
    push(&mock, MODEL, &[], refused("tok_1", false));
    push(&mock, FIRST, &[], refused("tok_2", false));
    mock.push_json(422, json!({}));
    let events = events(&client, beta_params()).await;
    assert_eq!(events[0]["message"]["model"], FIRST);
    assert_eq!(events[0]["message"]["id"], start_of(MODEL)["message"]["id"]);
    let last = refused("tok_2", false);
    let last = with_usage(last, [(MODEL, "message"), (FIRST, "message")]);
    let expected = [change_at(0, MODEL, FIRST), last].concat();
    assert_eq!(events[1..], expected);
}

#[tokio::test]
async fn a_refusal_of_the_last_fallback_has_the_usage_of_all() {
    let fallbacks = [BetaFallbackParam::new(FIRST)];
    let (client, mock) = client_with(BetaRefusalFallbackMiddleware::new(fallbacks));
    push(&mock, MODEL, &[], refused("tok_1", false));
    push(&mock, FIRST, &[], refused("tok_2", false));
    let events = events(&client, beta_params()).await;
    let all = [(MODEL, "message"), (FIRST, "fallback_message")];
    assert_eq!(events[3..], with_usage(refused("tok_2", false), all));
}

#[tokio::test]
async fn the_usage_has_the_iterations_that_each_model_reports() {
    let entry =
        |kind: &str, input: i64| json!({ "type": kind, "input_tokens": input, "output_tokens": 1 });
    let of = |model: &str, mut entry: Value| {
        entry["model"] = model.into();
        entry
    };
    let served = |input: i64, output: i64, cached: i64| {
        let mut usage = usage_of(FIRST, "fallback_message");
        usage["input_tokens"] = input.into();
        usage["output_tokens"] = output.into();
        usage["cache_read_input_tokens"] = cached.into();
        usage
    };
    let advice = of(SECOND, entry("advisor_message", 7));
    let last = of(FIRST, entry("fallback_message", 2));
    for (reported, expected) in [
        (
            json!([entry("message", 1), advice, entry("message", 2)]),
            json!([of(FIRST, entry("message", 1)), advice, last]),
        ),
        // The counts in `usage` are then those of the compaction.
        (
            json!([entry("compaction", 4)]),
            json!([entry("compaction", 4), served(0, 0, 0)]),
        ),
        (json!([]), json!([served(20, 12, 3)])),
        (Value::Null, json!([served(20, 12, 3)])),
    ] {
        let (client, mock) = client();
        push(&mock, MODEL, &[], refused("tok_1", false));
        let mut last = done();
        last[0]["usage"] = json!({
            "input_tokens": 20,
            "cache_read_input_tokens": 3,
            "output_tokens": 12,
            "iterations": reported,
        });
        push(&mock, FIRST, &text_at(0, "Hi!"), last);

        let events = events(&client, beta_params()).await;

        let iterations = &events[events.len() - 2]["usage"]["iterations"];
        let iterations = iterations.as_array().unwrap();
        assert_eq!(iterations[0], usage_of(MODEL, "message"));
        assert_eq!(json!(iterations[1..]), expected);
    }
}

#[tokio::test]
async fn input_transformations_that_the_caller_has_not_seen_come_at_the_end() {
    let dropped = |path: &str| {
        json!([{
            "type": "thinking_dropped",
            "path": path,
            "reason": "model_binding_mismatch",
        }])
    };
    let at_start = dropped("messages.1.content.0");
    let at_end = dropped("messages.1.content.1");
    let none = json!([]);
    let output = text_at(0, "Let me");
    for (output, start, end, expected) in [
        (&output[..], Some(&at_start), None, Some(&at_start)),
        (&output, Some(&at_start), Some(&at_end), Some(&at_end)),
        (&output, Some(&none), None, Some(&none)),
        (&output, None, None, None),
        // The caller sees the `message_start` of the fallback.
        (&[], Some(&at_start), None, None),
    ] {
        // The second reply is an answer, or a refusal after which the next request fails.
        for mut last in [done(), refused("tok_2", false)] {
            let (client, mock) = client();
            push(&mock, MODEL, output, refused("tok_1", false));
            let mut message_start = start_of(FIRST);
            if let Some(list) = start {
                message_start["message"]["input_transformations"] = list.clone();
            }
            if let Some(list) = end {
                last[0]["input_transformations"] = list.clone();
            }
            let reply = [&[message_start], &text_at(0, "Hi!")[..], &last].concat();
            mock.push_response(event_stream(frames(&reply)));
            mock.push_json(422, json!({}));

            let events = events(&client, beta_params()).await;

            let last = &events[events.len() - 2];
            assert_eq!(last.get("input_transformations"), expected, "{last}");
        }
    }
}

#[tokio::test]
async fn an_accepted_request_keeps_the_bytes_of_its_events() {
    let (client, mock) = client();
    let start = r#"{"type": "message_start", "message": {"id": "msg_1"}}"#;
    let events = format!("event:message_start\r\ndata:  {start}\r\n\r\n")
        + &frames(&mixed()[1..])
        + "event: future\ndata: {}\n\n";
    mock.push_response(event_stream(format!(": comment\n\n{events}")));

    let call = client.beta().messages().create_stream(beta_params());
    let mut stream = call.raw().await.unwrap().into_events();
    let mut received = String::new();
    while let Some(event) = stream.try_next().await.unwrap() {
        received += str::from_utf8(event.as_bytes()).unwrap();
    }

    assert_eq!(received, events);
}

#[tokio::test]
async fn a_stream_that_breaks_off_ends_as_it_does_without_the_middleware() {
    let error = api_error("overloaded_error", "Overloaded");
    let bodies: [&dyn Fn() -> Body; 6] = [
        &Body::empty,
        &|| frames(&[start()]).into(),
        &|| frames(&[start(), error.clone()]).into(),
        &|| then_reset(frames(&[start()])),
        &|| then_reset(frames(&hello()[..3])),
        // The last event has no blank line after it.
        &|| frames(&hello()).trim_end().to_owned().into(),
    ];
    let plain = mocked(Client::builder().api_key("fake-key"));
    let clients = [plain, client()];
    for body in bodies {
        let mut outcomes = Vec::new();
        for (client, mock) in &clients {
            mock.push_response(event_stream(body()));
            let call = client.beta().messages().create_stream(beta_params());
            let mut stream = call.max_retries(0).accumulate().await.unwrap();
            let mut events = Vec::new();
            let error = loop {
                match stream.try_next().await {
                    Ok(Some(event)) => events.push(json!(event)),
                    Ok(None) => break None,
                    Err(error) => break Some((error.to_string(), error.is_retryable())),
                }
            };
            let is_complete = stream.final_message().await.is_ok();
            outcomes.push((events, error, is_complete));
        }
        assert_eq!(outcomes[0], outcomes[1]);
    }
}

#[tokio::test]
async fn a_stream_starts_with_the_model_in_the_state() {
    let (client, mock) = client();
    push(&mock, FIRST, &[], refused("tok_1", false));
    push(&mock, SECOND, &text_at(0, "Hi!"), done());
    let state = state_at(0);
    let call = client.beta().messages().create_stream(beta_params());
    let stream = call.extension(state.clone()).accumulate().await.unwrap();
    let message = stream.final_message().await.unwrap();
    assert_eq!(json!(message.content[0]), change(FIRST, SECOND));
    assert_eq!(message.text(), "Hi!");
    assert_eq!(models(&mock), [FIRST, SECOND]);
    assert_eq!(state.index(), Some(1));

    let call = client.beta().messages().create_stream(beta_params());
    let error = call.extension(state_at(2)).await.unwrap_err();
    assert!(error.to_string().contains("out of range"), "{error}");
}

#[tokio::test]
async fn an_error_before_the_stream_is_returned() {
    let (client, mock) = client();
    mock.push_json(400, api_error("invalid_request_error", "Too long"));
    let call = client.beta().messages().create_stream(beta_params());
    let error = call.await.unwrap_err();
    assert!(error.to_string().contains("Too long"), "{error}");
    assert_eq!(mock.requests().len(), 1);
}

#[tokio::test]
async fn a_model_that_was_too_busy_once_is_not_asked_for_speed_again() {
    let (client, mock) = client();
    push(&mock, MODEL, &text_at(0, "Let me"), refused("tok_1", true));
    mock.push_json(529, json!({}));
    mock.push_json(400, json!({}));
    mock.push_json(500, json!({}));
    push(&mock, SECOND, &text_at(0, "Hi!"), done());
    events(&client, params_with(json!({ "speed": "fast" }))).await;
    assert_eq!(models(&mock), [MODEL, FIRST, FIRST, FIRST, SECOND]);
    let fast = Some(json!("fast"));
    assert_eq!(
        sent(&mock, "speed"),
        [fast.clone(), fast.clone(), None, None, fast]
    );
}

#[tokio::test]
async fn the_state_skips_fallbacks_that_fail() {
    let (client, mock) = client();
    let state = BetaFallbackState::new();
    push(&mock, MODEL, &[], refused("tok_1", false));
    mock.push_json(404, json!({}));
    mock.push_json(404, json!({}));
    push(&mock, MODEL, &text_at(0, "Hi!"), done());
    for _ in 0..2 {
        let call = client.beta().messages().create_stream(beta_params());
        let stream = call.extension(state.clone()).accumulate().await.unwrap();
        stream.final_message().await.unwrap();
        assert_eq!(state.index(), None);
    }
    assert_eq!(models(&mock), [MODEL, FIRST, SECOND, MODEL]);
}

#[tokio::test]
async fn a_text_that_was_refused_before_its_first_word_is_not_sent_back() {
    let (client, mock) = client();
    let opened = [block(0, json!({ "type": "text", "text": "" }))];
    push(&mock, MODEL, &opened, refused("tok_1", false));
    push(&mock, FIRST, &text_at(0, "Hi!"), done());
    let messages = client.beta().messages();
    let stream = messages.create_stream(beta_params()).accumulate();
    let message = stream.await.unwrap().final_message().await.unwrap();
    assert_eq!(json!(message.content[0]), text_block(""));

    let history = || {
        let reply = json!(BetaMessageParam::from(message.clone()));
        params_with(json!({ "messages": [{ "role": "user", "content": "Hi" }, reply] }))
    };
    mock.push_json(200, answer(MODEL));
    messages.create(history()).await.unwrap();
    push(&mock, MODEL, &text_at(0, "Hi!"), done());
    events(&client, history()).await;
    let expected = continuing(&[text_block("Hi!")]);
    assert_eq!(sent(&mock, "messages")[2..], [expected.clone(), expected]);
}

#[tokio::test]
async fn the_next_model_gets_partial_output_that_the_api_accepts() {
    let words = || text_at(0, "Let me").to_vec();
    let thinking = json!({ "type": "thinking", "thinking": "Hm", "signature": "c2ln" });
    let searching = json!({
        "type": "server_tool_use", "id": "srvtoolu_1", "name": "web_search", "input": {},
    });
    let found = json!({
        "type": "web_search_tool_result", "tool_use_id": "srvtoolu_1", "content": [],
    });
    let asking_a_server = json!({
        "type": "mcp_tool_use", "id": "mcptoolu_1", "name": "x", "server_name": "y", "input": {},
    });
    let then = |blocks: &[&Value]| {
        let blocks = blocks.iter().zip(1..);
        let blocks =
            blocks.flat_map(|(value, index)| [block(index, (*value).clone()), stop_block(index)]);
        [words(), blocks.collect()].concat()
    };
    let said = text_block("Let me");
    for (output, expected) in [
        (text_at(0, "Let me \n\n").to_vec(), vec![said.clone()]),
        (then(&[&text_block(" \n")]), vec![said.clone()]),
        (then(&[&text_block("")]), vec![said.clone()]),
        (
            [text_at(0, ""), text_at(1, "Let me")].concat(),
            vec![said.clone()],
        ),
        (then(&[&thinking]), vec![said.clone()]),
        (then(&[&tool()]), vec![said.clone()]),
        (then(&[&searching]), vec![said.clone()]),
        (then(&[&asking_a_server]), vec![said.clone()]),
        (
            then(&[&searching, &found]),
            vec![said, searching.clone(), found.clone()],
        ),
        (text_at(0, " ").to_vec(), vec![]),
    ] {
        let (client, mock) = client();
        push(&mock, MODEL, &output, refused("tok_1", true));
        push(&mock, FIRST, &text_at(0, "Hi!"), done());
        events(&client, beta_params()).await;
        assert_eq!(sent(&mock, "messages")[1], continuing(&expected));
    }
}

#[tokio::test]
async fn a_null_max_tokens_stands_for_that_of_the_request() {
    let fallbacks = [BetaFallbackParam::new(FIRST).max_tokens(Nullable::Null)];
    let (client, mock) = client_with(BetaRefusalFallbackMiddleware::new(fallbacks));
    mock.push_json(200, refusal("tok_1"));
    mock.push_json(200, answer(FIRST));
    client
        .beta()
        .messages()
        .create(beta_params())
        .await
        .unwrap();
    push(&mock, MODEL, &[], refused("tok_1", false));
    push(&mock, FIRST, &text_at(0, "Hi!"), done());
    events(&client, beta_params()).await;
    assert_eq!(sent(&mock, "max_tokens"), vec![Some(json!(1024)); 4]);
}

#[tokio::test]
async fn the_usage_is_that_of_the_model_that_answered() {
    let (client, mock) = client();
    push(&mock, MODEL, &text_at(0, "Let me"), refused("tok_1", true));
    let mut message_start = start_of(FIRST);
    message_start["message"]["usage"] = json!({
        "input_tokens": 20,
        "cache_creation_input_tokens": 2,
        "cache_read_input_tokens": 3,
        "output_tokens": 1,
    });
    let reply = [&[message_start], &text_at(0, "Hi!")[..], &done()].concat();
    mock.push_response(event_stream(frames(&reply)));
    let call = client.beta().messages().create_stream(beta_params());
    let message = call.accumulate().await.unwrap().final_message().await;
    let usage = message.unwrap().usage;
    assert_eq!((usage.input_tokens, usage.output_tokens), (20, 12));
    assert_eq!(usage.cache_creation_input_tokens, Some(2));
    assert_eq!(usage.cache_read_input_tokens, Some(3));
}
