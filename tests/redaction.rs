// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Values that hold a secret do not print it in `Debug`, `Display` or the sources of an error.
#![cfg(feature = "test-util")]

mod support;

use anthropic::{
    CallError, Client, ClientBuilder, RequestOptions,
    credentials::{AccessToken, SharedCredentials, TokenRequest},
    streaming::{ByteStream, EventStream, JsonlStream},
    transport::{
        Body, TransportError,
        mock::{InstantSleep, MockHttpClient},
    },
};
use serde_json::Value;
use support::*;

const SECRET_JSON: &str = r#"{"note":"hunter2"}"#;

fn with_secrets(builder: ClientBuilder) -> ClientBuilder {
    builder
        .base_url("https://api.test")
        .default_header("x-gateway-token", SECRET)
        .default_query("key", SECRET)
        .max_retries(0)
}

fn client() -> (Client, MockHttpClient) {
    let (client, mock, _) = mocked(with_secrets(builder_with_key(SECRET)));
    (client, mock)
}

fn options() -> RequestOptions {
    RequestOptions::new()
        .header("x-call-token", SECRET)
        .append_header("x-listed-token", SECRET)
        .query("signature", SECRET)
        .extension(SECRET)
}

fn token() -> AccessToken {
    AccessToken::new(SECRET).header("x-token-companion", SECRET)
}

#[tokio::test]
async fn keys_and_tokens_are_not_printed() {
    let mut leaks = Leaks::default();
    leaks.credential("key", builder_with_key(SECRET)).await;
    let rival = Client::builder().api_key(SECRET);
    leaks.credential("api_key", rival).await;
    let rival = Client::builder().auth_token(SECRET);
    leaks.credential("auth_token", rival).await;
    let tokens = Client::builder().credentials(token());
    leaks.credential("credentials", tokens).await;
    let provider = Client::builder().api_key_provider(token());
    leaks.credential("api_key_provider", provider).await;
    for &name in CREDENTIAL_CARRIERS {
        let in_header = Client::builder().default_header(name, SECRET);
        leaks.credential(name, in_header).await;
    }
    leaks.assert_none();
}

#[tokio::test]
async fn values_that_hold_a_token_do_not_print_it() {
    let (client, ..) = mocked(Client::builder().credentials(token()));
    let mut leaks = Leaks::default();
    leaks.debug("token", &token());
    leaks.debug("shared", &SharedCredentials::new(token()));
    let request = TokenRequest::new(&client).after_refusal(token());
    leaks.debug("request", &request);
    leaks.debug("authorization", &client.authorization().await.unwrap());
    leaks.assert_none();
}

#[test]
fn calls_do_not_print_secrets() {
    let (client, mock) = client();
    let mut leaks = Leaks::default();
    leaks.debug("options", &options());
    leaks.debug("method", &call(&client).options(options()));
    for path in [
        "https://user:hunter2@api.test/v1?key=hunter2#hunter2",
        "/v1/files?signature=hunter2",
        "/v1/files#hunter2",
    ] {
        let call = || client.post::<Value>(path).options(options());
        leaks.debug("json", &call().json_body(SECRET));
        leaks.debug("future", &call().into_future());
    }
    leaks.debug("items", &list(&client).options(options()).auto_pager());
    leaks.debug("pages", &list(&client).options(options()).pages());
    leaks.debug("body", &Body::from(SECRET));
    leaks.debug("mock", mock.push_json(200, SECRET_JSON));
    leaks.assert_none();
}

#[tokio::test]
async fn responses_do_not_print_secrets() {
    let (client, mock) = client();
    let answer = |body| mock.push_response(response(200, &[("set-cookie", SECRET)], body));
    let mut leaks = Leaks::default();

    answer(SECRET_JSON);
    let raw = client.get::<Value>("/").raw().await.unwrap();
    leaks.debug("raw", &raw);
    leaks.debug("headers", raw.headers());
    answer("null");
    let with_response = client.get::<()>("/").with_response().await;
    leaks.debug("with_response", &with_response.unwrap());
    answer(SECRET_JSON);
    leaks.debug("bytes", &client.get::<ByteStream>("/").await.unwrap());
    answer(SECRET_JSON);
    let events = client.get::<EventStream<Value>>("/").await;
    leaks.debug("events", &events.unwrap());
    answer(SECRET_JSON);
    let lines = client.get::<JsonlStream<Value>>("/").await;
    leaks.debug("lines", &lines.unwrap());

    leaks.assert_none();
}

#[tokio::test]
async fn pages_do_not_print_secrets() {
    let (client, mock) = client();
    let item: Value = serde_json::from_str(LIST.item).unwrap();
    let mut page = serde_json::json!({ LIST.items_field: [item], LIST.next_field: "p" });
    if let Some(has_more) = LIST.has_more_field {
        page[has_more] = true.into();
    }
    mock.push_response(response(200, &[("set-cookie", SECRET)], page.to_string()));

    let page = list(&client).options(options()).await.unwrap();

    let mut leaks = Leaks::default();
    leaks.debug("page", &page);
    leaks.debug("next page", &page.next_page().unwrap());
    leaks.debug("items", &page.into_auto_pager());
    leaks.assert_none();
}

