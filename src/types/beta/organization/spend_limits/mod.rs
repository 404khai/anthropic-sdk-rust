// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant, beta::AnthropicBeta},
    wire::{Rest, Wire},
};

/// Params and responses of `client.beta().organization().spend_limits().effective()`.
///
/// - [`list`](crate::resources::beta::organization::spend_limits::effective::Effective::list) takes [`EffectiveListParams`](crate::types::beta::organization::spend_limits::effective::EffectiveListParams) and returns pages of [`BetaSpendSummary`](crate::types::beta::organization::spend_limits::BetaSpendSummary).
pub mod effective;
/// Params and responses of `client.beta().organization().spend_limits().increase_requests()`.
///
/// - [`retrieve`](crate::resources::beta::organization::spend_limits::increase_requests::IncreaseRequests::retrieve) takes [`IncreaseRequestRetrieveParams`](crate::types::beta::organization::spend_limits::increase_requests::IncreaseRequestRetrieveParams) and returns [`BetaSpendLimitIncreaseRequest`](crate::types::beta::organization::spend_limits::increase_requests::BetaSpendLimitIncreaseRequest).
/// - [`list`](crate::resources::beta::organization::spend_limits::increase_requests::IncreaseRequests::list) takes [`IncreaseRequestListParams`](crate::types::beta::organization::spend_limits::increase_requests::IncreaseRequestListParams) and returns pages of [`BetaSpendLimitIncreaseRequest`](crate::types::beta::organization::spend_limits::increase_requests::BetaSpendLimitIncreaseRequest).
/// - [`approve`](crate::resources::beta::organization::spend_limits::increase_requests::IncreaseRequests::approve) takes [`IncreaseRequestApproveParams`](crate::types::beta::organization::spend_limits::increase_requests::IncreaseRequestApproveParams) and returns [`IncreaseRequestApproveResponse`](crate::types::beta::organization::spend_limits::increase_requests::IncreaseRequestApproveResponse).
/// - [`deny`](crate::resources::beta::organization::spend_limits::increase_requests::IncreaseRequests::deny) takes [`IncreaseRequestDenyParams`](crate::types::beta::organization::spend_limits::increase_requests::IncreaseRequestDenyParams) and returns [`BetaSpendLimitIncreaseRequest`](crate::types::beta::organization::spend_limits::increase_requests::BetaSpendLimitIncreaseRequest).
pub mod increase_requests;

