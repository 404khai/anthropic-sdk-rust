// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Google Cloud in a process with an environment of its own.

use std::sync::atomic::Ordering;

use anthropic::{
    platforms::{google_cloud, google_cloud::Auth, vertex},
    transport::TransportError,
};
use google_cloud_auth::credentials::Credentials;
use serde_json::{Value, json};

use crate::{
    common::{child::in_env, google::*, platforms::*},
    platforms::{
        every_platform::SECRET,
        google_cloud::{MODEL, builder, settings},
    },
    support::{finish, serve},
};

#[test]
fn an_unknown_project_or_workspace_is_a_dash_in_the_base_url() {
    in_env(&[], async || {
        let (client, _) = build(google_cloud::ClientBuilder::from_env());
        assert_eq!(
            client.base_url(),
            "https://claude.googleapis.com/v1/projects/-/locations/global/workspaces/-/invoke"
        );
    });
}

fn base_url(builder: google_cloud::ClientBuilder) -> String {
    let (client, _) = build(builder.auth(Auth::AccessToken("t".into())));
    client.base_url().to_owned()
}

#[test]
fn settings_come_from_the_environment() {
    let variables = [
        ("ANTHROPIC_GOOGLE_CLOUD_PROJECT", "ours"),
        ("GOOGLE_CLOUD_PROJECT", "googles"),
        ("ANTHROPIC_GOOGLE_CLOUD_LOCATION", "there"),
        ("ANTHROPIC_GOOGLE_CLOUD_WORKSPACE_ID", "theirs"),
        ("ANTHROPIC_WEBHOOK_SIGNING_KEY", "env-webhook-key"),
    ];
    in_env(&variables, async || {
        let from_env = base_url(google_cloud::ClientBuilder::from_env());
        assert!(from_env.ends_with("/projects/ours/locations/there/workspaces/theirs/invoke"));
        let from_code = base_url(
            google_cloud::ClientBuilder::from_env()
                .workspace_id("w")
                .project("p")
                .location("l"),
        );
        assert!(from_code.ends_with("/projects/p/locations/l/workspaces/w/invoke"));
        let client = google_cloud::Client::from_env().unwrap();
        assert_eq!(client.workspace_id(), Some("theirs"));
        assert_eq!(client.webhook_key(), Some("env-webhook-key"));
    });
    let variables = [
        ("ANTHROPIC_GOOGLE_CLOUD_PROJECT", ""),
        ("GOOGLE_CLOUD_PROJECT", "googles"),
        ("ANTHROPIC_GOOGLE_CLOUD_LOCATION", ""),
        ("ANTHROPIC_GOOGLE_CLOUD_BASE_URL", ""),
    ];
    in_env(&variables, async || {
        let from_env = base_url(google_cloud::ClientBuilder::from_env().workspace_id("w"));
        assert!(from_env.ends_with("/projects/googles/locations/global/workspaces/w/invoke"));
    });
    in_env(&[("GCLOUD_PROJECT", "legacy")], async || {
        let from_env = base_url(google_cloud::ClientBuilder::from_env().workspace_id("w"));
        assert!(from_env.ends_with("/projects/legacy/locations/global/workspaces/w/invoke"));
    });
    let variables = [("ANTHROPIC_GOOGLE_CLOUD_BASE_URL", "https://env.test")];
    in_env(&variables, async || {
        let from_env = google_cloud::ClientBuilder::from_env;
        assert_eq!(base_url(from_env()), "https://env.test");
        assert_eq!(base_url(from_env().workspace_id("w")), "https://env.test");
        let (client, _) = build(builder().base_url("https://code.test"));
        assert_eq!(client.base_url(), "https://code.test");
    });
    let variables = [("ANTHROPIC_GOOGLE_CLOUD_BASE_URL", "env.test")];
    in_env(&variables, async || {
        let error = build_error(google_cloud::ClientBuilder::from_env());
        assert_says(&error, &["ANTHROPIC_GOOGLE_CLOUD_BASE_URL"]);
    });
}

#[test]
fn custom_headers_in_the_environment_are_sent_and_give_way_to_a_credential_in_code() {
    let headers = "x-team: search\nAuthorization: Bearer from-custom-headers";
    in_env(&[("ANTHROPIC_CUSTOM_HEADERS", headers)], async || {
        let (provider, asked) = counting_provider();
        let platform = settings().auth(Auth::token_provider(provider));
        let request = sent(platform, hello(MODEL)).await;

        assert_eq!(request.header("x-team"), Some("search"));
        assert_eq!(request.header("authorization"), Some("Bearer token-1"));
        assert_eq!(asked.load(Ordering::SeqCst), 1);

        let found = sent(settings(), hello(MODEL)).await;
        assert_eq!(
            found.header("authorization"),
            Some("Bearer from-custom-headers")
        );
    });
}

