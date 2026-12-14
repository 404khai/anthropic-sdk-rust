// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    client::Client, resources::beta::organization::claude_code::managed_settings::ManagedSettings,
};

/// The `beta.organization.claude_code.managed_settings` resource.
pub mod managed_settings;

/// The `beta.organization.claude_code` resource.
///
/// This handle is returned by `client.beta().organization().claude_code()`.
#[derive(Clone, Debug)]
pub struct ClaudeCode {
    pub(crate) client: Client,
}

impl ClaudeCode {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.claude_code.managed_settings` resource.
    #[must_use]
    #[inline]
    pub fn managed_settings(&self) -> ManagedSettings {
        ManagedSettings::new(self.client.clone())
    }
}
