// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Google credentials, and the responses of Google's servers.

use std::sync::atomic::{AtomicUsize, Ordering};

use anthropic::{
    Client,
    platforms::{Builder, Platform},
    transport::{TokioSleep, mock::MockHttpClient},
};
use google_cloud_auth::{
    credentials::{CacheableResource, CredentialsProvider, EntityTag},
    errors::CredentialsError,
};
use http::{Extensions, HeaderMap};
use serde_json::{Value, json};

use crate::{common::child::Child, support::Exchange};

pub fn json(status: u16, body: &str) -> Exchange {
    Exchange::new(status, body).header("content-type", "application/json")
}

pub fn token() -> Exchange {
    let token = r#"{"access_token":"minted","expires_in":3600,"token_type":"Bearer"}"#;
    json(200, token)
}

/// Builds a client that waits in real time, because Google's library makes real requests.
pub fn build_waiting<P: Platform>(builder: Builder<P>) -> (Client, MockHttpClient) {
    let mock = MockHttpClient::new();
    let client = builder
        .http_client(mock.clone())
        .async_sleep(TokioSleep::new())
        .build()
        .unwrap();
    (client.into(), mock)
}

pub const CREDENTIALS_FILE: &str = "GOOGLE_APPLICATION_CREDENTIALS";

/// Returns a child whose credentials file does not exist yet.
pub fn with_credentials_file() -> Child {
    Child::new().env_path(CREDENTIALS_FILE, "credentials.json")
}

pub fn write_credentials(credentials: &Value) {
    let path = std::env::var_os(CREDENTIALS_FILE).unwrap();
    std::fs::write(path, credentials.to_string()).unwrap();
}

pub fn user_credentials(token_server: &str, quota_project: Option<&str>) -> Value {
    json!({
        "type": "authorized_user",
        "client_id": "client",
        "client_secret": "secret",
        "refresh_token": "refresh",
        "token_uri": format!("{token_server}/token"),
        "quota_project_id": quota_project,
    })
}

pub fn write_user_credentials(token_server: &str, quota_project: Option<&str>) {
    write_credentials(&user_credentials(token_server, quota_project));
}

pub fn from_metadata_server(project: &'static str) -> http::Response<&'static str> {
    let response = http::Response::builder().header("metadata-flavor", "Google");
    response.body(project).unwrap()
}

/// Credentials that fail `failures` times, and then have a token and a quota project.
#[derive(Debug, Default)]
pub struct Fake {
    pub failures: AtomicUsize,
    pub transient: bool,
    pub quota_project: Option<&'static str>,
}

impl CredentialsProvider for Fake {
    async fn headers(
        &self,
        _extensions: Extensions,
    ) -> Result<CacheableResource<HeaderMap>, CredentialsError> {
        let take_one = |left: usize| left.checked_sub(1);
        let failures = &self.failures;
        if failures
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, take_one)
            .is_ok()
        {
            return Err(CredentialsError::from_msg(self.transient, "failed"));
        }
        let mut data = HeaderMap::new();
        data.insert("authorization", "Bearer from-credentials".parse().unwrap());
        if let Some(project) = self.quota_project {
            data.insert("x-goog-user-project", project.parse().unwrap());
        }
        let entity_tag = EntityTag::new();
        Ok(CacheableResource::New { entity_tag, data })
    }

    async fn universe_domain(&self) -> Option<String> {
        None
    }
}
