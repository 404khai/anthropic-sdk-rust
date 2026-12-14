// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{client::Client, resources::organization::analytics::apps::chat::Chat};

/// The `organization.analytics.apps.chat` resource.
pub mod chat;

/// The `organization.analytics.apps` resource.
///
/// This handle is returned by `client.organization().analytics().apps()`.
#[derive(Clone, Debug)]
pub struct Apps {
    pub(crate) client: Client,
}

impl Apps {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `organization.analytics.apps.chat` resource.
    #[must_use]
    #[inline]
    pub fn chat(&self) -> Chat {
        Chat::new(self.client.clone())
    }
}
