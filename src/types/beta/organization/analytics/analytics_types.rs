// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaAnalyticsActor::Api`] variant.
///
/// On the wire: a JSON object with `"type": "api_actor"`.
///
/// [`BetaAnalyticsActor::Api`]: variant@crate::types::beta::organization::analytics::BetaAnalyticsActor::Api
#[derive(Clone, Object)]
#[wire(reply, tag = "api_actor")]
#[non_exhaustive]
pub struct BetaAnalyticsApiActor {
    /// Tagged API key ID.
    pub api_key_id: String,
    pub(crate) rest: Rest,
}

/// The element type of the `context_windows` parameter of [`UsageListParams`], [`CostListParams`], and
/// 4 other params structs.
///
/// Also the type of the [`BetaAnalyticsCostUsersItem::context_window`], [`BetaAnalyticsUsageUsersItem::context_window`],
/// and 4 other `context_window` fields.
///
/// [`UsageListParams`]: crate::types::beta::organization::analytics::usage::UsageListParams
/// [`CostListParams`]: crate::types::beta::organization::analytics::cost::CostListParams
/// [`BetaAnalyticsCostUsersItem::context_window`]: field@crate::types::beta::organization::analytics::BetaAnalyticsCostUsersItem::context_window
/// [`BetaAnalyticsUsageUsersItem::context_window`]: field@crate::types::beta::organization::analytics::BetaAnalyticsUsageUsersItem::context_window
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsContextWindow {
    /// Wire value: `0-200k`.
    From0To200k,
    /// Wire value: `200k-1M`.
    From200kTo1M,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsContextWindow {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::From0To200k => "0-200k",
            Self::From200kTo1M => "200k-1M",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["0-200k", "200k-1M"]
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
            "0-200k" => Some(Self::From0To200k),
            "200k-1M" => Some(Self::From200kTo1M),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsContextWindow {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsContextWindow {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsContextWindow {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsContextWindow {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsContextWindow {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsContextWindow {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Core Claude Code activity metrics for a single user on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsCoreCodeMetrics {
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
    pub lines_of_code: BetaAnalyticsLinesOfCode,
    /// Number of pull requests created via Claude Code
    pub pull_request_count: i64,
    pub(crate) rest: Rest,
}

/// Cowork activity metrics for a single user on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsCoworkMetrics {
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
pub struct BetaAnalyticsDesignMetrics {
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

/// The type of the [`BetaAnalyticsCostGroup::cost_type`] field.
///
/// [`BetaAnalyticsCostGroup::cost_type`]: field@crate::types::beta::organization::analytics::cost::BetaAnalyticsCostGroup::cost_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsGroupedCostType {
    /// Wire value: `code_execution`.
    CodeExecution,
    /// Wire value: `session_usage`.
    SessionUsage,
    /// Wire value: `tokens`.
    Tokens,
    /// Wire value: `web_search`.
    WebSearch,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsGroupedCostType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::CodeExecution => "code_execution",
            Self::SessionUsage => "session_usage",
            Self::Tokens => "tokens",
            Self::WebSearch => "web_search",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["code_execution", "session_usage", "tokens", "web_search"]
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
            "code_execution" => Some(Self::CodeExecution),
            "session_usage" => Some(Self::SessionUsage),
            "tokens" => Some(Self::Tokens),
            "web_search" => Some(Self::WebSearch),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsGroupedCostType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsGroupedCostType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsGroupedCostType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsGroupedCostType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsGroupedCostType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsGroupedCostType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The element type of the `inference_geos` parameter of [`UsageListParams`], [`CostListParams`], and
/// 4 other params structs.
///
/// [`UsageListParams`]: crate::types::beta::organization::analytics::usage::UsageListParams
/// [`CostListParams`]: crate::types::beta::organization::analytics::cost::CostListParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsInferenceGeoFilter {
    /// Wire value: `global`.
    Global,
    /// Wire value: `not_available`.
    NotAvailable,
    /// Wire value: `us`.
    Us,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsInferenceGeoFilter {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Global => "global",
            Self::NotAvailable => "not_available",
            Self::Us => "us",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["global", "not_available", "us"]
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
            "global" => Some(Self::Global),
            "not_available" => Some(Self::NotAvailable),
            "us" => Some(Self::Us),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsInferenceGeoFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsInferenceGeoFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsInferenceGeoFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsInferenceGeoFilter {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsInferenceGeoFilter {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsInferenceGeoFilter {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Lines of code added and removed via Claude Code.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsLinesOfCode {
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
pub struct BetaAnalyticsOfficeMetrics {
    /// Office Agent activity metrics for a single user on a given day within one Office product.
    #[wire(lazy)]
    pub excel: BetaAnalyticsOfficeProductMetrics,
    /// Office Agent activity metrics for a single user on a given day within one Office product.
    #[wire(lazy)]
    pub outlook: BetaAnalyticsOfficeProductMetrics,
    /// Office Agent activity metrics for a single user on a given day within one Office product.
    #[wire(lazy)]
    pub powerpoint: BetaAnalyticsOfficeProductMetrics,
    /// Office Agent activity metrics for a single user on a given day within one Office product.
    #[wire(lazy)]
    pub word: BetaAnalyticsOfficeProductMetrics,
    pub(crate) rest: Rest,
}

/// Office Agent activity metrics for a single user on a given day within one Office product.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsOfficeProductMetrics {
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
pub enum BetaAnalyticsOrder {
    /// Wire value: `asc`.
    Asc,
    /// Wire value: `desc`.
    Desc,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsOrder {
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

impl TryFrom<&str> for BetaAnalyticsOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsOrder {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsOrder {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsOrder {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaAnalyticsOrder);

/// Publicly documented product surfaces. `claude-tag` is Claude Tag, the Claude product in Slack. `chat_cowork_unified`
/// is Chat and Cowork unified, Cowork's features inside claude.ai chat: chat and Cowork usage by a member
/// who has it turned on is reported under this value instead of `chat` or `cowork`. It is accepted as
/// a filter only where Chat and Cowork unified is available. `claude_meetings` is work that Claude Meetings
/// runs for the organization rather than for a user account. Some of that work is reported under `claude_code`
/// instead, including work from before the organization's reports began to show `claude_meetings`. Other
/// Claude Meetings usage, such as Claude using a member's connectors in a meeting, is reported as a
/// member's own usage and not under `claude_meetings`. `science` is Claude Science. Use of the Claude
/// Science plugin in chat and Cowork can be reported under `chat`, `cowork`, or `chat_cowork_unified` instead.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsProductFilter {
    /// Wire value: `chat`.
    Chat,
    /// Wire value: `chat_cowork_unified`.
    ChatCoworkUnified,
    /// Wire value: `claude-tag`.
    ClaudeTag,
    /// Wire value: `claude_code`.
    ClaudeCode,
    /// Wire value: `claude_design`.
    ClaudeDesign,
    /// Wire value: `claude_in_chrome`.
    ClaudeInChrome,
    /// Wire value: `claude_meetings`.
    ClaudeMeetings,
    /// Wire value: `cowork`.
    Cowork,
    /// Wire value: `office_agent`.
    OfficeAgent,
    /// Wire value: `science`.
    Science,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsProductFilter {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Chat => "chat",
            Self::ChatCoworkUnified => "chat_cowork_unified",
            Self::ClaudeTag => "claude-tag",
            Self::ClaudeCode => "claude_code",
            Self::ClaudeDesign => "claude_design",
            Self::ClaudeInChrome => "claude_in_chrome",
            Self::ClaudeMeetings => "claude_meetings",
            Self::Cowork => "cowork",
            Self::OfficeAgent => "office_agent",
            Self::Science => "science",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "chat",
            "chat_cowork_unified",
            "claude-tag",
            "claude_code",
            "claude_design",
            "claude_in_chrome",
            "claude_meetings",
            "cowork",
            "office_agent",
            "science",
        ]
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
            "chat" => Some(Self::Chat),
            "chat_cowork_unified" => Some(Self::ChatCoworkUnified),
            "claude-tag" => Some(Self::ClaudeTag),
            "claude_code" => Some(Self::ClaudeCode),
            "claude_design" => Some(Self::ClaudeDesign),
            "claude_in_chrome" => Some(Self::ClaudeInChrome),
            "claude_meetings" => Some(Self::ClaudeMeetings),
            "cowork" => Some(Self::Cowork),
            "office_agent" => Some(Self::OfficeAgent),
            "science" => Some(Self::Science),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsProductFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsProductFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsProductFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsProductFilter {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsProductFilter {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsProductFilter {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaAnalyticsActor::User`] variant.
///
/// On the wire: a JSON object with `"type": "user_actor"`.
///
/// [`BetaAnalyticsActor::User`]: variant@crate::types::beta::organization::analytics::BetaAnalyticsActor::User
#[derive(Clone, Object)]
#[wire(reply, tag = "user_actor")]
#[non_exhaustive]
pub struct BetaAnalyticsReportUserActor {
    /// True when the account has been deleted, or when the user is no longer a member of the organization
    /// or its associated organizations (for example, their membership was removed or they were deprovisioned
    /// via your identity provider). `email_address` and `name` follow the rules described on those fields.
    /// The `user_id` is still populated for reconciliation.
    pub deleted: bool,
    /// The user's current email address, including for most users who are no longer members of the organization.
    /// Null when the account has been deleted and for system-minted service accounts. Can also be withheld
    /// (null) for a user who is no longer a member.
    #[wire(required)]
    pub email_address: Option<String>,
    /// The user's current full name. `"Deleted User"` when the account has been deleted, or when the
    /// user is no longer a member and the organization hides removed users' names. Otherwise null when
    /// the user has not set one, or when `email_address` is withheld.
    #[wire(required)]
    pub name: Option<String>,
    /// Tagged user ID.
    pub user_id: String,
    pub(crate) rest: Rest,
}

/// Claude Science activity metrics for a single user on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsScienceMetrics {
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

/// The type of the [`BetaAnalyticsUsageUsersItem::server_tool_use`], [`BetaAnalyticsUsageMetrics::server_tool_use`],
/// and [`BetaAnalyticsUsageBucketedResult::server_tool_use`] fields.
///
/// [`BetaAnalyticsUsageBucketedResult::server_tool_use`]: field@crate::types::beta::organization::analytics::BetaAnalyticsUsageBucketedResult::server_tool_use
/// [`BetaAnalyticsUsageUsersItem::server_tool_use`]: field@crate::types::beta::organization::analytics::BetaAnalyticsUsageUsersItem::server_tool_use
/// [`BetaAnalyticsUsageMetrics::server_tool_use`]: field@crate::types::beta::organization::analytics::usage::BetaAnalyticsUsageMetrics::server_tool_use
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsServerToolUse {
    /// The number of web search requests made.
    pub web_search_requests: i64,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaAnalyticsActor::ServiceAccount`] variant.
///
/// On the wire: a JSON object with `"type": "service_account_actor"`.
///
/// [`BetaAnalyticsActor::ServiceAccount`]: variant@crate::types::beta::organization::analytics::BetaAnalyticsActor::ServiceAccount
#[derive(Clone, Object)]
#[wire(reply, tag = "service_account_actor")]
#[non_exhaustive]
pub struct BetaAnalyticsServiceAccountActor {
    /// Tagged service account ID.
    pub service_account_id: String,
    pub(crate) rest: Rest,
}

/// The element type of the `service_tiers` parameter of [`UsageListParams`] and [`CostListParams`].
///
/// Also the type of the [`BetaAnalyticsCostGroup::service_tier`] and [`BetaAnalyticsUsageGroup::service_tier`] fields.
///
/// [`UsageListParams`]: crate::types::beta::organization::analytics::usage::UsageListParams
/// [`CostListParams`]: crate::types::beta::organization::analytics::cost::CostListParams
/// [`BetaAnalyticsUsageGroup::service_tier`]: field@crate::types::beta::organization::analytics::usage::BetaAnalyticsUsageGroup::service_tier
/// [`BetaAnalyticsCostGroup::service_tier`]: field@crate::types::beta::organization::analytics::cost::BetaAnalyticsCostGroup::service_tier
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsServiceTier {
    /// Wire value: `batch`.
    Batch,
    /// Wire value: `flex`.
    Flex,
    /// Wire value: `flex_discount`.
    FlexDiscount,
    /// Wire value: `priority`.
    Priority,
    /// Wire value: `priority_on_demand`.
    PriorityOnDemand,
    /// Wire value: `standard`.
    Standard,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsServiceTier {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Batch => "batch",
            Self::Flex => "flex",
            Self::FlexDiscount => "flex_discount",
            Self::Priority => "priority",
            Self::PriorityOnDemand => "priority_on_demand",
            Self::Standard => "standard",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "batch",
            "flex",
            "flex_discount",
            "priority",
            "priority_on_demand",
            "standard",
        ]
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
            "batch" => Some(Self::Batch),
            "flex" => Some(Self::Flex),
            "flex_discount" => Some(Self::FlexDiscount),
            "priority" => Some(Self::Priority),
            "priority_on_demand" => Some(Self::PriorityOnDemand),
            "standard" => Some(Self::Standard),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsServiceTier {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsServiceTier {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsServiceTier {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsServiceTier {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsServiceTier {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsServiceTier {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Per-day entry in the /summaries response.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsSingleDayActivitySummary {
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

/// The element type of the `speeds` parameter of [`UsageListParams`] and [`CostListParams`].
///
/// Also the type of the [`BetaAnalyticsCostGroup::speed`] and [`BetaAnalyticsUsageGroup::speed`] fields.
///
/// [`UsageListParams`]: crate::types::beta::organization::analytics::usage::UsageListParams
/// [`CostListParams`]: crate::types::beta::organization::analytics::cost::CostListParams
/// [`BetaAnalyticsUsageGroup::speed`]: field@crate::types::beta::organization::analytics::usage::BetaAnalyticsUsageGroup::speed
/// [`BetaAnalyticsCostGroup::speed`]: field@crate::types::beta::organization::analytics::cost::BetaAnalyticsCostGroup::speed
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsSpeed {
    /// Wire value: `fast`.
    Fast,
    /// Wire value: `standard`.
    Standard,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsSpeed {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Fast => "fast",
            Self::Standard => "standard",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["fast", "standard"]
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
            "fast" => Some(Self::Fast),
            "standard" => Some(Self::Standard),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsSpeed {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsSpeed {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsSpeed {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The `time_bucket_width` parameter of [`UsageListParams`] and [`CostListParams`].
///
/// [`UsageListParams`]: crate::types::beta::organization::analytics::usage::UsageListParams
/// [`CostListParams`]: crate::types::beta::organization::analytics::cost::CostListParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsTimeBucketWidth {
    /// Wire value: `1d`.
    Day,
    /// Wire value: `1h`.
    Hour,
    /// Wire value: `1m`.
    Minute,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsTimeBucketWidth {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Day => "1d",
            Self::Hour => "1h",
            Self::Minute => "1m",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["1d", "1h", "1m"]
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
            "1d" => Some(Self::Day),
            "1h" => Some(Self::Hour),
            "1m" => Some(Self::Minute),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsTimeBucketWidth {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsTimeBucketWidth {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsTimeBucketWidth {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsTimeBucketWidth {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsTimeBucketWidth {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsTimeBucketWidth {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaAnalyticsTimeBucketWidth);

/// The type of the [`BetaAnalyticsCostUsersItem::token_type`], [`BetaAnalyticsCostGroup::token_type`],
/// and [`BetaAnalyticsCostBucketedResult::token_type`] fields.
///
/// [`BetaAnalyticsCostBucketedResult::token_type`]: field@crate::types::beta::organization::analytics::BetaAnalyticsCostBucketedResult::token_type
/// [`BetaAnalyticsCostUsersItem::token_type`]: field@crate::types::beta::organization::analytics::BetaAnalyticsCostUsersItem::token_type
/// [`BetaAnalyticsCostGroup::token_type`]: field@crate::types::beta::organization::analytics::cost::BetaAnalyticsCostGroup::token_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsTokenType {
    /// Wire value: `cache_creation.ephemeral_1h_input_tokens`.
    CacheCreationEphemeral1hInputTokens,
    /// Wire value: `cache_creation.ephemeral_5m_input_tokens`.
    CacheCreationEphemeral5mInputTokens,
    /// Wire value: `cache_read_input_tokens`.
    CacheReadInputTokens,
    /// Wire value: `output_tokens`.
    OutputTokens,
    /// Wire value: `uncached_input_tokens`.
    UncachedInputTokens,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsTokenType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::CacheCreationEphemeral1hInputTokens => "cache_creation.ephemeral_1h_input_tokens",
            Self::CacheCreationEphemeral5mInputTokens => "cache_creation.ephemeral_5m_input_tokens",
            Self::CacheReadInputTokens => "cache_read_input_tokens",
            Self::OutputTokens => "output_tokens",
            Self::UncachedInputTokens => "uncached_input_tokens",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "cache_creation.ephemeral_1h_input_tokens",
            "cache_creation.ephemeral_5m_input_tokens",
            "cache_read_input_tokens",
            "output_tokens",
            "uncached_input_tokens",
        ]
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
            "cache_creation.ephemeral_1h_input_tokens" => {
                Some(Self::CacheCreationEphemeral1hInputTokens)
            }
            "cache_creation.ephemeral_5m_input_tokens" => {
                Some(Self::CacheCreationEphemeral5mInputTokens)
            }
            "cache_read_input_tokens" => Some(Self::CacheReadInputTokens),
            "output_tokens" => Some(Self::OutputTokens),
            "uncached_input_tokens" => Some(Self::UncachedInputTokens),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsTokenType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsTokenType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsTokenType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsTokenType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsTokenType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsTokenType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Accepted/rejected counts for a single Claude Code tool type.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsToolActionCounts {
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
pub struct BetaAnalyticsToolActions {
    /// Accepted/rejected counts for a single Claude Code tool type.
    #[wire(lazy)]
    pub edit_tool: BetaAnalyticsToolActionCounts,
    /// Accepted/rejected counts for a single Claude Code tool type.
    #[wire(lazy)]
    pub multi_edit_tool: BetaAnalyticsToolActionCounts,
    /// Accepted/rejected counts for a single Claude Code tool type.
    #[wire(lazy)]
    pub notebook_edit_tool: BetaAnalyticsToolActionCounts,
    /// Accepted/rejected counts for a single Claude Code tool type.
    #[wire(lazy)]
    pub write_tool: BetaAnalyticsToolActionCounts,
    pub(crate) rest: Rest,
}
