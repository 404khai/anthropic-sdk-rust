// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The methods that read webhook deliveries.

mod verified;

use anthropic::{
    Client, ClientBuilder,
    transport::{TransportError, client_fn, http, sleep_fn},
};

use crate::support::builder_with_key;

/// A client that cannot send, which these methods never do.
fn offline(builder: ClientBuilder) -> Client {
    let http = client_fn(|_, _| async {
        Err::<http::Response<()>, _>(TransportError::other("nothing is sent"))
    });
    builder
        .http_client(http)
        .async_sleep(sleep_fn(|_| async {}))
        .build()
        .expect("a client")
}

fn assert_decoded<T>(event: &T, payload: &str)
where
    T: serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    assert_eq!(
        *event,
        serde_json::from_str::<T>(payload).expect("an event")
    );
}

#[test]
fn decodes_the_payload_and_says_when_it_cannot() {
    const PAYLOAD: &str = "{\"id\":\"whe_0f1e2d3c4b5a69788796a5b4c3d2e1f0\",\"created_at\":\"2026-03-15T10:00:00Z\",\"data\":{\"id\":\"sesn_011CZkZAtmR3yMPDzynEDxu7\",\"organization_id\":\"org_011CZkZZAe0sMna4vkBdtrfx\",\"session_id\":\"sesn_011CZkZAtmR3yMPDzynEDxu7\",\"type\":\"session.status_idled\",\"workspace_id\":\"wrkspc_011CZkZaBF1tNoB5wlCeusgy\"},\"type\":\"event\"}";
    let client = offline(builder_with_key("sk-test"));
    let event = client
        .beta()
        .webhooks()
        .parse_unverified(PAYLOAD.as_bytes());
    assert_decoded(&event.expect("decodes"), PAYLOAD);
    let err = client
        .beta()
        .webhooks()
        .parse_unverified(br#"{"quoted" 1}"#);
    let err = err.expect_err("not JSON");
    assert!(!format!("{err} {err:?}").contains("quoted"), "{err:?}");
}
