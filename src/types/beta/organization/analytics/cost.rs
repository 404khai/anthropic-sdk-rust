// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{collections::BTreeMap, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownValue, UnknownVariant,
        beta::{
            AnthropicBeta,
            organization::analytics::{
                BetaAnalyticsActor, BetaAnalyticsActorType, BetaAnalyticsClaudeTagCategory,
                BetaAnalyticsContextWindow, BetaAnalyticsGroupedCostType,
                BetaAnalyticsInferenceGeoFilter, BetaAnalyticsServiceTier, BetaAnalyticsSpeed,
                BetaAnalyticsTimeBucketWidth, BetaAnalyticsTokenType,
                BetaAnalyticsUsageCostInferenceGeo, BetaAnalyticsUsageCostProductFilter,
                BetaAnalyticsUsageCostSortOrder,
            },
        },
    },
    wire::{Rest, Wire},
};

/// The dimension values one cost row is broken out by, including `cost_type` and `token_type`.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsCostGroup {
    /// The identity the usage is attributed to: the user if one is attributed, else the service account,
    /// else the federated (cloud-platform) identity, else the API key. Populated only when `actor` is
    /// in `group_by[]`; null for usage with no attributable identity, and for users' and federated identities'
    /// usage when the reader is a member who can see only some workspaces. Distinct identities the server
    /// cannot render also read null, each as its own row.
    #[wire(required, lazy)]
    pub actor: Option<BetaAnalyticsActor>,
    /// Kind of identity the usage is attributed to; matches `actor.type` when `actor` is set. Populated
    /// only when `actor_type` is in `group_by[]`.
    #[wire(required)]
    pub actor_type: Option<BetaAnalyticsActorType>,
    /// Claude Managed Agents agent whose session incurred the usage. Populated only when `agent_id` is
    /// in `group_by[]`; null for usage outside a managed session.
    #[wire(required)]
    pub agent_id: Option<String>,
    /// API key that authenticated the requests, as a tagged API key ID, whichever identity `actor` resolves
    /// to. Populated only when `api_key_id` is in `group_by[]`; null for usage not authenticated by
    /// an API key.
    #[wire(required)]
    pub api_key_id: Option<String>,
    /// claude.ai Project the usage ran in, as its Project ID (for example `claude_proj_...` or `chan_...`),
    /// never the Project name. Claude Enterprise organizations only: where the organization can't use
    /// this dimension, a request that groups or filters by it gets a 400\. Null unless `claude_project_id`
    /// is in `group_by[]`; also null for usage outside a Project, for products that do not record a Project,
    /// for most usage from before Project IDs were captured, and for some usage that had no Project assigned
    /// when it ran. Grouping by it cannot be combined with `group_by[]=rbac_group_id` or the `rbac_group_ids[]`
    /// filter. Grouped only by it, by Project tags, or by both (on `/cost`, `cost_type` and `token_type`
    /// don't count as other dimensions), the date range may span at most 3 days with `time_bucket_width`
    /// "1h" and at most 6 hours with "1m"; a parent organization's API key can group by it only with
    /// daily buckets or none, and can't group by a Project tag. Grouping by it or a Project tag with
    /// any other dimension needs daily buckets or none, an `ending_at`, and a date range of at most 3
    /// days; a parent organization's API key can't group that way.
    #[wire(required)]
    pub claude_project_id: Option<String>,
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
    pub cost_type: Option<BetaAnalyticsGroupedCostType>,
    /// Deployment that started the Claude Managed Agents session. Populated only when `deployment_id`
    /// is in `group_by[]`; null for usage outside a managed session and for sessions no deployment started.
    #[wire(required)]
    pub deployment_id: Option<String>,
    /// Claude Managed Agents environment the session ran in. Populated only when `environment_id` is
    /// in `group_by[]`; null for usage outside a managed session.
    #[wire(required)]
    pub environment_id: Option<String>,
    /// Inference region of the usage or cost. Null unless `inference_geo` is in `group_by[]`; it can
    /// also be null on grouped rows where the region is not set (the rows that `inference_geos[]=not_available` matches).
    #[wire(required)]
    pub inference_geo: Option<BetaAnalyticsUsageCostInferenceGeo>,
    /// Model that produced the usage or cost, as a model name in the form the `models[]` filter accepts
    /// (for example, `claude-opus-5-5`). Null unless `model` is in `group_by[]`; it can also be null
    /// on grouped rows whose usage or cost is not attributed to a specific model, such as code execution
    /// or some flat fees.
    #[wire(required)]
    pub model: Option<String>,
    /// UUID of the child organization the usage belongs to, on a parent organization's report across
    /// its children. Null unless `organization_id` is in `group_by[]`.
    #[wire(required)]
    pub organization_id: Option<String>,
    /// Product surface that produced the usage or cost. Null unless product is in `group_by[]`; it can
    /// also be null on grouped rows whose usage cannot be attributed to a known surface. Values include
    /// `chat`, `claude_code`, `cowork`, `office_agent`, `claude_in_chrome`, `claude_design`, `claude_tag`,
    /// `chat_cowork_unified`, `claude_meetings`, and `science`. `claude_tag` is Claude Tag, the Claude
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
    /// Service tier the usage was served at. Populated only when `service_tier` is in `group_by[]`;
    /// null for usage with no service tier (for example, code execution).
    #[wire(required)]
    pub service_tier: Option<BetaAnalyticsServiceTier>,
    /// Claude Managed Agents session that incurred the usage. Populated only when `session_id` is in
    /// `group_by[]`; null for usage outside a managed session.
    #[wire(required)]
    pub session_id: Option<String>,
    /// Slack channel the usage originated from. Populated only when `slack_channel_id` is in `group_by[]`;
    /// null for usage outside Slack, for some Claude Tag usage that has no channel recorded, and for
    /// usage recorded before channel attribution was enabled.
    #[wire(required)]
    pub slack_channel_id: Option<String>,
    /// Inference speed mode of the usage or cost: `fast` or `standard`. Null unless `speed` is in `group_by[]`.
    #[wire(required)]
    pub speed: Option<BetaAnalyticsSpeed>,
    /// The row's value for each tag in `group_by[]`, under its namespace, as in `{"claude_project": {"cost_code": "CC4410"}}`.
    /// A value is null for usage with no value for that key. Keys match ignoring case, so a row's key
    /// can differ in case from the key you sent. Under `claude_apps`, a value that isn't one of the
    /// key's values shows as `anthropic:unknown:<id>`, where `<id>` is the value's ID, or as `anthropic:unknown`
    /// if it has no ID. You can filter on these labels. Null unless a tag is in `group_by[]`.
    #[wire(required)]
    pub tags: Option<BTreeMap<String, BTreeMap<String, Option<String>>>>,
    /// Token type when `cost_type` is `tokens`; null otherwise.
    #[wire(required)]
    pub token_type: Option<BetaAnalyticsTokenType>,
    /// User profile the usage was attributed to, as a tagged `uprof_` ID. Populated only when `user_profile_id`
    /// is in `group_by[]`; null for usage that named no profile.
    #[wire(required)]
    pub user_profile_id: Option<String>,
    /// Workspace the usage occurred in, as a tagged workspace ID, including a Claude Platform organization's
    /// default workspace. Populated only when `workspace_id` is in `group_by[]`; null for usage in a
    /// Claude Enterprise organization's default workspace, which is its only workspace.
    #[wire(required)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`CostListGroupByItem::AnalyticsCostGroupBy`] variant.
