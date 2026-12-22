// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The element type of the [`BetaAnalyticsCostReportTimeBucket::results`] field.
///
/// [`BetaAnalyticsCostReportTimeBucket::results`]: field@crate::types::beta::organization::analytics::BetaAnalyticsCostReportTimeBucket::results
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsCostBucketedResult {
    /// Amount (post-discount, pre-credit) in fractional cents.
    pub amount: String,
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
    /// Cost component when `group_by[]=cost_type`; null otherwise (amount is the combined total).
    #[wire(required)]
    pub cost_type: Option<BetaAnalyticsCostType>,
    /// Currency code for the cost amount. Currently always `"USD"`.
    #[wire(default = "\"USD\"")]
    pub currency: String,
    /// Inference region of the usage or cost. Null unless `inference_geo` is in `group_by[]`; it can
    /// also be null on grouped rows where the region is not set (the rows that `inference_geos[]=not_available` matches).
    #[wire(required)]
    pub inference_geo: Option<BetaInferenceGeo>,
    /// List-price amount (pre-discount) in fractional cents.
    pub list_amount: String,
    /// Model that produced the usage or cost, as a model name in the form the `models[]` filter accepts
    /// (for example, `claude-opus-5-5`). Null unless `model` is in `group_by[]`; it can also be null
    /// on grouped rows whose usage or cost is not attributed to a specific model, such as code execution
    /// or some flat fees.
    #[wire(required)]
    pub model: Option<String>,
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
    /// Number of API requests in this row's scope. Null when `group_by` includes `cost_type` or `token_type`
    /// (the count has no per-component attribution; read it from the ungrouped response). For sandbox
    /// / code-execution events, this counts execution spans rather than HTTP requests (these rows surface
    /// with `product: null`).
    #[wire(required)]
    pub requests: Option<i64>,
    /// Slack channel the usage originated from. Populated only when `slack_channel_id` is in `group_by[]`;
    /// null for usage outside Slack, for some Claude Tag usage that has no channel recorded, and for
    /// usage recorded before channel attribution was enabled.
    #[wire(required)]
    pub slack_channel_id: Option<String>,
    /// Inference speed mode of the usage or cost: `fast` or `standard`. Null unless `speed` is in `group_by[]`.
    #[wire(required)]
    pub speed: Option<BetaAnalyticsCostBucketedResultSpeed>,
    /// Token type when `group_by[]=token_type` and `cost_type=tokens`; null otherwise.
    #[wire(required)]
    pub token_type: Option<BetaAnalyticsTokenType>,
    pub(crate) rest: Rest,
}

