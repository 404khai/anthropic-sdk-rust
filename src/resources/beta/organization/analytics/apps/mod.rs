// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{client::Client, resources::beta::organization::analytics::apps::chat::Chat};

/// The `beta.organization.analytics.apps.chat` resource.
pub mod chat;

/// The `beta.organization.analytics.apps` resource.
///
/// This handle is returned by `client.beta().organization().analytics().apps()`.
#[derive(Clone, Debug)]
pub struct Apps {
    pub(crate) client: Client,
}

impl Apps {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.analytics.apps.chat` resource.
    #[must_use]
    #[inline]
    pub fn chat(&self) -> Chat {
        Chat::new(self.client.clone())
    }
}
