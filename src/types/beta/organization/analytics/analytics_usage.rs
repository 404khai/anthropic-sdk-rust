// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The element type of the [`BetaAnalyticsUsageReportTimeBucket::results`] field.
///
/// [`BetaAnalyticsUsageReportTimeBucket::results`]: field@crate::types::beta::organization::analytics::BetaAnalyticsUsageReportTimeBucket::results
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsUsageBucketedResult {
    /// The number of input tokens for cache creation.
    #[wire(lazy)]
    pub cache_creation: BetaCacheCreation,
    /// The number of input tokens read from the cache.
    pub cache_read_input_tokens: i64,
    /// Claude Tag (Claude in Slack) spend category: `engaged` (a person addressed Claude in a channel
    /// or thread), `proactive` (Claude responded without being addressed), `scheduled` (a scheduled
    /// routine ran), `monitoring` (Claude watching a channel it was asked to monitor), or `dm` (direct
    /// messages with Claude). Populated only when `claude_tag_category` is in `group_by[]`; null for
    /// usage that is not Claude Tag. New categories may be added over time.
    #[wire(required)]
    pub claude_tag_category: Option<BetaAnalyticsClaudeTagCategory>,
    /// Slack user ID (for example `U0123ABCDEF`) of the member the Claude Tag (Claude in Slack) usage
    /// is attributed to, not a claude.ai user ID. Populated only when `claude_tag_user_id` is in `group_by[]`;
    /// null for usage that is not Claude Tag and for Claude Tag usage that is not attributed to a single
    /// user (for example `monitoring`, and `proactive` usage Claude initiated), so per-user rows can
    /// sum to less than the Claude Tag total. Cannot be combined with `group_by[]=rbac_group_id` or
    /// the `rbac_group_ids[]` filter.
    #[wire(required)]
    pub claude_tag_user_id: Option<String>,
    /// Context-window pricing tier of the usage or cost. Null unless `context_window` is in `group_by[]`;
    /// it can also be null on grouped rows with no context-window tier, such as code execution.
    #[wire(required)]
    pub context_window: Option<BetaAnalyticsContextWindow>,
    /// Inference region of the usage or cost. Null unless `inference_geo` is in `group_by[]`; it can
    /// also be null on grouped rows where the region is not set (the rows that `inference_geos[]=not_available` matches).
    #[wire(required)]
    pub inference_geo: Option<BetaInferenceGeo>,
    /// Model that produced the usage or cost, as a model name in the form the `models[]` filter accepts
    /// (for example, `claude-opus-5-5`). Null unless `model` is in `group_by[]`; it can also be null
    /// on grouped rows whose usage or cost is not attributed to a specific model, such as code execution
    /// or some flat fees.
    #[wire(required)]
    pub model: Option<String>,
    /// The number of output tokens generated.
    pub output_tokens: i64,
    /// Product surface that produced the usage or cost. Null unless product is in `group_by[]`; it can
    /// also be null on grouped rows whose usage cannot be attributed to a known surface. Values include
    /// `chat`, `claude_code`, `cowork`, `office_agent`, `claude_in_chrome`, `claude_design`, `claude-tag`,
    /// `chat_cowork_unified`, `claude_meetings`, and `science`. `claude-tag` is Claude Tag, the Claude
    /// product in Slack. `chat_cowork_unified` is Chat and Cowork unified, Cowork's features inside
    /// claude.ai chat: chat and Cowork usage by a member who has it turned on is reported under this
    /// value instead of `chat` or `cowork`. It is accepted as a filter only where Chat and Cowork unified
    /// is available. `claude_meetings` is work that Claude Meetings runs for the organization rather
    /// than for a user account. Some of that work is reported under `claude_code` instead, including
    /// work from before the organization's reports began to show `claude_meetings`. Other Claude Meetings
    /// usage, such as Claude using a member's connectors in a meeting, is reported as a member's own
    /// usage and not under `claude_meetings`. `science` is Claude Science. Use of the Claude Science
    /// plugin in chat and Cowork can be reported under `chat`, `cowork`, or `chat_cowork_unified` instead.
    /// `cc_security_autopatch` is work that Claude Security runs for the organization. Some unattributed
    /// usage is reported as "other".
    #[wire(required)]
    pub product: Option<String>,
    /// RBAC group (team) the usage is attributed to, in the public tagged `rbac_group_...` spelling
    /// — the same spelling the activity resources use for this key, so the same team has one id across
    /// resources and it round-trips as an `rbac_group_ids[]` filter value. Populated only when `rbac_group_id`
    /// is in `group_by[]`. Any-membership semantics: a user in several groups contributes their full
    /// usage to each of those groups' rows, so the named-group rows overlap and their sum can exceed
    /// the org total. A null value is the single unassigned row: users in no group on that (UTC) day.
    /// For the true org total, run the same query without `group_by[]`.
    #[wire(required)]
    pub rbac_group_id: Option<String>,
    /// Number of API requests in this row's scope. For sandbox / code-execution events, this counts execution
    /// spans rather than HTTP requests (these rows surface with `product: null`).
    #[wire(required)]
    pub requests: Option<i64>,
    /// Server-side tool usage metrics.
    #[wire(lazy)]
    pub server_tool_use: BetaAnalyticsServerToolUse,
    /// Slack channel the usage originated from. Populated only when `slack_channel_id` is in `group_by[]`;
    /// null for usage outside Slack, for some Claude Tag usage that has no channel recorded, and for
    /// usage recorded before channel attribution was enabled.
    #[wire(required)]
    pub slack_channel_id: Option<String>,
    /// Inference speed mode of the usage or cost: `fast` or `standard`. Null unless `speed` is in `group_by[]`.
    #[wire(required)]
    pub speed: Option<BetaAnalyticsUsageBucketedResultSpeed>,
    /// The number of uncached input tokens processed.
    pub uncached_input_tokens: i64,
    pub(crate) rest: Rest,
}