/// A configured spend limit: a cap on metered spend for one scope and period.
///
/// On the wire: a JSON object with `"type": "spend_limit"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "spend_limit")]
#[non_exhaustive]
pub struct BetaSpendLimit {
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
    pub auto_raise: Option<BetaSpendLimitAutoRaise>,
    /// RFC 3339 datetime at which the spend limit was created.
    pub created_at: Timestamp,
    /// ISO 4217 code of the organization's billing currency; the unit for `amount`.
    pub currency: String,
    /// Read-only. `false` when extra usage is switched off for this organization (`organization` limit);
    /// `amount` is kept and applies again when it's switched back on. Always `true` for other limits.
    pub is_enabled: bool,
    /// Length of the window the limit resets over. `amount` caps spend within each period.
    pub period: BetaSpendLimitPeriod,
    /// What the limit applies to. A tagged union on `type`; each variant carries the identifier for
    /// its scope.
    #[wire(lazy)]
    pub scope: BetaSpendLimitScope,
    /// RFC 3339 datetime at which the spend limit was last modified.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaSpendLimit {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// What the limit applies to. A tagged union on `type`; each variant carries the identifier for its scope.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaSpendLimitScope {
    /// Scope selecting a single member of the organization.
    ///
    /// `"type": "user"`
    #[wire("user")]
    User(BetaSpendLimitUserScope),
    /// `"type": "seat_tier"`
    #[wire("seat_tier")]
    SeatTier(BetaSpendLimitSeatTierScope),
    /// `"type": "rbac_group"`
    #[wire("rbac_group")]
    RbacGroup(BetaSpendLimitRbacGroupScope),
    /// `"type": "organization_service"`
    #[wire("organization_service")]
    OrganizationService(BetaSpendLimitOrganizationServiceScope),
    /// `"type": "organization"`
    #[wire("organization")]
    Organization(BetaSpendLimitOrganizationScope),
    /// Scope selecting one workspace of a Claude Console organization.
    ///
    /// `"type": "workspace"`
    #[wire("workspace")]
    Workspace(BetaSpendLimitWorkspaceScope),
    /// Scope of the monthly spend cap Anthropic sets for a Claude Console organization from its usage
    /// tier, or a higher cap Anthropic granted the organization. Read-only; its `created_at` and `updated_at`
    /// are the organization's creation time, so `amount` can change while `updated_at` stays the same.
    ///
    /// `"type": "usage_tier"`
    #[wire("usage_tier")]
    UsageTier(BetaSpendLimitUsageTierScope),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaSpendLimitScope {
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

impl From<BetaSpendLimitUserScope> for BetaSpendLimitScope {
    #[inline]
    fn from(value: BetaSpendLimitUserScope) -> Self {
        Self::User(value)
    }
}

impl From<BetaSpendLimitSeatTierScope> for BetaSpendLimitScope {
    #[inline]
    fn from(value: BetaSpendLimitSeatTierScope) -> Self {
        Self::SeatTier(value)
    }
}

impl From<BetaSpendLimitRbacGroupScope> for BetaSpendLimitScope {
    #[inline]
    fn from(value: BetaSpendLimitRbacGroupScope) -> Self {
        Self::RbacGroup(value)
    }
}

impl From<BetaSpendLimitOrganizationServiceScope> for BetaSpendLimitScope {
    #[inline]
    fn from(value: BetaSpendLimitOrganizationServiceScope) -> Self {
        Self::OrganizationService(value)
    }
}

impl From<BetaSpendLimitOrganizationScope> for BetaSpendLimitScope {
    #[inline]
    fn from(value: BetaSpendLimitOrganizationScope) -> Self {
        Self::Organization(value)
    }
}

impl From<BetaSpendLimitWorkspaceScope> for BetaSpendLimitScope {
    #[inline]
    fn from(value: BetaSpendLimitWorkspaceScope) -> Self {
        Self::Workspace(value)
    }
}

impl From<BetaSpendLimitUsageTierScope> for BetaSpendLimitScope {
    #[inline]
    fn from(value: BetaSpendLimitUsageTierScope) -> Self {
        Self::UsageTier(value)
    }
}

/// An automatic raise on a per-user limit, set when a member's spend-limit increase request was approved
/// automatically. Anthropic reverts the limit some time after `expires_at`, unless it is set to a different
/// amount first.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaSpendLimitAutoRaise {
    /// RFC 3339 datetime at which the raise expires: the start of the limit's next period. The limit
    /// keeps the raised amount until Anthropic reverts it some time later, so this can be in the past.
    pub expires_at: Timestamp,
    /// What the revert does: restore the member's earlier per-user amount, or remove this limit so an
    /// inherited one applies again.
    #[wire(lazy)]
    pub reverts_to: BetaSpendLimitAutoRaiseRevertsTo,
    /// Tagged ID (`slir_...`) of the spend-limit increase request whose automatic approval set this limit.
    pub spend_limit_increase_request_id: String,
    pub(crate) rest: Rest,
}

/// What the revert does: restore the member's earlier per-user amount, or remove this limit so an inherited
/// one applies again.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaSpendLimitAutoRaiseRevertsTo {
    /// The member had a per-user limit before the raise. The revert restores this amount.
    ///
    /// `"type": "amount"`
    #[wire("amount")]
    Amount(BetaSpendLimitAutoRaiseRevertsToAmount),
    /// The member had no per-user limit for this period before the raise. The revert removes this limit,
    /// and any inherited limit applies again.
    ///
    /// `"type": "inherited"`
    #[wire("inherited")]
    Inherited(BetaSpendLimitAutoRaiseRevertsToInherited),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaSpendLimitAutoRaiseRevertsTo {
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

impl From<BetaSpendLimitAutoRaiseRevertsToAmount> for BetaSpendLimitAutoRaiseRevertsTo {
    #[inline]
    fn from(value: BetaSpendLimitAutoRaiseRevertsToAmount) -> Self {
        Self::Amount(value)
    }
}

impl From<BetaSpendLimitAutoRaiseRevertsToInherited> for BetaSpendLimitAutoRaiseRevertsTo {
    #[inline]
    fn from(value: BetaSpendLimitAutoRaiseRevertsToInherited) -> Self {
        Self::Inherited(value)
    }
}

/// The member had a per-user limit before the raise. The revert restores this amount.
///
/// On the wire: a JSON object with `"type": "amount"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "amount")]
#[non_exhaustive]
pub struct BetaSpendLimitAutoRaiseRevertsToAmount {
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
pub struct BetaSpendLimitAutoRaiseRevertsToInherited {
    pub(crate) rest: Rest,
}

/// Carried by the [`SpendLimitSetScope::Organization`], [`BetaSpendLimitScope::Organization`], and 2
/// other variants.
///
/// On the wire: a JSON object with `"type": "organization"`.
///
/// [`BetaSpendLimitScope::Organization`]: variant@crate::types::beta::organization::spend_limits::BetaSpendLimitScope::Organization
/// [`SpendLimitSetScope::Organization`]: variant@crate::types::beta::organization::spend_limits::SpendLimitSetScope::Organization
#[derive(Clone, Default, Object)]
#[wire(both, tag = "organization")]
#[non_exhaustive]
pub struct BetaSpendLimitOrganizationScope {
    pub(crate) rest: Rest,
}

impl BetaSpendLimitOrganizationScope {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Carried by the [`BetaSpendLimitScope::OrganizationService`], [`BetaSpendSummaryScope::OrganizationService`],
/// and [`BetaSpendSummarySource::OrganizationService`] variants.
///
/// On the wire: a JSON object with `"type": "organization_service"`.
///
/// [`BetaSpendLimitScope::OrganizationService`]: variant@crate::types::beta::organization::spend_limits::BetaSpendLimitScope::OrganizationService
/// [`BetaSpendSummaryScope::OrganizationService`]: variant@crate::types::beta::organization::spend_limits::BetaSpendSummaryScope::OrganizationService
/// [`BetaSpendSummarySource::OrganizationService`]: variant@crate::types::beta::organization::spend_limits::BetaSpendSummarySource::OrganizationService
#[derive(Clone, Object)]
#[wire(reply, tag = "organization_service")]
#[non_exhaustive]
pub struct BetaSpendLimitOrganizationServiceScope {
    /// The `service` field.
    pub service: String,
    pub(crate) rest: Rest,
}

/// The `period` parameter of [`SpendLimitSetParams`] and [`IncreaseRequestApproveParams`].
///
/// Also the element type of the `period` parameter of [`EffectiveListParams`]; the type of the [`BetaSpendLimit::period`],
/// [`BetaSpendSummary::period`], and 2 other `period` fields.
///
/// [`SpendLimitSetParams`]: crate::types::beta::organization::spend_limits::SpendLimitSetParams
/// [`IncreaseRequestApproveParams`]: crate::types::beta::organization::spend_limits::increase_requests::IncreaseRequestApproveParams
/// [`EffectiveListParams`]: crate::types::beta::organization::spend_limits::effective::EffectiveListParams
/// [`BetaSpendLimit::period`]: field@crate::types::beta::organization::spend_limits::BetaSpendLimit::period
/// [`BetaSpendSummary::period`]: field@crate::types::beta::organization::spend_limits::BetaSpendSummary::period
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaSpendLimitPeriod {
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

impl BetaSpendLimitPeriod {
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

impl TryFrom<&str> for BetaSpendLimitPeriod {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaSpendLimitPeriod {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaSpendLimitPeriod {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaSpendLimitPeriod {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaSpendLimitPeriod {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaSpendLimitPeriod {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<BetaSpendLimitPeriod>> From<T> for Nullable<BetaSpendLimitPeriod> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

crate::optional::values!(BetaSpendLimitPeriod);

/// Carried by the [`BetaSpendLimitScope::RbacGroup`], [`BetaSpendSummaryScope::RbacGroup`], and [`BetaSpendSummarySource::RbacGroup`] variants.
///
/// On the wire: a JSON object with `"type": "rbac_group"`.
///
/// [`BetaSpendLimitScope::RbacGroup`]: variant@crate::types::beta::organization::spend_limits::BetaSpendLimitScope::RbacGroup
/// [`BetaSpendSummaryScope::RbacGroup`]: variant@crate::types::beta::organization::spend_limits::BetaSpendSummaryScope::RbacGroup
/// [`BetaSpendSummarySource::RbacGroup`]: variant@crate::types::beta::organization::spend_limits::BetaSpendSummarySource::RbacGroup
#[derive(Clone, Object)]
#[wire(reply, tag = "rbac_group")]
#[non_exhaustive]
pub struct BetaSpendLimitRbacGroupScope {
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
pub struct BetaSpendLimitScopedApiKeyActor {
    /// The `scoped_api_key_id` field.
    pub scoped_api_key_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaSpendLimitScope::SeatTier`], [`BetaSpendSummaryScope::SeatTier`], and [`BetaSpendSummarySource::SeatTier`] variants.
///
/// On the wire: a JSON object with `"type": "seat_tier"`.
///
/// [`BetaSpendLimitScope::SeatTier`]: variant@crate::types::beta::organization::spend_limits::BetaSpendLimitScope::SeatTier
/// [`BetaSpendSummaryScope::SeatTier`]: variant@crate::types::beta::organization::spend_limits::BetaSpendSummaryScope::SeatTier
/// [`BetaSpendSummarySource::SeatTier`]: variant@crate::types::beta::organization::spend_limits::BetaSpendSummarySource::SeatTier
#[derive(Clone, Object)]
#[wire(reply, tag = "seat_tier")]
#[non_exhaustive]
pub struct BetaSpendLimitSeatTierScope {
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
pub struct BetaSpendLimitUsageTierScope {
    pub(crate) rest: Rest,
}

/// A user within the organization. `name` and `email_address` are null when the underlying account is
/// unavailable or has been deleted; `deleted` is true only for deleted accounts.
///
/// On the wire: a JSON object with `"type": "user_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user_actor")]
#[non_exhaustive]
pub struct BetaSpendLimitUserActor {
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
#[wire(both, tag = "user")]
#[non_exhaustive]
pub struct BetaSpendLimitUserScope {
    /// Tagged ID of the member the spend limit applies to.
    pub user_id: String,
    pub(crate) rest: Rest,
}

impl BetaSpendLimitUserScope {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(user_id: impl Into<String>) -> Self {
        Self {
            user_id: user_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// Scope selecting one workspace of a Claude Console organization.
///
/// On the wire: a JSON object with `"type": "workspace"`.
#[derive(Clone, Object)]
#[wire(both, tag = "workspace")]
#[non_exhaustive]
pub struct BetaSpendLimitWorkspaceScope {
    /// Tagged ID of the workspace the spend limit applies to.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

impl BetaSpendLimitWorkspaceScope {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(workspace_id: impl Into<String>) -> Self {
        Self {
            workspace_id: workspace_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// Per-member effective-limit report row (`GET /spend_limits/effective`).
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaSpendSummary {
    /// The `actor` field.
    #[wire(lazy)]
    pub actor: BetaSpendSummaryActor,
    /// Effective limit amount as a non-negative integer decimal string in the minor unit of `currency`
    /// (cents for USD). `null` means no limit applies for this row's `period` — each period resolves
    /// independently, so another period may still cap this member.
    #[wire(required)]
    pub amount: Option<String>,
    /// The `auto_raise` of the limit that `spend_limit_id` identifies: `null` unless `source` is the
    /// member's own per-user limit (type `user`) and that limit has an automatic raise.
    #[wire(required, lazy)]
    pub auto_raise: Option<BetaSpendLimitAutoRaise>,
    /// ISO 4217 code of the organization's billing currency; the unit for `amount` and `period_to_date_spend`.
    pub currency: String,
    /// Period this row's effective limit and spend are reported for.
    pub period: BetaSpendLimitPeriod,
    /// The member's spend so far in the current period, as a non-negative decimal string in the minor
    /// unit of `currency` (cents for USD). May carry fractional minor units up to three decimal places
    /// (e.g. `"12050.5"`) — metered usage is not rounded to whole cents. Reads as `"0"` when the spend
    /// reading is temporarily unavailable.
    pub period_to_date_spend: String,
    /// The `scope` field.
    #[wire(lazy)]
    pub scope: BetaSpendSummaryScope,
    /// The `source` field.
    #[wire(lazy)]
    pub source: BetaSpendSummarySource,
    /// The `spend_limit_id` field.
    pub spend_limit_id: String,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaSpendSummary::actor`] field.
///
/// [`BetaSpendSummary::actor`]: field@crate::types::beta::organization::spend_limits::BetaSpendSummary::actor
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaSpendSummaryActor {
    /// A user within the organization. `name` and `email_address` are null when the underlying account
    /// is unavailable or has been deleted; `deleted` is true only for deleted accounts.
    ///
    /// `"type": "user_actor"`
    #[doc(alias = "user_actor")]
    #[wire("user_actor")]
    User(BetaSpendLimitUserActor),
    /// A scoped Admin API key acting on behalf of the organization.
    ///
    /// `"type": "scoped_api_key_actor"`
    #[doc(alias = "scoped_api_key_actor")]
    #[wire("scoped_api_key_actor")]
    ScopedApiKey(BetaSpendLimitScopedApiKeyActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaSpendSummaryActor {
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

impl From<BetaSpendLimitUserActor> for BetaSpendSummaryActor {
    #[inline]
    fn from(value: BetaSpendLimitUserActor) -> Self {
        Self::User(value)
    }
}

impl From<BetaSpendLimitScopedApiKeyActor> for BetaSpendSummaryActor {
    #[inline]
    fn from(value: BetaSpendLimitScopedApiKeyActor) -> Self {
        Self::ScopedApiKey(value)
    }
}

/// The type of the [`BetaSpendSummary::scope`] field.
///
/// [`BetaSpendSummary::scope`]: field@crate::types::beta::organization::spend_limits::BetaSpendSummary::scope
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaSpendSummaryScope {
    /// Scope selecting a single member of the organization.
    ///
    /// `"type": "user"`
    #[wire("user")]
    User(BetaSpendLimitUserScope),
    /// `"type": "seat_tier"`
    #[wire("seat_tier")]
    SeatTier(BetaSpendLimitSeatTierScope),
    /// `"type": "rbac_group"`
    #[wire("rbac_group")]
    RbacGroup(BetaSpendLimitRbacGroupScope),
    /// `"type": "organization_service"`
    #[wire("organization_service")]
    OrganizationService(BetaSpendLimitOrganizationServiceScope),
    /// `"type": "organization"`
    #[wire("organization")]
    Organization(BetaSpendLimitOrganizationScope),
    /// Scope selecting one workspace of a Claude Console organization.
    ///
    /// `"type": "workspace"`
    #[wire("workspace")]
    Workspace(BetaSpendLimitWorkspaceScope),
    /// Scope of the monthly spend cap Anthropic sets for a Claude Console organization from its usage
    /// tier, or a higher cap Anthropic granted the organization. Read-only; its `created_at` and `updated_at`
    /// are the organization's creation time, so `amount` can change while `updated_at` stays the same.
    ///
    /// `"type": "usage_tier"`
    #[wire("usage_tier")]
    UsageTier(BetaSpendLimitUsageTierScope),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaSpendSummaryScope {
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

impl From<BetaSpendLimitUserScope> for BetaSpendSummaryScope {
    #[inline]
    fn from(value: BetaSpendLimitUserScope) -> Self {
        Self::User(value)
    }
}

impl From<BetaSpendLimitSeatTierScope> for BetaSpendSummaryScope {
    #[inline]
    fn from(value: BetaSpendLimitSeatTierScope) -> Self {
        Self::SeatTier(value)
    }
}

impl From<BetaSpendLimitRbacGroupScope> for BetaSpendSummaryScope {
    #[inline]
    fn from(value: BetaSpendLimitRbacGroupScope) -> Self {
        Self::RbacGroup(value)
    }
}

impl From<BetaSpendLimitOrganizationServiceScope> for BetaSpendSummaryScope {
    #[inline]
    fn from(value: BetaSpendLimitOrganizationServiceScope) -> Self {
        Self::OrganizationService(value)
    }
}

impl From<BetaSpendLimitOrganizationScope> for BetaSpendSummaryScope {
    #[inline]
    fn from(value: BetaSpendLimitOrganizationScope) -> Self {
        Self::Organization(value)
    }
}

impl From<BetaSpendLimitWorkspaceScope> for BetaSpendSummaryScope {
    #[inline]
    fn from(value: BetaSpendLimitWorkspaceScope) -> Self {
        Self::Workspace(value)
    }
}

impl From<BetaSpendLimitUsageTierScope> for BetaSpendSummaryScope {
    #[inline]
    fn from(value: BetaSpendLimitUsageTierScope) -> Self {
        Self::UsageTier(value)
    }
}

/// The type of the [`BetaSpendSummary::source`] field.
///
/// [`BetaSpendSummary::source`]: field@crate::types::beta::organization::spend_limits::BetaSpendSummary::source
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaSpendSummarySource {
    /// Scope selecting a single member of the organization.
    ///
    /// `"type": "user"`
    #[wire("user")]
    User(BetaSpendLimitUserScope),
    /// `"type": "seat_tier"`
    #[wire("seat_tier")]
    SeatTier(BetaSpendLimitSeatTierScope),
    /// `"type": "rbac_group"`
    #[wire("rbac_group")]
    RbacGroup(BetaSpendLimitRbacGroupScope),
    /// `"type": "organization_service"`
    #[wire("organization_service")]
    OrganizationService(BetaSpendLimitOrganizationServiceScope),
    /// `"type": "organization"`
    #[wire("organization")]
    Organization(BetaSpendLimitOrganizationScope),
    /// Scope selecting one workspace of a Claude Console organization.
    ///
    /// `"type": "workspace"`
    #[wire("workspace")]
    Workspace(BetaSpendLimitWorkspaceScope),
    /// Scope of the monthly spend cap Anthropic sets for a Claude Console organization from its usage
    /// tier, or a higher cap Anthropic granted the organization. Read-only; its `created_at` and `updated_at`
    /// are the organization's creation time, so `amount` can change while `updated_at` stays the same.
    ///
    /// `"type": "usage_tier"`
    #[wire("usage_tier")]
    UsageTier(BetaSpendLimitUsageTierScope),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaSpendSummarySource {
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

impl From<BetaSpendLimitUserScope> for BetaSpendSummarySource {
    #[inline]
    fn from(value: BetaSpendLimitUserScope) -> Self {
        Self::User(value)
    }
}

impl From<BetaSpendLimitSeatTierScope> for BetaSpendSummarySource {
    #[inline]
    fn from(value: BetaSpendLimitSeatTierScope) -> Self {
        Self::SeatTier(value)
    }
}

impl From<BetaSpendLimitRbacGroupScope> for BetaSpendSummarySource {
    #[inline]
    fn from(value: BetaSpendLimitRbacGroupScope) -> Self {
        Self::RbacGroup(value)
    }
}

impl From<BetaSpendLimitOrganizationServiceScope> for BetaSpendSummarySource {
    #[inline]
    fn from(value: BetaSpendLimitOrganizationServiceScope) -> Self {
        Self::OrganizationService(value)
    }
}

impl From<BetaSpendLimitOrganizationScope> for BetaSpendSummarySource {
    #[inline]
    fn from(value: BetaSpendLimitOrganizationScope) -> Self {
        Self::Organization(value)
    }
}

impl From<BetaSpendLimitWorkspaceScope> for BetaSpendSummarySource {
    #[inline]
    fn from(value: BetaSpendLimitWorkspaceScope) -> Self {
        Self::Workspace(value)
    }
}

impl From<BetaSpendLimitUsageTierScope> for BetaSpendSummarySource {
    #[inline]
    fn from(value: BetaSpendLimitUsageTierScope) -> Self {
        Self::UsageTier(value)
    }
}

/// Returned by [`SpendLimits::delete`].
///
/// On the wire: a JSON object with `"type": "spend_limit_deleted"`.
///
/// [`SpendLimits::delete`]: crate::resources::beta::organization::spend_limits::SpendLimits::delete
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "spend_limit_deleted")]
#[non_exhaustive]
pub struct SpendLimitDeleteResponse {
    /// The `id` field.
    #[deprecated(note = "Use `spend_limit_id` instead; `id` always has the same value.")]
    pub id: String,
    /// ID of the deleted spend limit.
    pub spend_limit_id: String,
    pub(crate) rest: Rest,
}

impl SpendLimitDeleteResponse {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// Parameters for [`SpendLimits::retrieve`](crate::resources::beta::organization::spend_limits::SpendLimits::retrieve).
///
/// `spend_limit_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// This struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SpendLimitRetrieveParams {
    /// ID of the Spend Limit.
    pub spend_limit_id: String,
}

impl SpendLimitRetrieveParams {
    /// Creates the params from the required `spend_limit_id`.
    #[must_use]
    pub fn new(spend_limit_id: impl Into<String>) -> Self {
        Self {
            spend_limit_id: spend_limit_id.into(),
        }
    }
}

impl IntoParams<SpendLimitRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<SpendLimitRetrieveParams> {
        SpendLimitRetrieveParams::new(self)
    }
}

impl IntoParams<SpendLimitRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<SpendLimitRetrieveParams> {
        SpendLimitRetrieveParams::new(self)
    }
}

impl IntoParams<SpendLimitRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<SpendLimitRetrieveParams> {
        SpendLimitRetrieveParams::new(self)
    }
}

/// The element type of the `scope_type` parameter of [`SpendLimitListParams`].
///
/// [`SpendLimitListParams`]: crate::types::beta::organization::spend_limits::SpendLimitListParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum SpendLimitListScopeTypeItem {
    /// Wire value: `organization`.
    Organization,
    /// Wire value: `organization_service`.
    OrganizationService,
    /// Wire value: `rbac_group`.
    RbacGroup,
    /// Wire value: `seat_tier`.
    SeatTier,
    /// Wire value: `usage_tier`.
    UsageTier,
    /// Wire value: `user`.
    User,
    /// Wire value: `workspace`.
    Workspace,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl SpendLimitListScopeTypeItem {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Organization => "organization",
            Self::OrganizationService => "organization_service",
            Self::RbacGroup => "rbac_group",
            Self::SeatTier => "seat_tier",
            Self::UsageTier => "usage_tier",
            Self::User => "user",
            Self::Workspace => "workspace",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "organization",
            "organization_service",
            "rbac_group",
            "seat_tier",
            "usage_tier",
            "user",
            "workspace",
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
            "organization" => Some(Self::Organization),
            "organization_service" => Some(Self::OrganizationService),
            "rbac_group" => Some(Self::RbacGroup),
            "seat_tier" => Some(Self::SeatTier),
            "usage_tier" => Some(Self::UsageTier),
            "user" => Some(Self::User),
            "workspace" => Some(Self::Workspace),
            _ => None,
        }
    }
}

impl TryFrom<&str> for SpendLimitListScopeTypeItem {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for SpendLimitListScopeTypeItem {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for SpendLimitListScopeTypeItem {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for SpendLimitListScopeTypeItem {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for SpendLimitListScopeTypeItem {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for SpendLimitListScopeTypeItem {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`SpendLimits::list`](crate::resources::beta::organization::spend_limits::SpendLimits::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct SpendLimitListParams {
    /// Maximum number of limits per page. Defaults to `20`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Opaque cursor from a previous response's `next_page` field.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Return only limits with these scope types. Omit for all. A scope type that doesn't apply to the
    /// organization gets a 400 error.
    ///
    /// Sent as the `scope_type[]` query parameter, once for each item.
    pub scope_type: Option<Vec<SpendLimitListScopeTypeItem>>,
    /// Return only the limits whose `scope.workspace_id` is this workspace (`wrkspc_...`). Claude Console
    /// organizations only; other organizations get a 400 error.
    ///
    /// Sent as the `workspace_id` query parameter.
    pub workspace_id: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `spend-limit-reads-2026-09-26`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl SpendLimitListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Maximum number of limits per page. Defaults to `20`.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page` field.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Return only limits with these scope types. Omit for all. A scope type that doesn't apply to the
    /// organization gets a 400 error.
    #[must_use]
    pub fn scope_type(
        mut self,
        value: impl crate::IntoOption<Vec<SpendLimitListScopeTypeItem>>,
    ) -> Self {
        self.scope_type = value.into_option();
        self
    }

    /// Return only the limits whose `scope.workspace_id` is this workspace (`wrkspc_...`). Claude Console
    /// organizations only; other organizations get a 400 error.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `spend-limit-reads-2026-09-26`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`scope_type`](field@Self::scope_type).
    #[must_use]
    pub fn add_scope_type(mut self, value: impl Into<SpendLimitListScopeTypeItem>) -> Self {
        self.scope_type.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`SpendLimits::delete`](crate::resources::beta::organization::spend_limits::SpendLimits::delete).
///
/// `spend_limit_id` is the only required value, so the method also accepts it alone: `delete("…")`.
/// This struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SpendLimitDeleteParams {
    /// ID of the Spend Limit.
    pub spend_limit_id: String,
}

impl SpendLimitDeleteParams {
    /// Creates the params from the required `spend_limit_id`.
    #[must_use]
    pub fn new(spend_limit_id: impl Into<String>) -> Self {
        Self {
            spend_limit_id: spend_limit_id.into(),
        }
    }
}

impl IntoParams<SpendLimitDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<SpendLimitDeleteParams> {
        SpendLimitDeleteParams::new(self)
    }
}

impl IntoParams<SpendLimitDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<SpendLimitDeleteParams> {
        SpendLimitDeleteParams::new(self)
    }
}

impl IntoParams<SpendLimitDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<SpendLimitDeleteParams> {
        SpendLimitDeleteParams::new(self)
    }
}

/// What the limit applies to. Claude Enterprise organizations set `user` limits. Claude Console organizations
/// set `organization` and `workspace` limits. Any other combination returns 400\. Setting `organization`
/// and `workspace` limits through the API is in an early access preview. To request access, contact
/// your Anthropic account team.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum SpendLimitSetScope {
    /// Scope selecting a single member of the organization.
    ///
    /// `"type": "user"`
    #[wire("user")]
    User(BetaSpendLimitUserScope),
    /// `"type": "organization"`
    #[wire("organization")]
    Organization(BetaSpendLimitOrganizationScope),
    /// Scope selecting one workspace of a Claude Console organization.
    ///
    /// `"type": "workspace"`
    #[wire("workspace")]
    Workspace(BetaSpendLimitWorkspaceScope),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl SpendLimitSetScope {
    /// Creates a value whose `type` field is `user`.
    ///
    /// Scope selecting a single member of the organization.
    #[must_use]
    pub fn user(user_id: impl Into<String>) -> Self {
        Self::User(BetaSpendLimitUserScope::new(user_id))
    }

    /// Creates a value whose `type` field is `organization`.
    #[must_use]
    #[inline]
    pub fn organization() -> Self {
        Self::Organization(BetaSpendLimitOrganizationScope::new())
    }

    /// Creates a value whose `type` field is `workspace`.
    ///
    /// Scope selecting one workspace of a Claude Console organization.
    #[must_use]
    pub fn workspace(workspace_id: impl Into<String>) -> Self {
        Self::Workspace(BetaSpendLimitWorkspaceScope::new(workspace_id))
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::User(_) => "user",
            Self::Organization(_) => "organization",
            Self::Workspace(_) => "workspace",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaSpendLimitUserScope> for SpendLimitSetScope {
    #[inline]
    fn from(value: BetaSpendLimitUserScope) -> Self {
        Self::User(value)
    }
}

impl From<BetaSpendLimitOrganizationScope> for SpendLimitSetScope {
    #[inline]
    fn from(value: BetaSpendLimitOrganizationScope) -> Self {
        Self::Organization(value)
    }
}

impl From<BetaSpendLimitWorkspaceScope> for SpendLimitSetScope {
    #[inline]
    fn from(value: BetaSpendLimitWorkspaceScope) -> Self {
        Self::Workspace(value)
    }
}

impl TryFrom<serde_json::Value> for SpendLimitSetScope {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// Parameters for [`SpendLimits::set`](crate::resources::beta::organization::spend_limits::SpendLimits::set).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct SpendLimitSetParams {
    /// Limit amount as a non-negative integer decimal string in the minor unit of the organization's
    /// billing currency (cents for USD): "50000" is $500.00. `null` sets an explicit no-limit override
    /// for this scope and `period` only — each period resolves independently, so caps for other periods
    /// still apply.
    #[wire(required)]
    pub amount: Option<String>,
    /// What the limit applies to. Claude Enterprise organizations set `user` limits. Claude Console organizations
    /// set `organization` and `workspace` limits. Any other combination returns 400\. Setting `organization`
    /// and `workspace` limits through the API is in an early access preview. To request access, contact
    /// your Anthropic account team.
    pub scope: SpendLimitSetScope,
    /// The `period` field.
    pub period: Option<BetaSpendLimitPeriod>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl SpendLimitSetParams {
    /// Limit amount as a non-negative integer decimal string in the minor unit of the organization's
    /// billing currency (cents for USD): "50000" is $500.00. `null` sets an explicit no-limit override
    /// for this scope and `period` only — each period resolves independently, so caps for other periods
    /// still apply.
    ///
    /// Pass `None` to send `null`.
    #[must_use]
    pub fn amount(mut self, value: impl crate::types::TextOrNull) -> Self {
        self.amount = value.into_option();
        self.rest.reset(Self::SHAPE, "amount");
        self
    }

    /// What the limit applies to. Claude Enterprise organizations set `user` limits. Claude Console organizations
    /// set `organization` and `workspace` limits. Any other combination returns 400\. Setting `organization`
    /// and `workspace` limits through the API is in an early access preview. To request access, contact
    /// your Anthropic account team.
    #[must_use]
    pub fn scope(mut self, value: impl Into<SpendLimitSetScope>) -> Self {
        self.scope = value.into();
        self.rest.reset(Self::SHAPE, "scope");
        self
    }

    /// Sets [`period`](field@Self::period).
    #[must_use]
    pub fn period(mut self, value: impl crate::IntoOption<BetaSpendLimitPeriod>) -> Self {
        self.period = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`SpendLimitSetParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `amount`
/// - `scope`
#[must_use]
pub struct SpendLimitSetParamsBuilder<_S>(SpendLimitSetParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum amount {}

    #[derive(Debug)]
    pub enum scope {}

    impl SpendLimitSetParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](SpendLimitSetParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> SpendLimitSetParamsBuilder<(Unset<amount>, Unset<scope>)> {
            let blank = Self {
                amount: Wire::empty(),
                scope: Wire::empty(),
                period: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            SpendLimitSetParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> SpendLimitSetParamsBuilder<(_S1, _S2)> {
    /// Limit amount as a non-negative integer decimal string in the minor unit of the organization's
    /// billing currency (cents for USD): "50000" is $500.00. `null` sets an explicit no-limit override
    /// for this scope and `period` only — each period resolves independently, so caps for other periods
    /// still apply.
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn amount(
        mut self,
        value: impl crate::types::TextOrNull,
    ) -> SpendLimitSetParamsBuilder<(Set, _S2)> {
        self.0 = self.0.amount(value);
        SpendLimitSetParamsBuilder(self.0, PhantomData)
    }

    /// What the limit applies to. Claude Enterprise organizations set `user` limits. Claude Console organizations
    /// set `organization` and `workspace` limits. Any other combination returns 400\. Setting `organization`
    /// and `workspace` limits through the API is in an early access preview. To request access, contact
    /// your Anthropic account team.
    #[inline]
    pub fn scope(
        mut self,
        value: impl Into<SpendLimitSetScope>,
    ) -> SpendLimitSetParamsBuilder<(_S1, Set)> {
        self.0 = self.0.scope(value);
        SpendLimitSetParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> SpendLimitSetParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> SpendLimitSetParamsBuilder<_S> {
    /// Sets [`period`](field@SpendLimitSetParams::period).
    #[inline]
    pub fn period(mut self, value: impl crate::IntoOption<BetaSpendLimitPeriod>) -> Self {
        self.0 = self.0.period(value);
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@SpendLimitSetParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`SpendLimitSetParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for SpendLimitSetParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for SpendLimitSetParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("SpendLimitSetParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl SpendLimitRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/spend_limits/{}",
            crate::dispatch::path_segment("spend_limit_id", &self.spend_limit_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.spend_limits.retrieve",
                    "/v1/organizations/spend_limits/{spend_limit_id}",
                )
                .path_ids(&["anthropic.organization.spend_limit.id"])
            },
            http::Method::GET,
            path,
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl SpendLimitListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.spend_limits.list",
                    "/v1/organizations/spend_limits",
                )
                .query(&["limit", "page", "scope_type", "workspace_id"])
            },
            http::Method::GET,
            "/v1/organizations/spend_limits",
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .query("scope_type", &self.scope_type)
        .query("workspace_id", &self.workspace_id)
        .list_header(
            "anthropic-beta",
            &self.betas,
            "spend-limit-reads-2026-09-26",
        )
        .qualifiers(&[("beta", "true")])
    }
}

impl SpendLimitDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/spend_limits/{}",
            crate::dispatch::path_segment("spend_limit_id", &self.spend_limit_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.spend_limits.delete",
                    "/v1/organizations/spend_limits/{spend_limit_id}",
                )
                .path_ids(&["anthropic.organization.spend_limit.id"])
            },
            http::Method::DELETE,
            path,
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl SpendLimitSetParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.spend_limits.set",
                    "/v1/organizations/spend_limits",
                )
                .created_id("anthropic.organization.spend_limit.id", "id")
            },
            http::Method::POST,
            "/v1/organizations/spend_limits",
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
        .json(self)
    }
}

#[doc(no_inline)]
pub use crate::types::beta::BetaSpendLimitsAdminApiWritesNotEnabledErrorDetails;
