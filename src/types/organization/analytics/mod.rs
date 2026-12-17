// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use wire_derive::{Object, StringEnum};

use crate::{Date, Timestamp, types::UnknownValue, wire::Rest};

/// Params and responses of `client.organization().analytics().apps()`.
pub mod apps;
/// Params and responses of `client.organization().analytics().artifacts()`.
///
/// - [`list`](crate::resources::organization::analytics::artifacts::Artifacts::list) takes [`ArtifactListParams`](crate::types::organization::analytics::artifacts::ArtifactListParams) and returns pages of [`AnalyticsArtifactActivity`](crate::types::organization::analytics::AnalyticsArtifactActivity).
pub mod artifacts;
/// Params and responses of `client.organization().analytics().connectors()`.
///
/// - [`list`](crate::resources::organization::analytics::connectors::Connectors::list) takes [`ConnectorListParams`](crate::types::organization::analytics::connectors::ConnectorListParams) and returns pages of [`AnalyticsConnectorActivity`](crate::types::organization::analytics::AnalyticsConnectorActivity).
pub mod connectors;
/// Params and responses of `client.organization().analytics().plugins()`.
///
/// - [`list`](crate::resources::organization::analytics::plugins::Plugins::list) takes [`PluginListParams`](crate::types::organization::analytics::plugins::PluginListParams) and returns pages of [`AnalyticsPluginActivity`](crate::types::organization::analytics::AnalyticsPluginActivity).
pub mod plugins;
/// Params and responses of `client.organization().analytics().skills()`.
///
/// - [`list`](crate::resources::organization::analytics::skills::Skills::list) takes [`SkillListParams`](crate::types::organization::analytics::skills::SkillListParams) and returns pages of [`AnalyticsSkillActivity`](crate::types::organization::analytics::AnalyticsSkillActivity).
pub mod skills;
/// Params and responses of `client.organization().analytics().summaries()`.
///
/// - [`list`](crate::resources::organization::analytics::summaries::Summaries::list) takes [`SummaryListParams`](crate::types::organization::analytics::summaries::SummaryListParams) and returns pages of [`AnalyticsSingleDayActivitySummary`](crate::types::organization::analytics::AnalyticsSingleDayActivitySummary).
pub mod summaries;
/// Params and responses of `client.organization().analytics().users()`.
///
/// - [`list`](crate::resources::organization::analytics::users::Users::list) takes [`UserListParams`](crate::types::organization::analytics::users::UserListParams) and returns pages of [`AnalyticsUserActivity`](crate::types::organization::analytics::AnalyticsUserActivity).
pub mod users;

/// Artifact-creation activity for one (`artifact_type`, `is_shared`) bucket on a given day.
///
/// Artifacts form a small finite cube — the canonical MIME type (8 values incl. `other`) crossed with
/// shared-vs-private — so the response is the full set of non-empty buckets, not a ranked/paginated
/// list. Claude Code and Cowork artifacts report under `text/html` and are counted from 2026-08-17 onward;
/// earlier days contain claude.ai chat artifacts only. With `group_by[]=product` / `user_id` / `rbac_group_id`
/// each row is further split by the flat group keys and counts are scoped to that cut.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsArtifactActivity {
    /// Canonical artifact MIME type (e.g. `text/markdown`, `application/vnd.ant.react`, `image/svg+xml`),
    /// or `other`. Claude Code and Cowork artifacts report as `text/html`.
    pub artifact_type: String,
    /// Number of artifacts created in this bucket on the requested day
    pub artifacts_created_count: i64,
    /// Number of distinct users who created artifacts in this bucket on the requested day
    pub distinct_user_count: i64,
    /// Whether the artifacts in this bucket have ever been shared (a Claude Code / Cowork artifact is
    /// shared once anyone beyond its creator may open it: named members, the whole organization, or
    /// anyone with the link).
    pub is_shared: bool,
    /// Number of those artifacts that have been published (for Claude Code / Cowork artifacts: open to
    /// anyone with the link); never exceeds `artifacts_created_count`
    pub published_artifacts_created_count: i64,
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

/// A dimension to group artifact activity by.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum AnalyticsArtifactGroupBy {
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

impl AnalyticsArtifactGroupBy {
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

impl TryFrom<&str> for AnalyticsArtifactGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for AnalyticsArtifactGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for AnalyticsArtifactGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for AnalyticsArtifactGroupBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for AnalyticsArtifactGroupBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for AnalyticsArtifactGroupBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Chat activity recorded while members had Chat and Cowork unified turned on.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsChatCoworkUnifiedChatMetrics {
    /// Same measure as `chat_metrics.connectors_used_count`, for activity recorded while members had
    /// Chat and Cowork unified turned on.
    pub connectors_used_count: i64,
    /// Same measure as `chat_metrics.distinct_artifacts_created_count`, for activity recorded while
    /// members had Chat and Cowork unified turned on. Exact in date-range mode: a creation belongs to
    /// exactly one day, so the per-day counts never overlap and their sum over the window is the exact
    /// count of distinct creations in it.
    pub distinct_artifacts_created_count: i64,
    /// Same measure as `chat_metrics.distinct_connectors_used_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range mode. Null
    /// on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_connectors_used_count: Option<i64>,
    /// Number of distinct chat conversations the user participated in while they had Chat and Cowork
    /// unified turned on. A chat can be left out on a day when all its messages count in `sessions.message_count`.
    /// Approximate (typical error \<2%) in date-range mode. Null on aggregated rows where a distinct
    /// count cannot be computed.
    #[wire(required)]
    pub distinct_conversation_count: Option<i64>,
    /// Number of distinct files linked to the user while they had Chat and Cowork unified turned on,
    /// such as files they upload and images Claude's tools return while it works. Unlike `chat_metrics.distinct_files_uploaded_count`,
    /// it often includes files Claude delivers to them in Chat. Long text pasted into Chat usually counts
    /// as one file. Approximate (typical error \<2%) in date-range mode. Null on aggregated rows where
    /// a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_files_uploaded_count: Option<i64>,
    /// Same measure as `chat_metrics.distinct_projects_created_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on. Exact in date-range mode: a creation belongs to exactly
    /// one day, so the per-day counts never overlap and their sum over the window is the exact count
    /// of distinct creations in it.
    pub distinct_projects_created_count: i64,
    /// Same measure as `chat_metrics.distinct_projects_used_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range mode. Null
    /// on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_projects_used_count: Option<i64>,
    /// Always null: shared-artifact views are not currently measured.
    #[wire(required)]
    pub distinct_shared_artifacts_viewed_count: Option<i64>,
    /// Same measure as `chat_metrics.distinct_skills_used_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range mode. Null
    /// on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_skills_used_count: Option<i64>,
    /// Number of chat messages sent while members had Chat and Cowork unified turned on. A chat can start
    /// counting as a Cowork session, for example when Claude runs code or edits a file in it. Later
    /// messages in that chat can then count in `sessions.message_count` instead of here. So don't compare
    /// this count directly with `chat_metrics.message_count`.
    pub message_count: i64,
    /// Same measure as `chat_metrics.shared_conversations_viewed_count`, for activity recorded while
    /// members had Chat and Cowork unified turned on.
    pub shared_conversations_viewed_count: i64,
    /// Number of chat messages that used extended thinking while members had Chat and Cowork unified
    /// turned on. It leaves out messages that count in `sessions.message_count`, and `sessions` has
    /// no thinking count.
    pub thinking_message_count: i64,
    pub(crate) rest: Rest,
}

/// Activity in Chat and Cowork unified for one user on one day: `chat` holds chat activity and `sessions`
/// holds Cowork session activity.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsChatCoworkUnifiedMetrics {
    /// Chat activity recorded while members had Chat and Cowork unified turned on.
    #[wire(lazy)]
    pub chat: AnalyticsChatCoworkUnifiedChatMetrics,
    /// Cowork session activity recorded while members had Chat and Cowork unified turned on.
    #[wire(lazy)]
    pub sessions: AnalyticsChatCoworkUnifiedSessionsMetrics,
    pub(crate) rest: Rest,
}

