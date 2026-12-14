// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The default timer, compiled with the `rt-tokio` feature.

use std::time::Duration;

use super::AsyncSleep;

/// The default [`AsyncSleep`], built on tokio's timer.
///
/// `sleep` panics unless it is called in a tokio runtime with the timer enabled. `#[tokio::main]`
/// enables the timer.
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
pub struct TokioSleep;

impl TokioSleep {
    /// Creates the timer.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl AsyncSleep for TokioSleep {
    fn sleep(&self, duration: Duration) -> impl Future<Output = ()> + Send {
        // Exempt from tokio's cooperative scheduling budget, so that busy work in the same task
        // cannot keep the timer from firing.
        tokio::task::unconstrained(tokio::time::sleep(duration))
    }
}
