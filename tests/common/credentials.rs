// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Clients with credentials, on a mock transport.

use anthropic::{
    Client, ClientBuilder, Error,
    credentials::{IdentityToken, WorkloadIdentity},
    transport::mock::{InstantSleep, MockHttpClient, RecordedRequest},
};
use serde_json::{Value, json};

pub fn build(builder: ClientBuilder, mock: &MockHttpClient) -> Client {
    builder
        .http_client(mock.clone())
        .async_sleep(InstantSleep::new())
        .build()
        .expect("a client")
}

pub async fn ask(client: &Client) -> Result<Value, Error> {
    Ok(client.get("/v1/models").await?)
}

/// Sends one request of the client that `builder` builds, and returns it.
pub async fn sent(builder: ClientBuilder) -> RecordedRequest {
    let mock = MockHttpClient::new();
    mock.push_json(200, "{}");
    ask(&build(builder, &mock)).await.expect("an answer");
    mock.last_request()
}

/// Answers a request for a token.
pub fn issue(mock: &MockHttpClient, token: &str) {
    let issued = json!({ "access_token": token, "refresh_token": "next", "expires_in": 3600 });
    mock.push_json(200, issued.to_string());
}

pub fn workload() -> WorkloadIdentity {
    workload_with(IdentityToken::new("identity"))
}

pub fn workload_with(identity_token: IdentityToken) -> WorkloadIdentity {
    WorkloadIdentity::builder()
        .federation_rule_id("fdrl_1")
        .organization_id("org")
        .identity_token(identity_token)
        .build()
}
