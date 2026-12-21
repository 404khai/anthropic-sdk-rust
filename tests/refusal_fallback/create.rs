// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Messages that are not streamed, and the state of a conversation.

use anthropic::{
    ErrorType, RequestOptions,
    beta::{BetaFallbackState, BetaRefusalFallbackMiddleware},
    transport::{TransportError, http},
    types::beta::messages::{BetaFallbackParam, BetaResumptionParam, MessageCountTokensParams},
};
use serde_json::{Value, json};
use tracing::Level;

use super::*;
use crate::common::{events::*, logs::logged};

#[tokio::test]
async fn a_refused_request_goes_to_the_next_model() {
    let (client, mock) = client();
    mock.push_json(200, refusal("tok_1"));
    mock.push_json(200, refusal("tok_2"));
    mock.push_json(200, answer(SECOND));
    let state = BetaFallbackState::new();

    let call = client.beta().messages().create(beta_params());
    let message = call.extension(state.clone()).await.unwrap();

    let mut expected = answer(SECOND);
    let changes = [change(MODEL, FIRST), change(FIRST, SECOND)];
    expected["content"] = json!([changes[0], changes[1], text_block("Hi!")]);
    assert_eq!(json!(message), expected);
    let original = json!({
        "model": MODEL,
        "messages": [{ "role": "user", "content": "Hi" }],
        "max_tokens": 1024,
    });
    let later = [asking(FIRST, "tok_1"), asking(SECOND, "tok_2")];
    assert_eq!(bodies(&mock), [&[original], &later[..]].concat());
    assert_eq!(state.index(), Some(1));
}

#[tokio::test]
async fn the_last_refusal_is_returned_as_it_came() {
    let (client, mock) = client();
    for token in ["tok_1", "tok_2", "tok_3"] {
        mock.push_json(200, refusal(token));
    }
    let message = client
        .beta()
        .messages()
        .create(beta_params())
        .await
        .unwrap();
    assert_eq!(json!(message), refusal("tok_3"));
}

#[tokio::test]
async fn a_refusal_without_a_token_goes_to_the_next_model_too() {
    let (client, mock) = client();
    mock.push_json(200, reply("msg_1", "refusal", []));
    mock.push_json(200, answer(FIRST));
    let params = params_with(json!({ "fallback_credit_token": "tok_old" }));
    let message = client.beta().messages().create(params).await.unwrap();
    assert_eq!(message.text(), "Hi!");
    let tokens = [Some(json!("tok_old")), None];
    assert_eq!(sent(&mock, "fallback_credit_token"), tokens);
    assert_eq!(models(&mock), [MODEL, FIRST]);
}

#[tokio::test]
async fn calls_that_share_a_state_start_with_the_model_that_accepted() {
    let (client, mock) = client();
    let state = BetaFallbackState::new();
    mock.push_json(200, refusal("tok_1"));
    for _ in 0..3 {
        mock.push_json(200, answer(FIRST));
    }
    let messages = client.beta().messages();
    for state in [state.clone(), state.clone(), BetaFallbackState::new()] {
        let call = messages.create(beta_params()).extension(state);
        call.await.unwrap();
    }
    assert_eq!(models(&mock), [MODEL, FIRST, FIRST, MODEL]);
    assert_eq!(sent(&mock, "fallback_credit_token")[2], None);
    state.set_index(None);
    assert_eq!(state.index(), None);
}

#[tokio::test]
async fn an_index_beyond_the_fallbacks_is_an_error() {
    let (client, mock) = client();
    let call = client.beta().messages().create(beta_params());
    let error = call.extension(state_at(2)).await.unwrap_err();
    assert_eq!(
        error.to_string(),
        "the index 2 in the `BetaFallbackState` is out of range, because the middleware has 2 \
         fallbacks: was the state used with another middleware?"
    );
    assert_eq!(mock.requests().len(), 0);
}

#[tokio::test]
async fn the_fallbacks_param_is_an_error() {
    let (client, mock) = client();
    let call = client.beta().messages();
    let call = call.create(beta_params().fallbacks([BetaFallbackParam::new(FIRST)]));
    let error = call.await.unwrap_err().to_string();
    assert!(error.contains("`fallbacks` param"), "{error}");
    assert_eq!(mock.requests().len(), 0);
}

#[tokio::test]
async fn resumption_is_an_error_unless_it_is_disabled() {
    let enabled = || beta_params().resumption(BetaResumptionParam::enabled());
    let disabled = || beta_params().resumption(BetaResumptionParam::disabled());
    let resumes = || RequestOptions::new().beta_max_resumes(1);
    let resumes_if = || RequestOptions::new().beta_resume_if(|_| true);
    for (params, options, is_error) in [
        (enabled(), RequestOptions::new(), true),
        (beta_params(), resumes(), true),
        (beta_params(), resumes_if(), true),
        (disabled(), RequestOptions::new(), false),
        (disabled(), resumes(), false),
    ] {
        let (client, mock) = client();
        mock.push_json(200, answer(MODEL));
        mock.push_response(event_stream(frames(&hello())));
        let messages = client.beta().messages();
        let created = messages.create(params.clone()).options(options.clone());
        let created = created.await.map(drop);
        let streamed = messages.create_stream(params).options(options);
        let streamed = streamed.await.map(drop);

        for result in [created, streamed] {
            assert_eq!(result.is_err(), is_error);
            if let Err(error) = result {
                assert!(error.to_string().contains("`resumption`"), "{error}");
            }
        }
        assert_eq!(mock.requests().len(), if is_error { 0 } else { 2 });
    }
}

