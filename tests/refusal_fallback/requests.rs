// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What is sent to a fallback.

use anthropic::{
    Nullable,
    types::beta::{
        AnthropicBeta,
        messages::{
            BetaEffortLevel, BetaFallbackParam, BetaOutputConfig, BetaSpeed,
            BetaThinkingConfigAdaptive,
        },
    },
};

use super::*;

/// Sends a request that every model refuses, and returns the bodies that the fallbacks got.
async fn asked<const N: usize>(fallbacks: [BetaFallbackParam; N], fields: Value) -> Vec<Value> {
    let (client, mock) = client_with(BetaRefusalFallbackMiddleware::new(fallbacks));
    for _ in 0..=N {
        mock.push_json(200, refusal("tok_1"));
    }
    let call = client.beta().messages().create(params_with(fields));
    call.extension(state_at(None)).await.unwrap();
    bodies(&mock).split_off(1)
}

#[tokio::test]
async fn every_request_has_the_beta_and_names_the_helper() {
    let middleware = || BetaRefusalFallbackMiddleware::new([BetaFallbackParam::new(FIRST)]);
    let older = AnthropicBeta::FallbackCredit2026_06_01;
    // Only the newer beta takes a token with a `mode`.
    for (middleware, own, expected, token) in [
        (
            middleware(),
            "mine-2026-01-01",
            "mine-2026-01-01,fallback-credit-2026-07-01",
            credit("tok_1"),
        ),
        (
            middleware().betas([older]),
            "mine-2026-01-01",
            "mine-2026-01-01,fallback-credit-2026-06-01",
            json!("tok_1"),
        ),
        (
            middleware().betas([]),
            "fallback-credit-2026-07-01",
            "fallback-credit-2026-07-01",
            credit("tok_1"),
        ),
    ] {
        let (client, mock) = client_with(middleware);
        mock.push_json(200, refusal("tok_1"));
        mock.push_json(200, answer(FIRST));
        let params = beta_params().betas([AnthropicBeta::from(own)]);
        let call = client.beta().messages().create(params);
        call.header("x-stainless-helper", "mine").await.unwrap();
        let expected = Some(expected.to_owned());
        assert_eq!(
            headers(&mock, "anthropic-beta"),
            [expected.clone(), expected]
        );
        let helpers = Some("mine, fallback-refusal-middleware".to_owned());
        assert_eq!(
            headers(&mock, "x-stainless-helper"),
            [helpers.clone(), helpers]
        );
        assert_eq!(sent(&mock, "fallback_credit_token"), [None, Some(token)]);
    }
}

#[tokio::test]
async fn a_token_that_the_api_rejects_is_left_out() {
    let older = AnthropicBeta::FallbackCredit2026_06_01;
    let fallbacks = [BetaFallbackParam::new(FIRST)];
    let (client, mock) = client_with(BetaRefusalFallbackMiddleware::new(fallbacks).betas([older]));
    let messages = client.beta().messages();
    let rejected = || {
        mock.push_json(200, refusal("tok_1"));
        mock.push_json(400, json!({}));
    };
    rejected();
    mock.push_json(200, answer(FIRST));
    let message = messages.create(beta_params()).await.unwrap();
    assert_eq!(message.text(), "Hi!");

    // An error that has another cause comes back all the same.
    rejected();
    mock.push_json(400, json!({}));
    messages.create(beta_params()).await.unwrap_err();

    let tokens = [None, Some(json!("tok_1")), None];
    let tokens = [tokens.clone(), tokens].concat();
    assert_eq!(sent(&mock, "fallback_credit_token"), tokens);
}

#[tokio::test]
async fn a_token_of_the_caller_is_for_the_first_request() {
    let own = json!("tok_old");
    for index in [None, Some(0)] {
        let (client, mock) = client();
        mock.push_json(200, refusal("tok_1"));
        mock.push_json(200, answer(SECOND));
        let call = client.beta().messages();
        let call = call.create(params_with(json!({ "fallback_credit_token": own })));
        call.extension(state_at(index)).await.unwrap();
        let tokens = [Some(own.clone()), Some(credit("tok_1"))];
        assert_eq!(sent(&mock, "fallback_credit_token"), tokens);
    }
}