///
/// [`CostListGroupByItem::AnalyticsCostGroupBy`]: variant@crate::types::beta::organization::analytics::cost::CostListGroupByItem::AnalyticsCostGroupBy
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsCostGroupBy {
    /// Wire value: `actor`.
    Actor,
    /// Wire value: `actor_type`.
    ActorType,
    /// Wire value: `agent_id`.
    AgentId,
    /// Wire value: `api_key_id`.
    ApiKeyId,
    /// Wire value: `claude_project_id`.
    ClaudeProjectId,
    /// Wire value: `claude_tag_category`.
    ClaudeTagCategory,
    /// Wire value: `claude_tag_user_id`.
    ClaudeTagUserId,
    /// Wire value: `context_window`.
    ContextWindow,
    /// Wire value: `cost_type`.
    CostType,
    /// Wire value: `deployment_id`.
    DeploymentId,
    /// Wire value: `environment_id`.
    EnvironmentId,
    /// Wire value: `inference_geo`.
    InferenceGeo,
    /// Wire value: `model`.
    Model,
    /// Wire value: `organization_id`.
    OrganizationId,
    /// Wire value: `product`.
    Product,
    /// Wire value: `rbac_group_id`.
    RbacGroupId,
    /// Wire value: `service_tier`.
    ServiceTier,
    /// Wire value: `session_id`.
    SessionId,
    /// Wire value: `slack_channel_id`.
    SlackChannelId,
    /// Wire value: `speed`.
    Speed,
    /// Wire value: `token_type`.
    TokenType,
    /// Wire value: `user_profile_id`.
    UserProfileId,
    /// Wire value: `workspace_id`.
    WorkspaceId,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsCostGroupBy {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Actor => "actor",
            Self::ActorType => "actor_type",
            Self::AgentId => "agent_id",
            Self::ApiKeyId => "api_key_id",
            Self::ClaudeProjectId => "claude_project_id",
            Self::ClaudeTagCategory => "claude_tag_category",
            Self::ClaudeTagUserId => "claude_tag_user_id",
            Self::ContextWindow => "context_window",
            Self::CostType => "cost_type",
            Self::DeploymentId => "deployment_id",
            Self::EnvironmentId => "environment_id",
            Self::InferenceGeo => "inference_geo",
            Self::Model => "model",
            Self::OrganizationId => "organization_id",
            Self::Product => "product",
            Self::RbacGroupId => "rbac_group_id",
            Self::ServiceTier => "service_tier",
            Self::SessionId => "session_id",
            Self::SlackChannelId => "slack_channel_id",
            Self::Speed => "speed",
            Self::TokenType => "token_type",
            Self::UserProfileId => "user_profile_id",
            Self::WorkspaceId => "workspace_id",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "actor",
            "actor_type",
            "agent_id",
            "api_key_id",
            "claude_project_id",
            "claude_tag_category",
            "claude_tag_user_id",
            "context_window",
            "cost_type",
            "deployment_id",
            "environment_id",
            "inference_geo",
            "model",
            "organization_id",
            "product",
            "rbac_group_id",
            "service_tier",
            "session_id",
            "slack_channel_id",
            "speed",
            "token_type",
            "user_profile_id",
            "workspace_id",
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
            "actor" => Some(Self::Actor),
            "actor_type" => Some(Self::ActorType),
            "agent_id" => Some(Self::AgentId),
            "api_key_id" => Some(Self::ApiKeyId),
            "claude_project_id" => Some(Self::ClaudeProjectId),
            "claude_tag_category" => Some(Self::ClaudeTagCategory),
            "claude_tag_user_id" => Some(Self::ClaudeTagUserId),
            "context_window" => Some(Self::ContextWindow),
            "cost_type" => Some(Self::CostType),
            "deployment_id" => Some(Self::DeploymentId),
            "environment_id" => Some(Self::EnvironmentId),
            "inference_geo" => Some(Self::InferenceGeo),
            "model" => Some(Self::Model),
            "organization_id" => Some(Self::OrganizationId),
            "product" => Some(Self::Product),
            "rbac_group_id" => Some(Self::RbacGroupId),
            "service_tier" => Some(Self::ServiceTier),
            "session_id" => Some(Self::SessionId),
            "slack_channel_id" => Some(Self::SlackChannelId),
            "speed" => Some(Self::Speed),
            "token_type" => Some(Self::TokenType),
            "user_profile_id" => Some(Self::UserProfileId),
            "workspace_id" => Some(Self::WorkspaceId),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsCostGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsCostGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsCostGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsCostGroupBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsCostGroupBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsCostGroupBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The item type of pages returned by [`Cost::list`].
///
/// [`Cost::list`]: crate::resources::beta::organization::analytics::cost::Cost::list
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsCostItem {
    /// Cost for this row.
    #[wire(lazy)]
    pub cost: BetaAnalyticsCostMetrics,
    /// End of the period this row covers (exclusive), as an RFC 3339 UTC timestamp: the end of the row's
    /// time bucket when a time-bucket width is set; otherwise the requested `ending_at` (or, when omitted,
    /// the earlier of now and `starting_at` plus 31 days) rounded down to the hour, because without
    /// a time bucket the report covers whole hours.
    pub ending_at: Timestamp,
    /// The dimension values this row's cost is broken out by.
    #[wire(lazy)]
    pub group: BetaAnalyticsCostGroup,
    /// Start of the period this row covers (inclusive), as an RFC 3339 UTC timestamp: the start of the
    /// row's time bucket when a time-bucket width is set, otherwise the requested `starting_at` rounded
    /// down to the hour.
    pub starting_at: Timestamp,
    pub(crate) rest: Rest,
}

/// The cost of one row.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsCostMetrics {
    /// Amount (post-discount, pre-credit) in fractional cents (minor units).
    pub amount: String,
    /// Currency code for the cost amount. Currently always `"USD"`.
    #[wire(default = "\"USD\"")]
    pub currency: String,
    /// List-price amount (pre-discount) in fractional cents.
    pub list_amount: String,
    /// Number of API requests in this row's scope. Null when `group_by` includes `cost_type` or `token_type`
    /// (the count has no per-component attribution; read it from the ungrouped response). For sandbox
    /// / code-execution events, this counts execution spans rather than HTTP requests (these rows surface
    /// with `product: null`).
    #[wire(required)]
    pub requests: Option<i64>,
    pub(crate) rest: Rest,
}

/// The `order_by` parameter of [`CostListParams`].
///
/// [`CostListParams`]: crate::types::beta::organization::analytics::cost::CostListParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsCostOrderBy {
    /// Wire value: `amount`.
    Amount,
    /// Wire value: `list_amount`.
    ListAmount,
    /// Wire value: `time`.
    Time,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsCostOrderBy {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Amount => "amount",
            Self::ListAmount => "list_amount",
            Self::Time => "time",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["amount", "list_amount", "time"]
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
            "amount" => Some(Self::Amount),
            "list_amount" => Some(Self::ListAmount),
            "time" => Some(Self::Time),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsCostOrderBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsCostOrderBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsCostOrderBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsCostOrderBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsCostOrderBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsCostOrderBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaAnalyticsCostOrderBy);

/// The element type of the `group_by` parameter of [`CostListParams`].
///
/// [`CostListParams`]: crate::types::beta::organization::analytics::cost::CostListParams
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum CostListGroupByItem {
    /// A JSON string.
    AnalyticsCostGroupBy(BetaAnalyticsCostGroupBy),
    /// A JSON string.
    String(String),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl CostListGroupByItem {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }
}

impl From<String> for CostListGroupByItem {
    #[inline]
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for CostListGroupByItem {
    #[inline]
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}

impl From<&String> for CostListGroupByItem {
    #[inline]
    fn from(value: &String) -> Self {
        Self::String(value.into())
    }
}

impl From<BetaAnalyticsCostGroupBy> for CostListGroupByItem {
    #[inline]
    fn from(value: BetaAnalyticsCostGroupBy) -> Self {
        Self::AnalyticsCostGroupBy(value)
    }
}

impl TryFrom<Value> for CostListGroupByItem {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// Filters by tag value. `tags[claude_project][cost_code][]=CC4410` matches the tags of the claude.ai
/// Project the usage ran in. `tags[claude_apps][cost_code][]=CC4410` matches the value that `tags.claude_apps[cost_code]`
/// shows in `group_by[]`. Values for one key combine with OR, and different keys combine with AND. An
/// empty value matches usage with no value for that key. A request may hold at most 20 values across
/// all keys. A filter's keys and values are part of the URL, so they can appear in request logs. For
/// a parent organization's API key, or where the organization can't use these tags, a request with this
/// filter gets a 400\.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct CostListTags {
    /// The `claude_apps` field.
    pub claude_apps: Option<BTreeMap<String, Vec<String>>>,
    /// The `claude_project` field.
    pub claude_project: Option<BTreeMap<String, Vec<String>>>,
    pub(crate) rest: Rest,
}

impl CostListTags {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`claude_apps`](field@Self::claude_apps).
    #[must_use]
    pub fn claude_apps(
        mut self,
        value: impl crate::IntoOption<BTreeMap<String, Vec<String>>>,
    ) -> Self {
        self.claude_apps = value.into_option();
        self
    }

    /// Sets [`claude_project`](field@Self::claude_project).
    #[must_use]
    pub fn claude_project(
        mut self,
        value: impl crate::IntoOption<BTreeMap<String, Vec<String>>>,
    ) -> Self {
        self.claude_project = value.into_option();
        self
    }
}

crate::optional::values!(CostListTags);

/// Parameters for [`Cost::list`](crate::resources::beta::organization::analytics::cost::Cost::list).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CostListParams {
    /// Start of range, inclusive. RFC 3339 tz-aware. Must be no earlier than 2026-01-01T00:00:00Z and,
    /// on the first page, on a UTC day no more than 456 days before the current UTC day.
    ///
    /// Sent as the `starting_at` query parameter.
    pub starting_at: Timestamp,
    /// Filter to usage attributed to specific identities, by tagged ID: a `user_...`, `svac_...` (service
    /// account), or `apikey_...` ID. An `apikey_` entry matches only usage attributed to the key itself,
    /// not usage on that key attributed to a user or service account (use `api_key_ids[]` for every request
    /// a key authenticated). Federated identities have no tagged ID; select them with `actor_types[]`.
    /// Use `group_by[]=actor` to break out per-identity values.
    ///
    /// Sent as the `actor_ids[]` query parameter, once for each item.
    pub actor_ids: Option<Vec<String>>,
    /// Filter to usage attributed to specific kinds of identity. Use `group_by[]=actor_type` to break
    /// out per-kind values.
    ///
    /// Sent as the `actor_types[]` query parameter, once for each item.
    pub actor_types: Option<Vec<BetaAnalyticsActorType>>,
    /// Filter to usage incurred by sessions of specific Claude Managed Agents agents. Use `group_by[]=agent_id`
    /// to break out per-agent values.
    ///
    /// Sent as the `agent_ids[]` query parameter, once for each item.
    pub agent_ids: Option<Vec<String>>,
    /// Filter to usage authenticated by specific API keys, by tagged API key ID (`apikey_...`), whichever
    /// identity the usage is attributed to. Include an empty entry (`api_key_ids[]=`) to also match usage
    /// that no API key authenticated. Use `group_by[]=api_key_id` to break out per-key values; usage
    /// without a key has a null `api_key_id`.
    ///
    /// Sent as the `api_key_ids[]` query parameter, once for each item.
    pub api_key_ids: Option<Vec<String>>,
    /// Filter to usage in specific claude.ai Projects, by Project ID (for example `claude_proj_...` or
    /// `chan_...`), matched exactly. Usage outside a Project never matches. Use `group_by[]=claude_project_id`
    /// to break out per-Project values.
    ///
    /// Sent as the `claude_project_ids[]` query parameter, once for each item.
    pub claude_project_ids: Option<Vec<String>>,
    /// Filter to Claude Tag (Claude in Slack) usage in specific spend categories. Usage with no category
    /// never matches. Use `group_by[]=claude_tag_category` to break out per-category values.
    ///
    /// Sent as the `claude_tag_categories[]` query parameter, once for each item.
    pub claude_tag_categories: Option<Vec<BetaAnalyticsClaudeTagCategory>>,
    /// Filter to Claude Tag (Claude in Slack) usage attributed to specific Slack users, by Slack user
    /// ID (for example `U0123ABCDEF`), not claude.ai user ID. Usage that is not Claude Tag, and Claude
    /// Tag usage not attributed to a single user, never matches. Use `group_by[]=claude_tag_user_id`
    /// to break out per-user values.
    ///
    /// Sent as the `claude_tag_user_ids[]` query parameter, once for each item.
    pub claude_tag_user_ids: Option<Vec<String>>,
    /// Filter to specific context-window pricing tiers. Use `group_by[]=context_window` to break out
    /// per-tier values.
    ///
    /// Sent as the `context_windows[]` query parameter, once for each item.
    pub context_windows: Option<Vec<BetaAnalyticsContextWindow>>,
    /// Filter to usage incurred by Claude Managed Agents sessions that specific deployments started.
    /// Use `group_by[]=deployment_id` to break out per-deployment values.
    ///
    /// Sent as the `deployment_ids[]` query parameter, once for each item.
    pub deployment_ids: Option<Vec<String>>,
    /// End of range, exclusive. Required when `time_bucket_width` is set. Without `time_bucket_width`,
    /// defaults to the earlier of now and `starting_at` \+ 31 days. The range may span at most 31 days.
    /// With `claude_project_id` or a tag in `group_by[]`, the limit can be lower and `ending_at` can
    /// be required: see the `claude_project_id` row field and `group_by[]`. A `starting_at` or `ending_at`
    /// in the last second of a minute, such as 23:59:59, counts as the start of the next minute.
    ///
    /// Sent as the `ending_at` query parameter.
    pub ending_at: Option<Timestamp>,
    /// Filter to usage incurred by Claude Managed Agents sessions that ran in specific environments.
    /// Use `group_by[]=environment_id` to break out per-environment values.
    ///
    /// Sent as the `environment_ids[]` query parameter, once for each item.
    pub environment_ids: Option<Vec<String>>,
    /// If true, omit rows whose `actor` is a `user_actor` with `deleted: true`. Requires `group_by[]=actor`.
    /// Rows for other actor types, and rows whose `actor` is null, are always kept. A page may contain
    /// fewer than `limit` rows; use `has_more` and `next_page` to paginate as usual.
    ///
    /// Sent as the `exclude_deleted_users` query parameter.
    pub exclude_deleted_users: Option<bool>,
    /// Dimensions to break cost out by (at most 5, not counting `cost_type` and `token_type`): one row
    /// per combination of their values with cost in the range (and per time bucket, when `time_bucket_width`
    /// is set), every combination returned across pages rather than a capped top set. `cost_type` and
    /// `token_type` do not count toward `limit`: `cost_type` returns one row per cost component (tokens,
    /// web search, code execution, and `session_usage`, Claude Managed Agents session time); `token_type`
    /// returns one row per token type, each with `cost_type: "tokens"`; combining both returns the per-token-type
    /// rows plus the web-search, code-execution and session-usage rows. When omitted, a single row aggregates
    /// the whole range. Also takes up to 5 claude.ai Project tags, as `tags.claude_project[<key>]`,
    /// such as `tags.claude_project[cost_code]`; these don't count toward the 5 dimensions. `tags.claude_apps[<key>]`
    /// tags work the same way, and the two kinds share the limit of 5\. A `tags.claude_apps[<key>]` tag
    /// shows the chat or session's value for usage with no `claude_project_id`, and otherwise the Project's
    /// value. If the Project has no value for the key, it's null. A value set on a chat or session while
    /// it's in that Project may or may not count. With `time_bucket_width` "1h" or "1m", `group_by[]`
    /// takes only 1 tag. Grouping by a tag has the date-range limits given on the `claude_project_id`
    /// row field, and cannot be combined with `group_by[]=rbac_group_id` or the `rbac_group_ids[]` filter.
    /// For those date-range limits, one `tags.claude_apps[<key>]` key counts as grouping by Project.
    /// Beside `claude_project_id`, it needs daily buckets or none. Beside a Project tag or another `tags.claude_apps[<key>]`
    /// key, it counts as another dimension for those limits, though not toward the 5 dimensions. For
    /// a parent organization's API key, or where the organization can't use these tags, a request that
    /// groups by one gets a 400\.
    ///
    /// Sent as the `group_by[]` query parameter, once for each item.
    pub group_by: Option<Vec<CostListGroupByItem>>,
    /// Filter to specific inference regions. `not_available` matches rows where the region is unset.
    /// Use `group_by[]=inference_geo` to break out per-region values.
    ///
    /// Sent as the `inference_geos[]` query parameter, once for each item.
    pub inference_geos: Option<Vec<BetaAnalyticsInferenceGeoFilter>>,
    /// Number of rows per page (1-1000, default 20). `cost_type`/`token_type` fan-out rows (cost endpoint
    /// only) do not count toward this limit, so `data` can exceed it.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Models to include. Defaults to all models. Use `group_by[]=model` to break out per-model values.
    ///
    /// Sent as the `models[]` query parameter, once for each item.
    pub models: Option<Vec<String>>,
    /// Sort direction of the `order_by` metric, or of the time buckets when `order_by` is `time` and
    /// `time_bucket_width` is set. Defaults to `desc`.
    ///
    /// Sent as the `order` query parameter.
    pub order: Option<BetaAnalyticsUsageCostSortOrder>,
    /// Row order. A metric ranks rows by that metric in the `order` direction. `time` orders rows by
    /// time bucket in the `order` direction (newest first by default) and, within a bucket, by `amount`,
    /// highest first. `time` takes effect only with `time_bucket_width`; without it, `time` is the same
    /// as `amount`. Defaults to `amount`.
    ///
    /// Sent as the `order_by` query parameter.
    pub order_by: Option<BetaAnalyticsCostOrderBy>,
    /// Filter a parent organization's report to specific child organizations, by organization UUID or
    /// `org_` ID; an ID that is not one of its child organizations matches nothing. The report leaves
    /// out child organizations with HIPAA readiness enabled, and naming one returns a 400 error. Requires
    /// an API key created at the parent organization level. Use `group_by[]=organization_id` to break
    /// out per-organization values.
    ///
    /// Sent as the `organization_ids[]` query parameter, once for each item.
    pub organization_ids: Option<Vec<String>>,
    /// Opaque cursor from a previous response's `next_page` field.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Product surfaces to include. Defaults to all products.
    ///
    /// Sent as the `products[]` query parameter, once for each item.
    pub products: Option<Vec<BetaAnalyticsUsageCostProductFilter>>,
    /// Filter to usage attributed to specific RBAC groups. Accepts tagged RBAC group IDs (`rbac_group_...`)
    /// or bare group UUIDs. A row matches when the user belonged to any of the listed groups on the (UTC)
    /// day the usage occurred; usage with no group attribution never matches.
    ///
    /// Sent as the `rbac_group_ids[]` query parameter, once for each item.
    pub rbac_group_ids: Option<Vec<String>>,
    /// Filter to specific service tiers. Use `group_by[]=service_tier` to break out per-tier values.
    ///
    /// Sent as the `service_tiers[]` query parameter, once for each item.
    pub service_tiers: Option<Vec<BetaAnalyticsServiceTier>>,
    /// Filter to usage incurred by specific Claude Managed Agents sessions, by tagged session ID (`sesn_...`).
    /// Use `group_by[]=session_id` to break out per-session values.
    ///
    /// Sent as the `session_ids[]` query parameter, once for each item.
    pub session_ids: Option<Vec<String>>,
    /// Filter to usage originating from specific Slack channels. Use `group_by[]=slack_channel_id` to
    /// break out per-channel values.
    ///
    /// Sent as the `slack_channel_ids[]` query parameter, once for each item.
    pub slack_channel_ids: Option<Vec<String>>,
    /// Filter to fast or standard inference mode. Use `group_by[]=speed` to break out per-mode values.
    ///
    /// Sent as the `speeds[]` query parameter, once for each item.
    pub speeds: Option<Vec<BetaAnalyticsSpeed>>,
    /// Filters by tag value. `tags[claude_project][cost_code][]=CC4410` matches the tags of the claude.ai
    /// Project the usage ran in. `tags[claude_apps][cost_code][]=CC4410` matches the value that `tags.claude_apps[cost_code]`
    /// shows in `group_by[]`. Values for one key combine with OR, and different keys combine with AND.
    /// An empty value matches usage with no value for that key. A request may hold at most 20 values
    /// across all keys. A filter's keys and values are part of the URL, so they can appear in request
    /// logs. For a parent organization's API key, or where the organization can't use these tags, a
    /// request with this filter gets a 400\.
    ///
    /// Sent as the `tags` query parameter.
    pub tags: Option<CostListTags>,
    /// Time-bucket granularity. When set, rows are returned per time bucket (one per bucket and dimension
    /// combination with usage) and each row's `starting_at` and `ending_at` are that bucket's bounds;
    /// the time bucket counts toward `limit`. `ending_at` is required when `time_bucket_width` is set,
    /// and with `time_bucket_width="1m"` the range may span at most 24 hours, or 6 hours when `group_by[]`
    /// has `claude_project_id` or a tag. When omitted, each row aggregates the requested range with `starting_at`
    /// and `ending_at` each rounded down to the hour.
    ///
    /// Sent as the `time_bucket_width` query parameter.
    pub time_bucket_width: Option<BetaAnalyticsTimeBucketWidth>,
    /// Filter to usage attributed to specific user profiles, by tagged user profile ID (`uprof_...`).
    /// Use `group_by[]=user_profile_id` to break out per-profile values.
    ///
    /// Sent as the `user_profile_ids[]` query parameter, once for each item.
    pub user_profile_ids: Option<Vec<String>>,
    /// Filter to usage in specific workspaces, by tagged workspace ID (`wrkspc_...`). Use `group_by[]=workspace_id`
    /// to break out per-workspace values.
    ///
    /// Sent as the `workspace_ids[]` query parameter, once for each item.
    pub workspace_ids: Option<Vec<String>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `analytics-usage-cost-2026-08-24`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl CostListParams {
    /// Filter to usage attributed to specific identities, by tagged ID: a `user_...`, `svac_...` (service
    /// account), or `apikey_...` ID. An `apikey_` entry matches only usage attributed to the key itself,
    /// not usage on that key attributed to a user or service account (use `api_key_ids[]` for every request
    /// a key authenticated). Federated identities have no tagged ID; select them with `actor_types[]`.
    /// Use `group_by[]=actor` to break out per-identity values.
    #[must_use]
    pub fn actor_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.actor_ids = value.into_option();
        self
    }

    /// Filter to usage attributed to specific kinds of identity. Use `group_by[]=actor_type` to break
    /// out per-kind values.
    #[must_use]
    pub fn actor_types(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsActorType>>,
    ) -> Self {
        self.actor_types = value.into_option();
        self
    }

    /// Filter to usage incurred by sessions of specific Claude Managed Agents agents. Use `group_by[]=agent_id`
    /// to break out per-agent values.
    #[must_use]
    pub fn agent_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.agent_ids = value.into_option();
        self
    }

    /// Filter to usage authenticated by specific API keys, by tagged API key ID (`apikey_...`), whichever
    /// identity the usage is attributed to. Include an empty entry (`api_key_ids[]=`) to also match usage
    /// that no API key authenticated. Use `group_by[]=api_key_id` to break out per-key values; usage
    /// without a key has a null `api_key_id`.
    #[must_use]
    pub fn api_key_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.api_key_ids = value.into_option();
        self
    }

    /// Filter to usage in specific claude.ai Projects, by Project ID (for example `claude_proj_...` or
    /// `chan_...`), matched exactly. Usage outside a Project never matches. Use `group_by[]=claude_project_id`
    /// to break out per-Project values.
    #[must_use]
    pub fn claude_project_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.claude_project_ids = value.into_option();
        self
    }

    /// Filter to Claude Tag (Claude in Slack) usage in specific spend categories. Usage with no category
    /// never matches. Use `group_by[]=claude_tag_category` to break out per-category values.
    #[must_use]
    pub fn claude_tag_categories(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsClaudeTagCategory>>,
    ) -> Self {
        self.claude_tag_categories = value.into_option();
        self
    }

    /// Filter to Claude Tag (Claude in Slack) usage attributed to specific Slack users, by Slack user
    /// ID (for example `U0123ABCDEF`), not claude.ai user ID. Usage that is not Claude Tag, and Claude
    /// Tag usage not attributed to a single user, never matches. Use `group_by[]=claude_tag_user_id`
    /// to break out per-user values.
    #[must_use]
    pub fn claude_tag_user_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.claude_tag_user_ids = value.into_option();
        self
    }

    /// Filter to specific context-window pricing tiers. Use `group_by[]=context_window` to break out
    /// per-tier values.
    #[must_use]
    pub fn context_windows(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsContextWindow>>,
    ) -> Self {
        self.context_windows = value.into_option();
        self
    }

    /// Filter to usage incurred by Claude Managed Agents sessions that specific deployments started.
    /// Use `group_by[]=deployment_id` to break out per-deployment values.
    #[must_use]
    pub fn deployment_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.deployment_ids = value.into_option();
        self
    }

    /// End of range, exclusive. Required when `time_bucket_width` is set. Without `time_bucket_width`,
    /// defaults to the earlier of now and `starting_at` \+ 31 days. The range may span at most 31 days.
    /// With `claude_project_id` or a tag in `group_by[]`, the limit can be lower and `ending_at` can
    /// be required: see the `claude_project_id` row field and `group_by[]`. A `starting_at` or `ending_at`
    /// in the last second of a minute, such as 23:59:59, counts as the start of the next minute.
    #[must_use]
    pub fn ending_at(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.ending_at = value.into_option();
        self
    }

    /// Filter to usage incurred by Claude Managed Agents sessions that ran in specific environments.
    /// Use `group_by[]=environment_id` to break out per-environment values.
    #[must_use]
    pub fn environment_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.environment_ids = value.into_option();
        self
    }

    /// If true, omit rows whose `actor` is a `user_actor` with `deleted: true`. Requires `group_by[]=actor`.
    /// Rows for other actor types, and rows whose `actor` is null, are always kept. A page may contain
    /// fewer than `limit` rows; use `has_more` and `next_page` to paginate as usual.
    #[must_use]
    pub fn exclude_deleted_users(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.exclude_deleted_users = value.into_option();
        self
    }

    /// Dimensions to break cost out by (at most 5, not counting `cost_type` and `token_type`): one row
    /// per combination of their values with cost in the range (and per time bucket, when `time_bucket_width`
    /// is set), every combination returned across pages rather than a capped top set. `cost_type` and
    /// `token_type` do not count toward `limit`: `cost_type` returns one row per cost component (tokens,
    /// web search, code execution, and `session_usage`, Claude Managed Agents session time); `token_type`
    /// returns one row per token type, each with `cost_type: "tokens"`; combining both returns the per-token-type
    /// rows plus the web-search, code-execution and session-usage rows. When omitted, a single row aggregates
    /// the whole range. Also takes up to 5 claude.ai Project tags, as `tags.claude_project[<key>]`,
    /// such as `tags.claude_project[cost_code]`; these don't count toward the 5 dimensions. `tags.claude_apps[<key>]`
    /// tags work the same way, and the two kinds share the limit of 5\. A `tags.claude_apps[<key>]` tag
    /// shows the chat or session's value for usage with no `claude_project_id`, and otherwise the Project's
    /// value. If the Project has no value for the key, it's null. A value set on a chat or session while
    /// it's in that Project may or may not count. With `time_bucket_width` "1h" or "1m", `group_by[]`
    /// takes only 1 tag. Grouping by a tag has the date-range limits given on the `claude_project_id`
    /// row field, and cannot be combined with `group_by[]=rbac_group_id` or the `rbac_group_ids[]` filter.
    /// For those date-range limits, one `tags.claude_apps[<key>]` key counts as grouping by Project.
    /// Beside `claude_project_id`, it needs daily buckets or none. Beside a Project tag or another `tags.claude_apps[<key>]`
    /// key, it counts as another dimension for those limits, though not toward the 5 dimensions. For
    /// a parent organization's API key, or where the organization can't use these tags, a request that
    /// groups by one gets a 400\.
    #[must_use]
    pub fn group_by(mut self, value: impl crate::IntoOption<Vec<CostListGroupByItem>>) -> Self {
        self.group_by = value.into_option();
        self
    }

    /// Filter to specific inference regions. `not_available` matches rows where the region is unset.
    /// Use `group_by[]=inference_geo` to break out per-region values.
    #[must_use]
    pub fn inference_geos(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsInferenceGeoFilter>>,
    ) -> Self {
        self.inference_geos = value.into_option();
        self
    }

    /// Number of rows per page (1-1000, default 20). `cost_type`/`token_type` fan-out rows (cost endpoint
    /// only) do not count toward this limit, so `data` can exceed it.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Models to include. Defaults to all models. Use `group_by[]=model` to break out per-model values.
    #[must_use]
    pub fn models(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.models = value.into_option();
        self
    }

    /// Sort direction of the `order_by` metric, or of the time buckets when `order_by` is `time` and
    /// `time_bucket_width` is set. Defaults to `desc`.
    #[must_use]
    pub fn order(mut self, value: impl crate::IntoOption<BetaAnalyticsUsageCostSortOrder>) -> Self {
        self.order = value.into_option();
        self
    }

    /// Row order. A metric ranks rows by that metric in the `order` direction. `time` orders rows by
    /// time bucket in the `order` direction (newest first by default) and, within a bucket, by `amount`,
    /// highest first. `time` takes effect only with `time_bucket_width`; without it, `time` is the same
    /// as `amount`. Defaults to `amount`.
    #[must_use]
    pub fn order_by(mut self, value: impl crate::IntoOption<BetaAnalyticsCostOrderBy>) -> Self {
        self.order_by = value.into_option();
        self
    }

    /// Filter a parent organization's report to specific child organizations, by organization UUID or
    /// `org_` ID; an ID that is not one of its child organizations matches nothing. The report leaves
    /// out child organizations with HIPAA readiness enabled, and naming one returns a 400 error. Requires
    /// an API key created at the parent organization level. Use `group_by[]=organization_id` to break
    /// out per-organization values.
    #[must_use]
    pub fn organization_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.organization_ids = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page` field.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Product surfaces to include. Defaults to all products.
    #[must_use]
    pub fn products(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsUsageCostProductFilter>>,
    ) -> Self {
        self.products = value.into_option();
        self
    }

    /// Filter to usage attributed to specific RBAC groups. Accepts tagged RBAC group IDs (`rbac_group_...`)
    /// or bare group UUIDs. A row matches when the user belonged to any of the listed groups on the (UTC)
    /// day the usage occurred; usage with no group attribution never matches.
    #[must_use]
    pub fn rbac_group_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.rbac_group_ids = value.into_option();
        self
    }

    /// Filter to specific service tiers. Use `group_by[]=service_tier` to break out per-tier values.
    #[must_use]
    pub fn service_tiers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsServiceTier>>,
    ) -> Self {
        self.service_tiers = value.into_option();
        self
    }

    /// Filter to usage incurred by specific Claude Managed Agents sessions, by tagged session ID (`sesn_...`).
    /// Use `group_by[]=session_id` to break out per-session values.
    #[must_use]
    pub fn session_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.session_ids = value.into_option();
        self
    }

    /// Filter to usage originating from specific Slack channels. Use `group_by[]=slack_channel_id` to
    /// break out per-channel values.
    #[must_use]
    pub fn slack_channel_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.slack_channel_ids = value.into_option();
        self
    }

    /// Filter to fast or standard inference mode. Use `group_by[]=speed` to break out per-mode values.
    #[must_use]
    pub fn speeds(mut self, value: impl crate::IntoOption<Vec<BetaAnalyticsSpeed>>) -> Self {
        self.speeds = value.into_option();
        self
    }

    /// Filters by tag value. `tags[claude_project][cost_code][]=CC4410` matches the tags of the claude.ai
    /// Project the usage ran in. `tags[claude_apps][cost_code][]=CC4410` matches the value that `tags.claude_apps[cost_code]`
    /// shows in `group_by[]`. Values for one key combine with OR, and different keys combine with AND.
    /// An empty value matches usage with no value for that key. A request may hold at most 20 values
    /// across all keys. A filter's keys and values are part of the URL, so they can appear in request
    /// logs. For a parent organization's API key, or where the organization can't use these tags, a
    /// request with this filter gets a 400\.
    #[must_use]
    pub fn tags(mut self, value: impl crate::IntoOption<CostListTags>) -> Self {
        self.tags = value.into_option();
        self
    }

    /// Time-bucket granularity. When set, rows are returned per time bucket (one per bucket and dimension
    /// combination with usage) and each row's `starting_at` and `ending_at` are that bucket's bounds;
    /// the time bucket counts toward `limit`. `ending_at` is required when `time_bucket_width` is set,
    /// and with `time_bucket_width="1m"` the range may span at most 24 hours, or 6 hours when `group_by[]`
    /// has `claude_project_id` or a tag. When omitted, each row aggregates the requested range with `starting_at`
    /// and `ending_at` each rounded down to the hour.
    #[must_use]
    pub fn time_bucket_width(
        mut self,
        value: impl crate::IntoOption<BetaAnalyticsTimeBucketWidth>,
    ) -> Self {
        self.time_bucket_width = value.into_option();
        self
    }

    /// Filter to usage attributed to specific user profiles, by tagged user profile ID (`uprof_...`).
    /// Use `group_by[]=user_profile_id` to break out per-profile values.
    #[must_use]
    pub fn user_profile_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.user_profile_ids = value.into_option();
        self
    }

    /// Filter to usage in specific workspaces, by tagged workspace ID (`wrkspc_...`). Use `group_by[]=workspace_id`
    /// to break out per-workspace values.
    #[must_use]
    pub fn workspace_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.workspace_ids = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `analytics-usage-cost-2026-08-24`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`actor_ids`](field@Self::actor_ids).
    #[must_use]
    pub fn add_actor_id(mut self, value: impl Into<String>) -> Self {
        self.actor_ids.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`actor_types`](field@Self::actor_types).
    #[must_use]
    pub fn add_actor_type(mut self, value: impl Into<BetaAnalyticsActorType>) -> Self {
        self.actor_types.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`agent_ids`](field@Self::agent_ids).
    #[must_use]
    pub fn add_agent_id(mut self, value: impl Into<String>) -> Self {
        self.agent_ids.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`api_key_ids`](field@Self::api_key_ids).
    #[must_use]
    pub fn add_api_key_id(mut self, value: impl Into<String>) -> Self {
        self.api_key_ids.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`claude_project_ids`](field@Self::claude_project_ids).
    #[must_use]
    pub fn add_claude_project_id(mut self, value: impl Into<String>) -> Self {
        self.claude_project_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`claude_tag_categories`](field@Self::claude_tag_categories).
    #[must_use]
    pub fn add_claude_tag_category(
        mut self,
        value: impl Into<BetaAnalyticsClaudeTagCategory>,
    ) -> Self {
        self.claude_tag_categories
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`claude_tag_user_ids`](field@Self::claude_tag_user_ids).
    #[must_use]
    pub fn add_claude_tag_user_id(mut self, value: impl Into<String>) -> Self {
        self.claude_tag_user_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`context_windows`](field@Self::context_windows).
    #[must_use]
    pub fn add_context_window(mut self, value: impl Into<BetaAnalyticsContextWindow>) -> Self {
        self.context_windows
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`deployment_ids`](field@Self::deployment_ids).
    #[must_use]
    pub fn add_deployment_id(mut self, value: impl Into<String>) -> Self {
        self.deployment_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`environment_ids`](field@Self::environment_ids).
    #[must_use]
    pub fn add_environment_id(mut self, value: impl Into<String>) -> Self {
        self.environment_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`group_by`](field@Self::group_by).
    #[must_use]
    pub fn add_group_by(mut self, value: impl Into<CostListGroupByItem>) -> Self {
        self.group_by.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`inference_geos`](field@Self::inference_geos).
    #[must_use]
    pub fn add_inference_geo(mut self, value: impl Into<BetaAnalyticsInferenceGeoFilter>) -> Self {
        self.inference_geos
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`models`](field@Self::models).
    #[must_use]
    pub fn add_model(mut self, value: impl Into<String>) -> Self {
        self.models.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`organization_ids`](field@Self::organization_ids).
    #[must_use]
    pub fn add_organization_id(mut self, value: impl Into<String>) -> Self {
        self.organization_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`products`](field@Self::products).
    #[must_use]
    pub fn add_product(mut self, value: impl Into<BetaAnalyticsUsageCostProductFilter>) -> Self {
        self.products.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`rbac_group_ids`](field@Self::rbac_group_ids).
    #[must_use]
    pub fn add_rbac_group_id(mut self, value: impl Into<String>) -> Self {
        self.rbac_group_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`service_tiers`](field@Self::service_tiers).
    #[must_use]
    pub fn add_service_tier(mut self, value: impl Into<BetaAnalyticsServiceTier>) -> Self {
        self.service_tiers
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`session_ids`](field@Self::session_ids).
    #[must_use]
    pub fn add_session_id(mut self, value: impl Into<String>) -> Self {
        self.session_ids.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`slack_channel_ids`](field@Self::slack_channel_ids).
    #[must_use]
    pub fn add_slack_channel_id(mut self, value: impl Into<String>) -> Self {
        self.slack_channel_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`speeds`](field@Self::speeds).
    #[must_use]
    pub fn add_speed(mut self, value: impl Into<BetaAnalyticsSpeed>) -> Self {
        self.speeds.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`user_profile_ids`](field@Self::user_profile_ids).
    #[must_use]
    pub fn add_user_profile_id(mut self, value: impl Into<String>) -> Self {
        self.user_profile_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`workspace_ids`](field@Self::workspace_ids).
    #[must_use]
    pub fn add_workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`CostListParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `starting_at`
