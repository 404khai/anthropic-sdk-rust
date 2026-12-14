// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    client::Client,
    resources::beta::organization::providers::google::projects::data_controls::DataControls,
};

/// The `beta.organization.providers.google.projects.data_controls` resource.
pub mod data_controls;

/// The `beta.organization.providers.google.projects` resource.
///
/// This handle is returned by `client.beta().organization().providers().google().projects()`.
#[derive(Clone, Debug)]
pub struct Projects {
    pub(crate) client: Client,
}

impl Projects {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.providers.google.projects.data_controls` resource.
    #[must_use]
    #[inline]
    pub fn data_controls(&self) -> DataControls {
        DataControls::new(self.client.clone())
    }
}
