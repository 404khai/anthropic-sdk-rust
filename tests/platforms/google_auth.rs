// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Credentials of the `google-cloud-auth` crate that the caller provides.

use std::sync::atomic::{AtomicUsize, Ordering};

use anthropic::{
    CallError, ConfigError,
    error::RequestError,
    platforms::{vertex, vertex::Auth},
    transport::{TokioSleep, mock::MockHttpClient},
};
use google_cloud_auth::{
    credentials::{
        CacheableResource, Credentials as GoogleCredentials, CredentialsProvider, EntityTag,
        external_account, service_account,
    },
    errors::CredentialsError,
};
use http::{Extensions, HeaderMap};
use serde_json::json;

use crate::common::{google::*, platforms::*};

/// Credentials that answer only when two calls wait for them, with a new token for each.
#[derive(Debug)]
struct InPairs(tokio::sync::Barrier, AtomicUsize);

impl CredentialsProvider for InPairs {
    async fn headers(
        &self,
        _extensions: Extensions,
    ) -> Result<CacheableResource<HeaderMap>, CredentialsError> {
        self.0.wait().await;
        let bearer = format!("Bearer {}", self.1.fetch_add(1, Ordering::SeqCst));
        let data = HeaderMap::from_iter([(http::header::AUTHORIZATION, bearer.parse().unwrap())]);
        let entity_tag = EntityTag::new();
        Ok(CacheableResource::New { entity_tag, data })
    }

    async fn universe_domain(&self) -> Option<String> {
        None
    }
}

#[tokio::test(start_paused = true)]
async fn each_request_asks_the_credentials_from_code_itself() {
    let in_pairs = InPairs(tokio::sync::Barrier::new(2), AtomicUsize::new(0));
    let vertex = vertex::Client::builder().region("us-east5").project("p");
    let mock = MockHttpClient::new();
    let client = vertex
        .auth(GoogleCredentials::from(in_pairs))
        .http_client(mock.clone())
        .async_sleep(TokioSleep::new())
        .build()
        .unwrap();
    mock.push_json(200, MESSAGE).push_json(200, MESSAGE);
    let create = || client.messages().create(hello("m")).into_future();

    futures_util::future::try_join(create(), create())
        .await
        .unwrap();

    let requests = mock.requests();
    let token = |number: usize| requests[number].header("authorization");
    assert_ne!(token(0), token(1));
}

#[tokio::test]
async fn the_callers_credentials_need_a_project() {
    let credentials = || Fake {
        quota_project: Some("quota-project"),
        ..Fake::default()
    };
    let vertex = || vertex::Client::builder().region("us-east5");

    let request = sent(
        vertex()
            .project("p")
            .auth(GoogleCredentials::from(credentials())),
        hello("m"),
    )
    .await;
    assert!(request.uri.path().contains("/projects/p/"));
    assert_eq!(request.header("x-goog-user-project"), Some("quota-project"));

    let without = vertex().auth(GoogleCredentials::from(credentials()));
    let error = build_error(without);
    assert!(
        matches!(error, ConfigError::MissingSetting { .. }),
        "{error:?}"
    );
    assert_says(&error, &["project"]);
}

#[tokio::test]
async fn only_a_transient_credentials_failure_is_retried() {
    for transient in [true, false] {
        let credentials = Fake {
            failures: AtomicUsize::new(1),
            transient,
            ..Fake::default()
        };
        let vertex = vertex::Client::builder()
            .region("us")
            .project("p")
            .auth(GoogleCredentials::from(credentials));
        let (client, mock) = build(vertex);
        mock.push_json(200, MESSAGE);

        let result = client.messages().create(hello("m")).await;

        assert_eq!(result.is_ok(), transient);
    }
}

#[tokio::test]
async fn credentials_without_a_bearer_token_are_an_error() {
    let anonymous = google_cloud_auth::credentials::anonymous::Builder::new().build();
    let vertex = vertex::Client::builder()
        .region("us")
        .project("p")
        .auth(anonymous);
    let (client, mock) = build(vertex);

    let error = client.messages().create(hello("m")).await.unwrap_err();

    assert!(
        matches!(error, CallError::Request(RequestError::Credentials(_))),
        "{error:?}"
    );
    assert!(mock.requests().is_empty());
}

#[tokio::test]
async fn the_last_credential_wins() {
    let all = || {
        [
            (
                GoogleCredentials::from(Fake::default()).into(),
                Some("Bearer from-credentials"),
            ),
            (Auth::AccessToken("fixed".into()), Some("Bearer fixed")),
            (
                Auth::token_provider(counting_provider().0),
                Some("Bearer token-1"),
            ),
            (Auth::None, None),
        ]
    };
    for first in all()
        .map(|(auth, _)| auth)
        .into_iter()
        .chain([Auth::Default])
    {
        for (last, bearer) in all() {
            let vertex = vertex::Client::builder().region("us").project("p");
            let request = sent(vertex.auth(first.clone()).auth(last), hello("m")).await;
            assert_eq!(request.header("authorization"), bearer);
        }
    }
}

#[tokio::test]
async fn a_malformed_key_is_not_shown() {
    let credentials = service_account::Builder::new(json!({
        "type": "service_account",
        "project_id": "p",
        "client_email": "claude@p.iam.gserviceaccount.com",
        "private_key_id": "key-1",
        "private_key": "-----BEGIN KEY-----\\nhidden\\n-----END KEY-----",
    }));

    assert_hides_secret(credentials.build().unwrap(), "malformed").await;
}

#[tokio::test]
async fn a_missing_subject_token_file_is_the_reason() {
    let credentials = external_account::Builder::new(json!({
        "type": "external_account",
        "audience": "//iam.googleapis.com/pool",
        "subject_token_type": "urn:ietf:params:oauth:token-type:id_token",
        "token_url": "http://127.0.0.1:1/exchange",
        "credential_source": { "file": "/hidden/subject" },
    }));

    assert_hides_secret(credentials.build().unwrap(), "name: entity not found").await;
}

#[tokio::test]
async fn a_subject_token_in_another_field_is_not_shown() {
    let directory = tempfile::tempdir().unwrap();
    let subject = directory.path().join("subject.json");
    std::fs::write(&subject, r#"{"id_token": "hidden"}"#).unwrap();
    let format = json!({ "type": "json", "subject_token_field_name": "access_token" });
    let credentials = external_account::Builder::new(json!({
        "type": "external_account",
        "audience": "//iam.googleapis.com/pool",
        "subject_token_type": "urn:ietf:params:oauth:token-type:id_token",
        "token_url": "http://127.0.0.1:1/exchange",
        "credential_source": { "file": subject, "format": format },
    }));

    assert_hides_secret(credentials.build().unwrap(), "malformed").await;
}

async fn assert_hides_secret(credentials: GoogleCredentials, says: &str) {
    let vertex = vertex::Client::builder().region("us").project("p");
    let client = vertex.auth(credentials).build().unwrap();

    let error = client.authorization().await.unwrap_err();

    assert_says(&error, &[says]);
    assert_hides(&error, "hidden");
}
