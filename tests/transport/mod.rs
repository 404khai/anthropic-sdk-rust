// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The client on a mock transport and a mock timer, driven by a minimal executor, so that the
//! tests hold on any transport and any runtime.
#![cfg(feature = "test-util")]

mod auth;
mod construction;
mod credentials;
mod deadlines;
mod middleware;
mod redirects;
mod requests;
mod retries;
mod streams;
mod uploads;

use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use anthropic::{
    Client,
    transport::{
        Body, http,
        mock::{InstantSleep, MockHttpClient},
    },
};
use futures_util::StreamExt;

use crate::support::*;

const OK: &str = REPLY;

fn block_on<F: IntoFuture>(future: F) -> F::Output {
    struct ThreadWaker(std::thread::Thread);
    impl std::task::Wake for ThreadWaker {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = Arc::new(ThreadWaker(std::thread::current())).into();
    let mut cx = std::task::Context::from_waker(&waker);
    let mut future = std::pin::pin!(future.into_future());
    let started = std::time::Instant::now();
    loop {
        match future.as_mut().poll(&mut cx) {
            std::task::Poll::Ready(value) => return value,
            std::task::Poll::Pending => {
                assert!(
                    started.elapsed() < Duration::from_secs(30),
                    "still pending after 30 s: this future can never complete"
                );
                std::thread::park_timeout(Duration::from_millis(50));
            }
        }
    }
}

/// Work that takes this many turns of the executor.
fn yield_times(times: usize) -> impl Future<Output = ()> + Send + Unpin + 'static {
    let mut left = times;
    std::future::poll_fn(move |cx| {
        if left == 0 {
            return std::task::Poll::Ready(());
        }
        left -= 1;
        cx.waker().wake_by_ref();
        std::task::Poll::Pending
    })
}

fn client_on(mock: &MockHttpClient, sleep: &InstantSleep, max_retries: u32) -> Client {
    builder_with_key("transport-test-key")
        .base_url("https://api.test/prefix/")
        .max_retries(max_retries)
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client")
}

fn redirect(status: u16, location: &str) -> http::Response<Body> {
    response(status, &[("location", location)], "")
}
