// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Application Default Credentials, each time in a process with an environment of its own.

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use anthropic::{
    ErrorType,
    platforms::{vertex, vertex::Auth},
    transport::{Body, TransportError, mock::MockHttpClient, sleep_fn},
};
use serde_json::json;

use crate::{
    common::{
        child::{Child, in_env},
        google::*,
        platforms::*,
    },
    support::{Exchange, Step, finish, serve, serve_steps},
};

const INVALID_GRANT: &str =
    r#"{"error":"invalid_grant","error_description":"reauth related error"}"#;

#[test]
fn the_metadata_server_gives_the_token_and_the_project() {
    let (server, requests) = serve(vec![token()]);
    let host = server.trim_start_matches("http://");
    in_env(&[("GCE_METADATA_HOST", host)], async || {
        let (client, mock) = build_waiting(vertex::ClientBuilder::from_env().region("us-east5"));
        mock.push_response(from_metadata_server("machine-project\n"))
            .push_json(200, MESSAGE)
            .push_json(200, MESSAGE);

        client.messages().create(hello("m")).await.unwrap();
        client.messages().create(hello("m")).await.unwrap();

        let [asked, first, second] = &mock.requests()[..] else {
            panic!("the project is asked for once");
        };
        let host = std::env::var("GCE_METADATA_HOST").unwrap();
        assert_eq!(
            asked.uri.to_string(),
            format!("http://{host}/computeMetadata/v1/project/project-id")
        );
        assert_eq!(asked.headers.len(), 1);
        assert_eq!(asked.header("metadata-flavor"), Some("Google"));
        for request in [first, second] {
            assert!(request.uri.path().contains("/projects/machine-project/"));
            assert_eq!(request.header("authorization"), Some("Bearer minted"));
        }
    });
    let request = requests.join().unwrap().remove(0);
    assert_eq!(
        request.path(),
        "/computeMetadata/v1/instance/service-accounts/default/token"
    );
    let scope = "https://www.googleapis.com/auth/cloud-platform";
    assert_eq!(request.query_pairs(), [("scopes".into(), scope.into())]);
}

#[test]
fn the_machines_project_wins_over_the_quota_project() {
    let (server, _) = serve(vec![token()]);
    let variables = [
        ("GCE_METADATA_HOST", server.trim_start_matches("http://")),
        ("GOOGLE_CLOUD_QUOTA_PROJECT", "billing-only"),
    ];
    in_env(&variables, async || {
        let (client, mock) = build_waiting(vertex::ClientBuilder::from_env().region("us"));
        mock.push_response(from_metadata_server("machine-project"))
            .push_json(200, MESSAGE);

        client.messages().create(hello("m")).await.unwrap();

        let request = mock.last_request();
        assert!(request.uri.path().contains("/projects/machine-project/"));
    });
}

#[test]
fn the_metadata_server_is_asked_without_the_proxy() {
    let project = Exchange::new(200, "machine-project").header("metadata-flavor", "Google");
    let (server, asked) = serve(vec![project, token()]);
    let message = Exchange::new(200, MESSAGE).header("content-type", "application/json");
    let (proxy, proxied) = serve(vec![message]);
    let variables = [
        ("GCE_METADATA_HOST", server.trim_start_matches("http://")),
        ("TEST_PROXY", &proxy),
    ];
    in_env(&variables, async || {
        let client = vertex::ClientBuilder::from_env()
            .region("us-east5")
            .base_url("http://vertex.test/v1")
            .proxy(std::env::var("TEST_PROXY").unwrap())
            .max_retries(0)
            .build()
            .unwrap();
        client.messages().create(hello("m")).await.unwrap();
    });
    assert_eq!(asked.join().unwrap().len(), 2);
    let sent = proxied.join().unwrap().remove(0);
    assert!(sent.path().contains("/projects/machine-project/"));
}

