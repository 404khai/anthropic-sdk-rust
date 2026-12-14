// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The client on its default transport, against a scripted server on a socket.
#![cfg(feature = "reqwest")]

mod custom_requests;
mod downloads;
mod errors;
mod event_feed;
mod headers;
mod jsonl;
mod methods;
mod pagination;
mod redirects;
mod responses;
mod retries;
mod streams;
mod timeouts;
mod uploads;

use crate::support::*;

fn bad_request() -> Exchange {
    Exchange::new(400, ERROR_BODY)
}

fn ok() -> Exchange {
    Exchange::new(200, REPLY)
}

fn redirect(status: u16, location: &str) -> Exchange {
    Exchange::new(status, "").header("location", location)
}
