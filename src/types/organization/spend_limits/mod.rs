// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use wire_derive::{Object, StringEnum, Union};

use crate::{
    Nullable, Timestamp,
    types::{UnknownValue, UnknownVariant},
    wire::Rest,
};

/// Params and responses of `client.organization().spend_limits().effective()`.
///
/// - [`list`](crate::resources::organization::spend_limits::effective::Effective::list) takes [`EffectiveListParams`](crate::types::organization::spend_limits::effective::EffectiveListParams) and returns pages of [`SpendSummary`](crate::types::organization::spend_limits::SpendSummary).
pub mod effective;
/// Params and responses of `client.organization().spend_limits().increase_requests()`.
///
/// - [`retrieve`](crate::resources::organization::spend_limits::increase_requests::IncreaseRequests::retrieve) takes [`IncreaseRequestRetrieveParams`](crate::types::organization::spend_limits::increase_requests::IncreaseRequestRetrieveParams) and returns [`SpendLimitIncreaseRequest`](crate::types::organization::spend_limits::increase_requests::SpendLimitIncreaseRequest).
/// - [`list`](crate::resources::organization::spend_limits::increase_requests::IncreaseRequests::list) takes [`IncreaseRequestListParams`](crate::types::organization::spend_limits::increase_requests::IncreaseRequestListParams) and returns pages of [`SpendLimitIncreaseRequest`](crate::types::organization::spend_limits::increase_requests::SpendLimitIncreaseRequest).
/// - [`approve`](crate::resources::organization::spend_limits::increase_requests::IncreaseRequests::approve) takes [`IncreaseRequestApproveParams`](crate::types::organization::spend_limits::increase_requests::IncreaseRequestApproveParams) and returns [`IncreaseRequestApproveResponse`](crate::types::organization::spend_limits::increase_requests::IncreaseRequestApproveResponse).
/// - [`deny`](crate::resources::organization::spend_limits::increase_requests::IncreaseRequests::deny) takes [`IncreaseRequestDenyParams`](crate::types::organization::spend_limits::increase_requests::IncreaseRequestDenyParams) and returns [`SpendLimitIncreaseRequest`](crate::types::organization::spend_limits::increase_requests::SpendLimitIncreaseRequest).
pub mod increase_requests;

