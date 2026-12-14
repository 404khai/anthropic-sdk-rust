// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Settings of a call, its options and its client.

use super::*;

#[tokio::test]
async fn the_later_setting_wins_and_options_can_be_used_again() {
    let (client, mock, _) = mocked(
        builder()
            .default_header("x-a", "client")
            .default_query("q", "client"),
    );
    mock.push_json(200, "1").push_json(200, "1");
    let second = Duration::from_secs(1);
    let options = RequestOptions::new()
        .header("x-a", "options")
        .query("q", "options")
        .timeout(second);
    client
        .get::<u32>("/x")
        .header("X-A", "call")
        .query("q", "call")
        .timeout(second * 2)
        .options(&options)
        .await
        .expect("sent");
    client
        .get::<u32>("/x")
        .options(options)
        .header("x-a", "call")
        .remove_query("q")
        .timeout(second * 3)
        .await
        .expect("sent");
    let seen: Vec<_> = mock
        .requests()
        .iter()
        .map(|request| {
            (
                request.header("x-a").map(str::to_owned),
                request.uri.query().map(str::to_owned),
                request.options.timeout,
            )
        })
        .collect();
    assert_eq!(
        seen,
        [
            (
                Some("options".to_owned()),
                Some("q=options".to_owned()),
                Some(second)
            ),
            (Some("call".to_owned()), None, Some(second * 3)),
        ]
    );
}

#[tokio::test]
async fn the_limits_of_options_replace_those_of_the_call_and_of_the_client() {
    let secs = Duration::from_secs;
    let options = RequestOptions::new()
        .total_timeout(secs(30))
        .read_timeout(secs(2))
        .max_redirects(0);
    for on_client in [false, true] {
        let (client, mock, _) = mocked(if on_client {
            builder()
                .total_timeout(secs(90))
                .read_timeout(secs(9))
                .max_redirects(1)
        } else {
            builder()
        });
        let get = || {
            let call = client.get::<ByteStream>("/x");
            let call = if on_client {
                call
            } else {
                call.total_timeout(secs(90))
                    .read_timeout(secs(9))
                    .max_redirects(1)
            };
            call.options(&options)
        };
        mock.push_response(response(429, &[("retry-after", "60")], "{}"))
            .push_response(response(302, &[("location", "/y")], ""));
        assert!(
            matches!(get().await, Err(CallError::Api(_))),
            "no time to wait"
        );
        let surfaced = get().await.expect_err("the 302");
        assert_eq!(surfaced.status(), Some(http::StatusCode::FOUND));
        let request = mock.last_request();
        assert_eq!(request.options.read_timeout, Some(secs(2)));
        assert_eq!(request.header("x-stainless-read-timeout"), Some("2"));
    }
}

#[tokio::test]
async fn a_copy_of_a_client_can_drop_a_default_query_parameter() {
    let (client, ..) = mocked(
        builder()
            .default_query("a", "1")
            .default_query("b", "2")
            .default_query("a", "3"),
    );
    let (copy, mock, _) = mocked(client.to_builder().remove_default_query("a"));
    mock.push_json(200, "1");
    copy.get::<u32>("/x").await.expect("sent");
    assert_eq!(mock.last_request().uri.query(), Some("b=2"));
}

#[tokio::test]
async fn a_builder_takes_back_the_default_query_parameters_it_was_given() {
    let given = || builder().default_query("a", "1").default_query("b", "2");
    for (builder, sent) in [
        (given().remove_default_query("a"), Some("b=2")),
        (given().clear_default_query(), None),
    ] {
        let (client, mock, _) = mocked(builder);
        mock.push_json(200, "1");
        client.get::<u32>("/x").await.expect("sent");
        assert_eq!(mock.last_request().uri.query(), sent);
    }
}

#[tokio::test]
async fn the_fragment_of_a_base_url_is_not_part_of_its_query() {
    let (client, mock, _) = mocked(builder().base_url("https://api.test/v?sig=1#part"));
    mock.push_json(200, "1");
    client.get::<u32>("/x").await.expect("sent");
    assert_eq!(mock.last_request().uri, "https://api.test/v/x?sig=1");
}

