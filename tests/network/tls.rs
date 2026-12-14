// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A build that cannot make a TLS connection says so, and sends nothing in the clear.

use anthropic::error::ConfigError;

use super::*;

#[cfg(not(feature = "rustls-no-provider"))]
#[test]
fn an_https_base_url_fails_the_build_without_tls() {
    let error = builder("https://api.example.test").build().unwrap_err();
    assert!(matches!(error, ConfigError::Transport { .. }), "{error:?}");
}

#[cfg(not(feature = "rustls-no-provider"))]
#[tokio::test]
async fn an_https_request_is_not_sent_to_a_proxy_without_tls() {
    let (proxy, seen) = serve(vec![answer(200, "", "1")]);
    let client = builder("http://api.example.test")
        .proxy(proxy)
        .max_retries(0);
    let client = client.build().unwrap();
    let sent = client.get::<Value>("https://api.example.test/x").await;
    assert!(sent.unwrap_err().is_connect());
    assert!(seen.lock().unwrap().is_empty());
}

#[cfg(feature = "rustls-no-provider")]
#[test]
fn a_missing_crypto_provider_fails_the_build() {
    let error = builder("https://api.example.test").build().unwrap_err();
    assert!(matches!(error, ConfigError::Transport { .. }), "{error:?}");
}
