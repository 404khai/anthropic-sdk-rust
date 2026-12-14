// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The transport and timer that `ClientBuilder::build` uses by default.

use std::time::Duration;

use super::{SharedAsyncSleep, SharedHttpClient};
use crate::ConfigError;

#[derive(Clone)]
pub(crate) enum Proxy {
    #[cfg_attr(
        not(all(feature = "reqwest", not(target_family = "wasm"))),
        allow(dead_code, reason = "only the reqwest transport reads the proxy URL")
    )]
    Url(String),
    Disabled,
}

#[cfg(all(feature = "reqwest", not(target_family = "wasm")))]
pub(crate) fn http_client(
    base_url: &str,
    connect_timeout: Duration,
    proxy: Option<&Proxy>,
) -> Result<SharedHttpClient, ConfigError> {
    super::ReqwestClient::for_client(base_url, connect_timeout, proxy).map(SharedHttpClient::new)
}

#[cfg(all(feature = "reqwest", target_family = "wasm", target_os = "unknown"))]
pub(crate) fn http_client(
    _base_url: &str,
    _connect_timeout: Duration,
    proxy: Option<&Proxy>,
) -> Result<SharedHttpClient, ConfigError> {
    match proxy {
        None => Ok(SharedHttpClient::new(super::FetchClient::new())),
        Some(_) => Err(ConfigError::invalid_setting(
            "`ClientBuilder::proxy` and `no_proxy` are not supported with fetch, which uses the proxy settings of the JavaScript runtime; remove the call",
        )),
    }
}

#[cfg(not(all(
    feature = "reqwest",
    any(not(target_family = "wasm"), target_os = "unknown")
)))]
pub(crate) fn http_client(
    _base_url: &str,
    _connect_timeout: Duration,
    _proxy: Option<&Proxy>,
) -> Result<SharedHttpClient, ConfigError> {
    Err(ConfigError::missing_setting(
        "no HTTP client is set; enable the crate's `rustls` or `native-tls` feature, or call `ClientBuilder::http_client`",
    ))
}

#[cfg(all(feature = "rt-tokio", not(target_family = "wasm")))]
#[expect(clippy::unnecessary_wraps, reason = "it fails without the feature")]
pub(crate) fn sleep() -> Result<SharedAsyncSleep, ConfigError> {
    Ok(SharedAsyncSleep::new(super::TokioSleep::new()))
}

#[cfg(all(feature = "reqwest", target_family = "wasm", target_os = "unknown"))]
#[expect(clippy::unnecessary_wraps, reason = "it fails without the feature")]
pub(crate) fn sleep() -> Result<SharedAsyncSleep, ConfigError> {
    Ok(SharedAsyncSleep::new(super::JsSleep::new()))
}

#[cfg(not(any(
    all(feature = "rt-tokio", not(target_family = "wasm")),
    all(feature = "reqwest", target_family = "wasm", target_os = "unknown")
)))]
pub(crate) fn sleep() -> Result<SharedAsyncSleep, ConfigError> {
    Err(ConfigError::missing_setting(
        "no timer is set; enable the crate's `rt-tokio` feature, or call `ClientBuilder::async_sleep`",
    ))
}

#[cfg(all(target_family = "wasm", target_os = "unknown"))]
pub(crate) fn in_browser() -> bool {
    [
        "document",
        "DedicatedWorkerGlobalScope",
        "SharedWorkerGlobalScope",
    ]
    .into_iter()
    .any(|name| js_sys::Reflect::has(&js_sys::global(), &name.into()).unwrap_or(false))
}

#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
pub(crate) fn in_browser() -> bool {
    false
}