#[tokio::test]
async fn the_query_of_a_base_url_is_sent_as_written() {
    let base_url = "https://api.test/v?sig=a+b%20c/~=&flag&a%20\tb=1";
    let query = "sig=a+b%20c/~=&flag&a%20b=1";
    let (client, mock, _) = mocked(builder().base_url(base_url));
    let copy = client.to_builder().build().expect("valid");
    let without = client.with_options(RequestOptions::new().remove_query("a b"));
    for (call, sent) in [
        (client.get::<u32>("/x"), query),
        (copy.get("/x"), query),
        (without.get("/x"), "sig=a+b%20c/~=&flag"),
        (client.get("/x?flag=1"), "flag=1&sig=a+b%20c/~=&a%20b=1"),
        (
            client.get("/x").query("a b", "c d"),
            "sig=a+b%20c/~=&flag&a%20b=c%20d",
        ),
    ] {
        mock.push_json(200, "1");
        call.await.expect("sent");
        assert_eq!(mock.last_request().uri.query(), Some(sent));
    }
}

#[tokio::test]
async fn an_api_error_shows_the_path_that_answered_without_host_or_query() {
    let (client, mock, _) = mocked(builder().base_url("https://api.test/v?sig=1"));
    let response = |status: u16| http::Response::builder().status(status);
    mock.push_response(response(404).body("").expect("a response"));
    let error = client.get::<u32>("/x/a%20b?c=d").await.expect_err("404");
    let text = "404 status code (no body) (path: /v/x/a%20b)";
    assert_eq!(error.to_string(), text);

    let redirect = response(307).header("location", "https://other.test/y?token=1");
    mock.push_response(redirect.body("").expect("a response"));
    mock.push_response(response(404).body("").expect("a response"));
    let error = client.get::<u32>("/x").await.expect_err("404");
    assert_eq!(error.to_string(), "404 status code (no body) (path: /y)");
}

#[tokio::test]
async fn the_query_of_a_base_url_stays_off_other_hosts() {
    let (client, mock, _) = mocked(builder().base_url("https://api.test/v?sig=1"));
    for (path, sent) in [
        ("https://api.test/x", Some("sig=1")),
        ("https://elsewhere.test/x", None),
    ] {
        mock.push_json(200, "1");
        client.get::<u32>(path).await.expect("sent");
        assert_eq!(mock.last_request().uri.query(), sent, "{path}");
    }
}

#[test]
fn a_default_header_that_http_does_not_allow_fails_the_build_unless_it_is_cleared() {
    for builder in [
        builder().default_header("x a", "1"),
        builder().remove_default_header("x a"),
    ] {
        let build = |builder: ClientBuilder| {
            let built = builder
                .http_client(MockHttpClient::new())
                .async_sleep(InstantSleep::new())
                .build();
            built.err()
        };
        assert!(matches!(
            build(builder.clone()),
            Some(ConfigError::InvalidHeaderName { .. })
        ));
        assert!(build(builder.clear_default_headers()).is_none());
    }
}

#[test]
fn an_invalid_header_error_names_the_part_and_keeps_the_cause() {
    for (builder, message) in [
        (builder().default_header("x a", "1"), "a header name has"),
        (
            builder().default_header("x-a", "1\n2"),
            "the value of the header `x-a` has",
        ),
    ] {
        let error = builder
            .http_client(MockHttpClient::new())
            .async_sleep(InstantSleep::new())
            .build()
            .expect_err("invalid");
        assert!(error.to_string().starts_with(message), "{error}");
        assert!(std::error::Error::source(&error).is_some(), "{error:?}");
    }
}

#[tokio::test]
async fn default_headers_sets_every_value() {
    let mut headers = http::HeaderMap::new();
    headers.append("x-a", http::HeaderValue::from_static("1"));
    headers.append("x-a", http::HeaderValue::from_static("2"));
    let builder = builder()
        .default_header("x-a", "0")
        .default_headers(headers);
    let (client, mock, _) = mocked(builder);
    mock.push_json(200, "null");
    client.get::<()>("/x").await.expect("sent");
    let request = mock.last_request();
    let sent: Vec<_> = request.headers.get_all("x-a").iter().collect();
    assert_eq!(sent, ["1", "2"]);
}

