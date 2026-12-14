// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{client::Client, resources::beta::organization::apps::projects::tags::Tags};

/// The `beta.organization.apps.projects.tags` resource.
pub mod tags;

/// The `beta.organization.apps.projects` resource.
///
/// This handle is returned by `client.beta().organization().apps().projects()`.
#[derive(Clone, Debug)]
pub struct Projects {
    pub(crate) client: Client,
}

impl Projects {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.apps.projects.tags` resource.
    #[must_use]
    #[inline]
    pub fn tags(&self) -> Tags {
        Tags::new(self.client.clone())
    }
}