/// Cowork session activity recorded while members had Chat and Cowork unified turned on.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsChatCoworkUnifiedSessionsMetrics {
    /// Same measure as `cowork_metrics.action_count`, for activity recorded while members had Chat and
    /// Cowork unified turned on.
    pub action_count: i64,
    /// Same measure as `cowork_metrics.artifacts_created_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on. Exact in date-range mode: a creation belongs to exactly
    /// one day, so the per-day counts never overlap and their sum over the window is the exact count
    /// of distinct creations in it.
    pub artifacts_created_count: i64,
    /// Same measure as `cowork_metrics.connectors_used_count`, for activity recorded while members had
    /// Chat and Cowork unified turned on.
    pub connectors_used_count: i64,
    /// Same measure as `cowork_metrics.dispatch_turn_count`, for activity recorded while members had
    /// Chat and Cowork unified turned on.
    pub dispatch_turn_count: i64,
    /// Same measure as `cowork_metrics.distinct_connectors_used_count`, for activity recorded while
    /// members had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range
    /// mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_connectors_used_count: Option<i64>,
    /// Same measure as `cowork_metrics.distinct_plugins_used_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range mode. Null
    /// on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_plugins_used_count: Option<i64>,
    /// Same measure as `cowork_metrics.distinct_session_count`, for activity recorded while members had
    /// Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range mode. Null
    /// on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_count: Option<i64>,
    /// Same measure as `cowork_metrics.distinct_skills_used_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range mode. Null
    /// on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_skills_used_count: Option<i64>,
    /// Same measure as `cowork_metrics.edit_tool_count`, for activity recorded while members had Chat
    /// and Cowork unified turned on.
    #[wire(required)]
    pub edit_tool_count: Option<i64>,
    /// Same measure as `cowork_metrics.file_edit_count`, for activity recorded while members had Chat
    /// and Cowork unified turned on.
    #[wire(required)]
    pub file_edit_count: Option<i64>,
    /// Same measure as `cowork_metrics.message_count`, for activity recorded while members had Chat and
    /// Cowork unified turned on.
    pub message_count: i64,
    /// Same measure as `cowork_metrics.multi_edit_tool_count`, for activity recorded while members had
    /// Chat and Cowork unified turned on. Claude no longer has a multi-edit tool, so expect 0 when not
    /// null; each edit is now a separate Edit tool call, counted in `edit_tool_count` and `file_edit_count`.
    #[wire(required)]
    pub multi_edit_tool_count: Option<i64>,
    /// Same measure as `cowork_metrics.notebook_edit_tool_count`, for activity recorded while members
    /// had Chat and Cowork unified turned on.
    #[wire(required)]
    pub notebook_edit_tool_count: Option<i64>,
    /// Same measure as `cowork_metrics.plugins_used_count`, for activity recorded while members had
    /// Chat and Cowork unified turned on.
    #[wire(required)]
    pub plugins_used_count: Option<i64>,
    /// Same measure as `cowork_metrics.sessions_with_file_edits_count`, for activity recorded while
    /// members had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range
    /// mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub sessions_with_file_edits_count: Option<i64>,
    /// Same measure as `cowork_metrics.skills_used_count`, for activity recorded while members had Chat
    /// and Cowork unified turned on.
    pub skills_used_count: i64,
    /// Same measure as `cowork_metrics.write_tool_count`, for activity recorded while members had Chat
    /// and Cowork unified turned on.
    #[wire(required)]
    pub write_tool_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// Claude.ai activity metrics for a single user on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsChatMetrics {
    /// Number of MCP connector invocations.
    pub connectors_used_count: i64,
    /// Number of distinct artifacts created. Exact in date-range mode: a creation belongs to exactly
    /// one day, so the per-day counts never overlap and their sum over the window is the exact count
    /// of distinct creations in it.
    pub distinct_artifacts_created_count: i64,
    /// Distinct claude.ai connectors this user used. Excludes calls whose connector could not be identified
    /// and all calls from organizations with zero data retention. Approximate (typical error \<2%) in
    /// date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_connectors_used_count: Option<i64>,
    /// Number of distinct conversations the user participated in. Approximate (typical error \<2%) in
    /// date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_conversation_count: Option<i64>,
    /// Number of distinct files linked to the user. This includes files they upload and images Claude's
    /// tools return while it works, but usually not files Claude delivers to them in Chat. An image or
    /// PDF uploaded to a chat while code execution and file creation is on often counts as two files.
    /// Long text pasted into Chat usually counts as one file. Approximate (typical error \<2%) in date-range
    /// mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_files_uploaded_count: Option<i64>,
    /// Number of distinct projects created. Exact in date-range mode: a creation belongs to exactly
    /// one day, so the per-day counts never overlap and their sum over the window is the exact count
    /// of distinct creations in it.
    pub distinct_projects_created_count: i64,
    /// Number of distinct projects used. Approximate (typical error \<2%) in date-range mode. Null on
    /// aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_projects_used_count: Option<i64>,
    /// Number of distinct shared artifacts the user viewed. Approximate (typical error \<2%) in date-range
    /// mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_shared_artifacts_viewed_count: Option<i64>,
    /// Number of distinct skills used. Approximate (typical error \<2%) in date-range mode. Null on
    /// aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_skills_used_count: Option<i64>,
    /// Number of messages sent
    pub message_count: i64,
    /// Number of times the user opened a shared conversation in a project
    pub shared_conversations_viewed_count: i64,
    /// Number of messages that used extended thinking
    pub thinking_message_count: i64,
    pub(crate) rest: Rest,
}

/// Claude Code activity metrics for a single user on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsClaudeCodeMetrics {
    /// Core Claude Code activity metrics for a single user on a given day.
    #[wire(lazy)]
    pub core_metrics: AnalyticsCoreCodeMetrics,
    /// Per-tool accepted/rejected counts for Claude Code file modification tools.
    #[wire(lazy)]
    pub tool_actions: AnalyticsToolActions,
    pub(crate) rest: Rest,
}

