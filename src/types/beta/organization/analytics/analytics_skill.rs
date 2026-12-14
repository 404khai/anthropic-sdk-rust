// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Per-skill activity data for a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsSkillActivity {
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
    pub chat_metrics: BetaAnalyticsSkillChatMetrics,
    /// Claude Code activity metrics for a single skill on a given day.
    #[wire(lazy)]
    pub claude_code_metrics: BetaAnalyticsSkillClaudeCodeMetrics,
    /// Cowork activity metrics for a single skill on a given day.
    #[wire(lazy)]
    pub cowork_metrics: BetaAnalyticsSkillCoworkMetrics,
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
    pub office_metrics: BetaAnalyticsSkillOfficeMetrics,
    /// ID of the plugin recorded as having delivered the skill (for example `plugin_01JyHfbRkZvD1gW7oTqXc3Ne`):
    /// the `id` that the Plugins API (`/v1/organizations/plugins`) returns for that plugin, so that
    /// a skill's usage can be matched to its plugin. The value is the same on every `group_by[]` and
    /// `filter[]` cut of the skill. In date-range rollup mode (`starting_date`/`ending_date`) it is
    /// the one ID recorded in the range, or null if more than one was. Null when `skill_name` is a name
    /// rather than an opaque skill id, when no plugin is recorded as having delivered the skill, for
    /// skills from plugins that Anthropic publishes, and when plugin IDs are not enabled for this organization.
    /// One skill's usage can be split between a row keyed by its id and a row keyed by its name, so
    /// a sum by `plugin_id` can under-count a plugin's use. The plugin may since have been deleted,
    /// so a lookup of the ID can return 404\. This is not the `plugin_id` of `/v1/organizations/analytics/plugins`,
    /// which is a `name@marketplace` identifier.
    #[wire(required)]
    pub plugin_id: Option<String>,
    /// Skill share status (claude.ai only): one of `private`, `organization`, or `public`. Null for skills
    /// used only in Claude Code or Office (no per-skill share-status concept) and when share-status
    /// reporting is not yet available for the organization. Filterable via `filter[]=share_status:{value}`.
    #[wire(required)]
    pub share_status: Option<BetaAnalyticsSkillActivityShareStatus>,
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
    pub chat_cowork_unified_metrics: Option<BetaAnalyticsSkillChatCoworkUnifiedMetrics>,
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
pub enum BetaAnalyticsSkillActivityShareStatus {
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

impl BetaAnalyticsSkillActivityShareStatus {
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

impl TryFrom<&str> for BetaAnalyticsSkillActivityShareStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsSkillActivityShareStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsSkillActivityShareStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsSkillActivityShareStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsSkillActivityShareStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsSkillActivityShareStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// A skill's use in chat conversations recorded while members had Chat and Cowork unified turned on.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsSkillChatCoworkUnifiedChatMetrics {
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
pub struct BetaAnalyticsSkillChatCoworkUnifiedMetrics {
    /// A skill's use in chat conversations recorded while members had Chat and Cowork unified turned on.
    #[wire(lazy)]
    pub chat: BetaAnalyticsSkillChatCoworkUnifiedChatMetrics,
    /// A skill's use in Cowork sessions recorded while members had Chat and Cowork unified turned on.
    #[wire(lazy)]
    pub sessions: BetaAnalyticsSkillChatCoworkUnifiedSessionsMetrics,
    pub(crate) rest: Rest,
}

/// A skill's use in Cowork sessions recorded while members had Chat and Cowork unified turned on.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsSkillChatCoworkUnifiedSessionsMetrics {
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
pub struct BetaAnalyticsSkillChatMetrics {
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
pub struct BetaAnalyticsSkillClaudeCodeMetrics {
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
pub struct BetaAnalyticsSkillCoworkMetrics {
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
pub enum BetaAnalyticsSkillGroupBy {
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

impl BetaAnalyticsSkillGroupBy {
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

impl TryFrom<&str> for BetaAnalyticsSkillGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsSkillGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsSkillGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsSkillGroupBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsSkillGroupBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsSkillGroupBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Office Agent activity metrics for a single skill on a given day, broken out by Office product.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsSkillOfficeMetrics {
    /// Office Agent activity metrics for a single skill on a given day within one Office product.
    #[wire(lazy)]
    pub excel: BetaAnalyticsSkillOfficeProductMetrics,
    /// Office Agent activity metrics for a single skill on a given day within one Office product.
    #[wire(lazy)]
    pub outlook: BetaAnalyticsSkillOfficeProductMetrics,
    /// Office Agent activity metrics for a single skill on a given day within one Office product.
    #[wire(lazy)]
    pub powerpoint: BetaAnalyticsSkillOfficeProductMetrics,
    /// Office Agent activity metrics for a single skill on a given day within one Office product.
    #[wire(lazy)]
    pub word: BetaAnalyticsSkillOfficeProductMetrics,
    pub(crate) rest: Rest,
}

/// Office Agent activity metrics for a single skill on a given day within one Office product.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsSkillOfficeProductMetrics {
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
