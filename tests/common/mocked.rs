// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Clients over a mock transport, and the requests that they sent.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use anthropic::{
    platforms::{Builder, Platform},
    transport::mock::{InstantSleep, MockHttpClient},
};
use serde_json::Value;

/// Builds a client that sends its requests to a mock and never waits.
pub fn mocked<P: Platform>(builder: Builder<P>) -> (P::Client, MockHttpClient) {
    let mock = MockHttpClient::new();
    let client = builder
        .http_client(mock.clone())
        .async_sleep(InstantSleep::new())
        .build();
    (client.expect("a client"), mock)
}

/// Returns the JSON body of every request.
pub fn bodies(mock: &MockHttpClient) -> Vec<Value> {
    let requests = mock.requests();
    requests.iter().map(|request| request.json()).collect()
}

/// Returns one field of every request's body. An absent field is `None`, unlike one that is null.
pub fn sent(mock: &MockHttpClient, field: &str) -> Vec<Option<Value>> {
    let bodies = bodies(mock);
    bodies.iter().map(|body| body.get(field).cloned()).collect()
}

/// Returns one header of every request.
pub fn headers(mock: &MockHttpClient, name: &str) -> Vec<Option<String>> {
    let requests = mock.requests();
    requests
        .iter()
        .map(|request| request.header(name).map(str::to_owned))
        .collect()
}

/// A flag that is set when its guard is dropped.
#[derive(Clone, Default)]
pub struct DropFlag(Arc<AtomicBool>);

pub struct DropGuard(DropFlag);

impl DropFlag {
    pub fn guard(&self) -> DropGuard {
        DropGuard(self.clone())
    }

    pub fn is_set(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

impl Drop for DropGuard {
    fn drop(&mut self) {
        self.0.0.store(true, Ordering::SeqCst);
    }
}