#[must_use]
pub struct CostListParamsBuilder<_S>(CostListParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum starting_at {}

    impl CostListParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CostListParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CostListParamsBuilder<(Unset<starting_at>,)> {
            let blank = Self {
                starting_at: Wire::empty(),
                actor_ids: Wire::empty(),
                actor_types: Wire::empty(),
                agent_ids: Wire::empty(),
                api_key_ids: Wire::empty(),
                claude_project_ids: Wire::empty(),
                claude_tag_categories: Wire::empty(),
                claude_tag_user_ids: Wire::empty(),
                context_windows: Wire::empty(),
                deployment_ids: Wire::empty(),
                ending_at: Wire::empty(),
                environment_ids: Wire::empty(),
                exclude_deleted_users: Wire::empty(),
                group_by: Wire::empty(),
                inference_geos: Wire::empty(),
                limit: Wire::empty(),
                models: Wire::empty(),
                order: Wire::empty(),
                order_by: Wire::empty(),
                organization_ids: Wire::empty(),
                page: Wire::empty(),
                products: Wire::empty(),
                rbac_group_ids: Wire::empty(),
                service_tiers: Wire::empty(),
                session_ids: Wire::empty(),
                slack_channel_ids: Wire::empty(),
                speeds: Wire::empty(),
                tags: Wire::empty(),
                time_bucket_width: Wire::empty(),
                user_profile_ids: Wire::empty(),
                workspace_ids: Wire::empty(),
                betas: Wire::empty(),
            };
            CostListParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1> CostListParamsBuilder<(_S1,)> {
    /// Sets [`starting_at`](field@CostListParams::starting_at).
    #[inline]
    pub fn starting_at(mut self, value: impl Into<Timestamp>) -> CostListParamsBuilder<(Set,)> {
        self.0.starting_at = value.into();
        CostListParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CostListParams
    where
        _S1: IsSet,
    {
        self.0
    }
}

impl<_S> CostListParamsBuilder<_S> {
    /// Filter to usage attributed to specific identities, by tagged ID: a `user_...`, `svac_...` (service
    /// account), or `apikey_...` ID. An `apikey_` entry matches only usage attributed to the key itself,
    /// not usage on that key attributed to a user or service account (use `api_key_ids[]` for every request
    /// a key authenticated). Federated identities have no tagged ID; select them with `actor_types[]`.
    /// Use `group_by[]=actor` to break out per-identity values.
    #[inline]
    pub fn actor_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.actor_ids(value);
        self
    }

    /// Filter to usage attributed to specific kinds of identity. Use `group_by[]=actor_type` to break
    /// out per-kind values.
    #[inline]
    pub fn actor_types(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsActorType>>,
    ) -> Self {
        self.0 = self.0.actor_types(value);
        self
    }

    /// Filter to usage incurred by sessions of specific Claude Managed Agents agents. Use `group_by[]=agent_id`
    /// to break out per-agent values.
    #[inline]
    pub fn agent_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.agent_ids(value);
        self
    }

    /// Filter to usage authenticated by specific API keys, by tagged API key ID (`apikey_...`), whichever
    /// identity the usage is attributed to. Include an empty entry (`api_key_ids[]=`) to also match usage
    /// that no API key authenticated. Use `group_by[]=api_key_id` to break out per-key values; usage
    /// without a key has a null `api_key_id`.
    #[inline]
    pub fn api_key_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.api_key_ids(value);
        self
    }

    /// Filter to usage in specific claude.ai Projects, by Project ID (for example `claude_proj_...` or
    /// `chan_...`), matched exactly. Usage outside a Project never matches. Use `group_by[]=claude_project_id`
    /// to break out per-Project values.
    #[inline]
    pub fn claude_project_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.claude_project_ids(value);
        self
    }

    /// Filter to Claude Tag (Claude in Slack) usage in specific spend categories. Usage with no category
    /// never matches. Use `group_by[]=claude_tag_category` to break out per-category values.
    #[inline]
    pub fn claude_tag_categories(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsClaudeTagCategory>>,
    ) -> Self {
        self.0 = self.0.claude_tag_categories(value);
        self
    }

    /// Filter to Claude Tag (Claude in Slack) usage attributed to specific Slack users, by Slack user
    /// ID (for example `U0123ABCDEF`), not claude.ai user ID. Usage that is not Claude Tag, and Claude
    /// Tag usage not attributed to a single user, never matches. Use `group_by[]=claude_tag_user_id`
    /// to break out per-user values.
    #[inline]
    pub fn claude_tag_user_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.claude_tag_user_ids(value);
        self
    }

    /// Filter to specific context-window pricing tiers. Use `group_by[]=context_window` to break out
    /// per-tier values.
    #[inline]
    pub fn context_windows(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsContextWindow>>,
    ) -> Self {
        self.0 = self.0.context_windows(value);
        self
    }

    /// Filter to usage incurred by Claude Managed Agents sessions that specific deployments started.
    /// Use `group_by[]=deployment_id` to break out per-deployment values.
    #[inline]
    pub fn deployment_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.deployment_ids(value);
        self
    }

    /// End of range, exclusive. Required when `time_bucket_width` is set. Without `time_bucket_width`,
    /// defaults to the earlier of now and `starting_at` \+ 31 days. The range may span at most 31 days.
    /// With `claude_project_id` or a tag in `group_by[]`, the limit can be lower and `ending_at` can
    /// be required: see the `claude_project_id` row field and `group_by[]`. A `starting_at` or `ending_at`
    /// in the last second of a minute, such as 23:59:59, counts as the start of the next minute.
    #[inline]
    pub fn ending_at(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.0 = self.0.ending_at(value);
        self
    }

    /// Filter to usage incurred by Claude Managed Agents sessions that ran in specific environments.
    /// Use `group_by[]=environment_id` to break out per-environment values.
    #[inline]
    pub fn environment_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.environment_ids(value);
        self
    }

    /// If true, omit rows whose `actor` is a `user_actor` with `deleted: true`. Requires `group_by[]=actor`.
    /// Rows for other actor types, and rows whose `actor` is null, are always kept. A page may contain
    /// fewer than `limit` rows; use `has_more` and `next_page` to paginate as usual.
    #[inline]
    pub fn exclude_deleted_users(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.0 = self.0.exclude_deleted_users(value);
        self
    }

    /// Dimensions to break cost out by (at most 5, not counting `cost_type` and `token_type`): one row
    /// per combination of their values with cost in the range (and per time bucket, when `time_bucket_width`
    /// is set), every combination returned across pages rather than a capped top set. `cost_type` and
    /// `token_type` do not count toward `limit`: `cost_type` returns one row per cost component (tokens,
    /// web search, code execution, and `session_usage`, Claude Managed Agents session time); `token_type`
    /// returns one row per token type, each with `cost_type: "tokens"`; combining both returns the per-token-type
    /// rows plus the web-search, code-execution and session-usage rows. When omitted, a single row aggregates
    /// the whole range. Also takes up to 5 claude.ai Project tags, as `tags.claude_project[<key>]`,
    /// such as `tags.claude_project[cost_code]`; these don't count toward the 5 dimensions. `tags.claude_apps[<key>]`
    /// tags work the same way, and the two kinds share the limit of 5\. A `tags.claude_apps[<key>]` tag
    /// shows the chat or session's value for usage with no `claude_project_id`, and otherwise the Project's
    /// value. If the Project has no value for the key, it's null. A value set on a chat or session while
    /// it's in that Project may or may not count. With `time_bucket_width` "1h" or "1m", `group_by[]`
    /// takes only 1 tag. Grouping by a tag has the date-range limits given on the `claude_project_id`
    /// row field, and cannot be combined with `group_by[]=rbac_group_id` or the `rbac_group_ids[]` filter.
    /// For those date-range limits, one `tags.claude_apps[<key>]` key counts as grouping by Project.
    /// Beside `claude_project_id`, it needs daily buckets or none. Beside a Project tag or another `tags.claude_apps[<key>]`
    /// key, it counts as another dimension for those limits, though not toward the 5 dimensions. For
    /// a parent organization's API key, or where the organization can't use these tags, a request that
    /// groups by one gets a 400\.
    #[inline]
    pub fn group_by(mut self, value: impl crate::IntoOption<Vec<CostListGroupByItem>>) -> Self {
        self.0 = self.0.group_by(value);
        self
    }

    /// Filter to specific inference regions. `not_available` matches rows where the region is unset.
    /// Use `group_by[]=inference_geo` to break out per-region values.
    #[inline]
    pub fn inference_geos(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsInferenceGeoFilter>>,
    ) -> Self {
        self.0 = self.0.inference_geos(value);
        self
    }

    /// Number of rows per page (1-1000, default 20). `cost_type`/`token_type` fan-out rows (cost endpoint
    /// only) do not count toward this limit, so `data` can exceed it.
    #[inline]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.0 = self.0.limit(value);
        self
    }

    /// Models to include. Defaults to all models. Use `group_by[]=model` to break out per-model values.
    #[inline]
    pub fn models(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.models(value);
        self
    }

    /// Sort direction of the `order_by` metric, or of the time buckets when `order_by` is `time` and
    /// `time_bucket_width` is set. Defaults to `desc`.
    #[inline]
    pub fn order(mut self, value: impl crate::IntoOption<BetaAnalyticsUsageCostSortOrder>) -> Self {
        self.0 = self.0.order(value);
        self
    }

    /// Row order. A metric ranks rows by that metric in the `order` direction. `time` orders rows by
    /// time bucket in the `order` direction (newest first by default) and, within a bucket, by `amount`,
    /// highest first. `time` takes effect only with `time_bucket_width`; without it, `time` is the same
    /// as `amount`. Defaults to `amount`.
    #[inline]
    pub fn order_by(mut self, value: impl crate::IntoOption<BetaAnalyticsCostOrderBy>) -> Self {
        self.0 = self.0.order_by(value);
        self
    }

    /// Filter a parent organization's report to specific child organizations, by organization UUID or
    /// `org_` ID; an ID that is not one of its child organizations matches nothing. The report leaves
    /// out child organizations with HIPAA readiness enabled, and naming one returns a 400 error. Requires
    /// an API key created at the parent organization level. Use `group_by[]=organization_id` to break
    /// out per-organization values.
    #[inline]
    pub fn organization_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.organization_ids(value);
        self
    }

    /// Opaque cursor from a previous response's `next_page` field.
    #[inline]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.page(value);
        self
    }

    /// Product surfaces to include. Defaults to all products.
    #[inline]
    pub fn products(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsUsageCostProductFilter>>,
    ) -> Self {
        self.0 = self.0.products(value);
        self
    }

    /// Filter to usage attributed to specific RBAC groups. Accepts tagged RBAC group IDs (`rbac_group_...`)
    /// or bare group UUIDs. A row matches when the user belonged to any of the listed groups on the (UTC)
    /// day the usage occurred; usage with no group attribution never matches.
    #[inline]
    pub fn rbac_group_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.rbac_group_ids(value);
        self
    }

    /// Filter to specific service tiers. Use `group_by[]=service_tier` to break out per-tier values.
    #[inline]
    pub fn service_tiers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsServiceTier>>,
    ) -> Self {
        self.0 = self.0.service_tiers(value);
        self
    }

    /// Filter to usage incurred by specific Claude Managed Agents sessions, by tagged session ID (`sesn_...`).
    /// Use `group_by[]=session_id` to break out per-session values.
    #[inline]
    pub fn session_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.session_ids(value);
        self
    }

    /// Filter to usage originating from specific Slack channels. Use `group_by[]=slack_channel_id` to
    /// break out per-channel values.
    #[inline]
    pub fn slack_channel_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.slack_channel_ids(value);
        self
    }

    /// Filter to fast or standard inference mode. Use `group_by[]=speed` to break out per-mode values.
    #[inline]
    pub fn speeds(mut self, value: impl crate::IntoOption<Vec<BetaAnalyticsSpeed>>) -> Self {
        self.0 = self.0.speeds(value);
        self
    }

    /// Filters by tag value. `tags[claude_project][cost_code][]=CC4410` matches the tags of the claude.ai
    /// Project the usage ran in. `tags[claude_apps][cost_code][]=CC4410` matches the value that `tags.claude_apps[cost_code]`
    /// shows in `group_by[]`. Values for one key combine with OR, and different keys combine with AND.
    /// An empty value matches usage with no value for that key. A request may hold at most 20 values
    /// across all keys. A filter's keys and values are part of the URL, so they can appear in request
    /// logs. For a parent organization's API key, or where the organization can't use these tags, a
    /// request with this filter gets a 400\.
    #[inline]
    pub fn tags(mut self, value: impl crate::IntoOption<CostListTags>) -> Self {
        self.0 = self.0.tags(value);
        self
    }

    /// Time-bucket granularity. When set, rows are returned per time bucket (one per bucket and dimension
    /// combination with usage) and each row's `starting_at` and `ending_at` are that bucket's bounds;
    /// the time bucket counts toward `limit`. `ending_at` is required when `time_bucket_width` is set,
    /// and with `time_bucket_width="1m"` the range may span at most 24 hours, or 6 hours when `group_by[]`
    /// has `claude_project_id` or a tag. When omitted, each row aggregates the requested range with `starting_at`
    /// and `ending_at` each rounded down to the hour.
    #[inline]
    pub fn time_bucket_width(
        mut self,
        value: impl crate::IntoOption<BetaAnalyticsTimeBucketWidth>,
    ) -> Self {
        self.0 = self.0.time_bucket_width(value);
        self
    }

    /// Filter to usage attributed to specific user profiles, by tagged user profile ID (`uprof_...`).
    /// Use `group_by[]=user_profile_id` to break out per-profile values.
    #[inline]
    pub fn user_profile_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.user_profile_ids(value);
        self
    }

    /// Filter to usage in specific workspaces, by tagged workspace ID (`wrkspc_...`). Use `group_by[]=workspace_id`
    /// to break out per-workspace values.
    #[inline]
    pub fn workspace_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.workspace_ids(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `analytics-usage-cost-2026-08-24`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`actor_ids`](field@CostListParams::actor_ids).
    #[inline]
    pub fn add_actor_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_actor_id(value);
        self
    }

    /// Appends to [`actor_types`](field@CostListParams::actor_types).
    #[inline]
    pub fn add_actor_type(mut self, value: impl Into<BetaAnalyticsActorType>) -> Self {
        self.0 = self.0.add_actor_type(value);
        self
    }

    /// Appends to [`agent_ids`](field@CostListParams::agent_ids).
    #[inline]
    pub fn add_agent_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_agent_id(value);
        self
    }

    /// Appends to [`api_key_ids`](field@CostListParams::api_key_ids).
    #[inline]
    pub fn add_api_key_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_api_key_id(value);
        self
    }

    /// Appends to [`claude_project_ids`](field@CostListParams::claude_project_ids).
    #[inline]
    pub fn add_claude_project_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_claude_project_id(value);
        self
    }

    /// Appends to [`claude_tag_categories`](field@CostListParams::claude_tag_categories).
    #[inline]
    pub fn add_claude_tag_category(
        mut self,
        value: impl Into<BetaAnalyticsClaudeTagCategory>,
    ) -> Self {
        self.0 = self.0.add_claude_tag_category(value);
        self
    }

    /// Appends to [`claude_tag_user_ids`](field@CostListParams::claude_tag_user_ids).
    #[inline]
    pub fn add_claude_tag_user_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_claude_tag_user_id(value);
        self
    }

    /// Appends to [`context_windows`](field@CostListParams::context_windows).
    #[inline]
    pub fn add_context_window(mut self, value: impl Into<BetaAnalyticsContextWindow>) -> Self {
        self.0 = self.0.add_context_window(value);
        self
    }

    /// Appends to [`deployment_ids`](field@CostListParams::deployment_ids).
    #[inline]
    pub fn add_deployment_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_deployment_id(value);
        self
    }

    /// Appends to [`environment_ids`](field@CostListParams::environment_ids).
    #[inline]
    pub fn add_environment_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_environment_id(value);
        self
    }

    /// Appends to [`group_by`](field@CostListParams::group_by).
    #[inline]
    pub fn add_group_by(mut self, value: impl Into<CostListGroupByItem>) -> Self {
        self.0 = self.0.add_group_by(value);
        self
    }

    /// Appends to [`inference_geos`](field@CostListParams::inference_geos).
    #[inline]
    pub fn add_inference_geo(mut self, value: impl Into<BetaAnalyticsInferenceGeoFilter>) -> Self {
        self.0 = self.0.add_inference_geo(value);
        self
    }

    /// Appends to [`models`](field@CostListParams::models).
    #[inline]
    pub fn add_model(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_model(value);
        self
    }

    /// Appends to [`organization_ids`](field@CostListParams::organization_ids).
    #[inline]
    pub fn add_organization_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_organization_id(value);
        self
    }

    /// Appends to [`products`](field@CostListParams::products).
    #[inline]
    pub fn add_product(mut self, value: impl Into<BetaAnalyticsUsageCostProductFilter>) -> Self {
        self.0 = self.0.add_product(value);
        self
    }

    /// Appends to [`rbac_group_ids`](field@CostListParams::rbac_group_ids).
    #[inline]
    pub fn add_rbac_group_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_rbac_group_id(value);
        self
    }

    /// Appends to [`service_tiers`](field@CostListParams::service_tiers).
    #[inline]
    pub fn add_service_tier(mut self, value: impl Into<BetaAnalyticsServiceTier>) -> Self {
        self.0 = self.0.add_service_tier(value);
        self
    }

    /// Appends to [`session_ids`](field@CostListParams::session_ids).
    #[inline]
    pub fn add_session_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_session_id(value);
        self
    }

    /// Appends to [`slack_channel_ids`](field@CostListParams::slack_channel_ids).
    #[inline]
    pub fn add_slack_channel_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_slack_channel_id(value);
        self
    }

    /// Appends to [`speeds`](field@CostListParams::speeds).
    #[inline]
    pub fn add_speed(mut self, value: impl Into<BetaAnalyticsSpeed>) -> Self {
        self.0 = self.0.add_speed(value);
        self
    }

    /// Appends to [`user_profile_ids`](field@CostListParams::user_profile_ids).
    #[inline]
    pub fn add_user_profile_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_user_profile_id(value);
        self
    }

    /// Appends to [`workspace_ids`](field@CostListParams::workspace_ids).
    #[inline]
    pub fn add_workspace_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_workspace_id(value);
        self
    }

    /// Appends to [`betas`](field@CostListParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for CostListParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CostListParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CostListParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl CostListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.analytics.cost.list",
                    "/v1/organizations/analytics/cost",
                )
                .query(&[
                    "actor_ids",
                    "actor_types",
                    "agent_ids",
                    "api_key_ids",
                    "claude_project_ids",
                    "claude_tag_categories",
                    "claude_tag_user_ids",
                    "context_windows",
                    "deployment_ids",
                    "ending_at",
                    "environment_ids",
                    "exclude_deleted_users",
                    "group_by",
                    "inference_geos",
                    "limit",
                    "models",
                    "order",
                    "order_by",
                    "organization_ids",
                    "page",
                    "products",
                    "rbac_group_ids",
                    "service_tiers",
                    "session_ids",
                    "slack_channel_ids",
                    "speeds",
                    "starting_at",
                    "tags",
                    "time_bucket_width",
                    "user_profile_ids",
                    "workspace_ids",
                ])
            },
            http::Method::GET,
            "/v1/organizations/analytics/cost",
        )
        .query("starting_at", &self.starting_at)
        .query("actor_ids", &self.actor_ids)
        .query("actor_types", &self.actor_types)
        .query("agent_ids", &self.agent_ids)
        .query("api_key_ids", &self.api_key_ids)
        .query("claude_project_ids", &self.claude_project_ids)
        .query("claude_tag_categories", &self.claude_tag_categories)
        .query("claude_tag_user_ids", &self.claude_tag_user_ids)
        .query("context_windows", &self.context_windows)
        .query("deployment_ids", &self.deployment_ids)
        .query("ending_at", &self.ending_at)
        .query("environment_ids", &self.environment_ids)
        .query("exclude_deleted_users", &self.exclude_deleted_users)
        .query("group_by", &self.group_by)
        .query("inference_geos", &self.inference_geos)
        .query("limit", &self.limit)
        .query("models", &self.models)
        .query("order", &self.order)
        .query("order_by", &self.order_by)
        .query("organization_ids", &self.organization_ids)
        .query("page", &self.page)
        .query("products", &self.products)
        .query("rbac_group_ids", &self.rbac_group_ids)
        .query("service_tiers", &self.service_tiers)
        .query("session_ids", &self.session_ids)
        .query("slack_channel_ids", &self.slack_channel_ids)
        .query("speeds", &self.speeds)
        .query("tags", &self.tags)
        .query("time_bucket_width", &self.time_bucket_width)
        .query("user_profile_ids", &self.user_profile_ids)
        .query("workspace_ids", &self.workspace_ids)
        .list_header(
            "anthropic-beta",
            &self.betas,
            "analytics-usage-cost-2026-08-24",
        )
        .qualifiers(&[("beta", "true")])
    }
}
