// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The settings of a call, and the forms of its result.
#![cfg(feature = "test-util")]

mod bodies;
mod results;
mod settings;
mod timeouts;
mod with_options;

use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use anthropic::{
    Call, CallError, Client, ClientBuilder, RequestOptions, Upload,
    error::ConfigError,
    middleware::from_fn,
    streaming::{ByteStream, EventStream, JsonlStream},
    transport::{
        Body, TransportError, http,
        mock::{InstantSleep, MockHttpClient},
        sleep_fn,
    },
};
use futures_util::{FutureExt, StreamExt, TryStreamExt, stream};
use serde_json::{Value, json};

use crate::support::{self, *};

fn builder() -> ClientBuilder {
    support::builder_with_key("unit-test-key")
        .base_url("https://api.test")
        .max_retries(2)
}

/// A client whose waits take the time they say.
fn on_the_clock(builder: ClientBuilder) -> (Client, MockHttpClient) {
    let mock = MockHttpClient::new();
    (
        builder
            .http_client(mock.clone())
            .async_sleep(sleep_fn(tokio::time::sleep))
            .build()
            .expect("a client"),
        mock,
    )
}

fn is_refused<T>(result: Result<T, CallError>, variant: &str) -> bool {
    result.is_err_and(|error| support::is_refused(&error, variant))
}

#[tokio::test]
async fn nothing_is_sent_until_a_call_is_polled() {
    let (client, mock, _) = mocked(builder());
    drop(client.get::<Value>("/x").header("x-a", "1"));
    drop(client.get::<Value>("/x").into_future());
    assert!(mock.requests().is_empty());
}

#[tokio::test]
async fn a_call_outlives_its_client_and_runs_on_another_task() {
    let (client, mock, _) = mocked(builder());
    mock.push_json(200, "1");
    let call: Call<u32> = client.get("/x");
    drop(client);
    assert_eq!(
        tokio::spawn(call.into_future())
            .await
            .expect("a task")
            .expect("an answer"),
        1
    );
}

#[tokio::test]
async fn calls_go_into_combinators() {
    let (client, mock, _) = mocked(builder());
    for n in 1..=6 {
        mock.push_json(200, n.to_string());
    }
    let (a, b) = tokio::try_join!(client.get::<u32>("/a"), client.get::<u32>("/b")).expect("both");
    let c = tokio::time::timeout(Duration::from_secs(5), client.get::<u32>("/c"))
        .await
        .expect("in time");
    let rest: Vec<u32> = stream::iter(["/d", "/e", "/f"])
        .map(|path| client.get::<u32>(path).into_future())
        .buffered(2)
        .try_collect()
        .await
        .expect("all");
    assert_eq!(
        (a, b, c.expect("an answer"), rest),
        (1, 2, 3, vec![4, 5, 6])
    );
}

#[tokio::test]
async fn dropping_a_call_in_flight_drops_the_request() {
    struct Flag(Arc<AtomicBool>);
    impl Drop for Flag {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }
    let (client, mock) = on_the_clock(builder());
    let dropped = Arc::new(AtomicBool::new(false));
    let flag = Flag(dropped.clone());
    mock.push_handler(|_, _| async move {
        let _flag = flag;
        std::future::pending().await
    });
    let mut future = client.get::<Value>("/x").into_future();
    assert!((&mut future).now_or_never().is_none());
    assert!(!dropped.load(Ordering::SeqCst));
    drop(future);
    assert!(dropped.load(Ordering::SeqCst));
}

#[test]
fn debug_shows_no_secrets() {
    let (client, ..) = mocked(builder());
    let call = client
        .put::<()>("https://user:pw@api.test/x?sig=s3cr3t")
        .query("key", "s3cr3t")
        .header("authorization", "s3cr3t")
        .append_header("x-list", "s3cr3t")
        .extension("s3cr3t")
        .body("text/plain", "s3cr3t");
    let shown = format!("{call:?}");
    assert!(
        !shown.contains("s3cr3t") && !shown.contains("pw"),
        "{shown}"
    );
    for expected in [
        "PUT",
        "https://api.test/x",
        "key",
        "authorization",
        "x-list",
    ] {
        assert!(shown.contains(expected), "{expected} in {shown}");
    }
}

#[test]
fn call_future_is_small() {
    assert!(size_of::<anthropic::call::CallFuture<[u8; 4096]>>() <= 5 * size_of::<usize>());
}