#[tokio::test]
async fn a_default_header_replaces_every_value_of_its_name_and_none_of_another() {
    let mut headers = http::HeaderMap::new();
    headers.append("x-a", http::HeaderValue::from_static("1"));
    headers.append("x-a", http::HeaderValue::from_static("2"));
    for (name, expected) in [("X-A", &["3"] as &[&str]), ("x-b", &["1", "2"])] {
        let builder = builder().default_headers(headers.clone());
        let (client, mock, _) = mocked(builder.default_header(name, "3"));
        mock.push_json(200, "null");
        client.get::<()>("/x").await.expect("sent");
        let request = mock.last_request();
        let sent: Vec<_> = request.headers.get_all("x-a").iter().collect();
        assert_eq!(sent, expected);
    }
}

#[test]
fn default_headers_with_a_value_that_is_not_utf8_fail_the_build() {
    let value = http::HeaderValue::from_bytes(b"\xff").expect("opaque bytes");
    let headers = http::HeaderMap::from_iter([(http::HeaderName::from_static("x-b"), value)]);
    for builder in [builder(), builder().default_header("x-a", "1\n2")] {
        let error = builder
            .default_headers(headers.clone())
            .http_client(MockHttpClient::new())
            .async_sleep(InstantSleep::new())
            .build()
            .expect_err("invalid");
        assert!(
            matches!(&error, ConfigError::InvalidHeaderValue { name, .. } if name == "x-b"),
            "{error:?}"
        );
    }
}

#[tokio::test]
async fn append_header_adds_a_line() {
    type Case = (fn(Call<u32>) -> Call<u32>, &'static [&'static str]);
    let cases: [Case; 4] = [
        (
            |call| call.append_header("X-A", "a").append_header("x-a", "b, c"),
            &["a", "a", "b, c"],
        ),
        (
            |call| call.remove_header("x-a").append_header("x-a", "b"),
            &["b"],
        ),
        (
            |call| call.append_header("x-a", "b").remove_header("x-a"),
            &[],
        ),
        (
            |call| {
                call.append_header("x-a", "b")
                    .options(RequestOptions::new().header("x-a", "c"))
            },
            &["c"],
        ),
    ];
    for (adjust, expected) in cases {
        let (client, mock, _) = mocked(builder().default_header("x-a", "a"));
        mock.push_json(200, "1");
        adjust(client.get("/x")).await.expect("sent");
        let request = mock.last_request();
        let sent: Vec<_> = request.headers.get_all("x-a").iter().collect();
        assert_eq!(sent, expected);
        assert!(sent.iter().all(|value| value.is_sensitive()));
    }
}

#[tokio::test]
async fn headers_take_text_and_the_types_of_http() {
    let (client, mock, _) = mocked(builder().default_header(http::header::FROM, 1_u16));
    mock.push_json(200, "null");
    let options = RequestOptions::new().append_header(String::from("x-list"), &String::from("é"));
    client
        .get::<()>("/x")
        .header(http::header::ETAG, http::HeaderValue::from_static("a"))
        .remove_header(http::header::USER_AGENT)
        .options(options)
        .await
        .expect("sent");
    let request = mock.last_request();
    let sent = ["from", "etag", "user-agent"].map(|name| request.header(name));
    assert_eq!(sent, [Some("1"), Some("a"), None]);
    assert_eq!(request.headers["x-list"].as_bytes(), "é".as_bytes());
    assert!(request.headers["etag"].is_sensitive());

    let mut map = http::HeaderMap::new();
    map.append("x-a", http::HeaderValue::from_static("1"));
    map.append("x-a", http::HeaderValue::from_static("2"));
    mock.push_json(200, "null");
    let call = client.get::<()>("/x").header("x-a", "0").headers(map);
    call.await.expect("sent");
    let request = mock.last_request();
    let sent: Vec<_> = request.headers.get_all("x-a").iter().collect();
    assert_eq!(sent, ["1", "2"]);

    let not_text = http::HeaderValue::from_bytes(b"\xff").expect("a value");
    let options = RequestOptions::new().header("x-a", not_text);
    assert!(is_refused(
        client.get::<()>("/x").options(options).await,
        "InvalidHeaderValue"
    ));
}