#[tokio::test]
async fn the_state_skips_a_fallback_that_fails() {
    let (client, mock) = client();
    let state = BetaFallbackState::new();
    let create = || {
        let call = client.beta().messages().create(beta_params());
        call.extension(state.clone()).max_retries(0)
    };
    mock.push_json(200, refusal("tok_1"));
    mock.push_api_error(404, ErrorType::NotFound, "No such model");
    create().await.unwrap_err();
    assert_eq!(state.index(), None);

    mock.push_json(200, refusal("tok_2"));
    mock.push_json(200, refusal("tok_3"));
    mock.push_api_error(404, ErrorType::NotFound, "No such model");
    create().await.unwrap_err();
    assert_eq!(state.index(), Some(0));

    mock.push_json(200, answer(FIRST));
    create().await.unwrap();
    assert_eq!(models(&mock), [MODEL, FIRST, MODEL, FIRST, SECOND, FIRST]);
}

#[tokio::test]
async fn an_error_from_a_fallback_is_retried_from_the_start() {
    let (client, mock) = client();
    mock.push_json(200, refusal("tok_1"));
    mock.push_api_error(529, ErrorType::Overloaded, "Try again");
    mock.push_json(200, refusal("tok_2"));
    mock.push_json(200, answer(FIRST));
    let call = client.beta().messages().create(beta_params());
    let message = call.extension(BetaFallbackState::new()).await.unwrap();
    assert_eq!(message.text(), "Hi!");
    assert_eq!(models(&mock), [MODEL, FIRST, MODEL, FIRST]);
    let tokens = [None, Some(credit("tok_1")), None, Some(credit("tok_2"))];
    assert_eq!(sent(&mock, "fallback_credit_token"), tokens);
}

#[tokio::test]
async fn an_error_from_a_fallback_fails_the_call() {
    let (client, mock) = client();
    let create = || {
        client
            .beta()
            .messages()
            .create(beta_params())
            .max_retries(0)
    };
    mock.push_json(200, refusal("tok_1"));
    mock.push_api_error(400, ErrorType::InvalidRequest, "Too long");
    let error = create().await.unwrap_err();
    assert!(error.to_string().contains("Too long"), "{error}");

    mock.push_json(200, refusal("tok_1"));
    mock.push_error(TransportError::connect("refused"));
    let error = create().await.unwrap_err();
    assert!(error.to_string().contains("refused"), "{error}");

    mock.push_json(200, refusal("tok_1"));
    let mut cut_off = http::Response::new(then_reset("{"));
    *cut_off.status_mut() = http::StatusCode::BAD_REQUEST;
    mock.push_response(cut_off);
    let error = create().await.unwrap_err();
    assert_eq!(error.status(), Some(http::StatusCode::BAD_REQUEST));
    assert_eq!(models(&mock), [MODEL, FIRST].repeat(3));
}

#[tokio::test]
async fn a_response_that_changes_has_no_content_length() {
    let (client, mock) = client();
    let response = |body: String, content_type: &str| {
        http::Response::builder()
            .header("content-type", content_type)
            .header("content-length", body.len())
            .body(body)
            .unwrap()
    };
    let messages = client.beta().messages();

    for message in [refusal("tok_1"), answer(FIRST)] {
        mock.push_response(response(message.to_string(), "application/json"));
    }
    let created = messages.create(beta_params()).raw().await.unwrap();
    assert_eq!(created.headers().get("content-length"), None);

    mock.push_response(response(frames(&hello()), "text/event-stream"));
    let streamed = messages.create_stream(beta_params()).raw().await.unwrap();
    assert_eq!(streamed.headers().get("content-length"), None);
}

#[tokio::test]
async fn other_requests_pass_through() {
    let (client, mock) = client();
    let (without_fallbacks, empty) = client_with(BetaRefusalFallbackMiddleware::new([]));
    let refused = || refusal("tok_1");
    mock.push_json(200, refused())
        .push_json(200, json!({ "input_tokens": 1 }))
        .push_json(200, refused());
    empty.push_json(200, refused());

    let stable = client.messages().create(params()).extension(state_at(0));
    stable.await.unwrap();
    let count = MessageCountTokensParams::from(beta_params());
    let count = client.beta().messages().count_tokens(count);
    count.extension(state_at(0)).await.unwrap();
    let custom = client.post("/v1/messages").json_body(&beta_params());
    let _: Value = custom.await.unwrap();
    let call = without_fallbacks.beta().messages().create(beta_params());
    call.extension(state_at(0)).await.unwrap();

    for mock in [mock, empty] {
        assert_eq!(mock.remaining(), 0);
        for request in mock.requests() {
            assert_eq!(request.json()["model"], MODEL);
            assert_eq!(request.header("x-stainless-helper"), None);
            let betas = request.header("anthropic-beta").unwrap_or_default();
            assert!(!betas.contains("fallback-credit"), "{betas}");
        }
    }
}

#[tokio::test]
async fn a_fallback_without_a_state_is_logged_once() {
    let (client, mock) = client();
    for _ in 0..2 {
        mock.push_json(200, refusal("tok_1"));
        mock.push_json(200, answer(FIRST));
    }
    let messages = client.beta().messages();
    let twice = async {
        messages.create(beta_params()).await.unwrap();
        messages.create(beta_params()).await.unwrap();
    };
    let ((), log) = logged(Level::WARN, twice).await;
    assert_eq!(log.matches("BetaFallbackState").count(), 1, "{log}");
}
