// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    client::Client, resources::beta::user_profiles::providers::google::data_controls::DataControls,
};

/// The `beta.user_profiles.providers.google.data_controls` resource.
pub mod data_controls;

/// The `beta.user_profiles.providers.google` resource.
///
/// This handle is returned by `client.beta().user_profiles().providers().google()`.
#[derive(Clone, Debug)]
pub struct Google {
    pub(crate) client: Client,
}

impl Google {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.user_profiles.providers.google.data_controls` resource.
    #[must_use]
    #[inline]
    pub fn data_controls(&self) -> DataControls {
        DataControls::new(self.client.clone())
    }
}