#[test]
fn only_a_metadata_server_response_names_the_project() {
    let (server, _) = serve(vec![token()]);
    let host = server.trim_start_matches("http://");
    in_env(&[("GCE_METADATA_HOST", host)], async || {
        const DEADLINE: Duration = Duration::from_secs(3);
        let waits = Arc::new(Mutex::new(Vec::new()));
        let record = Arc::clone(&waits);
        let sleep = sleep_fn(move |duration| {
            record.lock().unwrap().push(duration);
            let is_deadline = duration == DEADLINE;
            tokio::time::sleep(if is_deadline {
                Duration::ZERO
            } else {
                duration
            })
        });
        let mock = MockHttpClient::new();
        let builder = vertex::ClientBuilder::from_env().region("us-east5");
        let client = builder
            .http_client(mock.clone())
            .async_sleep(sleep)
            .build()
            .unwrap();
        mock.push_json(200, "what a captive portal answers")
            .push_stall();
        let create = || client.messages().create(hello("m")).max_retries(0);

        for _ in 0..2 {
            assert_says(&create().await.unwrap_err(), &["project"]);
        }
        let waits = waits.lock().unwrap();
        assert!(waits.contains(&DEADLINE), "{waits:?}");
    });
}

#[test]
fn a_metadata_server_response_that_never_ends_does_not_hold_up_the_request() {
    in_env(&[], async || {
        // A response from elsewhere is dropped without a wait for the deadline of three seconds.
        for (flavor, deadline) in [("Google", Duration::ZERO), ("other", Duration::MAX)] {
            let sleep = sleep_fn(move |duration| {
                let is_deadline = duration == Duration::from_secs(3);
                tokio::time::sleep(if is_deadline { deadline } else { duration })
            });
            let mock = MockHttpClient::new();
            let client = vertex::ClientBuilder::from_env()
                .region("us-east5")
                .http_client(mock.clone())
                .async_sleep(sleep)
                .timeout(Duration::from_secs(1))
                .max_retries(0)
                .build()
                .unwrap();
            let endless = futures_util::stream::pending::<std::io::Result<Vec<u8>>>();
            let response = http::Response::builder().header("metadata-flavor", flavor);
            mock.push_response(response.body(Body::from_stream(endless)).unwrap());

            let result = client.messages().create(hello("m")).await;

            let error = result.unwrap_err();
            assert_eq!(error.is_timeout(), flavor == "Google", "{error}");
            assert_says(&error, &["project"]);
        }
    });
}

#[test]
fn a_failure_of_the_metadata_server_is_retried() {
    let (server, requests) = serve(vec![json(503, "{}"), token()]);
    let host = server.trim_start_matches("http://");
    in_env(&[("GCE_METADATA_HOST", host)], async || {
        let builder = vertex::ClientBuilder::from_env().region("us").project("p");
        let (client, mock) = build_waiting(builder);
        mock.push_json(200, MESSAGE);

        client.messages().create(hello("m")).await.unwrap();

        let request = mock.last_request();
        assert_eq!(request.header("authorization"), Some("Bearer minted"));
    });
    assert_eq!(requests.join().unwrap().len(), 2);
}

#[test]
fn a_metadata_server_that_does_not_answer_is_given_fifty_seconds() {
    let (server, _) = serve_steps(vec![Step::Stall(Duration::from_secs(20))]);
    let host = server.trim_start_matches("http://");
    in_env(&[("GCE_METADATA_HOST", host)], async || {
        let faster = sleep_fn(|duration| tokio::time::sleep(duration / 100));
        let builder = vertex::ClientBuilder::from_env()
            .region("us-east5")
            .project("p");
        let client = builder
            .http_client(MockHttpClient::new())
            .async_sleep(faster)
            .build()
            .unwrap();

        let result = client.messages().create(hello("m")).max_retries(0).await;

        let error = result.unwrap_err();
        assert!(error.is_retryable() && error.is_timeout(), "{error}");
        assert_says(&error, &["timed out after 50s"]);
    });
}

