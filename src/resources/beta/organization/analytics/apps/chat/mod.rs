// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    client::Client, resources::beta::organization::analytics::apps::chat::projects::Projects,
};

/// The `beta.organization.analytics.apps.chat.projects` resource.
pub mod projects;

/// The `beta.organization.analytics.apps.chat` resource.
///
/// This handle is returned by `client.beta().organization().analytics().apps().chat()`.
#[derive(Clone, Debug)]
pub struct Chat {
    pub(crate) client: Client,
}

impl Chat {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.analytics.apps.chat.projects` resource.
    #[must_use]
    #[inline]
    pub fn projects(&self) -> Projects {
        Projects::new(self.client.clone())
    }
}
