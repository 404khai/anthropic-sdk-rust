// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A clock that works on every target, including WebAssembly.

use std::time::SystemTime;

#[cfg(not(any(
    feature = "rt-tokio",
    all(target_family = "wasm", target_os = "unknown")
)))]
pub(crate) use std::time::Instant;
// tokio's `Instant` is used when available, because tests can pause its clock.
#[cfg(all(
    feature = "rt-tokio",
    not(all(target_family = "wasm", target_os = "unknown"))
))]
pub(crate) use tokio::time::Instant;
#[cfg(all(target_family = "wasm", target_os = "unknown"))]
pub(crate) use web_time::Instant;

#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
pub(crate) fn now() -> SystemTime {
    SystemTime::now()
}

// `SystemTime::now` panics on `wasm32-unknown-unknown`, so the time comes from JavaScript.
#[cfg(all(target_family = "wasm", target_os = "unknown"))]
pub(crate) fn now() -> SystemTime {
    web_time::web::SystemTimeExt::to_std(web_time::SystemTime::now())
}