/// Claude Tag activity metrics for a single linked user on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsClaudeTagMetrics {
    /// 1 on a day the user was active in Claude Tag in Slack, otherwise 0\. Summed over the window in
    /// date-range mode, so it is the number of active days; on grouped rows, the total of each member's
    /// active days. Null when Claude Tag data cannot be read for the request. Otherwise, 0 on a row
    /// filtered by project, and null on any other row when no covered day was measured.
    #[wire(required)]
    pub active_day_count: Option<i64>,
    /// Number of the user's Slack messages that made them active: @-mentions, direct messages, group
    /// direct message asks, and thread posts Claude answered. Other messages are not counted. Null when
    /// Claude Tag data cannot be read for the request. Otherwise, 0 on a row filtered by project, and
    /// null on any other row when no covered day was measured.
    #[wire(required)]
    pub active_message_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// Per-connector activity data for a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsConnectorActivity {
    /// Claude.ai activity metrics for a single connector on a given day.
    #[wire(lazy)]
    pub chat_metrics: AnalyticsConnectorChatMetrics,
    /// Claude Code activity metrics for a single connector on a given day.
    #[wire(lazy)]
    pub claude_code_metrics: AnalyticsConnectorClaudeCodeMetrics,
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
    pub cowork_metrics: AnalyticsConnectorCoworkMetrics,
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
    pub office_metrics: AnalyticsConnectorOfficeMetrics,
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
    pub chat_cowork_unified_metrics: Option<AnalyticsConnectorChatCoworkUnifiedMetrics>,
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
pub struct AnalyticsConnectorChatCoworkUnifiedChatMetrics {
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
pub struct AnalyticsConnectorChatCoworkUnifiedMetrics {
    /// A connector's use in chat conversations recorded while members had Chat and Cowork unified turned on.
    #[wire(lazy)]
    pub chat: AnalyticsConnectorChatCoworkUnifiedChatMetrics,
    /// A connector's use in Cowork sessions recorded while members had Chat and Cowork unified turned on.
    #[wire(lazy)]
    pub sessions: AnalyticsConnectorChatCoworkUnifiedSessionsMetrics,
    pub(crate) rest: Rest,
}

/// A connector's use in Cowork sessions recorded while members had Chat and Cowork unified turned on.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsConnectorChatCoworkUnifiedSessionsMetrics {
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
pub struct AnalyticsConnectorChatMetrics {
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
pub struct AnalyticsConnectorClaudeCodeMetrics {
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
pub struct AnalyticsConnectorCoworkMetrics {
    /// Number of distinct Cowork sessions in which the connector was used. Approximate (typical error
    /// \<2%) in date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_connector_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// A dimension to group connector activity by.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum AnalyticsConnectorGroupBy {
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

impl AnalyticsConnectorGroupBy {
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

impl TryFrom<&str> for AnalyticsConnectorGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for AnalyticsConnectorGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for AnalyticsConnectorGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for AnalyticsConnectorGroupBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for AnalyticsConnectorGroupBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for AnalyticsConnectorGroupBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Office Agent activity metrics for a single connector on a given day, broken out by Office product.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsConnectorOfficeMetrics {
    /// Office Agent activity metrics for a single connector on a given day within one Office product.
    #[wire(lazy)]
    pub excel: AnalyticsConnectorOfficeProductMetrics,
    /// Office Agent activity metrics for a single connector on a given day within one Office product.
    #[wire(lazy)]
    pub outlook: AnalyticsConnectorOfficeProductMetrics,
    /// Office Agent activity metrics for a single connector on a given day within one Office product.
    #[wire(lazy)]
    pub powerpoint: AnalyticsConnectorOfficeProductMetrics,
    /// Office Agent activity metrics for a single connector on a given day within one Office product.
    #[wire(lazy)]
    pub word: AnalyticsConnectorOfficeProductMetrics,
    pub(crate) rest: Rest,
}

/// Office Agent activity metrics for a single connector on a given day within one Office product.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsConnectorOfficeProductMetrics {
    /// Number of distinct Office Agent sessions in which the connector was used. Approximate (typical
    /// error \<2%) in date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_connector_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// Core Claude Code activity metrics for a single user on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsCoreCodeMetrics {
    /// Number of artifacts created in Claude Code sessions: an artifact counts once, on the day a session
    /// first saves it. Counted from 2026-08-17; 0 on earlier days. Exact in date-range mode: a creation
    /// belongs to exactly one day, so the per-day counts never overlap and their sum over the window
    /// is the exact count of distinct creations in it.
    pub artifacts_created_count: i64,
    /// Number of commits made via Claude Code
    pub commit_count: i64,
    /// Number of distinct Claude Code sessions. On aggregated rows and in date-range mode: summed per-day
    /// distinct counts. A session essentially never spans a UTC day, so the sum is in practice the true
    /// distinct count.
    #[wire(required)]
    pub distinct_session_count: Option<i64>,
    /// Lines of code added and removed via Claude Code.
    #[wire(lazy)]
    pub lines_of_code: AnalyticsLinesOfCode,
    /// Number of pull requests created via Claude Code
    pub pull_request_count: i64,
    pub(crate) rest: Rest,
}

/// Cowork activity metrics for a single user on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsCoworkMetrics {
    /// Number of tool actions completed in Cowork sessions
    pub action_count: i64,
    /// Number of artifacts created in Cowork sessions: an artifact counts once, on the day a session
    /// first saves it. Counted from 2026-08-17; 0 on earlier days. Exact in date-range mode: a creation
    /// belongs to exactly one day, so the per-day counts never overlap and their sum over the window
    /// is the exact count of distinct creations in it.
    pub artifacts_created_count: i64,
    /// Total number of connector invocations in Cowork sessions
    pub connectors_used_count: i64,
    /// Number of Dispatch (background agent) turns completed
    pub dispatch_turn_count: i64,
    /// Number of distinct connectors used in Cowork sessions. Approximate (typical error \<2%) in date-range
    /// mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_connectors_used_count: Option<i64>,
    /// Number of distinct plugins used in Cowork sessions. Null while Cowork plugin-use metrics are
    /// not enabled for this organization. Approximate (typical error \<2%) in date-range mode. Null on
    /// aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_plugins_used_count: Option<i64>,
    /// Number of distinct Cowork sessions. Approximate (typical error \<2%) in date-range mode. Null
    /// on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_count: Option<i64>,
    /// Number of distinct skills used in Cowork sessions. Approximate (typical error \<2%) in date-range
    /// mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_skills_used_count: Option<i64>,
    /// Number of successful Edit tool calls in Cowork sessions. Null while the file-edit metrics are
    /// not enabled for this organization.
    #[wire(required)]
    pub edit_tool_count: Option<i64>,
    /// Number of successful file-edit tool calls (Edit, MultiEdit, Write, NotebookEdit) in Cowork sessions.
    /// Null, never 0, while the file-edit metrics are not enabled for this organization.
    #[wire(required)]
    pub file_edit_count: Option<i64>,
    /// Number of messages sent in Cowork sessions
    pub message_count: i64,
    /// Number of successful MultiEdit tool calls in Cowork sessions. Null while the file-edit metrics
    /// are not enabled for this organization.
    #[wire(required)]
    pub multi_edit_tool_count: Option<i64>,
    /// Number of successful NotebookEdit tool calls in Cowork sessions. Null while the file-edit metrics
    /// are not enabled for this organization.
    #[wire(required)]
    pub notebook_edit_tool_count: Option<i64>,
    /// Total number of plugin invocations in Cowork sessions. Null while Cowork plugin-use metrics are
    /// not enabled for this organization.
    #[wire(required)]
    pub plugins_used_count: Option<i64>,
    /// Number of distinct Cowork sessions with at least one successful file-edit tool call. Null while
    /// the file-edit metrics are not enabled for this organization. Approximate (typical error \<2%)
    /// in date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub sessions_with_file_edits_count: Option<i64>,
    /// Total number of skill invocations in Cowork sessions
    pub skills_used_count: i64,
    /// Number of successful Write tool calls in Cowork sessions. Null while the file-edit metrics are
    /// not enabled for this organization.
    #[wire(required)]
    pub write_tool_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// Claude Design activity metrics for a single user on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsDesignMetrics {
    /// Number of distinct Claude Design projects created. Exact in date-range mode: a creation belongs
    /// to exactly one day, so the per-day counts never overlap and their sum over the window is the
    /// exact count of distinct creations in it.
    pub distinct_projects_created_count: i64,
    /// Number of distinct Claude Design projects the user worked in. Approximate (typical error \<2%)
    /// in date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_projects_used_count: Option<i64>,
    /// Number of distinct Claude Design sessions. Approximate (typical error \<2%) in date-range mode.
    /// Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_count: Option<i64>,
    /// Number of messages sent in Claude Design sessions
    pub message_count: i64,
    pub(crate) rest: Rest,
}

/// Lines of code added and removed via Claude Code.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsLinesOfCode {
    /// Lines of code added
    pub added_count: i64,
    /// Lines of code removed
    pub removed_count: i64,
    pub(crate) rest: Rest,
}

/// Office Agent activity metrics for a single user on a given day, broken out by Office product.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsOfficeMetrics {
    /// Office Agent activity metrics for a single user on a given day within one Office product.
    #[wire(lazy)]
    pub excel: AnalyticsOfficeProductMetrics,
    /// Office Agent activity metrics for a single user on a given day within one Office product.
    #[wire(lazy)]
    pub outlook: AnalyticsOfficeProductMetrics,
    /// Office Agent activity metrics for a single user on a given day within one Office product.
    #[wire(lazy)]
    pub powerpoint: AnalyticsOfficeProductMetrics,
    /// Office Agent activity metrics for a single user on a given day within one Office product.
    #[wire(lazy)]
    pub word: AnalyticsOfficeProductMetrics,
    pub(crate) rest: Rest,
}

/// Office Agent activity metrics for a single user on a given day within one Office product.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsOfficeProductMetrics {
    /// Number of MCP connector invocations
    pub connectors_used_count: i64,
    /// Number of distinct MCP connectors used. Approximate (typical error \<2%) in date-range mode. Null
    /// on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_connectors_used_count: Option<i64>,
    /// Number of distinct Office Agent sessions. Approximate (typical error \<2%) in date-range mode.
    /// Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_count: Option<i64>,
    /// Number of distinct skills used. Approximate (typical error \<2%) in date-range mode. Null on
    /// aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_skills_used_count: Option<i64>,
    /// Number of messages sent
    pub message_count: i64,
    /// Number of skill invocations
    pub skills_used_count: i64,
    pub(crate) rest: Rest,
}