#[test]
fn requests_that_start_together_load_the_credentials_once() {
    with_credentials_file().run(async || {
        let (server, requests) = serve(vec![token()]);
        let vertex = vertex::ClientBuilder::from_env().region("us-east5");
        let (client, mock) = build_waiting(vertex);
        write_user_credentials(&server, Some("quota-project"));

        let copy = client.to_builder().build().unwrap();
        let calls = [&client, &copy, &client].map(|client| {
            mock.push_json(200, MESSAGE);
            client.messages().create(hello("m")).into_future()
        });
        futures_util::future::try_join_all(calls).await.unwrap();

        let asked = finish(requests).await;
        assert!(asked[0].body.contains("refresh_token"), "{}", asked[0].body);
        for request in mock.requests() {
            assert!(request.uri.path().contains("/projects/quota-project/"));
            assert_eq!(request.header("authorization"), Some("Bearer minted"));
        }
    });
}

#[test]
fn a_missing_credentials_file_is_an_error() {
    with_credentials_file().run(async || {
        let (client, mock) = build(vertex::ClientBuilder::from_env().region("us"));

        let result = client.messages().create(hello("m")).await;

        assert_says(&result.unwrap_err(), &[CREDENTIALS_FILE, "os error 2"]);
        assert!(mock.requests().is_empty());
    });
}

#[test]
fn an_empty_credentials_variable_counts_as_unset() {
    let (server, _) = serve(vec![token()]);
    let variables = [
        (CREDENTIALS_FILE, ""),
        ("GCE_METADATA_HOST", server.trim_start_matches("http://")),
    ];
    in_env(&variables, async || {
        let vertex = vertex::ClientBuilder::from_env().region("us-east5");
        let (client, mock) = build_waiting(vertex);
        mock.push_response(from_metadata_server("machine-project"))
            .push_json(200, MESSAGE);

        client.messages().create(hello("m")).await.unwrap();

        let request = mock.last_request();
        assert!(request.uri.path().contains("/projects/machine-project/"));
        assert_eq!(request.header("authorization"), Some("Bearer minted"));
    });
}

#[test]
fn a_login_is_found_where_cloudsdk_config_points() {
    let child = Child::new().env("GOOGLE_CLOUD_QUOTA_PROJECT", "quota-project");
    child.env_path("CLOUDSDK_CONFIG", "").run(async || {
        let (server, _) = serve(vec![token()]);
        let login = user_credentials(&server, Some("in-the-file")).to_string();
        let saved = std::env::temp_dir().join("application_default_credentials.json");
        std::fs::write(saved, login).unwrap();
        let (client, mock) = build_waiting(vertex::ClientBuilder::from_env().region("us-east5"));
        mock.push_json(200, MESSAGE);

        client.messages().create(hello("m")).await.unwrap();

        let request = mock.last_request();
        assert!(request.uri.path().contains("/projects/quota-project/"));
        assert_eq!(request.header("authorization"), Some("Bearer minted"));
    });
}

#[cfg(unix)]
#[test]
fn a_login_is_found_in_the_home_directory() {
    let child = Child::new().env("ANTHROPIC_VERTEX_PROJECT_ID", "p");
    let child = child.env("CLOUD_ML_REGION", "us");
    child.env_path("HOME", "").run(async || {
        let (server, _) = serve(vec![token()]);
        let gcloud = std::env::temp_dir().join(".config/gcloud");
        std::fs::create_dir_all(&gcloud).unwrap();
        let login = user_credentials(&server, None).to_string();
        std::fs::write(gcloud.join("application_default_credentials.json"), login).unwrap();

        let client = vertex::Client::from_env().unwrap();

        let mut headers = http::HeaderMap::new();
        client.authorization().await.unwrap().apply_to(&mut headers);
        assert_eq!(headers["authorization"], "Bearer minted");
    });
}