#[test]
fn a_refused_setting_is_not_printed() {
    let mut leaks = Leaks::default();
    let base_urls = [
        "ftp://api.test?key=hunter2",
        "ftp://api.test#hunter2",
        "ftp://user:hunter2@api.test",
        "user:hunter2@api.test",
        "https://user:hunter2",
        "https://gateway.test:hunter2/v1",
        "http://user:99999hunter2/v1",
    ];
    let builders = base_urls.map(|url| (url, builder_with_key("key").base_url(url)));
    for (case, builder) in builders.into_iter().chain([
        ("key", builder_with_key("hunter2\nhunter2")),
        (
            "header",
            builder_with_key("key").default_header("x-gateway-token", "hunter2\n"),
        ),
        (
            "two keys",
            Client::builder().api_key(SECRET).auth_token(SECRET),
        ),
    ]) {
        let built = builder
            .http_client(MockHttpClient::new())
            .async_sleep(InstantSleep::new())
            .build();
        leaks.error(case, &built.expect_err(case));
    }
    leaks.assert_none();
}

#[tokio::test]
async fn failed_calls_do_not_print_secrets() {
    let (client, mock) = client();
    let get = |path: &str| client.get::<Value>(path).options(options());
    let mut leaks = Leaks::default();

    for path in [
        "ftp://user:hunter2@elsewhere.test/?hunter2",
        "https://user:hunter2@[/?hunter2",
    ] {
        let error = get(path).await.unwrap_err();
        assert!(is_refused(&error, "InvalidUrl"), "{error:?}");
        leaks.error(path, &error);
    }
    let header = get("/").header("x-call-token", "hunter2\n").await;
    leaks.error("header", &header.unwrap_err());
    assert!(mock.requests().is_empty());
    mock.push_json(400, ERROR_BODY);
    let elsewhere = get("https://elsewhere.test/v1?signature=hunter2").await;
    leaks.error("elsewhere", api_error(&elsewhere.unwrap_err()));
    mock.push_error(TransportError::connect("refused"));
    let error = get("/").await.unwrap_err();
    assert!(error.is_connect(), "{error:?}");
    leaks.error("connect", &error);
    mock.push_stall();
    let error = get("/").await.unwrap_err();
    assert!(error.is_timeout(), "{error:?}");
    leaks.error("timeout", &error);

    leaks.assert_none();
}

#[tokio::test]
async fn failed_redirects_do_not_print_the_secrets_of_their_target() {
    let (client, mock) = client();
    let signed = "https://user:hunter2@files.test/a?signature=hunter2#hunter2";
    let redirect = |status, location| {
        mock.push_response(response(status, &[("location", location)], ""));
    };
    let mut leaks = Leaks::default();

    redirect(302, signed);
    let not_followed = client.get::<Value>("/").max_redirects(0).await;
    leaks.error("not followed", api_error(&not_followed.unwrap_err()));
    redirect(302, leak(signed.replace("https", "http")));
    let insecure = client.get::<Value>("/").await.unwrap_err();
    assert!(is_refused(&insecure, "InsecureRedirect"), "{insecure:?}");
    leaks.error("insecure", &insecure);
    redirect(302, signed);
    mock.push_json(403, ERROR_BODY);
    let refused = client.get::<Value>("/").await;
    leaks.error("refused", api_error(&refused.unwrap_err()));
    redirect(307, signed);
    let spent = client.post::<Value>("/").body("text/plain", chunks(&["a"]));
    leaks.error("a spent body", api_error(&spent.await.unwrap_err()));

    leaks.assert_none();
}

#[tokio::test]
async fn a_parse_error_keeps_the_body_and_does_not_print_it_whole() {
    let (client, mock) = client();
    let cut_short = SECRET_JSON.trim_end_matches('}');
    let mut leaks = Leaks::default();

    mock.push_json(200, cut_short);
    let error = client.get::<Value>("/").await.unwrap_err();
    leaks.error("response", &error);
    assert!(matches!(error, CallError::Decode(error) if error.raw_body() == cut_short));
    let read = Body::from(cut_short).json::<Value>().await;
    leaks.error("body", &read.unwrap_err());
    mock.push_json(200, r#""hunter2""#);
    leaks.error("text for a struct", &call(&client).await.unwrap_err());

    leaks.assert_none();
}

#[cfg(feature = "reqwest")]
#[tokio::test]
async fn a_failed_connection_does_not_print_its_query() {
    let nothing_listens = "http://127.0.0.1:1";
    let builder = with_secrets(builder_with_key(SECRET)).base_url(nothing_listens);

    let refused = builder.no_proxy().build().unwrap().get::<Value>("/").await;

    let refused = refused.unwrap_err();
    assert!(refused.is_connect(), "{refused:?}");
    let mut leaks = Leaks::default();
    leaks.error("connect", &refused);
    leaks.assert_none();
}

#[cfg(all(
    feature = "reqwest-0_13",
    any(feature = "rustls", feature = "native-tls")
))]
#[test]
fn a_proxy_password_is_not_printed() {
    use anthropic::transport::{ReqwestClient, reqwest};

    let mut leaks = Leaks::default();
    for scheme in ["http", "https", "socks5"] {
        let proxy = format!("{scheme}://user:{SECRET}@proxy.test:1080");
        let client = builder_with_key("key").proxy(&proxy).build().unwrap();
        leaks.debug(scheme, &client);
        leaks.debug(scheme, &client.http_client());
        let configured =
            ReqwestClient::configure(|builder| builder.proxy(reqwest::Proxy::all(proxy).unwrap()));
        leaks.debug(scheme, &configured.unwrap());
    }
    leaks.assert_none();
}
