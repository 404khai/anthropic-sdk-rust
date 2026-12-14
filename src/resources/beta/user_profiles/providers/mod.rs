// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{client::Client, resources::beta::user_profiles::providers::google::Google};

/// The `beta.user_profiles.providers.google` resource.
pub mod google;

/// The `beta.user_profiles.providers` resource.
///
/// This handle is returned by `client.beta().user_profiles().providers()`.
#[derive(Clone, Debug)]
pub struct Providers {
    pub(crate) client: Client,
}

impl Providers {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.user_profiles.providers.google` resource.
    #[must_use]
    #[inline]
    pub fn google(&self) -> Google {
        Google::new(self.client.clone())
    }
}