/// Sort direction: `asc` or `desc`. Defaults to `asc` for the endpoint's sort column and to `desc` when
/// `order_by` names a metric (a top-N ranking). Applies to `order_by`, or to the endpoint's default
/// sort field when `order_by` is omitted.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum AnalyticsOrder {
    /// Wire value: `asc`.
    Asc,
    /// Wire value: `desc`.
    Desc,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl AnalyticsOrder {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["asc", "desc"]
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
            "asc" => Some(Self::Asc),
            "desc" => Some(Self::Desc),
            _ => None,
        }
    }
}

impl TryFrom<&str> for AnalyticsOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for AnalyticsOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for AnalyticsOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for AnalyticsOrder {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for AnalyticsOrder {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for AnalyticsOrder {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(AnalyticsOrder);

/// Per-plugin install \+ invocation activity for a given day.
///
/// With `group_by[]=user_id` / `rbac_group_id` / `product` (`cowork`, `claude_code` and `chat_cowork_unified`
/// only on this endpoint) each row is one (plugin, user), (plugin, group), or (plugin, product) cut:
/// the flat `user_id` / `rbac_group_id` / `product` keys carry the cut and the counts are scoped to it.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsPluginActivity {
    /// Claude Code activity metrics for a single plugin on a given day.
    #[wire(lazy)]
    pub claude_code_metrics: AnalyticsPluginClaudeCodeMetrics,
    /// Cowork activity metrics for a single plugin on a given day.
    #[wire(lazy)]
    pub cowork_metrics: AnalyticsPluginCoworkMetrics,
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
    pub chat_cowork_unified_metrics: Option<AnalyticsPluginChatCoworkUnifiedMetrics>,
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
pub struct AnalyticsPluginChatCoworkUnifiedMetrics {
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
pub struct AnalyticsPluginClaudeCodeMetrics {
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
pub struct AnalyticsPluginCoworkMetrics {
    /// Number of distinct Cowork sessions in which the plugin was invoked. Null on aggregated rows where
    /// a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_plugin_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// A dimension to group plugin activity by.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum AnalyticsPluginGroupBy {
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

impl AnalyticsPluginGroupBy {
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

impl TryFrom<&str> for AnalyticsPluginGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for AnalyticsPluginGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for AnalyticsPluginGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for AnalyticsPluginGroupBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for AnalyticsPluginGroupBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for AnalyticsPluginGroupBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Per-project activity data for a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsProjectActivity {
    /// Project creation timestamp in RFC 3339 format. Null if the project was deleted before attribution
    /// was recorded.
    #[wire(required)]
    pub created_at: Option<Timestamp>,
    /// User who created the project. Null if the project was deleted before attribution was recorded,
    /// or if the creator's account no longer exists.
    #[wire(required, lazy)]
    pub created_by: Option<AnalyticsUser>,
    /// Number of distinct conversations in the project. Null on aggregated rows where a distinct count
    /// cannot be computed.
    #[wire(required)]
    pub distinct_conversation_count: Option<i64>,
    /// Number of distinct users who used the project on the requested day, or, in date-range mode, over
    /// the requested window — recomputed as an exact distinct count over the window, never a sum of
    /// per-day values.
    pub distinct_user_count: i64,
    /// Number of messages sent in the project on the requested day
    pub message_count: i64,
    /// Tagged project identifier (e.g. `claude_proj_...`)
    pub project_id: String,
    /// Name of the project
    pub project_name: String,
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

/// A dimension to group chat project activity by.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum AnalyticsProjectGroupBy {
    /// Wire value: `rbac_group_id`.
    RbacGroupId,
    /// Wire value: `user_id`.
    UserId,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl AnalyticsProjectGroupBy {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::RbacGroupId => "rbac_group_id",
            Self::UserId => "user_id",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["rbac_group_id", "user_id"]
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
            "rbac_group_id" => Some(Self::RbacGroupId),
            "user_id" => Some(Self::UserId),
            _ => None,
        }
    }
}

impl TryFrom<&str> for AnalyticsProjectGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for AnalyticsProjectGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for AnalyticsProjectGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for AnalyticsProjectGroupBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for AnalyticsProjectGroupBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for AnalyticsProjectGroupBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Claude Science activity metrics for a single user on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsScienceMetrics {
    /// Number of delegations (handoffs to a specialized agent) in Claude Science sessions
    pub delegation_count: i64,
    /// Number of distinct Claude Science sessions. Approximate (typical error \<2%) in date-range mode.
    /// Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_count: Option<i64>,
    /// Number of messages sent in Claude Science sessions
    pub message_count: i64,
    /// Number of remote compute jobs launched from Claude Science sessions
    pub remote_compute_job_count: i64,
    /// Total number of skill invocations in Claude Science sessions
    pub skills_used_count: i64,
    pub(crate) rest: Rest,
}

/// Per-day entry in the /summaries response.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsSingleDayActivitySummary {
    /// Number of seats currently assigned to members. Null when the response is scoped to an RBAC group
    /// — seat assignment is org-wide and has no per-group analogue.
    #[wire(required)]
    pub assigned_seat_count: Option<i64>,
    /// Number of users with Cowork activity on the requested day
    pub cowork_daily_active_user_count: i64,
    /// Number of users with Cowork activity in the 30-day rolling window
    pub cowork_monthly_active_user_count: i64,
    /// Number of users with Cowork activity in the 7-day rolling window
    pub cowork_weekly_active_user_count: i64,
    /// Number of users with token consumption on the requested day
    pub daily_active_user_count: i64,
    /// Percentage of assigned seats with activity on the requested day (`DAU / assigned_seat_count * 100`).
    /// Null when the response is scoped to an RBAC group.
    #[wire(required)]
    pub daily_adoption_rate: Option<f64>,
    /// End of the aggregation period (exclusive), UTC midnight in RFC 3339 format (e.g. `2026-01-16T00:00:00Z`).
    pub ending_at: Timestamp,
    /// Number of users with token consumption in the 30-day rolling window
    pub monthly_active_user_count: i64,
    /// Percentage of assigned seats with activity in the 30-day rolling window (`MAU / assigned_seat_count * 100`).
    /// Null when the response is scoped to an RBAC group.
    #[wire(required)]
    pub monthly_adoption_rate: Option<f64>,
    /// Number of pending invitations to join the organization. Null when the response is scoped to an
    /// RBAC group.
    #[wire(required)]
    pub pending_invite_count: Option<i64>,
    /// Start of the aggregation period (inclusive), UTC midnight in RFC 3339 format (e.g. `2026-01-15T00:00:00Z`).
    pub starting_at: Timestamp,
    /// Number of users with token consumption in the 7-day rolling window
    pub weekly_active_user_count: i64,
    /// Percentage of assigned seats with activity in the 7-day rolling window (`WAU / assigned_seat_count * 100`).
    /// Null when the response is scoped to an RBAC group.
    #[wire(required)]
    pub weekly_adoption_rate: Option<f64>,
    /// Number of users with activity in Chat and Cowork unified on the requested day. Omitted from the
    /// response where Chat and Cowork unified is not available.
    pub chat_cowork_unified_daily_active_user_count: Option<i64>,
    /// Number of users with activity in Chat and Cowork unified in the 28-day rolling window (30 days
    /// when the request filters by `rbac_group_id`). Omitted from the response where Chat and Cowork
    /// unified is not available.
    pub chat_cowork_unified_monthly_active_user_count: Option<i64>,
    /// Number of users with activity in Chat and Cowork unified in the 7-day rolling window. Omitted
    /// from the response where Chat and Cowork unified is not available.
    pub chat_cowork_unified_weekly_active_user_count: Option<i64>,
    /// Number of users with claude.ai (chat) activity on the requested day. Omitted from the response
    /// while the per-product breakdown is not enabled for this organization.
    pub chat_daily_active_user_count: Option<i64>,
    /// Number of users with claude.ai (chat) activity in the 30-day rolling window. Omitted from the
    /// response while the per-product breakdown is not enabled for this organization.
    pub chat_monthly_active_user_count: Option<i64>,
    /// Number of users with claude.ai (chat) activity in the 7-day rolling window. Omitted from the response
    /// while the per-product breakdown is not enabled for this organization.
    pub chat_weekly_active_user_count: Option<i64>,
    /// Number of users with Claude Code activity on the requested day. Omitted from the response while
    /// the per-product breakdown is not enabled for this organization.
    pub claude_code_daily_active_user_count: Option<i64>,
    /// Number of users with Claude Code activity in the 30-day rolling window. Omitted from the response
    /// while the per-product breakdown is not enabled for this organization.
    pub claude_code_monthly_active_user_count: Option<i64>,
    /// Number of users with Claude Code activity in the 7-day rolling window. Omitted from the response
    /// while the per-product breakdown is not enabled for this organization.
    pub claude_code_weekly_active_user_count: Option<i64>,
    /// Number of users with Claude Design activity on the requested day. Omitted from the response while
    /// the per-product breakdown is not enabled for this organization.
    pub claude_design_daily_active_user_count: Option<i64>,
    /// Number of users with Claude Design activity in the 30-day rolling window. Omitted from the response
    /// while the per-product breakdown is not enabled for this organization.
    pub claude_design_monthly_active_user_count: Option<i64>,
    /// Number of users with Claude Design activity in the 7-day rolling window. Omitted from the response
    /// while the per-product breakdown is not enabled for this organization.
    pub claude_design_weekly_active_user_count: Option<i64>,
    /// Number of Slack users active in Claude Tag on the requested day. Counts distinct Slack users,
    /// including users who have not linked a Claude account, so it can exceed `daily_active_user_count`
    /// and `assigned_seat_count`. Null on a day with no measured value, when Claude Tag data cannot be
    /// read for the request, and when the response is scoped to an RBAC group, because an unlinked user
    /// belongs to no group. Omitted from the response on deployments that do not offer Claude Tag reporting.
    pub claude_tag_daily_active_user_count: Option<i64>,
    /// Number of Slack users active in Claude Tag in the 28-day rolling window. Counts distinct Slack
    /// users, including users who have not linked a Claude account, so it can exceed `daily_active_user_count`
    /// and `assigned_seat_count`. Null on a day with no measured value, when Claude Tag data cannot
    /// be read for the request, and when the response is scoped to an RBAC group, because an unlinked
    /// user belongs to no group. Omitted from the response on deployments that do not offer Claude Tag reporting.
    pub claude_tag_monthly_active_user_count: Option<i64>,
    /// Number of Slack users active in Claude Tag in the 7-day rolling window. Counts distinct Slack
    /// users, including users who have not linked a Claude account, so it can exceed `daily_active_user_count`
    /// and `assigned_seat_count`. Null on a day with no measured value, when Claude Tag data cannot
    /// be read for the request, and when the response is scoped to an RBAC group, because an unlinked
    /// user belongs to no group. Omitted from the response on deployments that do not offer Claude Tag reporting.
    pub claude_tag_weekly_active_user_count: Option<i64>,
    /// Number of users with Claude in Office activity on the requested day. Omitted from the response
    /// while the per-product breakdown is not enabled for this organization.
    pub office_agent_daily_active_user_count: Option<i64>,
    /// Number of users with Claude in Office activity in the 30-day rolling window. Omitted from the
    /// response while the per-product breakdown is not enabled for this organization.
    pub office_agent_monthly_active_user_count: Option<i64>,
    /// Number of users with Claude in Office activity in the 7-day rolling window. Omitted from the
    /// response while the per-product breakdown is not enabled for this organization.
    pub office_agent_weekly_active_user_count: Option<i64>,
    /// Number of users with Claude Science activity on the requested day. Omitted from the response while
    /// the per-product breakdown is not enabled for this organization.
    pub science_daily_active_user_count: Option<i64>,
    /// Number of users with a Claude Science seat entitlement (per-seat RBAC) at the time of the daily
    /// snapshot. The funnel top; independent of the org-level Claude Science toggle. Null when the response
    /// is scoped to an RBAC group — entitlement is org-wide and has no per-group analogue. Omitted from
    /// the response while the per-product breakdown is not enabled for this organization.
    pub science_entitled_user_count: Option<i64>,
    /// Number of users with Claude Science activity in the 30-day rolling window. Omitted from the response
    /// while the per-product breakdown is not enabled for this organization.
    pub science_monthly_active_user_count: Option<i64>,
    /// Number of users with Claude Science activity in the 7-day rolling window. Omitted from the response
    /// while the per-product breakdown is not enabled for this organization.
    pub science_weekly_active_user_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// Per-skill activity data for a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsSkillActivity {
    /// List-price (rate-card) value of the member requests attributed to this skill, as a decimal string
    /// in the minor unit of `currency` (cents for USD), from Claude Code, Cowork, and Office Agent request-level
    /// attribution — the value of requests that involved the skill, not the skill's incremental cost.
    /// Unlike `estimated_overage_spend` this reflects usage value regardless of how it was funded —
    /// seat-covered usage counts — but it is undiscounted and does not tie to billed spend or the organization's
    /// spend reporting. claude.ai chat usage carries no request-level attribution and contributes nothing:
    /// the field is null on `chat` product rows and on `office_agent` product cuts dated before 2026-06-18
    /// (the Office Agent attribution data-start), and on ungrouped rows it covers the Claude Code \+
    /// Cowork \+ Office Agent share only (null when no attributable usage exists). Also null under the
    /// same conditions as `estimated_overage_spend` (spend reporting not enabled for this organization,
    /// `office_agent` product cuts before the 2026-06-18 data-start). "0" means attributable usage existed
    /// but none was attributed to this skill. Addable across days: date-range rollup mode returns the
    /// window's sum. On `group_by[]` and `filter[]` shapes both amounts can total below the ungrouped
    /// value for the same skill over the same date or range: spend attributed to a member–skill pair
    /// with no counted usage on that day is excluded from those cuts.
    #[wire(required)]
    pub attributed_list_price: Option<String>,
    /// Claude.ai activity metrics for a single skill on a given day.
    #[wire(lazy)]
    pub chat_metrics: AnalyticsSkillChatMetrics,
    /// Claude Code activity metrics for a single skill on a given day.
    #[wire(lazy)]
    pub claude_code_metrics: AnalyticsSkillClaudeCodeMetrics,
    /// Cowork activity metrics for a single skill on a given day.
    #[wire(lazy)]
    pub cowork_metrics: AnalyticsSkillCoworkMetrics,
    /// Currency for this row's monetary fields (`estimated_overage_spend` and `attributed_list_price`),
    /// as an uppercase ISO-4217 code. Always "USD" when either amount is populated; null whenever both
    /// amounts are null.
    #[wire(required)]
    pub currency: Option<String>,
    /// Number of distinct users who used the skill on the requested day, or, in date-range mode, over
    /// the requested window — recomputed as an exact distinct count over the window, never a sum of
    /// per-day values. A skill counts as used only when it is explicitly activated — the model (or the
    /// user, via the skill's slash command) invokes it, reading its instructions into context as part
    /// of that activation. Skills that are merely installed or listed as available, or whose content
    /// reaches the context without an activation (preloaded, hook-injected, or read as a plain file),
    /// are not counted.
    pub distinct_user_count: i64,
    /// Distinct accounts that enabled this skill on the requested day (claude.ai only — the skill analog
    /// of plugin `install_count`). The count is org-wide: null when enable reporting is not enabled
    /// for this organization, or when the request scopes to `user_id` / `rbac_group_id` / `product`
    /// via `group_by[]` or `filter[]` (an org-wide count would be misleading on per-cut rows). A distinct
    /// count, not an event count: summing across days double-counts members who enable the skill on
    /// more than one day, so it is also null in date-range rollup mode (`starting_date`/`ending_date`).
    #[wire(required)]
    pub enable_count: Option<i64>,
    /// Estimated overage spend attributed to this skill, as a decimal string in the minor unit of `currency`
    /// (cents for USD; "1250" is $12.50, fractional cents possible) — an allocation of each member's
    /// daily post-discount, pre-credit metered overage spend (the same cost basis as the organization's
    /// spend reporting and the Cost & Usage API, so per-skill figures are directly comparable; spend
    /// with no skill attribution — including any member-day without skill invocations — is not represented,
    /// so skill rows sum to at most those totals) across the skills the member used. Overage only: usage
    /// covered by included seat allowances bills nothing and allocates $0 here — see `attributed_list_price`
    /// for the funding-independent usage-value companion. Claude Code, Cowork, and Office Agent spend
    /// use request-level skill attribution; claude.ai chat spend is approximated proportionally to skill-invoking
    /// messages. An estimate, not a billing number — and the cost of the requests/messages that involved
    /// the skill, not the skill's incremental cost (the same request would still have cost something
    /// without the skill active). "0" means no overage spend was attributed; null when spend reporting
    /// is not enabled for this organization, on `office_agent` product cuts dated before 2026-06-18
    /// (the Office Agent attribution data-start). Addable across days: date-range rollup mode (`starting_date`/`ending_date`)
    /// returns the window's sum. With `group_by[]=user_id` each row carries the user's own attributed
    /// spend. On `group_by[]` and `filter[]` shapes both amounts can total below the ungrouped value
    /// for the same skill over the same date or range: spend attributed to a member–skill pair with
    /// no counted usage on that day is excluded from those cuts.
    #[wire(required)]
    pub estimated_overage_spend: Option<String>,
    /// Total number of times this skill was invoked on the requested day (the skill analog of plugin
    /// `invocation_count`). Unlike `distinct_user_count` — which answers '# of users' — this is the
    /// true '# of uses'. A skill counts as used only when it is explicitly activated — the model (or
    /// the user, via the skill's slash command) invokes it, reading its instructions into context as
    /// part of that activation. Skills that are merely installed or listed as available, or whose content
    /// reaches the context without an activation (preloaded, hook-injected, or read as a plain file),
    /// are not counted. Null when invocation reporting is not enabled for this organization. Sum across
    /// a date range for total uses in the window — date-range rollup mode (`starting_date`/`ending_date`)
    /// returns this sum directly.
    #[wire(required)]
    pub invocation_count: Option<i64>,
    /// Office Agent activity metrics for a single skill on a given day, broken out by Office product.
    #[wire(lazy)]
    pub office_metrics: AnalyticsSkillOfficeMetrics,
    /// ID of the plugin that the skill came from, as the Plugins API returns it. Null if that isn't known,
    /// and for Anthropic's plugins.
    #[wire(required)]
    pub plugin_id: Option<String>,
    /// Skill share status (claude.ai only): one of `private`, `organization`, or `public`. Null for skills
    /// used only in Claude Code or Office (no per-skill share-status concept) and when share-status
    /// reporting is not yet available for the organization. Filterable via `filter[]=share_status:{value}`.
    #[wire(required)]
    pub share_status: Option<AnalyticsSkillActivityShareStatus>,
    /// Human-readable display name for rows whose `skill_name` is an opaque skill id (user/organization
    /// skill types and plugin-delivered skills, whose user-defined names usage reports generally withhold).
    /// Organization-shared skills and skills delivered by the organization's own plugins (its plugin
    /// marketplaces and its library) resolve; plugin skill names are shown without their 'plugin:' prefix.
    /// The literal 'unknown' bucket row gets a fixed 'Unknown skill' label. For a member's own skill
    /// (private or personal-plugin) it is null, except when the skill's owner used it from Claude Code
    /// or Cowork in the requested period: then it shows the name that client reported at the time. Apart
    /// from that, the names of members' own skills are not disclosed to analytics-key holders. Also
    /// null for Anthropic-provided plugin skills (not resolved), for an organization skill or plugin
    /// whose name can no longer be found (for example, one since deleted), when `skill_name` is already
    /// a display name, or when display-name resolution is not enabled for this organization.
    #[wire(required)]
    pub skill_display_name: Option<String>,
    /// Name of the skill
    pub skill_name: String,
    /// Skill use recorded while members had Chat and Cowork unified (Cowork's features inside claude.ai
    /// chat) turned on, split into chat conversations and Cowork sessions. A count is null in date-range
    /// mode where it cannot be computed. Omitted from the response where Chat and Cowork unified is
    /// not available.
    #[wire(lazy)]
    pub chat_cowork_unified_metrics: Option<AnalyticsSkillChatCoworkUnifiedMetrics>,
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

/// Skill share status (claude.ai only): one of `private`, `organization`, or `public`. Null for skills
/// used only in Claude Code or Office (no per-skill share-status concept) and when share-status reporting
/// is not yet available for the organization. Filterable via `filter[]=share_status:{value}`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum AnalyticsSkillActivityShareStatus {
    /// Wire value: `organization`.
    Organization,
    /// Wire value: `private`.
    Private,
    /// Wire value: `public`.
    Public,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl AnalyticsSkillActivityShareStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Organization => "organization",
            Self::Private => "private",
            Self::Public => "public",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["organization", "private", "public"]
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
            "organization" => Some(Self::Organization),
            "private" => Some(Self::Private),
            "public" => Some(Self::Public),
            _ => None,
        }
    }
}

impl TryFrom<&str> for AnalyticsSkillActivityShareStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for AnalyticsSkillActivityShareStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for AnalyticsSkillActivityShareStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for AnalyticsSkillActivityShareStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for AnalyticsSkillActivityShareStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for AnalyticsSkillActivityShareStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// A skill's use in chat conversations recorded while members had Chat and Cowork unified turned on.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsSkillChatCoworkUnifiedChatMetrics {
    /// Same measure as `chat_metrics.distinct_conversation_skill_used_count`, for activity recorded while
    /// members had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range
    /// mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_conversation_skill_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// A skill's use in Chat and Cowork unified on one day: `chat` holds its use in chat conversations and
/// `sessions` its use in Cowork sessions.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsSkillChatCoworkUnifiedMetrics {
    /// A skill's use in chat conversations recorded while members had Chat and Cowork unified turned on.
    #[wire(lazy)]
    pub chat: AnalyticsSkillChatCoworkUnifiedChatMetrics,
    /// A skill's use in Cowork sessions recorded while members had Chat and Cowork unified turned on.
    #[wire(lazy)]
    pub sessions: AnalyticsSkillChatCoworkUnifiedSessionsMetrics,
    pub(crate) rest: Rest,
}

/// A skill's use in Cowork sessions recorded while members had Chat and Cowork unified turned on.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsSkillChatCoworkUnifiedSessionsMetrics {
    /// Same measure as `cowork_metrics.distinct_session_skill_used_count`, for activity recorded while
    /// members had Chat and Cowork unified turned on. Approximate (typical error \<2%) in date-range
    /// mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_skill_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// Claude.ai activity metrics for a single skill on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsSkillChatMetrics {
    /// Number of distinct conversations in which the skill was used. A skill counts as used only when
    /// it is explicitly activated — the model (or the user, via the skill's slash command) invokes it,
    /// reading its instructions into context as part of that activation. Skills that are merely installed
    /// or listed as available, or whose content reaches the context without an activation (preloaded,
    /// hook-injected, or read as a plain file), are not counted. Approximate (typical error \<2%) in
    /// date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_conversation_skill_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// Claude Code activity metrics for a single skill on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsSkillClaudeCodeMetrics {
    /// Number of distinct Claude Code sessions in which the skill was used. A skill counts as used only
    /// when it is explicitly activated — the model (or the user, via the skill's slash command) invokes
    /// it, reading its instructions into context as part of that activation. Skills that are merely
    /// installed or listed as available, or whose content reaches the context without an activation
    /// (preloaded, hook-injected, or read as a plain file), are not counted. Approximate (typical error
    /// \<2%) in date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_skill_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// Cowork activity metrics for a single skill on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsSkillCoworkMetrics {
    /// Number of distinct Cowork sessions in which the skill was used. A skill counts as used only when
    /// it is explicitly activated — the model (or the user, via the skill's slash command) invokes it,
    /// reading its instructions into context as part of that activation. Skills that are merely installed
    /// or listed as available, or whose content reaches the context without an activation (preloaded,
    /// hook-injected, or read as a plain file), are not counted. Approximate (typical error \<2%) in
    /// date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_skill_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// A dimension to group skill activity by.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum AnalyticsSkillGroupBy {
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

impl AnalyticsSkillGroupBy {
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

impl TryFrom<&str> for AnalyticsSkillGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for AnalyticsSkillGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for AnalyticsSkillGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for AnalyticsSkillGroupBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for AnalyticsSkillGroupBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for AnalyticsSkillGroupBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Office Agent activity metrics for a single skill on a given day, broken out by Office product.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsSkillOfficeMetrics {
    /// Office Agent activity metrics for a single skill on a given day within one Office product.
    #[wire(lazy)]
    pub excel: AnalyticsSkillOfficeProductMetrics,
    /// Office Agent activity metrics for a single skill on a given day within one Office product.
    #[wire(lazy)]
    pub outlook: AnalyticsSkillOfficeProductMetrics,
    /// Office Agent activity metrics for a single skill on a given day within one Office product.
    #[wire(lazy)]
    pub powerpoint: AnalyticsSkillOfficeProductMetrics,
    /// Office Agent activity metrics for a single skill on a given day within one Office product.
    #[wire(lazy)]
    pub word: AnalyticsSkillOfficeProductMetrics,
    pub(crate) rest: Rest,
}

/// Office Agent activity metrics for a single skill on a given day within one Office product.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsSkillOfficeProductMetrics {
    /// Number of distinct Office Agent sessions in which the skill was used. A skill counts as used only
    /// when it is explicitly activated — the model (or the user, via the skill's slash command) invokes
    /// it, reading its instructions into context as part of that activation. Skills that are merely
    /// installed or listed as available, or whose content reaches the context without an activation
    /// (preloaded, hook-injected, or read as a plain file), are not counted. Approximate (typical error
    /// \<2%) in date-range mode. Null on aggregated rows where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_skill_used_count: Option<i64>,
    pub(crate) rest: Rest,
}

/// Accepted/rejected counts for a single Claude Code tool type.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsToolActionCounts {
    /// Number of tool proposals accepted
    pub accepted_count: i64,
    /// Number of tool proposals rejected
    pub rejected_count: i64,
    pub(crate) rest: Rest,
}

/// Per-tool accepted/rejected counts for Claude Code file modification tools.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsToolActions {
    /// Accepted/rejected counts for a single Claude Code tool type.
    #[wire(lazy)]
    pub edit_tool: AnalyticsToolActionCounts,
    /// Accepted/rejected counts for a single Claude Code tool type.
    #[wire(lazy)]
    pub multi_edit_tool: AnalyticsToolActionCounts,
    /// Accepted/rejected counts for a single Claude Code tool type.
    #[wire(lazy)]
    pub notebook_edit_tool: AnalyticsToolActionCounts,
    /// Accepted/rejected counts for a single Claude Code tool type.
    #[wire(lazy)]
    pub write_tool: AnalyticsToolActionCounts,
    pub(crate) rest: Rest,
}

