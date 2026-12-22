// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The log lines of a call: their levels, and the secrets and content that they leave out.
#![cfg(feature = "test-util")]

mod support;

use std::{
    collections::BTreeSet,
    io,
    sync::{Arc, LazyLock, Mutex},
};

use anthropic::{
    Call, CallError, Client,
    middleware::from_fn,
    transport::{TransportError, http::HeaderValue, mock::MockHttpClient},
};
use serde_json::{Value, json};
use support::*;
use tracing::{Dispatch, Level, instrument::WithSubscriber, subscriber::NoSubscriber};

const MEBIBYTE: usize = 1024 * 1024;

#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);

impl io::Write for Lines {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Returns the output of `work`, and what the SDK logs meanwhile at `level` and above.
async fn logged<F: IntoFuture>(level: Level, work: F) -> (F::Output, String) {
    // With fewer than two subscribers, a thread that has none can disable a line for every thread.
    static SPARE_SUBSCRIBERS: LazyLock<[Dispatch; 2]> =
        LazyLock::new(|| [(); 2].map(|()| Dispatch::new(NoSubscriber::new())));
    LazyLock::force(&SPARE_SUBSCRIBERS);

    let lines = Lines::default();
    let writer = lines.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(format!("anthropic={level}"))
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    let output = work.into_future().with_subscriber(subscriber).await;
    let text = String::from_utf8(lines.0.lock().unwrap().clone()).unwrap();
    (output, text)
}

fn client() -> (Client, MockHttpClient) {
    let builder = builder_with_key("hunter2")
        .base_url("https://api.test")
        .default_header("x-gateway", "hunter2")
        .max_retries(0);
    let (client, mock, _) = mocked(builder);
    (client, mock)
}

/// Returns the log, with bodies, of a call that sends `sent` and receives `received`.
async fn log_of_bodies(sent: &str, received: &str) -> String {
    let (client, mock) = client();
    mock.push_json(200, received.to_owned());
    let call = client.post::<Value>("/widgets");
    let call = call.body("application/json", sent.to_owned());
    logged(Level::TRACE, call).await.1
}

/// Returns the log of a call whose first two attempts fail.
async fn log_of_retries(level: Level) -> String {
    let (client, mock) = client();
    mock.push_json(503, ERROR_BODY);
    mock.push_error(TransportError::connect("refused"));
    let headers = [(REQUEST_ID_HEADER, "req_1"), ("set-cookie", "hunter2")];
    mock.push_response(response(200, &headers, r#""my answer""#));
    let call: Call<Value> = client.post("/widgets").json_body(&"my question");
    let call = call
        .max_retries(2)
        .header("x-token", "hunter2")
        .query("key", "hunter2")
        .middleware(from_fn(|mut request, next| {
            let headers = request.headers_mut();
            headers.insert("x-added", HeaderValue::from_static("hunter2"));
            next.run(request)
        }));

    let (reply, log) = logged(level, call).await;

    reply.unwrap();
    log
}

#[track_caller]
fn assert_has(log: &str, parts: &[&str]) {
    for part in parts {
        assert!(log.contains(part), "{part} is not in {log}");
    }
}

#[track_caller]
fn assert_no_secret(log: &str) {
    assert!(!log.is_empty() && !log.contains("hunter2"), "{log}");
}

#[tokio::test]
async fn a_retried_call_logs_nothing_at_warn() {
    assert_eq!(log_of_retries(Level::WARN).await, "");
}

#[tokio::test]
async fn retries_are_logged_at_info() {
    let log = log_of_retries(Level::INFO).await;

    let lines: Vec<_> = log.lines().collect();
    assert_eq!(lines.len(), 2, "{log}");
    assert_has(lines[0], &["status=503", "attempt=1", "retries_left=2"]);
    assert_has(lines[1], &["refused", "attempt=2", "retries_left=1"]);
    for line in lines {
        assert_has(
            line,
            &["INFO anthropic::http: retrying request", "wait_ms="],
        );
    }
}

#[tokio::test]
async fn requests_and_responses_are_logged_at_debug_without_bodies() {
    let log = log_of_retries(Level::DEBUG).await;

    assert_eq!(log.matches("sending request").count(), 3, "{log}");
    assert_eq!(log.matches("received response").count(), 2, "{log}");
    assert_has(
        &log,
        &[
            r#"method=POST url="https://api.test/widgets""#,
            r#""content-type": "application/json""#,
            r#""x-token": "REDACTED""#,
            "status=200",
            "elapsed_ms=",
            r#"request_id="req_1""#,
        ],
    );
    assert!(!log.contains("my question") && !log.contains("my answer"));
}

#[tokio::test]
async fn bodies_are_logged_once_at_trace_and_credentials_never() {
    let log = log_of_retries(Level::TRACE).await;

    assert_eq!(log.matches("my question").count(), 1, "{log}");
    assert_eq!(log.matches("my answer").count(), 1, "{log}");
    assert_no_secret(&log);
}

#[tokio::test]
async fn the_lines_of_a_call_share_a_number() {
    let numbers = async || -> BTreeSet<String> {
        let log = log_of_retries(Level::DEBUG).await;
        let number = |line: &str| {
            let mut words = line.split_whitespace();
            words.find(|word| word.starts_with("call=")).unwrap().into()
        };
        let of_call = |line: &&str| line.contains("anthropic::http");
        log.lines().filter(of_call).map(number).collect()
    };

    let (first, second) = (numbers().await, numbers().await);

    assert_eq!((first.len(), second.len()), (1, 1));
    assert_ne!(first, second);
}

#[tokio::test]
async fn only_the_lines_of_a_method_have_an_operation() {
    let (client, mock) = client();
    mock.push_json(200, REPLY).push_json(200, "null");

    let (_, method) = logged(Level::DEBUG, call(&client)).await;
    let (_, custom) = logged(Level::DEBUG, client.get::<()>("/widgets")).await;

    assert_has(&method, &["operation=\""]);
    assert!(!custom.is_empty() && !custom.contains("operation="));
}

#[tokio::test]
async fn the_lines_of_a_call_have_its_conversation_id() {
    let (client, mock) = client();
    mock.push_json(200, "null");
    let call = client.get::<()>("/widgets").conversation_id("conv_1");

    let (_, log) = logged(Level::DEBUG, call).await;

    assert_eq!(
        log.matches(r#"conversation_id="conv_1""#).count(),
        2,
        "{log}"
    );
}

#[tokio::test]
async fn a_request_to_another_origin_is_logged_without_its_query() {
    let (client, mock) = client();
    mock.push_json(200, "null");
    let call = client.get::<()>("https://other.test/x?signature=hunter2");

    let (_, log) = logged(Level::DEBUG, call).await;

    assert_eq!(log.matches("credentials are omitted").count(), 1, "{log}");
    assert_no_secret(&log);
}

#[tokio::test]
async fn urls_in_response_headers_are_logged_without_their_secrets() {
    let (client, mock) = client();
    let target = "https://user:hunter2@files.test/x?signature=hunter2";
    let (link, refresh) = (format!("<{target}>; rel=next"), format!("0; url={target}"));
    let headers = [
        ("location", target),
        ("content-location", target),
        ("link", &link),
        ("refresh", &refresh),
    ];
    mock.push_response(response(307, &headers, ""));
    let relative = [("location", "/y?email=a@b.test&signature=hunter2")];
    mock.push_response(response(307, &relative, ""));
    mock.push_json(200, "null");

    let (reply, log) = logged(Level::DEBUG, client.get::<()>("/widgets")).await;

    reply.unwrap();
    assert_has(&log, &[r#""location": "#, r#"url="https://files.test/y""#]);
    assert_no_secret(&log);
}

#[tokio::test]
async fn a_failed_call_says_whether_it_is_retryable() {
    for (status, expected) in [(400, "retryable=false"), (500, "retryable=true")] {
        let (client, mock) = client();
        mock.push_json(status, ERROR_BODY);

        let (_, log) = logged(Level::DEBUG, client.get::<()>("/widgets")).await;

        assert_has(&log, &["request failed", expected]);
    }
}

#[tokio::test]
async fn an_error_of_the_api_is_logged_by_its_kind_without_its_body() {
    let (client, mock) = client();
    mock.push_json(403, r#"{"error":{"message":"hunter2"}}"#);

    let (_, log) = logged(Level::DEBUG, client.get::<()>("/widgets")).await;

    assert_has(&log, &["the API returned an error: PermissionDenied"]);
    assert_no_secret(&log);
}

#[tokio::test]
async fn an_error_of_middleware_is_logged_without_its_message() {
    let (client, _) = client();
    let failing = from_fn(|_, _| async { Err(CallError::retryable("hunter2")) });
    let call = client.get::<()>("/widgets").middleware(failing);

    let (_, log) = logged(Level::DEBUG, call.max_retries(1)).await;

    let reason = "a middleware or the HTTP client failed";
    assert_eq!(log.matches(reason).count(), 2, "{log}");
    assert_no_secret(&log);
}

#[tokio::test]
async fn fields_with_secret_names_are_redacted_in_bodies() {
    let sent = json!({
        "api_key": "hunter2",
        "auth": [{ "password": "hunter2", "secret_value": "hunter2" }],
        "token": null,
        "secret": false,
        "tokens": "sent",
    });
    let received = json!({
        "credential": { "private_key": "hunter2" },
        "link": { "url": "hunter2", "expires_at": "2030-01-01T00:00:00Z" },
        "reserved": { "$serde_json::private::RawValue": 1 },
        "tokens": "received",
    });

    let log = log_of_bodies(&sent.to_string(), &format!("\u{feff}{received}")).await;

    let kept = [r#""token":null"#, r#""secret":false"#];
    assert_has(&log, &kept);
    assert_has(&log, &[r#""tokens":"sent""#, r#""tokens":"received""#]);
    assert_no_secret(&log);
}

#[tokio::test]
async fn fields_that_the_spec_marks_as_secret_are_redacted_in_bodies() {
    let marked: &[(&str, &[&str])] = &[
        ("key", &["scope", "type"]),
        ("key", &["type"]),
        ("mcp_server_url", &[]),
        (
            "resource",
            &[
                "client_id",
                "refresh_token",
                "token_endpoint",
                "token_endpoint_auth",
            ],
        ),
        (
            "resource",
            &["client_id", "token_endpoint", "token_endpoint_auth"],
        ),
        ("token_endpoint", &[]),
        (
            "url",
            &[
                "created_at",
                "description",
                "disabled_reason",
                "enabled_events",
                "id",
                "name",
                "signing_secret",
                "state",
                "updated_at",
            ],
        ),
        (
            "url",
            &[
                "created_at",
                "description",
                "disabled_reason",
                "enabled_events",
                "id",
                "name",
                "state",
                "updated_at",
            ],
        ),
        ("url", &["enabled_events"]),
        ("url", &["expires_at", "type"]),
        ("url", &["name", "type"]),
        ("url", &[]),
        ("username", &[]),
        ("value", &["name"]),
    ];
    for (name, beside) in marked {
        let mut body = json!({ *name: "hunter2" });
        for key in *beside {
            body[key] = Value::Null;
        }

        let log = log_of_bodies(&body.to_string(), &body.to_string()).await;

        assert_eq!(log.matches(r#"":"REDACTED""#).count(), 2, "{log}");
        assert_no_secret(&log);
    }
}

#[tokio::test]
async fn json_that_cannot_be_redacted_is_logged_by_its_size() {
    let too_deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for body in [
        r#" {"token":"hunter2","#.to_owned(),
        format!(r#"[{{"token":"hunter2"}},{too_deep}]"#),
    ] {
        let log = log_of_bodies(&body, &body).await;

        let size = format!("bytes={} body=<not JSON>", body.len());
        assert_eq!(log.matches(&size).count(), 2, "{log}");
        assert_no_secret(&log);
    }
}

#[tokio::test]
async fn plain_text_is_logged_of_a_response_but_not_of_a_request() {
    let log = log_of_bodies("grant=hunter2", "upstream went away").await;

    assert_has(&log, &["bytes=13 body=<not JSON>", "upstream went away"]);
    assert_no_secret(&log);
}

#[tokio::test]
async fn an_empty_body_is_not_logged() {
    let log = log_of_bodies("", "").await;

    assert_has(&log, &["received response"]);
    assert!(!log.contains("bytes="), "{log}");
}

#[tokio::test]
async fn a_body_of_one_mebibyte_is_logged_by_its_size() {
    for (size, is_shown) in [(MEBIBYTE - 1, true), (MEBIBYTE, false)] {
        let body = format!("\"{}\"", "a".repeat(size - 2));

        let log = log_of_bodies(&body, "null").await;

        assert!(log.contains(&format!("bytes={size} ")), "{size}");
        assert_eq!(log.contains("aaaa"), is_shown, "{size}");
        assert_eq!(log.contains("<too long>"), !is_shown, "{size}");
    }
}

#[tokio::test]
async fn an_error_body_that_was_cut_is_not_logged() {
    let (client, mock) = client();
    mock.push_json(400, "a".repeat(MEBIBYTE + 1));

    let (_, log) = logged(Level::TRACE, client.get::<()>("/widgets")).await;

    assert!(log.contains("<too long>") && !log.contains("aaaa"));
}

#[tokio::test]
async fn events_are_not_logged() {
    let (client, mock) = client();
    let events = event("a", r#"{"type":"hunter2"}"#) + &event("a", r#"{"type":"hunter2"#);
    mock.push_response(response(200, &[], events));

    let (_, log) = logged(Level::TRACE, async {
        let events = open_stream(&client).await.unwrap();
        assert_eq!(futures_util::StreamExt::count(events).await, 2);
    })
    .await;

    assert_no_secret(&log);
}

#[tokio::test]
async fn a_list_that_ends_early_is_logged_at_warn() {
    for (has_more, cursor, warns) in [
        (true, None, true),
        (true, Some("next"), false),
        (false, None, false),
    ] {
        let (client, mock) = client();
        let page = json!({
            LIST.items_field: [serde_json::from_str::<Value>(LIST.item).unwrap()],
            LIST.has_more_field.unwrap(): has_more,
            LIST.next_field: cursor,
        });
        mock.push_json(200, page.to_string());

        let (page, log) = logged(Level::WARN, list(&client)).await;

        page.unwrap();
        assert_eq!(log.contains("the list ends early"), warns, "{log}");
    }
}

mod tokens {
    use std::time::Duration;

    use anthropic::{
        credentials::{AccessToken, Credentials, TokenRequest},
        transport::BoxError,
    };

    use super::*;

    fn client(credentials: impl Credentials) -> (Client, MockHttpClient) {
        let builder = Client::builder().base_url("https://api.test");
        let (client, mock, _) = mocked(builder.max_retries(0).credentials(credentials));
        (client, mock)
    }

    async fn fixed() -> io::Result<&'static str> {
        Ok("hunter2")
    }

    /// Asks the API for a token that is due for a refresh at once.
    struct TokenExchange;

    impl Credentials for TokenExchange {
        async fn token(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
            let copy = request.client().to_builder().build()?;
            let token: String = copy.post("/token").json_body(&"hunter2").await?;
            Ok(AccessToken::new(token).expires_in(Duration::from_secs(60)))
        }
    }

    #[tokio::test]
    async fn a_resend_with_a_new_token_is_logged_at_info() {
        let (client, mock) = client(fixed);
        mock.push_json(401, ERROR_BODY).push_json(200, "null");

        let (reply, log) = logged(Level::INFO, client.get::<()>("/widgets")).await;

        reply.unwrap();
        assert_has(&log, &["retrying request", "status=401"]);
    }

    #[tokio::test]
    async fn an_error_of_credentials_is_logged_without_its_message() {
        let (client, _) = client(|| async { Err::<&str, _>(io::Error::other("hunter2")) });

        let (_, log) = logged(Level::DEBUG, client.get::<()>("/widgets")).await;

        assert_has(&log, &["request failed", "request not sent: Credentials"]);
        assert_no_secret(&log);
    }

    #[tokio::test]
    async fn the_bodies_of_token_requests_are_not_logged() {
        let (client, mock) = client(TokenExchange);
        mock.push_json(200, r#""hunter2""#);
        mock.push_json(200, "null");
        let copy = client.to_builder().build().unwrap();
        let call = copy.post::<()>("/widgets").json_body(&"shown");

        let (reply, log) = logged(Level::TRACE, call).await;

        reply.unwrap();
        assert_has(&log, &["https://api.test/token", "shown"]);
        assert_no_secret(&log);
    }

    #[cfg(feature = "rt-tokio")]
    #[tokio::test]
    async fn a_failed_refresh_is_logged_at_warn_without_the_error_body() {
        let (client, mock) = client(TokenExchange);
        mock.push_json(200, r#""hunter2""#);
        mock.push_json(200, "null");
        client.get::<()>("/widgets").await.unwrap();
        mock.push_json(400, r#"{"error":{"message":"hunter2"}}"#);
        mock.push_json(200, "null");

        let (reply, log) = logged(Level::WARN, client.get::<()>("/widgets")).await;

        reply.unwrap();
        assert_has(&log, &["could not refresh the access token"]);
        assert_no_secret(&log);
    }

    #[tokio::test]
    async fn a_refused_upload_that_cannot_be_resent_is_warned_of_once() {
        let (client, mock) = client(fixed);
        let refused = async || {
            mock.push_json(401, ERROR_BODY);
            let chunks = futures_util::stream::iter([io::Result::Ok("once")]);
            let upload = anthropic::Upload::from_stream(chunks, "a.txt");
            logged(Level::WARN, send_upload(&client, upload)).await.1
        };

        let (first, second) = (refused().await, refused().await);

        assert_eq!(first.matches("cannot be sent again").count(), 1, "{first}");
        assert_eq!((second.as_str(), mock.requests().len()), ("", 2));
    }
}
