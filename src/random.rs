// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Random numbers for jitter and unique names. They are not cryptographically secure.

use std::hash::{BuildHasher, RandomState};

// Each `RandomState` has different, randomly seeded keys, so hashing `()` gives a random number.
#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
pub(crate) fn u64() -> u64 {
    RandomState::new().hash_one(())
}

// On `wasm32-unknown-unknown`, `RandomState` has the same keys in every instance of the module,
// so the random input comes from JavaScript.
#[cfg(all(target_family = "wasm", target_os = "unknown"))]
pub(crate) fn u64() -> u64 {
    RandomState::new().hash_one(js_sys::Math::random().to_bits())
}

/// Returns a number in `0.0..=1.0`.
pub(crate) fn fraction() -> f64 {
    let high_bits = (u64() >> 32) as u32;
    f64::from(high_bits) / f64::from(u32::MAX)
}
