// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The entry that a token adds to the beta header.

use anthropic::{
    Client,
    credentials::AccessToken,
    transport::{http, mock::MockHttpClient},
};
use serde_json::Value;

use crate::common::credentials::*;

#[tokio::test]
async fn the_token_entry_joins_the_list_header() {
    let token = || Client::builder().credentials(AccessToken::new("token"));
    let with_beta = || {
        let token = AccessToken::new("token").header("anthropic-beta", "theirs");
        Client::builder().credentials(token)
    };
    for (builder, given, sent) in [
        (token(), None, Some("oauth-2025-04-20")),
        (token(), Some("mine"), Some("mine,oauth-2025-04-20")),
        (with_beta(), None, Some("oauth-2025-04-20,theirs")),
        (
            with_beta(),
            Some("mine"),
            Some("mine,oauth-2025-04-20,theirs"),
        ),
        (Client::builder().api_key("key"), None, None),
        (Client::builder().auth_token("token"), None, None),
        (
            Client::builder().api_key_provider(AccessToken::new("key")),
            None,
            None,
        ),
    ] {
        let mock = MockHttpClient::new();
        mock.push_json(200, "{}");
        let call = build(builder, &mock).get::<Value>("/v1/x");
        let call = given
            .into_iter()
            .fold(call, |call, given| call.header("anthropic-beta", given));
        call.await.expect("answered");
        assert_eq!(mock.last_request().header("anthropic-beta"), sent);
    }
}

#[tokio::test]
async fn the_token_entry_follows_the_header_and_the_token() {
    let mock = MockHttpClient::new();
    mock.push_json(200, "{}");
    let token = AccessToken::new("token").header("anthropic-beta", "theirs");
    let client = build(Client::builder().credentials(token), &mock);
    let call = client.get::<Value>("/v1/x").remove_header("anthropic-beta");
    call.await.expect("answered");
    assert_eq!(mock.last_request().header("anthropic-beta"), None);

    let mut headers = http::HeaderMap::new();
    headers.insert("anthropic-beta", http::HeaderValue::from_static("mine"));
    let authorization = client.authorization().await.expect("a token");
    authorization.apply_to(&mut headers);
    assert_eq!(headers["anthropic-beta"], "mine,oauth-2025-04-20,theirs");
}
