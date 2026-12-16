// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Per-plugin install \+ invocation activity for a given day.
///
/// With `group_by[]=user_id` / `rbac_group_id` / `product` (`cowork`, `claude_code` and `chat_cowork_unified`
/// only on this endpoint) each row is one (plugin, user), (plugin, group), or (plugin, product) cut:
/// the flat `user_id` / `rbac_group_id` / `product` keys carry the cut and the counts are scoped to it.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsPluginActivity {
    /// Claude Code activity metrics for a single plugin on a given day.
    #[wire(lazy)]
    pub claude_code_metrics: BetaAnalyticsPluginClaudeCodeMetrics,
    /// Cowork activity metrics for a single plugin on a given day.
    #[wire(lazy)]
    pub cowork_metrics: BetaAnalyticsPluginCoworkMetrics,
    /// Number of distinct users with recorded install or invocation activity for the plugin on the requested
    /// day (install-only users count), or, in date-range mode, over the requested window — recomputed
    /// as an exact distinct count over the window, never a sum of per-day values.
    pub distinct_user_count: i64,
    /// Number of distinct users who installed the plugin on the requested day, or, in date-range mode,
    /// over the requested window — recomputed as an exact distinct count over the window, never a sum
    /// of per-day values.
    #[wire(required)]
    pub install_count: Option<i64>,
    /// Number of plugin invocations on the requested day
    pub invocation_count: i64,
    /// ID of the organization's own plugin, as the Plugins API returns it. Null for other plugins, and
    /// if the ID isn't known. A future API version will return it as `plugin_id` instead.
    #[wire(required)]
    pub organization_plugin_id: Option<String>,
    /// Same as `qualified_plugin_name`. A future API version will return the plugin's ID here instead.
    #[wire(required)]
    pub plugin_id: Option<String>,
    /// Name of the plugin
    pub plugin_name: String,
    /// Plugin and marketplace name (e.g. `serena@claude-plugins-official`). Null if it isn't known.
    #[wire(required)]
    pub qualified_plugin_name: Option<String>,
    /// Plugin use recorded while members had Chat and Cowork unified (Cowork's features inside claude.ai
    /// chat) turned on. A count is null in date-range mode where it cannot be computed. Omitted from
    /// the response where Chat and Cowork unified is not available.
    #[wire(lazy)]
    pub chat_cowork_unified_metrics: Option<BetaAnalyticsPluginChatCoworkUnifiedMetrics>,
    /// Product that produced this row's activity: one of `chat`, `claude_code`, `cowork`, `office_agent`,
    /// or `chat_cowork_unified` (Chat and Cowork unified). These are the canonical Cost & Usage product
    /// names; an `office_agent` row's per-surface breakdown is in its `office_metrics`. On `/plugins`
    /// only `cowork`, `claude_code` and `chat_cowork_unified` occur (the only surfaces with plugin attribution);
    /// on `/artifacts` only `chat`, `claude_code`, `cowork` and `chat_cowork_unified` occur (the surfaces
    /// that create artifacts); `/apps/chat/projects` does not support the product dimension (a `product`
    /// entry in `group_by[]` or `filter[]` there is rejected). Present only when the request grouped
    /// by `product`.
    pub product: Option<String>,
    /// Tagged RBAC group identifier (`rbac_group_...`), matching the spend-limits API spelling. Present
    /// only when the request grouped by `rbac_group_id`.
    pub rbac_group_id: Option<String>,
    /// Resolved RBAC group display name, alongside `rbac_group_id` when name resolution is available.
    /// Null if the group has been deleted or its name could not be resolved; `rbac_group_id` remains
    /// the stable key.
    pub rbac_group_name: Option<String>,
    /// Tagged user identifier (e.g. `user_...`). Present only when the request grouped by `user_id`.
    pub user_id: Option<String>,
    pub(crate) rest: Rest,
}

/// A plugin's use in Cowork sessions recorded while members had Chat and Cowork unified turned on.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsPluginChatCoworkUnifiedMetrics {
    /// Same measure as `cowork_metrics.distinct_session_plugin_used_count`, for activity recorded while
    /// members had Chat and Cowork unified turned on. Null on aggregated rows where a distinct count
    /// cannot be computed.
    #[wire(required)]
    pub distinct_session_plugin_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// Claude Code activity metrics for a single plugin on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsPluginClaudeCodeMetrics {
    /// Number of distinct Claude Code sessions in which the plugin was invoked. Null on aggregated rows
    /// where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_plugin_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// Cowork activity metrics for a single plugin on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsPluginCoworkMetrics {
    /// Number of distinct Cowork sessions in which the plugin was invoked. Null on aggregated rows where
    /// a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_plugin_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// A dimension to group plugin activity by.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsPluginGroupBy {
    /// Wire value: `product`.
    Product,
    /// Wire value: `rbac_group_id`.
    RbacGroupId,
    /// Wire value: `user_id`.
    UserId,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsPluginGroupBy {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Product => "product",
            Self::RbacGroupId => "rbac_group_id",
            Self::UserId => "user_id",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["product", "rbac_group_id", "user_id"]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "product" => Some(Self::Product),
            "rbac_group_id" => Some(Self::RbacGroupId),
            "user_id" => Some(Self::UserId),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsPluginGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsPluginGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsPluginGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsPluginGroupBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsPluginGroupBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsPluginGroupBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
