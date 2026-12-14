// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Clients made by `with_options`.

use super::*;

#[tokio::test]
async fn with_options_sets_defaults_that_a_copy_can_clear() {
    let (client, mock, _) = mocked(builder());
    let options = RequestOptions::new().header("x-a", "1").query("q", 1);
    let tagged = client.with_options(options.append_header("x-b", "1"));
    for _ in 0..4 {
        mock.push_json(200, "1");
    }
    let call = tagged
        .get::<u32>("/x")
        .header("x-a", "2")
        .header("x-b", "2");
    call.query("q", 2).await.expect("sent");
    let request = mock.last_request();
    assert_eq!(request.header("x-a"), Some("2"));
    assert_eq!(request.headers.get_all("x-b").iter().count(), 1);
    assert_eq!(request.uri.query(), Some("q=2"));

    let copy = |builder: ClientBuilder| {
        let built = builder
            .http_client(mock.clone())
            .async_sleep(InstantSleep::new())
            .build();
        built.expect("a client")
    };
    let replaced = tagged.to_builder().default_header("x-a", "3");
    let replaced = copy(replaced.default_header("x-b", "3").default_query("q", 3));
    replaced.get::<u32>("/x").await.expect("sent");
    let request = mock.last_request();
    assert_eq!(request.header("x-a"), Some("3"));
    assert_eq!(request.header("x-b"), Some("3"));
    assert_eq!(request.uri.query(), Some("q=3"));

    let removed = tagged.to_builder().remove_default_header("x-a");
    let removed = removed.remove_default_header("x-b");
    let removed = copy(removed.remove_default_query("q"));
    let cleared = tagged.to_builder().clear_default_headers();
    let cleared = cleared.without_auth();
    for client in [removed, copy(cleared.clear_default_query())] {
        client.get::<u32>("/x").await.expect("sent");
        let request = mock.last_request();
        assert_eq!((request.header("x-a"), request.header("x-b")), (None, None));
        assert_eq!(request.uri.query(), None);
    }
}

#[tokio::test]
async fn a_parameter_that_with_options_sets_or_removes_replaces_the_clients() {
    let base_url = "https://api.test/base?sig=1";
    let (client, mock, _) = mocked(builder().base_url(base_url).default_query("a", 1));
    let query = async |options: RequestOptions| {
        mock.push_json(200, "1");
        let client = client.with_options(options);
        client.get::<u32>("/x").await.expect("sent");
        let request = mock.last_request();
        request.uri.query().unwrap_or_default().to_owned()
    };
    let options = RequestOptions::new;
    assert_eq!(query(options()).await, "sig=1&a=1");
    assert_eq!(query(options().query("a", 2)).await, "sig=1&a=2");
    assert_eq!(query(options().query("sig", 2)).await, "a=1&sig=2");
    assert_eq!(query(options().remove_query("sig")).await, "a=1");
    assert_eq!(query(options().remove_query("a")).await, "sig=1");
    let added = options().query("b", 1).remove_query("b");
    assert_eq!(query(added.clone()).await, "sig=1&a=1");
    assert_eq!(query(added.query("b", 2)).await, "sig=1&a=1&b=2");
}

#[tokio::test]
async fn the_middleware_of_with_options_is_inside_the_clients_and_outside_that_of_a_copy() {
    let order = Arc::new(Mutex::new(Vec::new()));
    let noting = |name: &'static str| {
        let order = Arc::clone(&order);
        from_fn(move |request, next| {
            order.lock().expect("no panic").push(name);
            async move { next.run(request).await }
        })
    };
    let (client, mock, _) = mocked(builder().middleware(noting("client")));
    let client = client.with_options(RequestOptions::new().middleware(noting("options")));
    let copy = client.to_builder().middleware(noting("copy"));
    let copy = copy
        .http_client(mock.clone())
        .async_sleep(InstantSleep::new())
        .build();
    mock.push_json(200, "1");
    let call = copy.expect("a client").get::<u32>("/x");
    call.middleware(noting("call")).await.expect("sent");
    assert_eq!(
        *order.lock().expect("no panic"),
        ["client", "options", "copy", "call"]
    );
}

#[tokio::test]
async fn an_invalid_header_of_with_options_fails_its_calls_and_a_copy() {
    let (client, mock, _) = mocked(builder());
    let invalid = client.with_options(RequestOptions::new().header("x-a", "a\nb"));
    assert!(invalid.get::<u32>("/x").await.is_err());
    let copy = |builder: ClientBuilder| {
        builder
            .http_client(mock.clone())
            .async_sleep(InstantSleep::new())
            .build()
    };
    let error = copy(invalid.to_builder()).expect_err("refused");
    assert!(
        matches!(error, ConfigError::InvalidHeaderValue { .. }),
        "{error:?}"
    );
    let cleared = invalid.to_builder().clear_default_headers();
    assert!(copy(cleared).is_ok());
}