#[tokio::test]
async fn each_fallback_changes_the_original_params() {
    let fields = json!({
        "temperature": 0.5,
        "speed": "fast",
        "thinking": { "type": "adaptive" },
        "output_config": { "effort": "high", "future": 1 },
        "fallback_credit_token": "tok_old",
    });
    let changed = BetaFallbackParam::new(FIRST)
        .max_tokens(64)
        .speed(Nullable::Null)
        .thinking(Nullable::Null)
        .output_config(BetaOutputConfig::new().effort(BetaEffortLevel::Low));

    let requests = asked([changed, BetaFallbackParam::new(SECOND)], fields).await;

    let mut first = asking(FIRST, "tok_1");
    first["max_tokens"] = 64.into();
    first["temperature"] = 0.5.into();
    first["output_config"] = json!({ "effort": "low", "future": 1 });
    let mut second = asking(SECOND, "tok_1");
    second["temperature"] = 0.5.into();
    second["speed"] = "fast".into();
    second["thinking"] = json!({ "type": "adaptive" });
    second["output_config"] = json!({ "effort": "high", "future": 1 });
    assert_eq!(requests, [first, second]);
}

#[tokio::test]
async fn an_output_config_without_fields_is_left_out() {
    let no_effort = || BetaOutputConfig::new().effort(Nullable::Null);
    for (config, original, expected) in [
        (
            no_effort().into(),
            json!({ "output_config": { "effort": "high" } }),
            None,
        ),
        (no_effort().into(), json!({}), None),
        (
            Nullable::Null,
            json!({ "output_config": { "effort": "high" } }),
            None,
        ),
        (
            BetaOutputConfig::new().effort(BetaEffortLevel::Low).into(),
            json!({}),
            Some(json!({ "effort": "low" })),
        ),
    ] {
        let fallback = BetaFallbackParam::new(FIRST).output_config(config);
        let requests = asked([fallback], original).await;
        assert_eq!(requests[0].get("output_config"), expected.as_ref());
    }
}

#[tokio::test]
async fn thinking_between_tools_is_disabled_unless_the_fallback_sets_thinking() {
    let adaptive = BetaFallbackParam::new(SECOND).thinking(BetaThinkingConfigAdaptive::new());
    let fields = json!({ "thinking": { "type": "between_tools" } });
    let requests = asked([BetaFallbackParam::new(FIRST), adaptive], fields).await;
    assert_eq!(requests[0]["thinking"], json!({ "type": "disabled" }));
    assert_eq!(requests[1]["thinking"], json!({ "type": "adaptive" }));
}

#[tokio::test]
async fn a_model_that_does_not_run_at_fast_speed_is_asked_again_without_speed() {
    let fallback = || BetaFallbackParam::new(FIRST);
    let fast = || Some(json!("fast"));
    for (status, fallback, index, expected) in [
        // The API's answer for a model without a fast mode.
        (400, fallback(), None, vec![fast(), fast(), None]),
        (429, fallback(), None, vec![fast(), fast(), None]),
        (529, fallback(), None, vec![fast(), fast(), None]),
        // The first request goes to the fallback.
        (429, fallback(), Some(0), vec![fast(), None]),
        (500, fallback(), None, vec![fast(), fast()]),
        (
            429,
            fallback().speed(BetaSpeed::Fast),
            None,
            vec![fast(), fast()],
        ),
    ] {
        let (client, mock) = client_with(BetaRefusalFallbackMiddleware::new([fallback]));
        if index.is_none() {
            mock.push_json(200, refusal("tok_1"));
        }
        for _ in index.map_or(1, |_| 0)..expected.len() {
            mock.push_json(status, json!({}));
        }
        let call = client.beta().messages();
        let call = call.create(params_with(json!({ "speed": "fast" })));
        let error = call.max_retries(0).extension(state_at(index)).await;
        assert!(error.is_err());
        assert_eq!(sent(&mock, "speed"), expected, "{status}");
    }
}

