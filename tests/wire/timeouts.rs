// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Timeouts.

use std::time::Duration;

use super::*;

#[tokio::test]
async fn client_timeout_surfaces_as_a_timeout_error() {
    let (base_url, handle) = serve_steps(vec![Step::Stall(Duration::from_secs(5))]);
    let client = builder_with_key("wire-test-key")
        .base_url(&base_url)
        .timeout(Duration::from_millis(400))
        .max_retries(0)
        .build()
        .expect("client");
    let err = call(&client).await.expect_err("a stalled server");
    let address = base_url.trim_start_matches("http://");
    assert_eq!(
        err.to_string(),
        format!("request to {address} timed out after 400ms")
    );
    assert!(err.is_timeout() && err.is_retryable(), "got {err:?}");
    // Dropping the client hangs up, releasing the stalled server.
    drop(client);
    assert_eq!(finish(handle).await.len(), 1);
}
