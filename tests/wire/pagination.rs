// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Paginated lists.

use std::fmt::Debug;

use anthropic::{Call, Page, middleware::from_fn};
use futures_util::StreamExt;
use serde_json::Value;

use super::*;

type Lists<T> = fn(&anthropic::Client) -> Call<Page<T>>;

fn page(list: &List, items: usize, cursors: &[(&str, &str)], has_more: bool) -> Exchange {
    let item: Value = serde_json::from_str(list.item).expect("JSON");
    let mut body = serde_json::Map::new();
    body.insert(list.items_field.into(), vec![item; items].into());
    for (field, cursor) in cursors {
        body.insert((*field).into(), (*cursor).into());
    }
    if let Some(field) = list.has_more_field {
        body.insert(field.into(), has_more.into());
    }
    Exchange::new(200, Value::Object(body).to_string())
}

fn page_before(list: &List, items: usize, cursor: &str) -> Exchange {
    page(list, items, &[(list.next_field, cursor)], true)
}

/// With a cursor where a flag says that it is the last, to show that the flag decides.
fn last_page(list: &List, items: usize) -> Exchange {
    match list.has_more_field {
        Some(_) => page(list, items, &[(list.next_field, "never-followed")], false),
        None => page(list, items, &[], false),
    }
}

fn param(request: &Recorded, name: &str) -> Option<String> {
    request
        .query_pairs()
        .into_iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| v)
}

fn cursors(list: &List, requests: &[Recorded]) -> Vec<String> {
    let cursor = |request| param(request, list.next_param).unwrap_or_default();
    requests.iter().map(cursor).collect()
}

/// Every request has the path, the params and the header of the first.
fn assert_alike(list: &List, requests: &[Recorded]) {
    for request in requests {
        assert_eq!(
            (request.method.as_str(), request.path()),
            (list.method, list.path)
        );
        if let Some((name, value)) = list.other_param {
            assert_eq!(
                param(request, name).as_deref(),
                Some(value),
                "{}",
                request.target
            );
        }
        assert_eq!(request.header("x-probe"), Some("kept"));
    }
}

async fn walks_to_the_end<T: Debug>(list: &List, call: Lists<T>) {
    let (base_url, server) = serve(vec![
        page_before(list, 2, "c1"),
        page_before(list, 2, "c2"),
        last_page(list, 1),
    ]);
    let client = wire_client(&base_url, 0);
    let items: Vec<_> = call(&client)
        .header("x-probe", "kept")
        .auto_pager()
        .collect()
        .await;
    assert_eq!(items.len(), 5);
    assert!(items.iter().all(Result::is_ok), "{items:?}");
    let requests = finish(server).await;
    assert_alike(list, &requests);
    assert_eq!(cursors(list, &requests), ["", "c1", "c2"]);
}

async fn meets_an_empty_page<T>(list: &List, call: Lists<T>) {
    let mut script = vec![page_before(list, 1, "c1"), page_before(list, 0, "c2")];
    let (items, asked): (usize, &[&str]) = if list.passes_over_empty_pages {
        script.push(page(list, 2, &[], false));
        (3, &["", "c1", "c2"])
    } else {
        (1, &["", "c1"])
    };
    let (base_url, server) = serve(script);
    let client = wire_client(&base_url, 0);
    assert_eq!(call(&client).auto_pager().count().await, items);
    assert_eq!(cursors(list, &finish(server).await), asked);
}

#[tokio::test]
async fn the_pager_follows_cursors_to_the_last_page() {
    walks_to_the_end(&LIST, list).await;
}

#[tokio::test]
async fn a_nested_pager_carries_its_path_arguments_on_every_page() {
    walks_to_the_end(&NESTED_LIST, nested_list).await;
}

#[tokio::test]
async fn an_empty_page_follows_the_rule_of_its_list() {
    meets_an_empty_page(&LIST, list).await;
}

#[tokio::test]
async fn next_page_by_hand_walks_to_the_last_page() {
    let (base_url, server) = serve(vec![page_before(&LIST, 1, "c1"), last_page(&LIST, 3)]);
    let client = wire_client(&base_url, 0);
    let first = list(&client)
        .header("x-probe", "kept")
        .await
        .expect("the first page");
    assert_eq!(first.data.len(), 1);
    assert!(first.has_next_page());
    assert_eq!(first.next_cursor(), Some("c1"));
    assert_eq!(serde_json::to_value(&first).unwrap()[LIST.next_field], "c1");
    let second = first
        .next_page()
        .expect("a next page")
        .await
        .expect("the second page");
    assert_eq!(second.data.len(), 3);
    assert!(!second.has_next_page());
    assert!(second.next_page().is_none());
    assert_eq!(second.next_cursor(), None);
    let requests = finish(server).await;
    assert_eq!(requests.len(), 2);
    assert_alike(&LIST, &requests);
}

