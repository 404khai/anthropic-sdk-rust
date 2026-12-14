// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The client, its settings, and the requests and responses of the API's methods.

mod errors;
mod long_requests;

use anthropic::{
    Call, Client, ClientBuilder,
    transport::mock::{MockHttpClient, RecordedRequest},
};

use crate::common::mocked;

fn builder() -> ClientBuilder {
    Client::builder().api_key("my-key")
}

fn client() -> (Client, MockHttpClient) {
    mocked::mocked(builder())
}

/// Sends a call whose response does not matter, and returns its request.
async fn sent<T: 'static>(mock: &MockHttpClient, call: Call<T>) -> RecordedRequest {
    mock.push_json(200, "{}");
    drop(call.raw().await.unwrap());
    mock.last_request()
}
