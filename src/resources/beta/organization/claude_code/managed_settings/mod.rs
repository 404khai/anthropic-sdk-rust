// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    client::Client,
    resources::beta::organization::claude_code::managed_settings::{
        configuration::Configuration, rbac_group_default::RbacGroupDefault, rbac_groups::RbacGroups,
    },
};

/// The `beta.organization.claude_code.managed_settings.configuration` resource.
pub mod configuration;
/// The `beta.organization.claude_code.managed_settings.rbac_group_default` resource.
pub mod rbac_group_default;
/// The `beta.organization.claude_code.managed_settings.rbac_groups` resource.
pub mod rbac_groups;

/// The `beta.organization.claude_code.managed_settings` resource.
///
/// This handle is returned by `client.beta().organization().claude_code().managed_settings()`.
#[derive(Clone, Debug)]
pub struct ManagedSettings {
    pub(crate) client: Client,
}

impl ManagedSettings {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.claude_code.managed_settings.configuration` resource.
    #[must_use]
    #[inline]
    pub fn configuration(&self) -> Configuration {
        Configuration::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.claude_code.managed_settings.rbac_groups` resource.
    #[must_use]
    #[inline]
    pub fn rbac_groups(&self) -> RbacGroups {
        RbacGroups::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.claude_code.managed_settings.rbac_group_default` resource.
    #[must_use]
    #[inline]
    pub fn rbac_group_default(&self) -> RbacGroupDefault {
        RbacGroupDefault::new(self.client.clone())
    }
}
