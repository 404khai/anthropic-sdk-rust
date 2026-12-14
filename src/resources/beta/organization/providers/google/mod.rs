// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{client::Client, resources::beta::organization::providers::google::projects::Projects};

/// The `beta.organization.providers.google.projects` resource.
pub mod projects;

/// The `beta.organization.providers.google` resource.
///
/// This handle is returned by `client.beta().organization().providers().google()`.
#[derive(Clone, Debug)]
pub struct Google {
    pub(crate) client: Client,
}

impl Google {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.providers.google.projects` resource.
    #[must_use]
    #[inline]
    pub fn projects(&self) -> Projects {
        Projects::new(self.client.clone())
    }
}
