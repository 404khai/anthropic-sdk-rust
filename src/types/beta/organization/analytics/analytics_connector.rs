// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Per-connector activity data for a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsConnectorActivity {
    /// Claude.ai activity metrics for a single connector on a given day.
    #[wire(lazy)]
    pub chat_metrics: BetaAnalyticsConnectorChatMetrics,
    /// Claude Code activity metrics for a single connector on a given day.
    #[wire(lazy)]
    pub claude_code_metrics: BetaAnalyticsConnectorClaudeCodeMetrics,
    /// Human-readable display name for rows whose `connector_name` is an opaque connector id rather than
    /// a readable name, resolved at request time from the organization's connectors (including connectors
    /// that have since been removed). `connector_name` remains the row's stable key for sorting and pagination,
    /// and `filter[]=connector_name:{value}` also matches these rows by display name. Display names are
    /// not unique, and the same connector's claude.ai usage can appear under a separate row with a readable
    /// `connector_name`. Null when `connector_name` is already a readable name, when the id cannot be
    /// resolved to one of the organization's connectors, or when display-name resolution is not enabled
    /// for this organization.
    #[wire(required)]
    pub connector_display_name: Option<String>,
    /// Name of the connector. Some rows carry an opaque connector id here instead of a readable name;
    /// `connector_display_name` holds the resolved name for those rows.
    pub connector_name: String,
    /// Cowork activity metrics for a single connector on a given day.
    #[wire(lazy)]
    pub cowork_metrics: BetaAnalyticsConnectorCoworkMetrics,
    /// Number of distinct users who used the connector on the requested day, or, in date-range mode,
    /// over the requested window — recomputed as an exact distinct count over the window, never a sum
    /// of per-day values.
    pub distinct_user_count: i64,
    /// Number of distinct users whose use of this connector on the requested day ran on their own individual
    /// credential, connected through their own consent flow. Companion bucket to `managed_auth_distinct_user_count`,
    /// which carries the measurement, attribution, and null rules. Users whose requests used no stored
    /// credential count in neither bucket.
    #[wire(required)]
    pub individual_auth_distinct_user_count: Option<i64>,
    /// Number of distinct users whose use of this connector on the requested day ran on Enterprise Managed
    /// Auth (an organization-managed credential provisioned through the organization's identity provider),
    /// read from the token record each request used. Null, never 0, when managed-auth reporting is not
    /// enabled for the organization, the value cannot be attributed to the row, no credentialed requests
    /// and no managed-token mint events (a managed credential being provisioned for a user's use of the
    /// connector) were observed that day, or the day predates 2026-07-01, the first day the backing data
    /// exists (forward-only data, no backfill). When credentialed requests or mint events were observed
    /// and attributed, both managed-auth fields populate, reporting 0 for a bucket with no users; the
    /// two counts are independent, not a partition — a user whose requests that day used both kinds of
    /// credential counts in both. Mint events carry user but not surface attribution, so they count as
    /// observed auth activity on `user_id` and `rbac_group_id` cuts — attributed to the user the credential
    /// was provisioned for — but never on a cut that references `product` (group or filter). Date-range
    /// rollup mode (`starting_date`/`ending_date`) computes both fields exactly over the window — distinct
    /// users with at least one qualifying day — when the whole window starts on or after 2026-07-01,
    /// with the null-versus-0 and mint-event rules applying with the window in place of the day; a range
    /// starting earlier reports every managed-auth field as null, never a partial-window value.
    #[wire(required)]
    pub managed_auth_distinct_user_count: Option<i64>,
    /// Office Agent activity metrics for a single connector on a given day, broken out by Office product.
    #[wire(lazy)]
    pub office_metrics: BetaAnalyticsConnectorOfficeMetrics,
    /// Number of connector tool calls on the requested day whose trusted read-only annotation marked
    /// them read-only. Call count, not distinct users. Every call recorded on a classified surface lands
    /// in exactly one of `read_call_count`, `write_call_count`, or `unclassified_call_count`, so the
    /// three sum to the day's classified calls. Classification is forward-only per surface: claude.ai
    /// from 2026-06-01, Claude Code from 2026-05-30, Claude in Office from 2026-05-29, Cowork from 2026-06-02
    /// (Cowork clients predating annotation forwarding land in `unclassified_call_count`). Null, never
    /// 0, when the value cannot be stated: the read/write split is not enabled for this organization,
    /// or the day predates 2026-05-29. For a date-range total, sum the per-day values, but treat a window
    /// that extends before 2026-05-29 as null rather than summing only its covered days — date-range
    /// rollup mode (`starting_date`/`ending_date`) applies both rules server-side.
    #[wire(required)]
    pub read_call_count: Option<i64>,
    /// Number of connector tool calls on the requested day with no trusted read-only annotation — the
    /// annotation is optional in the MCP spec and is discarded when connector access controls are active,
    /// so unclassified calls are common. This field shows how much of the day's classified activity the
    /// read/write split actually covers. Call count, not distinct users. One of the three call-classification
    /// buckets; see `read_call_count` for the per-surface data-start dates, null conditions, and date-range guidance.
    #[wire(required)]
    pub unclassified_call_count: Option<i64>,
    /// Number of connector tool calls on the requested day whose trusted read-only annotation marked
    /// them not read-only. Call count, not distinct users. One of the three call-classification buckets;
    /// see `read_call_count` for the per-surface data-start dates, null conditions, and date-range guidance.
    #[wire(required)]
    pub write_call_count: Option<i64>,
    /// Connector use recorded while members had Chat and Cowork unified (Cowork's features inside claude.ai
    /// chat) turned on, split into chat conversations and Cowork sessions. A count is null in date-range
    /// mode where it cannot be computed. Omitted from the response where Chat and Cowork unified is
    /// not available.
    #[wire(lazy)]
    pub chat_cowork_unified_metrics: Option<BetaAnalyticsConnectorChatCoworkUnifiedMetrics>,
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

