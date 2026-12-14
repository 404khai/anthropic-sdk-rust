// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    client::Client,
    resources::beta::{
        files::Files, messages::Messages, models::Models, skills::Skills,
        user_profiles::UserProfiles, webhooks::Webhooks,
    },
};

/// The `beta.agents` resource.
#[cfg(feature = "managed-agents")]
pub mod agents;
/// The `beta.bedrock` resource.
#[doc(hidden)]
#[cfg(feature = "managed-agents")]
pub mod bedrock;
/// The `beta.compliance` resource.
#[cfg(feature = "admin")]
pub mod compliance;
/// The `beta.deployment_runs` resource.
#[cfg(feature = "managed-agents")]
pub mod deployment_runs;
/// The `beta.deployments` resource.
#[cfg(feature = "managed-agents")]
pub mod deployments;
/// The `beta.dreams` resource.
#[cfg(feature = "managed-agents")]
pub mod dreams;
/// The `beta.environments` resource.
#[cfg(feature = "managed-agents")]
pub mod environments;
/// The `beta.files` resource.
pub mod files;
/// The `beta.memory_stores` resource.
#[cfg(feature = "managed-agents")]
pub mod memory_stores;
/// The `beta.messages` resource.
pub mod messages;
/// The `beta.models` resource.
pub mod models;
/// The `beta.organization` resource.
#[cfg(feature = "admin")]
pub mod organization;
/// The `beta.sessions` resource.
#[cfg(feature = "managed-agents")]
pub mod sessions;
/// The `beta.skills` resource.
pub mod skills;
/// The `beta.tunnels` resource.
#[cfg(feature = "managed-agents")]
pub mod tunnels;
/// Register the end customers that your platform serves, so each request can name who it's for. To get
/// started, see the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles).
pub mod user_profiles;
/// The `beta.vaults` resource.
#[cfg(feature = "managed-agents")]
pub mod vaults;
/// The `beta.webhooks` resource.
pub mod webhooks;

/// The `beta` resource.
///
/// This handle is returned by `client.beta()`.
///
/// **Beta:** this covers Anthropic beta features, and may change in a minor release. See the [versioning policy](crate#versioning-and-stability).
#[derive(Clone, Debug)]
pub struct Beta {
    pub(crate) client: Client,
}

impl Beta {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.models` resource.
    #[must_use]
    #[inline]
    pub fn models(&self) -> Models {
        Models::new(self.client.clone())
    }

    /// Returns a handle to the `beta.messages` resource.
    #[must_use]
    #[inline]
    pub fn messages(&self) -> Messages {
        Messages::new(self.client.clone())
    }

    /// Returns a handle to the `beta.agents` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    #[inline]
    pub fn agents(&self) -> crate::resources::beta::agents::Agents {
        crate::resources::beta::agents::Agents::new(self.client.clone())
    }

    /// Returns a handle to the `beta.environments` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    #[inline]
    pub fn environments(&self) -> crate::resources::beta::environments::Environments {
        crate::resources::beta::environments::Environments::new(self.client.clone())
    }

    /// Returns a handle to the `beta.sessions` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    #[inline]
    pub fn sessions(&self) -> crate::resources::beta::sessions::Sessions {
        crate::resources::beta::sessions::Sessions::new(self.client.clone())
    }

    /// Returns a handle to the `beta.deployments` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    #[inline]
    pub fn deployments(&self) -> crate::resources::beta::deployments::Deployments {
        crate::resources::beta::deployments::Deployments::new(self.client.clone())
    }

    /// Returns a handle to the `beta.deployment_runs` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    #[inline]
    pub fn deployment_runs(&self) -> crate::resources::beta::deployment_runs::DeploymentRuns {
        crate::resources::beta::deployment_runs::DeploymentRuns::new(self.client.clone())
    }

    /// Returns a handle to the `beta.vaults` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    #[inline]
    pub fn vaults(&self) -> crate::resources::beta::vaults::Vaults {
        crate::resources::beta::vaults::Vaults::new(self.client.clone())
    }

    /// Returns a handle to the `beta.memory_stores` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    #[inline]
    pub fn memory_stores(&self) -> crate::resources::beta::memory_stores::MemoryStores {
        crate::resources::beta::memory_stores::MemoryStores::new(self.client.clone())
    }

    /// Returns a handle to the `beta.files` resource.
    #[must_use]
    #[inline]
    pub fn files(&self) -> Files {
        Files::new(self.client.clone())
    }

    /// Returns a handle to the `beta.skills` resource.
    #[must_use]
    #[inline]
    pub fn skills(&self) -> Skills {
        Skills::new(self.client.clone())
    }

    /// Returns a handle to the `beta.webhooks` resource.
    #[must_use]
    #[inline]
    pub fn webhooks(&self) -> Webhooks {
        Webhooks::new(self.client.clone())
    }

    /// Returns a handle to the `beta.user_profiles` resource.
    ///
    /// Register the end customers that your platform serves, so each request can name who it's for.
    /// To get started, see the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles).
    #[must_use]
    #[inline]
    pub fn user_profiles(&self) -> UserProfiles {
        UserProfiles::new(self.client.clone())
    }

    /// Returns a handle to the `beta.dreams` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    #[inline]
    pub fn dreams(&self) -> crate::resources::beta::dreams::Dreams {
        crate::resources::beta::dreams::Dreams::new(self.client.clone())
    }

    /// Returns a handle to the `beta.tunnels` resource.
    #[cfg(feature = "managed-agents")]
    #[must_use]
    #[inline]
    pub fn tunnels(&self) -> crate::resources::beta::tunnels::Tunnels {
        crate::resources::beta::tunnels::Tunnels::new(self.client.clone())
    }

    /// Returns a handle to the `beta.compliance` resource.
    #[cfg(feature = "admin")]
    #[must_use]
    #[inline]
    pub fn compliance(&self) -> crate::resources::beta::compliance::Compliance {
        crate::resources::beta::compliance::Compliance::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization` resource.
    #[cfg(feature = "admin")]
    #[must_use]
    #[inline]
    pub fn organization(&self) -> crate::resources::beta::organization::Organization {
        crate::resources::beta::organization::Organization::new(self.client.clone())
    }
}