#[test]
fn the_credentials_are_loaded_again_after_a_401() {
    let second = json(
        200,
        r#"{"access_token":"second","expires_in":3600,"token_type":"Bearer"}"#,
    );
    let (server, _) = serve(vec![token(), second]);
    let host = server.trim_start_matches("http://");
    in_env(&[("GCE_METADATA_HOST", host)], async || {
        let vertex = vertex::ClientBuilder::from_env().region("us").project("p");
        let (client, mock) = build_waiting(vertex);
        mock.push_api_error(401, ErrorType::Authentication, "expired")
            .push_json(200, MESSAGE);

        client.messages().create(hello("m")).await.unwrap_err();
        client.messages().create(hello("m")).await.unwrap();

        let request = mock.last_request();
        assert_eq!(request.header("authorization"), Some("Bearer second"));
    });
}

#[test]
fn the_credentials_are_loaded_again_after_their_runtime_ended() {
    with_credentials_file().run(async || {
        let expired = r#"{"access_token":"expired","expires_in":0,"token_type":"Bearer"}"#;
        let (server, _) = serve(vec![json(200, expired), token()]);
        write_user_credentials(&server, None);
        let vertex = vertex::ClientBuilder::from_env().region("us").project("p");
        let (client, mock) = build_waiting(vertex);
        mock.push_json(200, MESSAGE).push_json(200, MESSAGE);
        let in_another_runtime = || {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            runtime.block_on(client.messages().create(hello("m")).into_future())
        };
        let first = std::thread::scope(|scope| scope.spawn(in_another_runtime).join());
        first.unwrap().unwrap();

        client.messages().create(hello("m")).await.unwrap();

        let tokens = mock.requests();
        let tokens = tokens.iter().map(|it| it.header("authorization"));
        assert!(tokens.eq([Some("Bearer expired"), Some("Bearer minted")]));
    });
}

#[test]
fn a_failed_request_for_the_project_is_retried() {
    let (server, _) = serve(vec![token()]);
    let host = server.trim_start_matches("http://");
    in_env(&[("GCE_METADATA_HOST", host)], async || {
        let (client, mock) = build_waiting(vertex::ClientBuilder::from_env().region("us"));
        let mut unavailable = from_metadata_server("");
        *unavailable.status_mut() = http::StatusCode::SERVICE_UNAVAILABLE;
        mock.push_response(unavailable)
            .push_error(TransportError::connect("refused"))
            .push_response(from_metadata_server("machine-project"))
            .push_json(200, MESSAGE);

        client.messages().create(hello("m")).await.unwrap();

        let request = mock.last_request();
        assert!(request.uri.path().contains("/projects/machine-project/"));
    });
}

#[test]
fn a_login_that_impersonates_a_service_account_sends_the_accounts_token() {
    Child::new().env_path("CLOUDSDK_CONFIG", "").run(async || {
        let account = r#"{"accessToken":"impersonated","expireTime":"2999-01-01T00:00:00Z"}"#;
        let (server, requests) = serve(vec![token(), json(200, account)]);
        let login = json!({
            "type": "impersonated_service_account",
            "service_account_impersonation_url": format!("{server}/v1/projects/-/serviceAccounts/a@b.test:generateAccessToken"),
            "source_credentials": user_credentials(&server, None),
        });
        let saved = std::env::temp_dir().join("application_default_credentials.json");
        std::fs::write(saved, login.to_string()).unwrap();
        let (client, mock) = build_waiting(vertex::ClientBuilder::from_env().region("us").project("p"));
        mock.push_json(200, MESSAGE);

        client.messages().create(hello("m")).await.unwrap();

        let request = mock.last_request();
        assert_eq!(request.header("authorization"), Some("Bearer impersonated"));
        assert!(finish(requests).await[1].body.contains("cloud-platform"));
    });
}

#[test]
fn the_error_for_a_missing_role_has_the_status() {
    with_credentials_file().run(async || {
        let denied = r#"{"error":{"code":403,"message":"hidden","status":"PERMISSION_DENIED"}}"#;
        let (server, _) = serve(vec![token(), json(403, denied)]);
        write_credentials(&json!({
            "type": "impersonated_service_account",
            "service_account_impersonation_url": format!("{server}/v1/projects/-/serviceAccounts/a@b.test:generateAccessToken"),
            "source_credentials": user_credentials(&server, None),
        }));
        let vertex = vertex::ClientBuilder::from_env().region("us").project("p");

        let error = build_waiting(vertex).0.authorization().await.unwrap_err();

        assert_says(&error, &["rejected with status 403"]);
        assert_hides(&error, "hidden");
    });
}

