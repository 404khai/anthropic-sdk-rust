// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    client::Client,
    resources::beta::organization::apps::{project_tag_keys::ProjectTagKeys, projects::Projects},
};

/// The `beta.organization.apps.project_tag_keys` resource.
pub mod project_tag_keys;
/// The `beta.organization.apps.projects` resource.
pub mod projects;

/// The `beta.organization.apps` resource.
///
/// This handle is returned by `client.beta().organization().apps()`.
#[derive(Clone, Debug)]
pub struct Apps {
    pub(crate) client: Client,
}

impl Apps {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.apps.project_tag_keys` resource.
    #[must_use]
    #[inline]
    pub fn project_tag_keys(&self) -> ProjectTagKeys {
        ProjectTagKeys::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.apps.projects` resource.
    #[must_use]
    #[inline]
    pub fn projects(&self) -> Projects {
        Projects::new(self.client.clone())
    }
}