/// Inference speed mode of the usage or cost: `fast` or `standard`. Null unless `speed` is in `group_by[]`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsUsageBucketedResultSpeed {
    /// Wire value: `fast`.
    Fast,
    /// Wire value: `standard`.
    Standard,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsUsageBucketedResultSpeed {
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

impl TryFrom<&str> for BetaAnalyticsUsageBucketedResultSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsUsageBucketedResultSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsUsageBucketedResultSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsUsageBucketedResultSpeed {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsUsageBucketedResultSpeed {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsUsageBucketedResultSpeed {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The type of the [`BetaAnalyticsCostGroup::inference_geo`] and [`BetaAnalyticsUsageGroup::inference_geo`] fields.
///
/// [`BetaAnalyticsUsageGroup::inference_geo`]: field@crate::types::beta::organization::analytics::usage::BetaAnalyticsUsageGroup::inference_geo
/// [`BetaAnalyticsCostGroup::inference_geo`]: field@crate::types::beta::organization::analytics::cost::BetaAnalyticsCostGroup::inference_geo
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsUsageCostInferenceGeo {
    /// Wire value: `global`.
    Global,
    /// Wire value: `us`.
    Us,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsUsageCostInferenceGeo {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Global => "global",
            Self::Us => "us",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["global", "us"]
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
            "us" => Some(Self::Us),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsUsageCostInferenceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsUsageCostInferenceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsUsageCostInferenceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsUsageCostInferenceGeo {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsUsageCostInferenceGeo {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsUsageCostInferenceGeo {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Publicly documented product surfaces. `claude_tag` is Claude Tag, the Claude product in Slack. `chat_cowork_unified`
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
pub enum BetaAnalyticsUsageCostProductFilter {
    /// Wire value: `chat`.
    Chat,
    /// Wire value: `chat_cowork_unified`.
    ChatCoworkUnified,
    /// Wire value: `claude_code`.
    ClaudeCode,
    /// Wire value: `claude_console`.
    ClaudeConsole,
    /// Wire value: `claude_design`.
    ClaudeDesign,
    /// Wire value: `claude_in_chrome`.
    ClaudeInChrome,
    /// Wire value: `claude_meetings`.
    ClaudeMeetings,
    /// Wire value: `claude_tag`.
    ClaudeTag,
    /// Wire value: `cowork`.
    Cowork,
    /// Wire value: `managed_agents_api`.
    ManagedAgentsApi,
    /// Wire value: `message_batches_api`.
    MessageBatchesApi,
    /// Wire value: `messages_api`.
    MessagesApi,
    /// Wire value: `office_agent`.
    OfficeAgent,
    /// Wire value: `science`.
    Science,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsUsageCostProductFilter {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Chat => "chat",
            Self::ChatCoworkUnified => "chat_cowork_unified",
            Self::ClaudeCode => "claude_code",
            Self::ClaudeConsole => "claude_console",
            Self::ClaudeDesign => "claude_design",
            Self::ClaudeInChrome => "claude_in_chrome",
            Self::ClaudeMeetings => "claude_meetings",
            Self::ClaudeTag => "claude_tag",
            Self::Cowork => "cowork",
            Self::ManagedAgentsApi => "managed_agents_api",
            Self::MessageBatchesApi => "message_batches_api",
            Self::MessagesApi => "messages_api",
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
            "claude_code",
            "claude_console",
            "claude_design",
            "claude_in_chrome",
            "claude_meetings",
            "claude_tag",
            "cowork",
            "managed_agents_api",
            "message_batches_api",
            "messages_api",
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
            "claude_code" => Some(Self::ClaudeCode),
            "claude_console" => Some(Self::ClaudeConsole),
            "claude_design" => Some(Self::ClaudeDesign),
            "claude_in_chrome" => Some(Self::ClaudeInChrome),
            "claude_meetings" => Some(Self::ClaudeMeetings),
            "claude_tag" => Some(Self::ClaudeTag),
            "cowork" => Some(Self::Cowork),
            "managed_agents_api" => Some(Self::ManagedAgentsApi),
            "message_batches_api" => Some(Self::MessageBatchesApi),
            "messages_api" => Some(Self::MessagesApi),
            "office_agent" => Some(Self::OfficeAgent),
            "science" => Some(Self::Science),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsUsageCostProductFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsUsageCostProductFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsUsageCostProductFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsUsageCostProductFilter {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsUsageCostProductFilter {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsUsageCostProductFilter {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The `order` parameter of [`UsageListParams`] and [`CostListParams`].
///
/// [`UsageListParams`]: crate::types::beta::organization::analytics::usage::UsageListParams
/// [`CostListParams`]: crate::types::beta::organization::analytics::cost::CostListParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsUsageCostSortOrder {
    /// Wire value: `asc`.
    Asc,
    /// Wire value: `desc`.
    Desc,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsUsageCostSortOrder {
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

impl TryFrom<&str> for BetaAnalyticsUsageCostSortOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsUsageCostSortOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsUsageCostSortOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsUsageCostSortOrder {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsUsageCostSortOrder {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsUsageCostSortOrder {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaAnalyticsUsageCostSortOrder);

/// The item type of pages returned by [`UsageReport::list`].
///
/// [`UsageReport::list`]: crate::resources::beta::organization::analytics::usage_report::UsageReport::list
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsUsageReportTimeBucket {
    /// End of the time bucket (exclusive) in RFC 3339 format.
    pub ending_at: Timestamp,
    /// Rows for this time bucket. Empty when the bucket has no data; otherwise a single combined row
    /// when `group_by[]` is omitted, or one row per group (subject to the per-bucket group cap described
    /// on the `group_by[]` parameter).
    #[wire(lazy)]
    pub results: Vec<BetaAnalyticsUsageBucketedResult>,
    /// Start of the time bucket (inclusive) in RFC 3339 format.
    pub starting_at: Timestamp,
    pub(crate) rest: Rest,
}

/// The item type of pages returned by [`UserUsageReport::list`].
///
/// [`UserUsageReport::list`]: crate::resources::beta::organization::analytics::user_usage_report::UserUsageReport::list
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsUsageUsersItem {
    /// The user this row's usage or cost is attributed to. Always a `user_actor`.
    #[wire(lazy)]
    pub actor: BetaAnalyticsUsageUsersItemActor,
    /// The number of input tokens for cache creation.
    #[wire(lazy)]
    pub cache_creation: BetaCacheCreation,
    /// The number of input tokens read from the cache.
    pub cache_read_input_tokens: i64,
    /// Claude Tag (Claude in Slack) spend category: `engaged` (a person addressed Claude in a channel
    /// or thread), `proactive` (Claude responded without being addressed), `scheduled` (a scheduled
    /// routine ran), `monitoring` (Claude watching a channel it was asked to monitor), or `dm` (direct
    /// messages with Claude). Populated only when `claude_tag_category` is in `group_by[]`; null for
    /// usage that is not Claude Tag. New categories may be added over time.
    #[wire(required)]
    pub claude_tag_category: Option<BetaAnalyticsClaudeTagCategory>,
    /// Slack user ID (for example `U0123ABCDEF`) of the member the Claude Tag (Claude in Slack) usage
    /// is attributed to, not a claude.ai user ID. Populated only when `claude_tag_user_id` is in `group_by[]`;
    /// null for usage that is not Claude Tag and for Claude Tag usage that is not attributed to a single
    /// user (for example `monitoring`, and `proactive` usage Claude initiated), so per-user rows can
    /// sum to less than the Claude Tag total. Cannot be combined with `group_by[]=rbac_group_id` or
    /// the `rbac_group_ids[]` filter.
    #[wire(required)]
    pub claude_tag_user_id: Option<String>,
    /// Context-window pricing tier of the usage or cost. Null unless `context_window` is in `group_by[]`;
    /// it can also be null on grouped rows with no context-window tier, such as code execution.
    #[wire(required)]
    pub context_window: Option<BetaAnalyticsContextWindow>,
    /// End of the row's UTC time bucket (exclusive), as an RFC 3339 timestamp; equal to `starting_at`
    /// plus one `bucket_width`. Null unless `bucket_width` is set.
    #[wire(required)]
    pub ending_at: Option<Timestamp>,
    /// Inference region of the usage or cost. Null unless `inference_geo` is in `group_by[]`; it can
    /// also be null on grouped rows where the region is not set (the rows that `inference_geos[]=not_available` matches).
    #[wire(required)]
    pub inference_geo: Option<BetaInferenceGeo>,
    /// Model that produced the usage or cost, as a model name in the form the `models[]` filter accepts
    /// (for example, `claude-opus-5-5`). Null unless `model` is in `group_by[]`; it can also be null
    /// on grouped rows whose usage or cost is not attributed to a specific model, such as code execution
    /// or some flat fees.
    #[wire(required)]
    pub model: Option<String>,
    /// The number of output tokens generated.
    pub output_tokens: i64,
    /// Product surface that produced the usage or cost. Null unless product is in `group_by[]`; it can
    /// also be null on grouped rows whose usage cannot be attributed to a known surface. Values include
    /// `chat`, `claude_code`, `cowork`, `office_agent`, `claude_in_chrome`, `claude_design`, `claude-tag`,
    /// `chat_cowork_unified`, `claude_meetings`, and `science`. `claude-tag` is Claude Tag, the Claude
    /// product in Slack. `chat_cowork_unified` is Chat and Cowork unified, Cowork's features inside
    /// claude.ai chat: chat and Cowork usage by a member who has it turned on is reported under this
    /// value instead of `chat` or `cowork`. It is accepted as a filter only where Chat and Cowork unified
    /// is available. `claude_meetings` is work that Claude Meetings runs for the organization rather
    /// than for a user account. Some of that work is reported under `claude_code` instead, including
    /// work from before the organization's reports began to show `claude_meetings`. Other Claude Meetings
    /// usage, such as Claude using a member's connectors in a meeting, is reported as a member's own
    /// usage and not under `claude_meetings`. `science` is Claude Science. Use of the Claude Science
    /// plugin in chat and Cowork can be reported under `chat`, `cowork`, or `chat_cowork_unified` instead.
    /// `cc_security_autopatch` is work that Claude Security runs for the organization. Some unattributed
    /// usage is reported as "other".
    #[wire(required)]
    pub product: Option<String>,
    /// RBAC group (team) the usage is attributed to, in the public tagged `rbac_group_...` spelling
    /// — the same spelling the activity resources use for this key, so the same team has one id across
    /// resources and it round-trips as an `rbac_group_ids[]` filter value. Populated only when `rbac_group_id`
    /// is in `group_by[]`. Any-membership semantics: a user in several groups contributes their full
    /// usage to each of those groups' rows, so the named-group rows overlap and their sum can exceed
    /// the org total. A null value is the single unassigned row: users in no group on that (UTC) day.
    /// For the true org total, run the same query without `group_by[]`.
    #[wire(required)]
    pub rbac_group_id: Option<String>,
    /// Number of API requests in this row's scope. For sandbox / code-execution events, this counts execution
    /// spans rather than HTTP requests (these rows surface with `product: null`).
    #[wire(required)]
    pub requests: Option<i64>,
    /// Server-side tool usage metrics.
    #[wire(lazy)]
    pub server_tool_use: BetaAnalyticsServerToolUse,
    /// Slack channel the usage originated from. Populated only when `slack_channel_id` is in `group_by[]`;
    /// null for usage outside Slack, for some Claude Tag usage that has no channel recorded, and for
    /// usage recorded before channel attribution was enabled.
    #[wire(required)]
    pub slack_channel_id: Option<String>,
    /// Inference speed mode of the usage or cost: `fast` or `standard`. Null unless `speed` is in `group_by[]`.
    #[wire(required)]
    pub speed: Option<BetaAnalyticsUsageUsersItemSpeed>,
    /// Start of the row's UTC time bucket (inclusive), as an RFC 3339 timestamp. Null unless `bucket_width`
    /// is set; without `bucket_width`, each row aggregates the requested range with `starting_at` and
    /// `ending_at` each rounded down to the hour.
    #[wire(required)]
    pub starting_at: Option<Timestamp>,
    /// Total token count across all token types. This is the value the default `order_by` (`total_tokens`)
    /// sorts on.
    pub total_tokens: i64,
    /// The number of uncached input tokens processed.
    pub uncached_input_tokens: i64,
    pub(crate) rest: Rest,
}

/// The user this row's usage or cost is attributed to. Always a `user_actor`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaAnalyticsUsageUsersItemActor {
    /// `"type": "user_actor"`
    #[doc(alias = "user_actor")]
    #[wire("user_actor")]
    User(BetaAnalyticsUserActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaAnalyticsUsageUsersItemActor {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::User(_) => "user_actor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaAnalyticsUserActor> for BetaAnalyticsUsageUsersItemActor {
    #[inline]
    fn from(value: BetaAnalyticsUserActor) -> Self {
        Self::User(value)
    }
}

/// Inference speed mode of the usage or cost: `fast` or `standard`. Null unless `speed` is in `group_by[]`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsUsageUsersItemSpeed {
    /// Wire value: `fast`.
    Fast,
    /// Wire value: `standard`.
    Standard,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsUsageUsersItemSpeed {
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

impl TryFrom<&str> for BetaAnalyticsUsageUsersItemSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsUsageUsersItemSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsUsageUsersItemSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsUsageUsersItemSpeed {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsUsageUsersItemSpeed {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsUsageUsersItemSpeed {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