#[tokio::test]
async fn call_options_override_client_options() {
    let (client, mock, _) = mocked(builder().default_header("x-a", "client"));
    let tagged = client.with_options(RequestOptions::new().header("x-a", "1").query("q", 1));
    let tagged = tagged.with_options(RequestOptions::new().append_header("x-b", "1"));
    let quick = tagged.with_options(RequestOptions::new().max_retries(0));
    mock.push_json(500, "{}")
        .push_json(500, "{}")
        .push_json(200, "1");
    assert!(quick.get::<u32>("/x").await.is_err());
    let patient = quick.to_builder().max_retries(1);
    let patient = patient
        .http_client(mock.clone())
        .async_sleep(InstantSleep::new())
        .build();
    let retried = patient.expect("a client").get::<u32>("/x").await;
    assert_eq!(retried.expect("tried again"), 1);

    let rebuilt = tagged.to_builder();
    let rebuilt = rebuilt
        .http_client(mock.clone())
        .async_sleep(InstantSleep::new())
        .build();
    let sent = |own: Option<&'static str>| {
        let request = mock.last_request();
        assert_eq!(request.header("x-a"), own.or(Some("1")));
        assert_eq!(request.headers.get_all("x-b").iter().count(), 1);
        assert_eq!(request.uri.query(), Some("q=1"));
    };
    mock.push_json(200, "1")
        .push_json(200, "1")
        .push_json(200, "1");
    tagged.get::<u32>("/x").await.expect("sent");
    sent(None);
    tagged
        .get::<u32>("/x")
        .header("x-a", "2")
        .await
        .expect("sent");
    sent(Some("2"));
    rebuilt
        .expect("a client")
        .get::<u32>("/x")
        .await
        .expect("sent");
    sent(None);
    mock.push_json(200, "1");
    client.get::<u32>("/x").await.expect("sent");
    assert_eq!(mock.last_request().header("x-a"), Some("client"));
}

#[tokio::test]
async fn cookies_are_joined_with_a_semicolon() {
    let (client, mock, _) = mocked(builder().default_header("cookie", "a=1"));
    mock.push_json(200, "null");
    let call = client.get::<()>("/x").append_header("Cookie", "b=2,3");
    call.await.expect("sent");
    assert_eq!(mock.last_request().header("cookie"), Some("a=1; b=2,3"));
}

#[tokio::test]
async fn a_user_agent_and_the_names_of_helpers_are_appended_on_one_line() {
    for (name, joined) in [("user-agent", "a b"), ("x-stainless-helper", "a, b")] {
        let (client, mock, _) = mocked(builder());
        mock.push_json(200, "null");
        let call = client.get::<()>("/x").remove_header(name);
        let call = call.append_header(name, "a").append_header(name, "b");
        call.await.expect("sent");
        let request = mock.last_request();
        let sent: Vec<_> = request.headers.get_all(name).iter().collect();
        assert_eq!(sent, [joined]);
        assert!(sent[0].is_sensitive(), "{name}");
    }
}

#[tokio::test]
async fn a_removed_header_stays_off_when_another_is_appended() {
    let (client, mock, _) = mocked(builder());
    mock.push_json(200, "null");
    let call = client.post::<()>("/x").json_body(&1);
    let call = call.remove_header("content-type").append_header("x-a", "1");
    call.await.expect("sent");
    assert_eq!(mock.last_request().header("content-type"), None);
}

#[tokio::test]
async fn a_removed_header_is_on_no_attempt() {
    let name = "x-stainless-retry-count";
    for on_client in [false, true] {
        let (client, mock, _) = mocked(if on_client {
            builder().remove_default_header(name)
        } else {
            builder()
        });
        mock.push_json(500, "{}").push_json(200, "null");
        let call = client.get::<()>("/x");
        let call = if on_client {
            call
        } else {
            call.remove_header(name)
        };
        call.await.expect("retried");
        assert!(
            mock.requests()
                .iter()
                .all(|sent| sent.header(name).is_none())
        );
    }
}

#[tokio::test]
async fn the_layers_of_a_query_keep_their_order() {
    let (client, mock, _) = mocked(
        builder()
            .default_query("z", "1")
            .default_query("in", "client")
            .default_query("a", 2),
    );
    mock.push_json(200, "null");
    let call = client
        .get::<()>("/files/a%2Fb?beta=true&in=path")
        .query("limit", "10");
    call.await.expect("sent");
    let uri = mock.last_request().uri;
    assert_eq!(uri.path(), "/files/a%2Fb");
    assert_eq!(uri.query(), Some("beta=true&in=path&z=1&a=2&limit=10"));
}