#[test]
fn a_file_where_cloudsdk_config_points_is_read_as_the_type_it_names() {
    let secrets = json!({
        "client_id": "client",
        "client_secret": "hidden",
        "refresh_token": "hidden",
        "client_email": "claude@p.iam.gserviceaccount.com",
        "project_id": "p",
        "private_key_id": "key-1",
        "private_key": "hidden",
    });
    for (kind, says) in [
        ("service_account", "malformed"),
        ("external_account", "malformed"),
        ("later", "is not supported"),
    ] {
        let (server, _) = serve(vec![token()]);
        let child = Child::new().env_path("CLOUDSDK_CONFIG", "");
        let child = child.env("GCE_METADATA_HOST", server.trim_start_matches("http://"));
        child.run(async || {
            let mut file = secrets.clone();
            file["type"] = kind.into();
            file["token_uri"] =
                format!("http://{}", std::env::var("GCE_METADATA_HOST").unwrap()).into();
            let saved = std::env::temp_dir().join("application_default_credentials.json");
            std::fs::write(saved, file.to_string()).unwrap();
            let vertex = vertex::ClientBuilder::from_env().region("us").project("p");

            let error = build_waiting(vertex).0.authorization().await.unwrap_err();

            assert_says(&error, &[says]);
            assert_hides(&error, "hidden");
        });
    }
}

#[test]
fn a_key_that_is_given_instead_of_its_path_is_not_shown() {
    let encoded = "hidden/".repeat(60);
    let quoted = r#"'{"refresh_token": "hidden"}'"#;
    for key in [r#" {"private_key": "hidden"}"#, quoted, &encoded] {
        in_env(&[(CREDENTIALS_FILE, key)], async || {
            let builder = || vertex::ClientBuilder::from_env().region("us");
            for builder in [builder(), builder().project("p")] {
                let (client, _) = build(builder);

                let error = client.messages().create(hello("m")).await.unwrap_err();

                assert_says(&error, &[CREDENTIALS_FILE, "path"]);
                assert_hides(&error, "hidden");
            }
        });
    }
}

/// Returns a builder with a token and without a project.
fn without_project() -> vertex::ClientBuilder {
    vertex::ClientBuilder::from_env()
        .region("us-east5")
        .default_header("authorization", "mine")
}

#[cfg(unix)]
#[test]
fn gcloud_is_not_asked_for_the_project() {
    use std::os::unix::fs::PermissionsExt;

    with_credentials_file().env_path("PATH", "").run(async || {
        let gcloud = std::env::temp_dir().join("gcloud");
        std::fs::write(&gcloud, "#!/bin/sh\necho from-gcloud\n").unwrap();
        std::fs::set_permissions(&gcloud, PermissionsExt::from_mode(0o755)).unwrap();
        write_user_credentials("https://token.test", Some("quota-project"));
        let (client, mock) = build_waiting(without_project());
        mock.push_json(200, MESSAGE);

        client.messages().create(hello("m")).await.unwrap();

        let path = mock.last_request().uri.path().to_owned();
        assert!(path.contains("/projects/quota-project/"), "{path}");
    });
}