/// A user in the organization, identified by tagged id and email address.
///
/// On the wire: a JSON object with `"type": "user"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user")]
#[non_exhaustive]
pub struct AnalyticsUser {
    /// Tagged user identifier (e.g. `user_...`)
    pub id: String,
    /// Email address of the user
    pub email_address: String,
    pub(crate) rest: Rest,
}

/// Per-user activity data for a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct AnalyticsUserActivity {
    /// Claude.ai activity metrics for a single user on a given day.
    #[wire(lazy)]
    pub chat_metrics: AnalyticsChatMetrics,
    /// Number of the user's requests to Claude models that ran under a tag, across all products. A request
    /// in a project counts if the project has a tag. Any other request counts if its chat or session
    /// has one. A recent day's count can still grow. Null if tags aren't available to the organization,
    /// the date range is over 31 days, rows are grouped, the request filters by `rbac_group_id` or `project_id`,
    /// or the counts can't be read.
    #[wire(required)]
    pub claude_apps_tagged_request_count: Option<i64>,
    /// Claude Code activity metrics for a single user on a given day.
    #[wire(lazy)]
    pub claude_code_metrics: AnalyticsClaudeCodeMetrics,
    /// Number of completed connector file downloads by the user, into any product. File content that
    /// a connector takes or returns inside a tool call does not count, which leaves out the Google Drive,
    /// Gmail and Microsoft 365 connectors. A transfer on a day when the user had no other activity is
    /// not reported. Null if the organization has a customer-managed encryption key, on a row filtered
    /// by project, when no covered day was measured, and when the value cannot be read for the request.
    /// Counted from 2026-12-14; a date range that starts earlier covers only the days since.
    #[wire(required)]
    pub connector_file_download_count: Option<i64>,
    /// Number of completed connector file uploads by the user, from any product. File content that a
    /// connector takes or returns inside a tool call does not count, which leaves out the Google Drive,
    /// Gmail and Microsoft 365 connectors. A transfer on a day when the user had no other activity is
    /// not reported. Null if the organization has a customer-managed encryption key, on a row filtered
    /// by project, when no covered day was measured, and when the value cannot be read for the request.
    /// Counted from 2026-12-14; a date range that starts earlier covers only the days since.
    #[wire(required)]
    pub connector_file_upload_count: Option<i64>,
    /// Cowork activity metrics for a single user on a given day.
    #[wire(lazy)]
    pub cowork_metrics: AnalyticsCoworkMetrics,
    /// Claude Design activity metrics for a single user on a given day.
    #[wire(lazy)]
    pub design_metrics: AnalyticsDesignMetrics,
    /// Number of distinct active users represented by this row. Only set for grouped rollups (`group_by[]`);
    /// null for per-user rows. In date-range mode, recomputed as an exact distinct count of the group's
    /// active members over the requested window, never a sum of per-day values.
    #[wire(required)]
    pub distinct_user_count: Option<i64>,
    /// Office Agent activity metrics for a single user on a given day, broken out by Office product.
    #[wire(lazy)]
    pub office_metrics: AnalyticsOfficeMetrics,
    /// Claude Science activity metrics for a single user on a given day.
    #[wire(lazy)]
    pub science_metrics: AnalyticsScienceMetrics,
    /// The user this row describes. Null on rows aggregated across users.
    #[wire(required, lazy)]
    pub user: Option<AnalyticsUser>,
    /// Number of web searches performed
    pub web_search_count: i64,
    /// Activity recorded while the member had Chat and Cowork unified (Cowork's features inside claude.ai
    /// chat) turned on, split into `chat` (chat activity) and `sessions` (Cowork activity). Omitted from
    /// the response where Chat and Cowork unified is not available.
    #[wire(lazy)]
    pub chat_cowork_unified_metrics: Option<AnalyticsChatCoworkUnifiedMetrics>,
    /// Claude Tag activity in Slack by a user who has linked a Claude account. Activity by Slack users
    /// who have not linked an account appears only in the `/summaries` Claude Tag counts, so these rows
    /// do not add up to those counts. Omitted from the response on deployments that do not offer Claude
    /// Tag reporting.
    #[wire(lazy)]
    pub claude_tag_metrics: Option<AnalyticsClaudeTagMetrics>,
    /// Most recent UTC day (YYYY-MM-DD) on which the user had any counted activity, within the requested
    /// window: equal to the requested `date` in single-day mode, and to the latest active day from `starting_date`
    /// (inclusive) to `ending_date` (exclusive) in date-range rollup mode — never a day earlier than
    /// the window start. On filtered requests (`filter[]`) only days matching the filter count: with
    /// `filter[]=rbac_group_id:{id}` it is the last day the user was active while a member of that group,
    /// consistent with the row's other metrics. On grouped (`group_by[]`) rows it is the latest day
    /// any member of the group was active (the requested `date` in single-day mode). Omitted from the
    /// response while last-activity reporting is not enabled for this organization.
    pub last_activity_date: Option<Date>,
    /// Tagged RBAC group identifier (`rbac_group_...`), matching the spend-limits API spelling. Present
    /// only when the request grouped by `rbac_group_id`.
    pub rbac_group_id: Option<String>,
    /// Resolved RBAC group display name, alongside `rbac_group_id` when name resolution is available.
    /// Null if the group has been deleted or its name could not be resolved; `rbac_group_id` remains
    /// the stable key.
    pub rbac_group_name: Option<String>,
    pub(crate) rest: Rest,
}

/// A dimension to group user activity by.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum AnalyticsUserGroupBy {
    /// Wire value: `rbac_group_id`.
    RbacGroupId,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl AnalyticsUserGroupBy {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::RbacGroupId => "rbac_group_id",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["rbac_group_id"]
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
            "rbac_group_id" => Some(Self::RbacGroupId),
            _ => None,
        }
    }
}

impl TryFrom<&str> for AnalyticsUserGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for AnalyticsUserGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for AnalyticsUserGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for AnalyticsUserGroupBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for AnalyticsUserGroupBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for AnalyticsUserGroupBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
