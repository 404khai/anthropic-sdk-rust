// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    client::Client,
    resources::organization::analytics::{
        apps::Apps, artifacts::Artifacts, connectors::Connectors, plugins::Plugins, skills::Skills,
        summaries::Summaries, users::Users,
    },
};

/// The `organization.analytics.apps` resource.
pub mod apps;
/// The `organization.analytics.artifacts` resource.
pub mod artifacts;
/// The `organization.analytics.connectors` resource.
pub mod connectors;
/// The `organization.analytics.plugins` resource.
pub mod plugins;
/// The `organization.analytics.skills` resource.
pub mod skills;
/// The `organization.analytics.summaries` resource.
pub mod summaries;
/// The `organization.analytics.users` resource.
pub mod users;

/// The `organization.analytics` resource.
///
/// This handle is returned by `client.organization().analytics()`.
#[derive(Clone, Debug)]
pub struct Analytics {
    pub(crate) client: Client,
}

impl Analytics {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `organization.analytics.summaries` resource.
    #[must_use]
    #[inline]
    pub fn summaries(&self) -> Summaries {
        Summaries::new(self.client.clone())
    }

    /// Returns a handle to the `organization.analytics.users` resource.
    #[must_use]
    #[inline]
    pub fn users(&self) -> Users {
        Users::new(self.client.clone())
    }

    /// Returns a handle to the `organization.analytics.apps` resource.
    #[must_use]
    #[inline]
    pub fn apps(&self) -> Apps {
        Apps::new(self.client.clone())
    }

    /// Returns a handle to the `organization.analytics.connectors` resource.
    #[must_use]
    #[inline]
    pub fn connectors(&self) -> Connectors {
        Connectors::new(self.client.clone())
    }

    /// Returns a handle to the `organization.analytics.plugins` resource.
    #[must_use]
    #[inline]
    pub fn plugins(&self) -> Plugins {
        Plugins::new(self.client.clone())
    }

    /// Returns a handle to the `organization.analytics.skills` resource.
    #[must_use]
    #[inline]
    pub fn skills(&self) -> Skills {
        Skills::new(self.client.clone())
    }

    /// Returns a handle to the `organization.analytics.artifacts` resource.
    #[must_use]
    #[inline]
    pub fn artifacts(&self) -> Artifacts {
        Artifacts::new(self.client.clone())
    }
}