/// A connector's use in chat conversations recorded while members had Chat and Cowork unified turned on.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsConnectorChatCoworkUnifiedChatMetrics {
    /// Same measure as `chat_metrics.distinct_conversation_connector_used_count`, for activity recorded
    /// while members had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range
    /// mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_conversation_connector_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// A connector's use in Chat and Cowork unified on one day: `chat` holds its use in chat conversations
/// and `sessions` its use in Cowork sessions.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsConnectorChatCoworkUnifiedMetrics {
    /// A connector's use in chat conversations recorded while members had Chat and Cowork unified turned on.
    #[wire(lazy)]
    pub chat: BetaAnalyticsConnectorChatCoworkUnifiedChatMetrics,
    /// A connector's use in Cowork sessions recorded while members had Chat and Cowork unified turned on.
    #[wire(lazy)]
    pub sessions: BetaAnalyticsConnectorChatCoworkUnifiedSessionsMetrics,
    pub(crate) rest: Rest,
}

/// A connector's use in Cowork sessions recorded while members had Chat and Cowork unified turned on.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsConnectorChatCoworkUnifiedSessionsMetrics {
    /// Same measure as `cowork_metrics.distinct_session_connector_used_count`, for activity recorded
    /// while members had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range
    /// mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_connector_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// Claude.ai activity metrics for a single connector on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsConnectorChatMetrics {
    /// Number of distinct conversations in which the connector was used. Approximate (typical error \<2%)
    /// in date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_conversation_connector_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// Claude Code activity metrics for a single connector on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsConnectorClaudeCodeMetrics {
    /// Number of distinct Claude Code sessions in which the connector was used. Approximate (typical
    /// error \<2%) in date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_connector_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// Cowork activity metrics for a single connector on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsConnectorCoworkMetrics {
    /// Number of distinct Cowork sessions in which the connector was used. Approximate (typical error
    /// \<2%) in date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_connector_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// A dimension to group connector activity by.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsConnectorGroupBy {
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

impl BetaAnalyticsConnectorGroupBy {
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

impl TryFrom<&str> for BetaAnalyticsConnectorGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsConnectorGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsConnectorGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsConnectorGroupBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsConnectorGroupBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsConnectorGroupBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Office Agent activity metrics for a single connector on a given day, broken out by Office product.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsConnectorOfficeMetrics {
    /// Office Agent activity metrics for a single connector on a given day within one Office product.
    #[wire(lazy)]
    pub excel: BetaAnalyticsConnectorOfficeProductMetrics,
    /// Office Agent activity metrics for a single connector on a given day within one Office product.
    #[wire(lazy)]
    pub outlook: BetaAnalyticsConnectorOfficeProductMetrics,
    /// Office Agent activity metrics for a single connector on a given day within one Office product.
    #[wire(lazy)]
    pub powerpoint: BetaAnalyticsConnectorOfficeProductMetrics,
    /// Office Agent activity metrics for a single connector on a given day within one Office product.
    #[wire(lazy)]
    pub word: BetaAnalyticsConnectorOfficeProductMetrics,
    pub(crate) rest: Rest,
}

/// Office Agent activity metrics for a single connector on a given day within one Office product.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsConnectorOfficeProductMetrics {
    /// Number of distinct Office Agent sessions in which the connector was used. Approximate (typical
    /// error \<2%) in date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_connector_used_count: Option<i64>,
    pub(crate) rest: Rest,
}
