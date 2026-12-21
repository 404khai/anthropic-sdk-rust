// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `BetaRefusalFallbackMiddleware`

mod create;
mod requests;
mod stream;

use anthropic::{
    Client,
    beta::{BetaFallbackState, BetaRefusalFallbackMiddleware},
    transport::mock::MockHttpClient,
    types::beta::messages::{BetaFallbackParam, MessageCreateParams},
};
use serde_json::{Value, json};

pub use crate::common::{messages::*, mocked::*};

pub const FIRST: &str = "claude-opus-4-8";
pub const SECOND: &str = "claude-haiku-4-5";

/// Returns a client that falls back to [`FIRST`] and then to [`SECOND`].
pub fn client() -> (Client, MockHttpClient) {
    client_with(BetaRefusalFallbackMiddleware::new(
        [FIRST, SECOND].map(BetaFallbackParam::new),
    ))
}

pub fn client_with(middleware: BetaRefusalFallbackMiddleware) -> (Client, MockHttpClient) {
    mocked(Client::builder().api_key("fake-key").middleware(middleware))
}

pub fn state_at(index: impl Into<Option<usize>>) -> BetaFallbackState {
    let state = BetaFallbackState::new();
    state.set_index(index);
    state
}

/// Returns params that set the given fields besides the required ones.
pub fn params_with(fields: Value) -> MessageCreateParams {
    let Value::Object(fields) = fields else {
        panic!("{fields} is not an object");
    };
    let set = |params: MessageCreateParams, (name, value)| params.extra_field(name, value);
    fields.into_iter().fold(beta_params(), set)
}

/// Returns the body of the request that asks `model` after a refusal.
pub fn asking(model: &str, token: &str) -> Value {
    json!({
        "model": model,
        "messages": [{ "role": "user", "content": "Hi" }],
        "max_tokens": 1024,
        "fallback_credit_token": credit(token),
    })
}

pub fn credit(token: &str) -> Value {
    json!({ "token": token, "mode": "best_effort" })
}

pub fn stop_details(token: &str) -> Value {
    json!({
        "type": "refusal",
        "category": "cyber",
        "explanation": null,
        "fallback_credit_token": token,
        "fallback_has_prefill_claim": false,
    })
}

/// Returns a message with which a model refuses.
pub fn refusal(token: &str) -> Value {
    let mut message = reply("msg_refused", "refusal", []);
    message["stop_details"] = stop_details(token);
    message
}

/// Returns a message with which `model` answers.
pub fn answer(model: &str) -> Value {
    let mut message = reply("msg_answered", "end_turn", [text_block("Hi!")]);
    message["model"] = model.into();
    message
}

/// Returns the block that marks a change of model after a [`refusal`].
pub fn change(from: &str, to: &str) -> Value {
    let mut block = fallback(from, to);
    block["trigger"]["category"] = "cyber".into();
    block
}

/// Returns the model of every request.
pub fn models(mock: &MockHttpClient) -> Vec<String> {
    let models = sent(mock, "model").into_iter();
    models
        .map(|model| model.unwrap().as_str().unwrap().to_owned())
        .collect()
}
