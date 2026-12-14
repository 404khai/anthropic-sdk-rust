// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Clients and responses that need no network.

use anthropic::{
    Client, ClientBuilder,
    transport::{
        Body, TransportError, http,
        mock::{InstantSleep, MockHttpClient},
    },
};
use futures_util::{StreamExt, stream};

pub fn mocked(builder: ClientBuilder) -> (Client, MockHttpClient, InstantSleep) {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = builder
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build();
    (client.expect("a client"), mock, sleep)
}

pub fn response(
    status: u16,
    headers: &[(&str, &str)],
    body: impl Into<Body>,
) -> http::Response<Body> {
    let mut response = http::Response::builder().status(status);
    for (name, value) in headers {
        response = response.header(*name, *value);
    }
    response.body(body.into()).expect("a response")
}

pub fn chunks(pieces: &[&'static str]) -> Body {
    Body::from_stream(stream::iter(pieces.to_vec()).map(Ok::<_, std::io::Error>))
}

pub fn broken_after(first: &'static str) -> Body {
    Body::from_stream(stream::iter([Ok(first), Err(TransportError::io("reset"))]))
}

/// A body that delivers `first` and then never another byte.
pub fn then_silence(first: &'static str) -> Body {
    Body::from_stream(stream::iter([Ok::<_, std::io::Error>(first)]).chain(stream::pending()))
}