#[test]
fn builder_ignores_the_environment_and_debug_output_hides_it() {
    let base_url = "https://proxy.test?key=cloud-secret";
    in_env(
        &[("ANTHROPIC_GOOGLE_CLOUD_BASE_URL", base_url)],
        async || {
            let ignoring = google_cloud::Client::builder().auth(Auth::AccessToken("token".into()));
            assert_says(&build_error(ignoring), &["project"]);
            let (client, _) = mocked(builder());
            let shown = format!("{client:?} {:?}", client.to_builder());
            assert!(!shown.contains(SECRET), "{shown}");
        },
    );
}

fn looking() -> google_cloud::ClientBuilder {
    google_cloud::ClientBuilder::from_env().workspace_id("w")
}

#[test]
fn the_quota_project_of_google_credentials_is_not_used() {
    with_credentials_file().run(async || {
        let (server, _) = serve(vec![token()]);
        write_user_credentials(&server, Some("quota-project"));

        let (client, _) = build_waiting(looking());
        let result = client.messages().create(hello("m")).await;
        assert_says(&result.unwrap_err(), &["project"]);

        let own = Credentials::from(Fake {
            quota_project: Some("quota-project"),
            ..Fake::default()
        });
        for builder in [looking().project("p"), looking().project("p").auth(own)] {
            let (client, mock) = build_waiting(builder);
            mock.push_json(200, MESSAGE).push_json(200, MESSAGE);
            client.messages().create(hello("m")).await.unwrap();
            assert_eq!(mock.last_request().header("x-goog-user-project"), None);

            let call = client.messages().create(hello("m"));
            call.header("x-goog-user-project", "own").await.unwrap();
            let request = mock.last_request();
            assert_eq!(request.header("x-goog-user-project"), Some("own"));
        }
    });
}

#[test]
fn a_workforce_login_is_exchanged_for_a_token() {
    with_credentials_file().run(async || {
        for builder in [
            any(vertex::ClientBuilder::from_env().region("us").project("p")),
            any(looking().project("p")),
        ] {
            let (server, requests) = serve(vec![token()]);
            write_credentials(&workforce_login(&server));
            let (client, mock) = build_waiting(builder);
            mock.push_json(200, MESSAGE);

            client.messages().create(hello("m")).await.unwrap();

            let request = mock.last_request();
            assert_eq!(request.header("authorization"), Some("Bearer minted"));
            let asked = finish(requests).await.remove(0);
            assert_eq!(asked.path(), "/v1/oauthtoken");
            assert_eq!(
                asked.body,
                "grant_type=refresh_token&refresh_token=hidden-refresh"
            );
        }
    });
}

#[test]
fn the_error_for_a_broken_or_rejected_workforce_login_hides_its_secrets() {
    with_credentials_file().run(async || {
        let rejection = r#"{"error":"invalid_grant","error_description":"hidden-refresh"}"#;
        let (server, _) = serve(vec![json(400, rejection)]);
        let login = workforce_login(&server);
        let mut broken = login.clone();
        broken["client_id"] = Value::Null;
        for (file, says) in [(broken, "malformed"), (login, "rejected with status 400")] {
            write_credentials(&file);

            let (client, _) = build_waiting(looking().project("p"));
            let error = client.authorization().await.unwrap_err();

            assert_says(&error, &[says]);
            assert_hides(&error, "hidden");
        }
    });
}

fn workforce_login(token_server: &str) -> Value {
    json!({
        "type": "external_account_authorized_user",
        "audience": "//iam.googleapis.com/locations/global/workforcePools/pool/providers/provider",
        "client_id": "client",
        "client_secret": "hidden-secret",
        "refresh_token": "hidden-refresh",
        "token_url": format!("{token_server}/v1/oauthtoken"),
    })
}

#[test]
fn without_a_metadata_server_the_project_is_missing() {
    in_env(&[], async || {
        let mut not_found = from_metadata_server("Not Found");
        *not_found.status_mut() = http::StatusCode::NOT_FOUND;
        let (client, mock) = build(looking());
        mock.push_response(not_found)
            .push_error(TransportError::connect("refused"))
            .push_error(TransportError::connect("refused"));

        let result = client.messages().create(hello("m")).await;

        assert_says(&result.unwrap_err(), &["project"]);
    });
}

#[test]
fn the_default_project_is_put_into_the_url_of_each_request() {
    with_credentials_file().run(async || {
        write_credentials(&json!({ "type": "service_account", "project_id": "key-project" }));
        let (client, mock) = build(looking().default_header("authorization", "mine"));
        for _ in 0..2 {
            mock.push_json(200, MESSAGE);
            client.messages().create(hello("m")).await.unwrap();
            assert_eq!(
                mock.last_request().uri.path(),
                "/v1/projects/key-project/locations/global/workspaces/w/invoke/v1/messages"
            );
        }
    });
}
