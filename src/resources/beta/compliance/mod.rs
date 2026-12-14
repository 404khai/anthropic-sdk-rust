// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{client::Client, resources::beta::compliance::review::Review};

/// The `beta.compliance.review` resource.
pub mod review;

/// The `beta.compliance` resource.
///
/// This handle is returned by `client.beta().compliance()`.
#[derive(Clone, Debug)]
pub struct Compliance {
    pub(crate) client: Client,
}

impl Compliance {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.compliance.review` resource.
    #[must_use]
    #[inline]
    pub fn review(&self) -> Review {
        Review::new(self.client.clone())
    }
}