#[tokio::test]
async fn every_page_goes_through_middleware() {
    let (base_url, server) = serve(vec![page_before(&LIST, 1, "c1"), last_page(&LIST, 1)]);
    let stamp = from_fn(|mut request, next| async move {
        request.headers_mut().insert("x-stamp", 1.into());
        next.run(request).await
    });
    let call = list(&wire_client(&base_url, 0)).middleware(stamp);
    assert_eq!(call.auto_pager().count().await, 2);
    for request in finish(server).await {
        assert_eq!(request.header("x-stamp"), Some("1"));
    }
}

#[tokio::test]
async fn a_pager_outlives_its_client_and_runs_on_a_spawned_task() {
    let (base_url, server) = serve(vec![page_before(&LIST, 1, "c1"), last_page(&LIST, 2)]);
    let mut pages = list(&wire_client(&base_url, 0)).pages();
    let seen = tokio::spawn(async move {
        let mut seen = 0;
        while let Some(page) = pages.try_next().await.expect("a page") {
            seen += page.data.len();
        }
        seen
    });
    assert_eq!(seen.await.expect("the task ends"), 3);
    assert_eq!(finish(server).await.len(), 2);
}

#[tokio::test]
async fn backward_pagination_sends_the_previous_cursor_and_never_the_next_one() {
    let both = [(PREVIOUS_FIELD, "earlier"), (LIST.next_field, "later")];
    let (base_url, server) = serve(vec![page(&LIST, 1, &both, true), last_page(&LIST, 1)]);
    let client = wire_client(&base_url, 0);
    let call = list_before(&client, "origin").header("x-probe", "kept");
    assert_eq!(call.auto_pager().count().await, 2);
    let requests = finish(server).await;
    assert_alike(&LIST, &requests);
    assert_eq!(
        param(&requests[0], PREVIOUS_PARAM).as_deref(),
        Some("origin")
    );
    assert_eq!(
        param(&requests[1], PREVIOUS_PARAM).as_deref(),
        Some("earlier")
    );
    assert_eq!(cursors(&LIST, &requests), ["", ""]);
}

#[tokio::test]
async fn a_failing_page_is_retried_with_the_same_cursor() {
    let unavailable = || busy(503);
    let (base_url, server) = serve(vec![
        page_before(&LIST, 2, "c1"),
        unavailable(),
        unavailable(),
    ]);
    let client = wire_client(&base_url, 1);
    let items: Vec<_> = list(&client).auto_pager().collect().await;
    assert_eq!(items.len(), 3, "two items, then the error, then the end");
    assert!(items[0].is_ok() && items[1].is_ok());
    assert_eq!(
        status_of(items[2].as_ref().expect_err("the failure")),
        Some(503)
    );
    let requests = finish(server).await;
    assert_eq!(cursors(&LIST, &requests), ["", "c1", "c1"]);
    assert_eq!(requests[1].header("x-stainless-retry-count"), Some("0"));
    assert_eq!(requests[2].header("x-stainless-retry-count"), Some("1"));
}

#[tokio::test]
async fn a_page_has_the_headers_of_its_response() {
    let mut headers = vec![("x-probe", "seen"), (REQUEST_ID_HEADER, "req_page")];
    headers.extend(RESPONSE_HEADERS.map(|name| (name, name)));
    let (base_url, server) = serve(vec![last_page(&LIST, 1).headers(&headers)]);
    let page = list(&wire_client(&base_url, 0)).await.expect("a page");
    assert_eq!(page.header("X-Probe"), Some("seen"));
    assert_eq!(page.request_id(), Some("req_page"));
    let read: [Option<&str>; RESPONSE_HEADERS.len()] = response_headers!(page);
    assert_eq!(read, RESPONSE_HEADERS.map(Some));
    assert_eq!(finish(server).await.len(), 1);
}

#[tokio::test]
async fn text_after_the_json_of_a_page_is_a_decode_error() {
    let mut page = last_page(&LIST, 1);
    page.body += " and more";
    let (base_url, server) = serve(vec![page]);
    let err = list(&wire_client(&base_url, 0))
        .await
        .expect_err("not only JSON");
    assert!(matches!(err, anthropic::CallError::Decode(_)), "{err:?}");
    assert_eq!(finish(server).await.len(), 1);
}

#[tokio::test]
async fn a_pager_knows_how_much_is_left_only_on_the_last_page() {
    use futures_util::{Stream, stream::FusedStream};

    let script = || vec![page_before(&LIST, 1, "c1"), last_page(&LIST, 2)];
    let (base_url, server) = serve(script().into_iter().chain(script()).collect());
    let client = wire_client(&base_url, 0);
    let mut items = list(&client).auto_pager();
    let mut left = vec![(items.size_hint(), items.is_terminated())];
    while items.next().await.is_some() {
        left.push((items.size_hint(), items.is_terminated()));
    }
    assert_eq!(
        left,
        [
            ((0, None), false),
            ((0, None), false),
            ((1, Some(1)), false),
            ((0, Some(0)), false)
        ]
    );
    assert!(items.is_terminated());

    let mut pages = list(&client).pages();
    let mut ended = vec![pages.is_terminated()];
    while pages.next().await.is_some() {
        ended.push(pages.is_terminated());
    }
    assert_eq!(ended, [false, false, false]);
    assert!(pages.is_terminated());
    assert_eq!(finish(server).await.len(), 4);
}