#[tokio::test]
async fn a_query_parameter_replaces_the_one_in_the_path() {
    let (client, mock, _) = mocked(builder());
    mock.push_json(200, "null").push_json(200, "null");
    let call = || client.get::<()>("/x?a%5B%5D=1&sig=x%2fy&b");
    call().query("a[]", "2").await.expect("sent");
    assert_eq!(
        mock.last_request().uri.query(),
        Some("sig=x%2fy&b&a%5B%5D=2")
    );
    let bare = call()
        .remove_query("a[]")
        .remove_query("sig")
        .remove_query("b");
    bare.await.expect("sent");
    assert_eq!(mock.last_request().uri.query(), None);
}

#[tokio::test]
async fn max_retries_and_max_redirects_hold_for_one_call() {
    for middleware in [false, true] {
        let pass = from_fn(|request, next| async move { next.run(request).await });
        let (client, mock, _) = mocked(if middleware {
            builder().middleware(pass)
        } else {
            builder()
        });
        mock.push_json(500, "{}");
        assert!(client.get::<()>("/x").max_retries(0).await.is_err());
        mock.push_response(response(302, &[("location", "/y")], ""));
        let error = client.get::<()>("/x").max_redirects(0).await;
        assert_eq!(
            error.expect_err("the 302").status(),
            Some(http::StatusCode::FOUND)
        );
        mock.push_response(response(302, &[("location", "/y")], ""))
            .push_json(200, "null");
        client.get::<()>("/x").await.expect("the client's limit");
        assert_eq!(mock.requests().len(), 4);
    }
}

#[tokio::test]
async fn call_middleware_runs_inside_client_middleware_on_every_attempt() {
    #[derive(Clone)]
    struct Tag(&'static str);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let layer = |name: &'static str| {
        let seen = seen.clone();
        from_fn(move |request, next| {
            let tag = request
                .extensions()
                .get::<Tag>()
                .map_or("none", |tag| tag.0);
            seen.lock().expect("a lock").push(format!("{name} {tag}"));
            async move { next.run(request).await }
        })
    };
    let (client, mock, _) = mocked(builder().middleware(layer("client")));
    mock.push_json(500, "{}")
        .push_json(200, "null")
        .push_json(200, "null");
    let options = RequestOptions::new()
        .middleware(layer("options"))
        .extension(Tag("later"));
    client
        .get::<()>("/x")
        .middleware(layer("call"))
        .extension(Tag("first"))
        .options(options)
        .await
        .expect("retried");
    client.get::<()>("/x").await.expect("sent");
    let attempt = ["client later", "call later", "options later"];
    assert_eq!(
        *seen.lock().expect("a lock"),
        [&attempt[..], &attempt[..], &["client none"]].concat()
    );
}

#[tokio::test]
async fn clear_middleware_removes_middleware_from_client_options() {
    let (client, mock, _) = mocked(builder());
    let refuses = from_fn(|_, _| async { Err(CallError::other("refused")) });
    let client = client.with_options(RequestOptions::new().middleware(refuses));
    assert!(client.get::<()>("/x").await.is_err());
    mock.push_json(200, "null");
    let bare = client.to_builder().clear_middleware().build();
    bare.expect("a client").get::<()>("/x").await.expect("sent");
}

#[tokio::test]
async fn an_extension_reaches_the_http_client() {
    let mock = anthropic::transport::client_fn(|request: http::Request<Body>, _| async move {
        Ok(response(
            200,
            &[],
            request
                .extensions()
                .get::<u32>()
                .map(u32::to_string)
                .unwrap_or_default(),
        ))
    });
    let client = builder()
        .http_client(mock)
        .async_sleep(InstantSleep::new())
        .build()
        .expect("a client");
    assert_eq!(
        client
            .get::<Option<u32>>("/x")
            .extension(7_u32)
            .await
            .expect("an answer"),
        Some(7)
    );
    assert_eq!(
        client.get::<Option<u32>>("/x").await.expect("an answer"),
        None
    );
}