/// Inference speed mode of the usage or cost: `fast` or `standard`. Null unless `speed` is in `group_by[]`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsCostBucketedResultSpeed {
    /// Wire value: `fast`.
    Fast,
    /// Wire value: `standard`.
    Standard,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsCostBucketedResultSpeed {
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

impl TryFrom<&str> for BetaAnalyticsCostBucketedResultSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsCostBucketedResultSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsCostBucketedResultSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsCostBucketedResultSpeed {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsCostBucketedResultSpeed {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsCostBucketedResultSpeed {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The item type of pages returned by [`CostReport::list`].
///
/// [`CostReport::list`]: crate::resources::beta::organization::analytics::cost_report::CostReport::list
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsCostReportTimeBucket {
    /// End of the time bucket (exclusive) in RFC 3339 format.
    pub ending_at: Timestamp,
    /// Rows for this time bucket. Empty when the bucket has no data; otherwise a single combined row
    /// when `group_by[]` is omitted, or one row per group (subject to the per-bucket group cap described
    /// on the `group_by[]` parameter).
    #[wire(lazy)]
    pub results: Vec<BetaAnalyticsCostBucketedResult>,
    /// Start of the time bucket (inclusive) in RFC 3339 format.
    pub starting_at: Timestamp,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaAnalyticsCostUsersItem::cost_type`] and [`BetaAnalyticsCostBucketedResult::cost_type`] fields.
///
/// [`BetaAnalyticsCostBucketedResult::cost_type`]: field@crate::types::beta::organization::analytics::BetaAnalyticsCostBucketedResult::cost_type
/// [`BetaAnalyticsCostUsersItem::cost_type`]: field@crate::types::beta::organization::analytics::BetaAnalyticsCostUsersItem::cost_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsCostType {
    /// Wire value: `code_execution`.
    CodeExecution,
    /// Wire value: `tokens`.
    Tokens,
    /// Wire value: `web_search`.
    WebSearch,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsCostType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::CodeExecution => "code_execution",
            Self::Tokens => "tokens",
            Self::WebSearch => "web_search",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["code_execution", "tokens", "web_search"]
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
            "tokens" => Some(Self::Tokens),
            "web_search" => Some(Self::WebSearch),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsCostType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsCostType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsCostType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsCostType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsCostType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsCostType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The item type of pages returned by [`UserCostReport::list`].
///
/// [`UserCostReport::list`]: crate::resources::beta::organization::analytics::user_cost_report::UserCostReport::list
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsCostUsersItem {
    /// The user this row's usage or cost is attributed to. Always a `user_actor`.
    #[wire(lazy)]
    pub actor: BetaAnalyticsCostUsersItemActor,
    /// Amount (post-discount, pre-credit) in fractional cents (minor units).
    pub amount: String,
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
    /// Cost component breakdown; null when returning the combined total.
    #[wire(required)]
    pub cost_type: Option<BetaAnalyticsCostType>,
    /// Currency code for the cost amount. Currently always `"USD"`.
    #[wire(default = "\"USD\"")]
    pub currency: String,
    /// End of the row's UTC time bucket (exclusive), as an RFC 3339 timestamp; equal to `starting_at`
    /// plus one `bucket_width`. Null unless `bucket_width` is set.
    #[wire(required)]
    pub ending_at: Option<Timestamp>,
    /// Inference region of the usage or cost. Null unless `inference_geo` is in `group_by[]`; it can
    /// also be null on grouped rows where the region is not set (the rows that `inference_geos[]=not_available` matches).
    #[wire(required)]
    pub inference_geo: Option<BetaInferenceGeo>,
    /// List-price amount (pre-discount) in fractional cents.
    pub list_amount: String,
    /// Model that produced the usage or cost, as a model name in the form the `models[]` filter accepts
    /// (for example, `claude-opus-5-5`). Null unless `model` is in `group_by[]`; it can also be null
    /// on grouped rows whose usage or cost is not attributed to a specific model, such as code execution
    /// or some flat fees.
    #[wire(required)]
    pub model: Option<String>,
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
    /// Number of API requests in this row's scope. Null when `group_by` includes `cost_type` or `token_type`
    /// (the count has no per-component attribution; read it from the ungrouped response). For sandbox
    /// / code-execution events, this counts execution spans rather than HTTP requests (these rows surface
    /// with `product: null`).
    #[wire(required)]
    pub requests: Option<i64>,
    /// Slack channel the usage originated from. Populated only when `slack_channel_id` is in `group_by[]`;
    /// null for usage outside Slack, for some Claude Tag usage that has no channel recorded, and for
    /// usage recorded before channel attribution was enabled.
    #[wire(required)]
    pub slack_channel_id: Option<String>,
    /// Inference speed mode of the usage or cost: `fast` or `standard`. Null unless `speed` is in `group_by[]`.
    #[wire(required)]
    pub speed: Option<BetaAnalyticsCostUsersItemSpeed>,
    /// Start of the row's UTC time bucket (inclusive), as an RFC 3339 timestamp. Null unless `bucket_width`
    /// is set; without `bucket_width`, each row aggregates the requested range with `starting_at` and
    /// `ending_at` each rounded down to the hour.
    #[wire(required)]
    pub starting_at: Option<Timestamp>,
    /// Token type when `cost_type` is `tokens`; null otherwise.
    #[wire(required)]
    pub token_type: Option<BetaAnalyticsTokenType>,
    pub(crate) rest: Rest,
}

/// The user this row's usage or cost is attributed to. Always a `user_actor`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaAnalyticsCostUsersItemActor {
    /// `"type": "user_actor"`
    #[doc(alias = "user_actor")]
    #[wire("user_actor")]
    User(BetaAnalyticsUserActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaAnalyticsCostUsersItemActor {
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

impl From<BetaAnalyticsUserActor> for BetaAnalyticsCostUsersItemActor {
    #[inline]
    fn from(value: BetaAnalyticsUserActor) -> Self {
        Self::User(value)
    }
}

/// Inference speed mode of the usage or cost: `fast` or `standard`. Null unless `speed` is in `group_by[]`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsCostUsersItemSpeed {
    /// Wire value: `fast`.
    Fast,
    /// Wire value: `standard`.
    Standard,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsCostUsersItemSpeed {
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

impl TryFrom<&str> for BetaAnalyticsCostUsersItemSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsCostUsersItemSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsCostUsersItemSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsCostUsersItemSpeed {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsCostUsersItemSpeed {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsCostUsersItemSpeed {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