/// A configured spend limit: a cap on metered spend for one scope and period.
///
/// On the wire: a JSON object with `"type": "spend_limit"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "spend_limit")]
#[non_exhaustive]
pub struct SpendLimit {
    /// Unique tagged ID of the spend limit (`spl_...`).
    pub id: String,
    /// Limit amount as a non-negative integer decimal string in the minor unit of `currency` (cents for
    /// USD): "50000" is $500.00. `null` means no numeric cap is configured at this scope — see the effective
    /// report for whether a limit applies.
    #[wire(required)]
    pub amount: Option<String>,
    /// Read-only. The automatic raise on this limit, or `null` if it has none. Only a Claude Enterprise
    /// member's per-user limit can have one. The raise is set when the member's spend-limit increase
    /// request is approved automatically, and Anthropic reverts the limit some time after the raise's
    /// `expires_at`. Setting the limit to a different amount before the revert, through this API or in
    /// claude.ai, ends the raise for good: this field becomes `null` and the limit is not reverted,
    /// even if a later write sets the raised amount again. Setting the same amount leaves the raise in
    /// place, and the limit still reverts. A later period's automatic approval can start a new raise
    /// on the same limit.
    #[wire(required, lazy)]
    pub auto_raise: Option<SpendLimitAutoRaise>,
    /// RFC 3339 datetime at which the spend limit was created.
    pub created_at: Timestamp,
    /// ISO 4217 code of the organization's billing currency; the unit for `amount`.
    pub currency: String,
    /// Read-only. `false` when extra usage is switched off for this organization (`organization` limit);
    /// `amount` is kept and applies again when it's switched back on. Always `true` for other limits.
    pub is_enabled: bool,
    /// Length of the window the limit resets over. `amount` caps spend within each period.
    pub period: SpendLimitPeriod,
    /// What the limit applies to. A tagged union on `type`; each variant carries the identifier for
    /// its scope.
    #[wire(lazy)]
    pub scope: SpendLimitScope,
    /// RFC 3339 datetime at which the spend limit was last modified.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

/// What the limit applies to. A tagged union on `type`; each variant carries the identifier for its scope.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum SpendLimitScope {
    /// Scope selecting a single member of the organization.
    ///
    /// `"type": "user"`
    #[wire("user")]
    User(SpendLimitUserScope),
    /// `"type": "seat_tier"`
    #[wire("seat_tier")]
    SeatTier(SpendLimitSeatTierScope),
    /// `"type": "rbac_group"`
    #[wire("rbac_group")]
    RbacGroup(SpendLimitRbacGroupScope),
    /// `"type": "organization_service"`
    #[wire("organization_service")]
    OrganizationService(SpendLimitOrganizationServiceScope),
    /// `"type": "organization"`
    #[wire("organization")]
    Organization(SpendLimitOrganizationScope),
    /// Scope selecting one workspace of a Claude Console organization.
    ///
    /// `"type": "workspace"`
    #[wire("workspace")]
    Workspace(SpendLimitWorkspaceScope),
    /// Scope of the monthly spend cap Anthropic sets for a Claude Console organization from its usage
    /// tier, or a higher cap Anthropic granted the organization. Read-only; its `created_at` and `updated_at`
    /// are the organization's creation time, so `amount` can change while `updated_at` stays the same.
    ///
    /// `"type": "usage_tier"`
    #[wire("usage_tier")]
    UsageTier(SpendLimitUsageTierScope),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl SpendLimitScope {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::User(_) => "user",
            Self::SeatTier(_) => "seat_tier",
            Self::RbacGroup(_) => "rbac_group",
            Self::OrganizationService(_) => "organization_service",
            Self::Organization(_) => "organization",
            Self::Workspace(_) => "workspace",
            Self::UsageTier(_) => "usage_tier",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<SpendLimitUserScope> for SpendLimitScope {
    #[inline]
    fn from(value: SpendLimitUserScope) -> Self {
        Self::User(value)
    }
}

impl From<SpendLimitSeatTierScope> for SpendLimitScope {
    #[inline]
    fn from(value: SpendLimitSeatTierScope) -> Self {
        Self::SeatTier(value)
    }
}

impl From<SpendLimitRbacGroupScope> for SpendLimitScope {
    #[inline]
    fn from(value: SpendLimitRbacGroupScope) -> Self {
        Self::RbacGroup(value)
    }
}

impl From<SpendLimitOrganizationServiceScope> for SpendLimitScope {
    #[inline]
    fn from(value: SpendLimitOrganizationServiceScope) -> Self {
        Self::OrganizationService(value)
    }
}

impl From<SpendLimitOrganizationScope> for SpendLimitScope {
    #[inline]
    fn from(value: SpendLimitOrganizationScope) -> Self {
        Self::Organization(value)
    }
}

impl From<SpendLimitWorkspaceScope> for SpendLimitScope {
    #[inline]
    fn from(value: SpendLimitWorkspaceScope) -> Self {
        Self::Workspace(value)
    }
}

impl From<SpendLimitUsageTierScope> for SpendLimitScope {
    #[inline]
    fn from(value: SpendLimitUsageTierScope) -> Self {
        Self::UsageTier(value)
    }
}

/// An automatic raise on a per-user limit, set when a member's spend-limit increase request was approved
/// automatically. Anthropic reverts the limit some time after `expires_at`, unless it is set to a different
/// amount first.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct SpendLimitAutoRaise {
    /// RFC 3339 datetime at which the raise expires: the start of the limit's next period. The limit
    /// keeps the raised amount until Anthropic reverts it some time later, so this can be in the past.
    pub expires_at: Timestamp,
    /// What the revert does: restore the member's earlier per-user amount, or remove this limit so an
    /// inherited one applies again.
    #[wire(lazy)]
    pub reverts_to: SpendLimitAutoRaiseRevertsTo,
    /// Tagged ID (`slir_...`) of the spend-limit increase request whose automatic approval set this limit.
    pub spend_limit_increase_request_id: String,
    pub(crate) rest: Rest,
}

/// What the revert does: restore the member's earlier per-user amount, or remove this limit so an inherited
/// one applies again.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum SpendLimitAutoRaiseRevertsTo {
    /// The member had a per-user limit before the raise. The revert restores this amount.
    ///
    /// `"type": "amount"`
    #[wire("amount")]
    Amount(SpendLimitAutoRaiseRevertsToAmount),
    /// The member had no per-user limit for this period before the raise. The revert removes this limit,
    /// and any inherited limit applies again.
    ///
    /// `"type": "inherited"`
    #[wire("inherited")]
    Inherited(SpendLimitAutoRaiseRevertsToInherited),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl SpendLimitAutoRaiseRevertsTo {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Amount(_) => "amount",
            Self::Inherited(_) => "inherited",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<SpendLimitAutoRaiseRevertsToAmount> for SpendLimitAutoRaiseRevertsTo {
    #[inline]
    fn from(value: SpendLimitAutoRaiseRevertsToAmount) -> Self {
        Self::Amount(value)
    }
}

impl From<SpendLimitAutoRaiseRevertsToInherited> for SpendLimitAutoRaiseRevertsTo {
    #[inline]
    fn from(value: SpendLimitAutoRaiseRevertsToInherited) -> Self {
        Self::Inherited(value)
    }
}

/// The member had a per-user limit before the raise. The revert restores this amount.
///
/// On the wire: a JSON object with `"type": "amount"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "amount")]
#[non_exhaustive]
pub struct SpendLimitAutoRaiseRevertsToAmount {
    /// The per-user limit the member had before the raise, as a non-negative integer decimal string in
    /// the minor unit of the limit's `currency`.
    pub amount: String,
    pub(crate) rest: Rest,
}

/// The member had no per-user limit for this period before the raise. The revert removes this limit,
/// and any inherited limit applies again.
///
/// On the wire: a JSON object with `"type": "inherited"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "inherited")]
#[non_exhaustive]
pub struct SpendLimitAutoRaiseRevertsToInherited {
    pub(crate) rest: Rest,
}

/// Carried by the [`SpendSummaryScope::Organization`], [`SpendSummarySource::Organization`], and [`SpendLimitScope::Organization`] variants.
///
/// On the wire: a JSON object with `"type": "organization"`.
///
/// [`SpendLimitScope::Organization`]: variant@crate::types::organization::spend_limits::SpendLimitScope::Organization
/// [`SpendSummaryScope::Organization`]: variant@crate::types::organization::spend_limits::SpendSummaryScope::Organization
/// [`SpendSummarySource::Organization`]: variant@crate::types::organization::spend_limits::SpendSummarySource::Organization
#[derive(Clone, Object)]
#[wire(reply, tag = "organization")]
#[non_exhaustive]
pub struct SpendLimitOrganizationScope {
    pub(crate) rest: Rest,
}

/// Carried by the [`SpendSummaryScope::OrganizationService`], [`SpendSummarySource::OrganizationService`],
/// and [`SpendLimitScope::OrganizationService`] variants.
///
/// On the wire: a JSON object with `"type": "organization_service"`.
///
/// [`SpendLimitScope::OrganizationService`]: variant@crate::types::organization::spend_limits::SpendLimitScope::OrganizationService
/// [`SpendSummaryScope::OrganizationService`]: variant@crate::types::organization::spend_limits::SpendSummaryScope::OrganizationService
/// [`SpendSummarySource::OrganizationService`]: variant@crate::types::organization::spend_limits::SpendSummarySource::OrganizationService
#[derive(Clone, Object)]
#[wire(reply, tag = "organization_service")]
#[non_exhaustive]
pub struct SpendLimitOrganizationServiceScope {
    /// The `service` field.
    pub service: String,
    pub(crate) rest: Rest,
}

/// The `period` parameter of [`IncreaseRequestApproveParams`].
///
/// Also the element type of the `period` parameter of [`EffectiveListParams`]; the type of the [`SpendSummary::period`],
/// [`SpendLimitIncreaseRequest::period`], and 2 other `period` fields.
///
/// [`IncreaseRequestApproveParams`]: crate::types::organization::spend_limits::increase_requests::IncreaseRequestApproveParams
/// [`EffectiveListParams`]: crate::types::organization::spend_limits::effective::EffectiveListParams
/// [`SpendSummary::period`]: field@crate::types::organization::spend_limits::SpendSummary::period
/// [`SpendLimitIncreaseRequest::period`]: field@crate::types::organization::spend_limits::increase_requests::SpendLimitIncreaseRequest::period
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum SpendLimitPeriod {
    /// Wire value: `daily`.
    Daily,
    /// Wire value: `monthly`.
    Monthly,
    /// Wire value: `weekly`.
    Weekly,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl SpendLimitPeriod {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Daily => "daily",
            Self::Monthly => "monthly",
            Self::Weekly => "weekly",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["daily", "monthly", "weekly"]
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
            "daily" => Some(Self::Daily),
            "monthly" => Some(Self::Monthly),
            "weekly" => Some(Self::Weekly),
            _ => None,
        }
    }
}

impl TryFrom<&str> for SpendLimitPeriod {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for SpendLimitPeriod {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for SpendLimitPeriod {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for SpendLimitPeriod {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for SpendLimitPeriod {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for SpendLimitPeriod {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<SpendLimitPeriod>> From<T> for Nullable<SpendLimitPeriod> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Carried by the [`SpendSummaryScope::RbacGroup`], [`SpendSummarySource::RbacGroup`], and [`SpendLimitScope::RbacGroup`] variants.
///
/// On the wire: a JSON object with `"type": "rbac_group"`.
///
/// [`SpendLimitScope::RbacGroup`]: variant@crate::types::organization::spend_limits::SpendLimitScope::RbacGroup
/// [`SpendSummaryScope::RbacGroup`]: variant@crate::types::organization::spend_limits::SpendSummaryScope::RbacGroup
/// [`SpendSummarySource::RbacGroup`]: variant@crate::types::organization::spend_limits::SpendSummarySource::RbacGroup
#[derive(Clone, Object)]
#[wire(reply, tag = "rbac_group")]
#[non_exhaustive]
pub struct SpendLimitRbacGroupScope {
    /// The `rbac_group_id` field.
    pub rbac_group_id: String,
    pub(crate) rest: Rest,
}

/// A scoped Admin API key acting on behalf of the organization.
///
/// On the wire: a JSON object with `"type": "scoped_api_key_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "scoped_api_key_actor")]
#[non_exhaustive]
pub struct SpendLimitScopedApiKeyActor {
    /// The `scoped_api_key_id` field.
    pub scoped_api_key_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`SpendSummaryScope::SeatTier`], [`SpendSummarySource::SeatTier`], and [`SpendLimitScope::SeatTier`] variants.
///
/// On the wire: a JSON object with `"type": "seat_tier"`.
///
/// [`SpendLimitScope::SeatTier`]: variant@crate::types::organization::spend_limits::SpendLimitScope::SeatTier
/// [`SpendSummaryScope::SeatTier`]: variant@crate::types::organization::spend_limits::SpendSummaryScope::SeatTier
/// [`SpendSummarySource::SeatTier`]: variant@crate::types::organization::spend_limits::SpendSummarySource::SeatTier
#[derive(Clone, Object)]
#[wire(reply, tag = "seat_tier")]
#[non_exhaustive]
pub struct SpendLimitSeatTierScope {
    /// The `seat_tier` field.
    pub seat_tier: String,
    pub(crate) rest: Rest,
}

/// Scope of the monthly spend cap Anthropic sets for a Claude Console organization from its usage tier,
/// or a higher cap Anthropic granted the organization. Read-only; its `created_at` and `updated_at`
/// are the organization's creation time, so `amount` can change while `updated_at` stays the same.
///
/// On the wire: a JSON object with `"type": "usage_tier"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "usage_tier")]
#[non_exhaustive]
pub struct SpendLimitUsageTierScope {
    pub(crate) rest: Rest,
}

/// A user within the organization. `name` and `email_address` are null when the underlying account is
/// unavailable or has been deleted; `deleted` is true only for deleted accounts.
///
/// On the wire: a JSON object with `"type": "user_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user_actor")]
#[non_exhaustive]
pub struct SpendLimitUserActor {
    /// True only when the underlying account has been deleted.
    #[wire(default = "false")]
    pub deleted: bool,
    /// The user's email address. Null when the account is unavailable or has been deleted.
    #[wire(required)]
    pub email_address: Option<String>,
    /// The user's current display name. Null when the account is unavailable, has been deleted, or has
    /// no name set.
    #[wire(required)]
    pub name: Option<String>,
    /// Tagged ID of the user.
    pub user_id: String,
    pub(crate) rest: Rest,
}

/// Scope selecting a single member of the organization.
///
/// On the wire: a JSON object with `"type": "user"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user")]
#[non_exhaustive]
pub struct SpendLimitUserScope {
    /// Tagged ID of the member the spend limit applies to.
    pub user_id: String,
    pub(crate) rest: Rest,
}

/// Scope selecting one workspace of a Claude Console organization.
///
/// On the wire: a JSON object with `"type": "workspace"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "workspace")]
#[non_exhaustive]
pub struct SpendLimitWorkspaceScope {
    /// Tagged ID of the workspace the spend limit applies to.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Per-member effective-limit report row (`GET /spend_limits/effective`).
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct SpendSummary {
    /// The `actor` field.
    #[wire(lazy)]
    pub actor: SpendSummaryActor,
    /// Effective limit amount as a non-negative integer decimal string in the minor unit of `currency`
    /// (cents for USD). `null` means no limit applies for this row's `period` — each period resolves
    /// independently, so another period may still cap this member.
    #[wire(required)]
    pub amount: Option<String>,
    /// The `auto_raise` of the limit that `spend_limit_id` identifies: `null` unless `source` is the
    /// member's own per-user limit (type `user`) and that limit has an automatic raise.
    #[wire(required, lazy)]
    pub auto_raise: Option<SpendLimitAutoRaise>,
    /// ISO 4217 code of the organization's billing currency; the unit for `amount` and `period_to_date_spend`.
    pub currency: String,
    /// Period this row's effective limit and spend are reported for.
    pub period: SpendLimitPeriod,
    /// The member's spend so far in the current period, as a non-negative decimal string in the minor
    /// unit of `currency` (cents for USD). May carry fractional minor units up to three decimal places
    /// (e.g. `"12050.5"`) — metered usage is not rounded to whole cents. Reads as `"0"` when the spend
    /// reading is temporarily unavailable.
    pub period_to_date_spend: String,
    /// The `scope` field.
    #[wire(lazy)]
    pub scope: SpendSummaryScope,
    /// The `source` field.
    #[wire(lazy)]
    pub source: SpendSummarySource,
    /// The `spend_limit_id` field.
    pub spend_limit_id: String,
    pub(crate) rest: Rest,
}

/// The type of the [`SpendSummary::actor`] field.
///
/// [`SpendSummary::actor`]: field@crate::types::organization::spend_limits::SpendSummary::actor
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum SpendSummaryActor {
    /// A user within the organization. `name` and `email_address` are null when the underlying account
    /// is unavailable or has been deleted; `deleted` is true only for deleted accounts.
    ///
    /// `"type": "user_actor"`
    #[doc(alias = "user_actor")]
    #[wire("user_actor")]
    User(SpendLimitUserActor),
    /// A scoped Admin API key acting on behalf of the organization.
    ///
    /// `"type": "scoped_api_key_actor"`
    #[doc(alias = "scoped_api_key_actor")]
    #[wire("scoped_api_key_actor")]
    ScopedApiKey(SpendLimitScopedApiKeyActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl SpendSummaryActor {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::User(_) => "user_actor",
            Self::ScopedApiKey(_) => "scoped_api_key_actor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<SpendLimitUserActor> for SpendSummaryActor {
    #[inline]
    fn from(value: SpendLimitUserActor) -> Self {
        Self::User(value)
    }
}

impl From<SpendLimitScopedApiKeyActor> for SpendSummaryActor {
    #[inline]
    fn from(value: SpendLimitScopedApiKeyActor) -> Self {
        Self::ScopedApiKey(value)
    }
}

/// The type of the [`SpendSummary::scope`] field.
///
/// [`SpendSummary::scope`]: field@crate::types::organization::spend_limits::SpendSummary::scope
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum SpendSummaryScope {
    /// Scope selecting a single member of the organization.
    ///
    /// `"type": "user"`
    #[wire("user")]
    User(SpendLimitUserScope),
    /// `"type": "seat_tier"`
    #[wire("seat_tier")]
    SeatTier(SpendLimitSeatTierScope),
    /// `"type": "rbac_group"`
    #[wire("rbac_group")]
    RbacGroup(SpendLimitRbacGroupScope),
    /// `"type": "organization_service"`
    #[wire("organization_service")]
    OrganizationService(SpendLimitOrganizationServiceScope),
    /// `"type": "organization"`
    #[wire("organization")]
    Organization(SpendLimitOrganizationScope),
    /// Scope selecting one workspace of a Claude Console organization.
    ///
    /// `"type": "workspace"`
    #[wire("workspace")]
    Workspace(SpendLimitWorkspaceScope),
    /// Scope of the monthly spend cap Anthropic sets for a Claude Console organization from its usage
    /// tier, or a higher cap Anthropic granted the organization. Read-only; its `created_at` and `updated_at`
    /// are the organization's creation time, so `amount` can change while `updated_at` stays the same.
    ///
    /// `"type": "usage_tier"`
    #[wire("usage_tier")]
    UsageTier(SpendLimitUsageTierScope),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl SpendSummaryScope {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::User(_) => "user",
            Self::SeatTier(_) => "seat_tier",
            Self::RbacGroup(_) => "rbac_group",
            Self::OrganizationService(_) => "organization_service",
            Self::Organization(_) => "organization",
            Self::Workspace(_) => "workspace",
            Self::UsageTier(_) => "usage_tier",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<SpendLimitUserScope> for SpendSummaryScope {
    #[inline]
    fn from(value: SpendLimitUserScope) -> Self {
        Self::User(value)
    }
}

impl From<SpendLimitSeatTierScope> for SpendSummaryScope {
    #[inline]
    fn from(value: SpendLimitSeatTierScope) -> Self {
        Self::SeatTier(value)
    }
}

impl From<SpendLimitRbacGroupScope> for SpendSummaryScope {
    #[inline]
    fn from(value: SpendLimitRbacGroupScope) -> Self {
        Self::RbacGroup(value)
    }
}

impl From<SpendLimitOrganizationServiceScope> for SpendSummaryScope {
    #[inline]
    fn from(value: SpendLimitOrganizationServiceScope) -> Self {
        Self::OrganizationService(value)
    }
}

impl From<SpendLimitOrganizationScope> for SpendSummaryScope {
    #[inline]
    fn from(value: SpendLimitOrganizationScope) -> Self {
        Self::Organization(value)
    }
}

impl From<SpendLimitWorkspaceScope> for SpendSummaryScope {
    #[inline]
    fn from(value: SpendLimitWorkspaceScope) -> Self {
        Self::Workspace(value)
    }
}

impl From<SpendLimitUsageTierScope> for SpendSummaryScope {
    #[inline]
    fn from(value: SpendLimitUsageTierScope) -> Self {
        Self::UsageTier(value)
    }
}

/// The type of the [`SpendSummary::source`] field.
///
/// [`SpendSummary::source`]: field@crate::types::organization::spend_limits::SpendSummary::source
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum SpendSummarySource {
    /// Scope selecting a single member of the organization.
    ///
    /// `"type": "user"`
    #[wire("user")]
    User(SpendLimitUserScope),
    /// `"type": "seat_tier"`
    #[wire("seat_tier")]
    SeatTier(SpendLimitSeatTierScope),
    /// `"type": "rbac_group"`
    #[wire("rbac_group")]
    RbacGroup(SpendLimitRbacGroupScope),
    /// `"type": "organization_service"`
    #[wire("organization_service")]
    OrganizationService(SpendLimitOrganizationServiceScope),
    /// `"type": "organization"`
    #[wire("organization")]
    Organization(SpendLimitOrganizationScope),
    /// Scope selecting one workspace of a Claude Console organization.
    ///
    /// `"type": "workspace"`
    #[wire("workspace")]
    Workspace(SpendLimitWorkspaceScope),
    /// Scope of the monthly spend cap Anthropic sets for a Claude Console organization from its usage
    /// tier, or a higher cap Anthropic granted the organization. Read-only; its `created_at` and `updated_at`
    /// are the organization's creation time, so `amount` can change while `updated_at` stays the same.
    ///
    /// `"type": "usage_tier"`
    #[wire("usage_tier")]
    UsageTier(SpendLimitUsageTierScope),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl SpendSummarySource {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::User(_) => "user",
            Self::SeatTier(_) => "seat_tier",
            Self::RbacGroup(_) => "rbac_group",
            Self::OrganizationService(_) => "organization_service",
            Self::Organization(_) => "organization",
            Self::Workspace(_) => "workspace",
            Self::UsageTier(_) => "usage_tier",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<SpendLimitUserScope> for SpendSummarySource {
    #[inline]
    fn from(value: SpendLimitUserScope) -> Self {
        Self::User(value)
    }
}

impl From<SpendLimitSeatTierScope> for SpendSummarySource {
    #[inline]
    fn from(value: SpendLimitSeatTierScope) -> Self {
        Self::SeatTier(value)
    }
}

impl From<SpendLimitRbacGroupScope> for SpendSummarySource {
    #[inline]
    fn from(value: SpendLimitRbacGroupScope) -> Self {
        Self::RbacGroup(value)
    }
}

impl From<SpendLimitOrganizationServiceScope> for SpendSummarySource {
    #[inline]
    fn from(value: SpendLimitOrganizationServiceScope) -> Self {
        Self::OrganizationService(value)
    }
}

impl From<SpendLimitOrganizationScope> for SpendSummarySource {
    #[inline]
    fn from(value: SpendLimitOrganizationScope) -> Self {
        Self::Organization(value)
    }
}

impl From<SpendLimitWorkspaceScope> for SpendSummarySource {
    #[inline]
    fn from(value: SpendLimitWorkspaceScope) -> Self {
        Self::Workspace(value)
    }
}

impl From<SpendLimitUsageTierScope> for SpendSummarySource {
    #[inline]
    fn from(value: SpendLimitUsageTierScope) -> Self {
        Self::UsageTier(value)
    }
}