#[tokio::test]
async fn a_busy_fast_model_that_the_caller_named_is_not_asked_again() {
    let (client, mock) = client();
    mock.push_json(429, json!({}));
    let call = client.beta().messages();
    let call = call.create(params_with(json!({ "speed": "fast" })));
    call.max_retries(0).await.unwrap_err();
    assert_eq!(mock.requests().len(), 1);
}

#[tokio::test]
async fn earlier_replies_lose_what_the_api_rejects() {
    let thinking = json!({ "type": "thinking", "thinking": "Hm", "signature": "c2ln" });
    let redacted = json!({ "type": "redacted_thinking", "data": "eA==" });
    let call = |kind: &str, id: &str| json!({ "type": kind, "id": id, "name": "x", "input": {} });
    let result = json!({
        "type": "web_search_tool_result",
        "tool_use_id": "srvtoolu_done",
        "content": [],
    });
    let answer_to =
        |id: &str| json!({ "type": "tool_result", "tool_use_id": id, "content": "Sunny" });
    let later = [answer_to("toolu_answered"), answer_to("toolu_2")];
    let user = |content: Value| json!({ "role": "user", "content": content });
    let assistant = |content: Value| json!({ "role": "assistant", "content": content });
    let searched = call("server_tool_use", "srvtoolu_done");
    let future = json!({ "type": "future_block" });
    let kept = json!([thinking, redacted, call("tool_use", "toolu_2")]);
    let messages = json!([
        user(json!("Hi")),
        assistant(json!([
            thinking,
            change(MODEL, FIRST),
            thinking,
            redacted,
            text_block("Let me see"),
            future,
            searched,
            result,
            call("server_tool_use", "srvtoolu_open"),
            call("tool_use", "toolu_1"),
            call("tool_use", "toolu_answered"),
            text_block(""),
            text_block("\n\n"),
            call("mcp_tool_use", "mcptoolu_open"),
            change(FIRST, SECOND),
            thinking,
            redacted,
            text_block(""),
            thinking,
            call("tool_use", "toolu_2"),
            text_block(""),
        ])),
        user(json!(later)),
        assistant(json!([change(MODEL, FIRST)])),
        assistant(json!([
            thinking,
            change(MODEL, FIRST),
            kept[0],
            kept[1],
            kept[2]
        ])),
        assistant(kept.clone()),
        assistant(json!([])),
    ]);
    let expected = json!([
        user(json!("Hi")),
        assistant(json!([
            text_block("Let me see"),
            future,
            searched,
            result,
            call("tool_use", "toolu_answered"),
            // Without the thinking, which the last model had without the blocks above.
            text_block(""),
            call("tool_use", "toolu_2"),
        ])),
        user(json!(later)),
        assistant(kept.clone()),
        assistant(kept.clone()),
        assistant(json!([])),
    ]);

    let (client, mock) = client();
    mock.push_json(200, refusal("tok_1"));
    mock.push_json(200, answer(FIRST));
    let call = client.beta().messages();
    let call = call.create(params_with(json!({ "messages": messages })));
    call.await.unwrap();

    assert_eq!(
        sent(&mock, "messages"),
        [Some(expected.clone()), Some(expected)]
    );
}

#[cfg(feature = "vertex-no-google-auth")]
#[tokio::test]
async fn a_platform_gets_the_request_in_its_own_format() {
    use anthropic::platforms::vertex::{Auth, ClientBuilder};

    let fallbacks = [BetaFallbackParam::new("claude-opus-4-8")];
    let builder = ClientBuilder::from_env()
        .region("us-east5")
        .project("my-project")
        .auth(Auth::None)
        .middleware(BetaRefusalFallbackMiddleware::new(fallbacks));
    let (client, mock) = mocked(builder);
    mock.push_json(200, refusal("tok_1"));
    mock.push_json(200, answer(FIRST));

    let message = client.beta().messages().create(beta_params()).await;

    assert_eq!(message.unwrap().text(), "Hi!");
    let requests = mock.requests();
    for (request, model) in requests.iter().zip([MODEL, FIRST]) {
        let path = request.uri.path();
        assert!(path.ends_with(&format!("{model}:rawPredict")), "{path}");
    }
    assert_eq!(requests[1].json()["fallback_credit_token"], credit("tok_1"));
}
