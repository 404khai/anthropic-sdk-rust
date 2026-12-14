// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    client::Client,
    resources::beta::organization::analytics::{
        apps::Apps, artifacts::Artifacts, connectors::Connectors, cost::Cost,
        cost_report::CostReport, plugins::Plugins, projects::Projects, skills::Skills,
        summaries::Summaries, usage::Usage, usage_report::UsageReport,
        user_cost_report::UserCostReport, user_usage_report::UserUsageReport, users::Users,
    },
};

/// The `beta.organization.analytics.apps` resource.
pub mod apps;
/// The `beta.organization.analytics.artifacts` resource.
pub mod artifacts;
/// The `beta.organization.analytics.connectors` resource.
pub mod connectors;
/// The `beta.organization.analytics.cost` resource.
pub mod cost;
/// The `beta.organization.analytics.cost_report` resource.
pub mod cost_report;
/// The `beta.organization.analytics.plugins` resource.
pub mod plugins;
/// The `beta.organization.analytics.projects` resource.
pub mod projects;
/// The `beta.organization.analytics.skills` resource.
pub mod skills;
/// The `beta.organization.analytics.summaries` resource.
pub mod summaries;
/// The `beta.organization.analytics.usage` resource.
pub mod usage;
/// The `beta.organization.analytics.usage_report` resource.
pub mod usage_report;
/// The `beta.organization.analytics.user_cost_report` resource.
pub mod user_cost_report;
/// The `beta.organization.analytics.user_usage_report` resource.
pub mod user_usage_report;
/// The `beta.organization.analytics.users` resource.
pub mod users;

/// The `beta.organization.analytics` resource.
///
/// This handle is returned by `client.beta().organization().analytics()`.
#[derive(Clone, Debug)]
pub struct Analytics {
    pub(crate) client: Client,
}

impl Analytics {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.analytics.summaries` resource.
    #[must_use]
    #[inline]
    pub fn summaries(&self) -> Summaries {
        Summaries::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.analytics.users` resource.
    #[must_use]
    #[inline]
    pub fn users(&self) -> Users {
        Users::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.analytics.apps` resource.
    #[must_use]
    #[inline]
    pub fn apps(&self) -> Apps {
        Apps::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.analytics.projects` resource.
    #[must_use]
    #[inline]
    pub fn projects(&self) -> Projects {
        Projects::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.analytics.connectors` resource.
    #[must_use]
    #[inline]
    pub fn connectors(&self) -> Connectors {
        Connectors::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.analytics.plugins` resource.
    #[must_use]
    #[inline]
    pub fn plugins(&self) -> Plugins {
        Plugins::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.analytics.skills` resource.
    #[must_use]
    #[inline]
    pub fn skills(&self) -> Skills {
        Skills::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.analytics.artifacts` resource.
    #[must_use]
    #[inline]
    pub fn artifacts(&self) -> Artifacts {
        Artifacts::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.analytics.usage` resource.
    #[must_use]
    #[inline]
    pub fn usage(&self) -> Usage {
        Usage::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.analytics.cost` resource.
    #[must_use]
    #[inline]
    pub fn cost(&self) -> Cost {
        Cost::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.analytics.usage_report` resource.
    #[must_use]
    #[inline]
    pub fn usage_report(&self) -> UsageReport {
        UsageReport::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.analytics.user_usage_report` resource.
    #[must_use]
    #[inline]
    pub fn user_usage_report(&self) -> UserUsageReport {
        UserUsageReport::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.analytics.cost_report` resource.
    #[must_use]
    #[inline]
    pub fn cost_report(&self) -> CostReport {
        CostReport::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.analytics.user_cost_report` resource.
    #[must_use]
    #[inline]
    pub fn user_cost_report(&self) -> UserCostReport {
        UserCostReport::new(self.client.clone())
    }
}