#[test]
fn default_credentials_that_fail_leave_no_task_running() {
    with_credentials_file().run(async || {
        let (server, _) = serve(vec![json(400, INVALID_GRANT)]);
        write_user_credentials(&server, None);
        let vertex = vertex::ClientBuilder::from_env()
            .region("us-east5")
            .project("p");
        let (client, _) = build_waiting(vertex);
        let alive = || {
            tokio::runtime::Handle::current()
                .metrics()
                .num_alive_tasks()
        };
        let before = alive();

        client.authorization().await.unwrap_err();

        // The tasks of Google's library end on their own, soon after the error.
        let ended = async {
            while alive() != before {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        };
        let ended = tokio::time::timeout(Duration::from_secs(10), ended).await;
        ended.expect("the tasks end");
    });
}

#[test]
fn credentials_without_a_project_leave_it_missing() {
    with_credentials_file().run(async || {
        let (server, _) = serve(vec![token()]);
        write_user_credentials(&server, None);
        let (client, mock) = build_waiting(vertex::ClientBuilder::from_env().region("us-east5"));

        let result = client.messages().create(hello("m")).await;

        assert_says(&result.unwrap_err(), &["call `project` on the builder"]);
        assert!(mock.requests().is_empty());
    });
}

#[test]
fn the_error_for_a_rejected_login_says_how_to_log_in() {
    with_credentials_file().run(async || {
        let (server, _) = serve(vec![json(400, INVALID_GRANT)]);
        write_user_credentials(&server, None);
        let vertex = vertex::ClientBuilder::from_env()
            .region("us-east5")
            .project("p");
        let (client, _) = build_waiting(vertex);

        let result = client.authorization().await;

        let error = result.unwrap_err();
        let says = [
            "gcloud auth application-default login",
            "rejected with status 400",
        ];
        assert_says(&error, &says);
        assert_hides(&error, "invalid_grant");
    });
}

#[test]
fn a_project_in_the_credentials_file_stays_one_path_segment() {
    with_credentials_file().run(async || {
        write_credentials(&json!({ "type": "service_account", "project_id": "a/b" }));
        let request = sent(without_project(), hello("m")).await;
        assert!(request.uri.path().contains("/projects/a%2Fb/"));
        for project in ["..", ";x"] {
            write_credentials(&json!({ "type": "service_account", "project_id": project }));
            let (client, mock) = build(without_project());
            let result = client.messages().create(hello("m")).await;
            assert_says(&result.unwrap_err(), &["project"]);
            assert!(mock.requests().is_empty());
        }
    });
}

#[test]
fn an_external_account_exchanges_its_token_and_sends_its_quota_project() {
    with_credentials_file().run(async || {
        let (server, requests) = serve(vec![json(
            200,
            r#"{"access_token":"federated","issued_token_type":"urn:ietf:params:oauth:token-type:access_token","token_type":"Bearer","expires_in":3600}"#,
        )]);
        let subject = std::env::temp_dir().join("subject.jwt");
        std::fs::write(&subject, "subject-token").unwrap();
        let account = json!({
            "type": "external_account",
            "audience": "//iam.googleapis.com/projects/1/locations/global/workloadIdentityPools/p/providers/q",
            "subject_token_type": "urn:ietf:params:oauth:token-type:jwt",
            "token_url": format!("{server}/token"),
            "credential_source": { "file": subject },
            "quota_project_id": "quota-project",
        });
        write_credentials(&account);
        let vertex = vertex::ClientBuilder::from_env().region("us-east5").project("p");
        let (client, mock) = build_waiting(vertex);
        mock.push_json(200, MESSAGE);

        client.messages().create(hello("m")).await.unwrap();

        let request = mock.last_request();
        assert_eq!(request.header("authorization"), Some("Bearer federated"));
        assert_eq!(request.header("x-goog-user-project"), Some("quota-project"));
        let asked = finish(requests).await.remove(0).body;
        assert!(asked.contains("subject_token=subject-token"), "{asked}");
        assert!(asked.contains("cloud-platform"), "{asked}");
    });
}

#[test]
fn builder_looks_for_credentials_only_if_asked() {
    with_credentials_file().run(async || {
        let (server, _) = serve(vec![token()]);
        write_user_credentials(&server, Some("quota-project"));
        let vertex = || vertex::Client::builder().region("us-east5");
        let says = ["no credentials", "`auth`", "`from_env`"];
        assert_says(&build_error(vertex().project("p")), &says);

        let (client, mock) = build_waiting(vertex().project("p").auth(Auth::Default));
        mock.push_json(200, MESSAGE);
        client.messages().create(hello("m")).await.unwrap();
        let request = mock.last_request();
        assert_eq!(request.header("authorization"), Some("Bearer minted"));
    });
}
