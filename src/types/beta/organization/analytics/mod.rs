// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use wire_derive::{Object, StringEnum, Union};

use crate::{
    Date, Timestamp,
    types::{UnknownValue, UnknownVariant, beta::messages::BetaCacheCreation},
    wire::Rest,
};

#[doc(no_inline)]
pub use crate::types::beta::organization::workspaces::BetaInferenceGeo;

/// Params and responses of `client.beta().organization().analytics().apps()`.
pub mod apps;
/// Params and responses of `client.beta().organization().analytics().artifacts()`.
///
/// - [`list`](crate::resources::beta::organization::analytics::artifacts::Artifacts::list) takes [`ArtifactListParams`](crate::types::beta::organization::analytics::artifacts::ArtifactListParams) and returns pages of [`BetaAnalyticsArtifactActivity`](crate::types::beta::organization::analytics::BetaAnalyticsArtifactActivity).
pub mod artifacts;
/// Params and responses of `client.beta().organization().analytics().connectors()`.
///
/// - [`list`](crate::resources::beta::organization::analytics::connectors::Connectors::list) takes [`ConnectorListParams`](crate::types::beta::organization::analytics::connectors::ConnectorListParams) and returns pages of [`BetaAnalyticsConnectorActivity`](crate::types::beta::organization::analytics::BetaAnalyticsConnectorActivity).
pub mod connectors;
/// Params and responses of `client.beta().organization().analytics().cost()`.
///
/// - [`list`](crate::resources::beta::organization::analytics::cost::Cost::list) takes [`CostListParams`](crate::types::beta::organization::analytics::cost::CostListParams) and returns pages of [`BetaAnalyticsCostItem`](crate::types::beta::organization::analytics::cost::BetaAnalyticsCostItem).
pub mod cost;
/// Params and responses of `client.beta().organization().analytics().cost_report()`.
///
/// - [`list`](crate::resources::beta::organization::analytics::cost_report::CostReport::list) takes [`CostReportListParams`](crate::types::beta::organization::analytics::cost_report::CostReportListParams) and returns pages of [`BetaAnalyticsCostReportTimeBucket`](crate::types::beta::organization::analytics::BetaAnalyticsCostReportTimeBucket).
pub mod cost_report;
/// Params and responses of `client.beta().organization().analytics().plugins()`.
///
/// - [`list`](crate::resources::beta::organization::analytics::plugins::Plugins::list) takes [`PluginListParams`](crate::types::beta::organization::analytics::plugins::PluginListParams) and returns pages of [`BetaAnalyticsPluginActivity`](crate::types::beta::organization::analytics::BetaAnalyticsPluginActivity).
pub mod plugins;
/// Params and responses of `client.beta().organization().analytics().projects()`.
///
/// - [`list`](crate::resources::beta::organization::analytics::projects::Projects::list) takes [`ProjectListParams`](crate::types::beta::organization::analytics::projects::ProjectListParams) and returns pages of [`BetaAnalyticsSessionProjectActivity`](crate::types::beta::organization::analytics::BetaAnalyticsSessionProjectActivity).
pub mod projects;
/// Params and responses of `client.beta().organization().analytics().skills()`.
///
/// - [`list`](crate::resources::beta::organization::analytics::skills::Skills::list) takes [`SkillListParams`](crate::types::beta::organization::analytics::skills::SkillListParams) and returns pages of [`BetaAnalyticsSkillActivity`](crate::types::beta::organization::analytics::BetaAnalyticsSkillActivity).
pub mod skills;
/// Params and responses of `client.beta().organization().analytics().summaries()`.
///
/// - [`list`](crate::resources::beta::organization::analytics::summaries::Summaries::list) takes [`SummaryListParams`](crate::types::beta::organization::analytics::summaries::SummaryListParams) and returns pages of [`BetaAnalyticsSingleDayActivitySummary`](crate::types::beta::organization::analytics::BetaAnalyticsSingleDayActivitySummary).
pub mod summaries;
/// Params and responses of `client.beta().organization().analytics().usage()`.
///
/// - [`list`](crate::resources::beta::organization::analytics::usage::Usage::list) takes [`UsageListParams`](crate::types::beta::organization::analytics::usage::UsageListParams) and returns pages of [`BetaAnalyticsUsageItem`](crate::types::beta::organization::analytics::usage::BetaAnalyticsUsageItem).
pub mod usage;
/// Params and responses of `client.beta().organization().analytics().usage_report()`.
///
/// - [`list`](crate::resources::beta::organization::analytics::usage_report::UsageReport::list) takes [`UsageReportListParams`](crate::types::beta::organization::analytics::usage_report::UsageReportListParams) and returns pages of [`BetaAnalyticsUsageReportTimeBucket`](crate::types::beta::organization::analytics::BetaAnalyticsUsageReportTimeBucket).
pub mod usage_report;
/// Params and responses of `client.beta().organization().analytics().user_cost_report()`.
///
/// - [`list`](crate::resources::beta::organization::analytics::user_cost_report::UserCostReport::list) takes [`UserCostReportListParams`](crate::types::beta::organization::analytics::user_cost_report::UserCostReportListParams) and returns pages of [`BetaAnalyticsCostUsersItem`](crate::types::beta::organization::analytics::BetaAnalyticsCostUsersItem).
pub mod user_cost_report;
/// Params and responses of `client.beta().organization().analytics().user_usage_report()`.
///
/// - [`list`](crate::resources::beta::organization::analytics::user_usage_report::UserUsageReport::list) takes [`UserUsageReportListParams`](crate::types::beta::organization::analytics::user_usage_report::UserUsageReportListParams) and returns pages of [`BetaAnalyticsUsageUsersItem`](crate::types::beta::organization::analytics::BetaAnalyticsUsageUsersItem).
pub mod user_usage_report;
/// Params and responses of `client.beta().organization().analytics().users()`.
///
/// - [`list`](crate::resources::beta::organization::analytics::users::Users::list) takes [`UserListParams`](crate::types::beta::organization::analytics::users::UserListParams) and returns pages of [`BetaAnalyticsUserActivity`](crate::types::beta::organization::analytics::BetaAnalyticsUserActivity).
pub mod users;

mod analytics_actor;
mod analytics_artifact;
mod analytics_chat;
mod analytics_claude;
mod analytics_connector;
mod analytics_cost;
mod analytics_federated;
mod analytics_plugin;
mod analytics_project;
mod analytics_session;
mod analytics_skill;
mod analytics_types;
mod analytics_usage;
mod analytics_user;

pub use analytics_actor::*;
pub use analytics_artifact::*;
pub use analytics_chat::*;
pub use analytics_claude::*;
pub use analytics_connector::*;
pub use analytics_cost::*;
pub use analytics_federated::*;
pub use analytics_plugin::*;
pub use analytics_project::*;
pub use analytics_session::*;
pub use analytics_skill::*;
pub use analytics_types::*;
pub use analytics_usage::*;
pub use analytics_user::*;
