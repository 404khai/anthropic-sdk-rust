// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownValue, UnknownVariant,
        beta::organization::spend_limits::{
            BetaSpendLimit, BetaSpendLimitPeriod, BetaSpendLimitScopedApiKeyActor,
            BetaSpendLimitUserActor, BetaSpendSummary,
        },
    },
    wire::{Rest, Wire},
};

/// Returned by [`IncreaseRequests::retrieve`] and [`IncreaseRequests::deny`].
///
/// Also the item type of pages returned by [`IncreaseRequests::list`].
///
/// On the wire: a JSON object with `"type": "spend_limit_increase_request"`.
///
/// [`IncreaseRequests::retrieve`]: crate::resources::beta::organization::spend_limits::increase_requests::IncreaseRequests::retrieve
/// [`IncreaseRequests::deny`]: crate::resources::beta::organization::spend_limits::increase_requests::IncreaseRequests::deny
/// [`IncreaseRequests::list`]: crate::resources::beta::organization::spend_limits::increase_requests::IncreaseRequests::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "spend_limit_increase_request")]
#[non_exhaustive]
pub struct BetaSpendLimitIncreaseRequest {
    /// The `id` field.
    pub id: String,
    /// Who submitted the increase request.
    #[wire(lazy)]
    pub actor: BetaSpendLimitIncreaseRequestActor,
    /// The `created_at` field.
    pub created_at: Timestamp,
    /// The `period` field.
    pub period: BetaSpendLimitPeriod,
    /// How the request was resolved, or `null` while it is pending.
    #[wire(required, lazy)]
    pub resolution: Option<BetaSpendLimitIncreaseRequestResolution>,
    /// The `resolved_at` field.
    #[wire(required)]
    pub resolved_at: Option<Timestamp>,
    /// Who approved or denied the increase request.
    #[wire(required, lazy)]
    pub resolved_by: Option<BetaSpendLimitIncreaseRequestResolvedBy>,
    /// Per-member effective-limit report row (`GET /spend_limits/effective`).
    #[wire(required, lazy)]
    pub spend_summary: Option<BetaSpendSummary>,
    /// The `status` field.
    pub status: BetaSpendLimitIncreaseRequestStatus,
    pub(crate) rest: Rest,
}

impl BetaSpendLimitIncreaseRequest {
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

/// Who submitted the increase request.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaSpendLimitIncreaseRequestActor {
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

impl BetaSpendLimitIncreaseRequestActor {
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

impl From<BetaSpendLimitUserActor> for BetaSpendLimitIncreaseRequestActor {
    #[inline]
    fn from(value: BetaSpendLimitUserActor) -> Self {
        Self::User(value)
    }
}

impl From<BetaSpendLimitScopedApiKeyActor> for BetaSpendLimitIncreaseRequestActor {
    #[inline]
    fn from(value: BetaSpendLimitScopedApiKeyActor) -> Self {
        Self::ScopedApiKey(value)
    }
}

/// The request was approved automatically under the organization's auto-approval setting. The member's
/// per-user limit for the request's `period` was raised by a fixed amount for the rest of that period.
/// While the raise is in place, that limit's `auto_raise` field says when it expires.
///
/// On the wire: a JSON object with `"type": "auto_approval"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "auto_approval")]
#[non_exhaustive]
pub struct BetaSpendLimitIncreaseRequestAutoApprovalResolution {
    /// The per-user limit the approval set, as a non-negative integer decimal string in the minor unit
    /// of `currency`.
    pub amount: String,
    /// ISO 4217 code of the currency of `amount` and `increase_amount`.
    pub currency: String,
    /// What the approval added to the limit that stopped the member, as a non-negative integer decimal
    /// string in the minor unit of `currency`.
    pub increase_amount: String,
    pub(crate) rest: Rest,
}

/// The request was resolved in some way other than automatic approval: an approve or deny call to this
/// API, an admin's action in claude.ai, or an action by Anthropic.
///
/// On the wire: a JSON object with `"type": "decision"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "decision")]
#[non_exhaustive]
pub struct BetaSpendLimitIncreaseRequestDecisionResolution {
    pub(crate) rest: Rest,
}

/// How the request was resolved: `auto_approval` when it was approved automatically under the organization's
/// auto-approval setting, and `decision` for every other resolution (an approve or deny call to this
/// API, an admin's action in claude.ai, or an action by Anthropic).
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaSpendLimitIncreaseRequestResolution {
    /// The request was resolved in some way other than automatic approval: an approve or deny call to
    /// this API, an admin's action in claude.ai, or an action by Anthropic.
    ///
    /// `"type": "decision"`
    #[wire("decision")]
    Decision(BetaSpendLimitIncreaseRequestDecisionResolution),
    /// The request was approved automatically under the organization's auto-approval setting. The member's
    /// per-user limit for the request's `period` was raised by a fixed amount for the rest of that period.
    /// While the raise is in place, that limit's `auto_raise` field says when it expires.
    ///
    /// `"type": "auto_approval"`
    #[wire("auto_approval")]
    AutoApproval(BetaSpendLimitIncreaseRequestAutoApprovalResolution),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaSpendLimitIncreaseRequestResolution {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Decision(_) => "decision",
            Self::AutoApproval(_) => "auto_approval",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaSpendLimitIncreaseRequestDecisionResolution>
    for BetaSpendLimitIncreaseRequestResolution
{
    #[inline]
    fn from(value: BetaSpendLimitIncreaseRequestDecisionResolution) -> Self {
        Self::Decision(value)
    }
}

impl From<BetaSpendLimitIncreaseRequestAutoApprovalResolution>
    for BetaSpendLimitIncreaseRequestResolution
{
    #[inline]
    fn from(value: BetaSpendLimitIncreaseRequestAutoApprovalResolution) -> Self {
        Self::AutoApproval(value)
    }
}

/// Who approved or denied the increase request.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaSpendLimitIncreaseRequestResolvedBy {
    /// A user within the organization. `name` and `email_address` are null when the underlying account
    /// is unavailable or has been deleted; `deleted` is true only for deleted accounts.
    ///
    /// `"type": "user_actor"`
    #[wire("user_actor")]
    UserActor(BetaSpendLimitUserActor),
    /// A scoped Admin API key acting on behalf of the organization.
    ///
    /// `"type": "scoped_api_key_actor"`
    #[wire("scoped_api_key_actor")]
    ScopedApiKeyActor(BetaSpendLimitScopedApiKeyActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaSpendLimitIncreaseRequestResolvedBy {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::UserActor(_) => "user_actor",
            Self::ScopedApiKeyActor(_) => "scoped_api_key_actor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaSpendLimitUserActor> for BetaSpendLimitIncreaseRequestResolvedBy {
    #[inline]
    fn from(value: BetaSpendLimitUserActor) -> Self {
        Self::UserActor(value)
    }
}

impl From<BetaSpendLimitScopedApiKeyActor> for BetaSpendLimitIncreaseRequestResolvedBy {
    #[inline]
    fn from(value: BetaSpendLimitScopedApiKeyActor) -> Self {
        Self::ScopedApiKeyActor(value)
    }
}

/// The element type of the `status` parameter of [`IncreaseRequestListParams`].
///
/// Also the type of the [`BetaSpendLimitIncreaseRequest::status`] and [`IncreaseRequestApproveResponse::status`] fields.
///
/// [`IncreaseRequestListParams`]: crate::types::beta::organization::spend_limits::increase_requests::IncreaseRequestListParams
/// [`BetaSpendLimitIncreaseRequest::status`]: field@crate::types::beta::organization::spend_limits::increase_requests::BetaSpendLimitIncreaseRequest::status
/// [`IncreaseRequestApproveResponse::status`]: field@crate::types::beta::organization::spend_limits::increase_requests::IncreaseRequestApproveResponse::status
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaSpendLimitIncreaseRequestStatus {
    /// Wire value: `approved`.
    Approved,
    /// Wire value: `denied`.
    Denied,
    /// Wire value: `pending`.
    Pending,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaSpendLimitIncreaseRequestStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Approved => "approved",
            Self::Denied => "denied",
            Self::Pending => "pending",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["approved", "denied", "pending"]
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
            "approved" => Some(Self::Approved),
            "denied" => Some(Self::Denied),
            "pending" => Some(Self::Pending),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaSpendLimitIncreaseRequestStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaSpendLimitIncreaseRequestStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaSpendLimitIncreaseRequestStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaSpendLimitIncreaseRequestStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaSpendLimitIncreaseRequestStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaSpendLimitIncreaseRequestStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Returned by [`IncreaseRequests::approve`].
///
/// On the wire: a JSON object with `"type": "spend_limit_increase_request"`.
///
/// [`IncreaseRequests::approve`]: crate::resources::beta::organization::spend_limits::increase_requests::IncreaseRequests::approve
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "spend_limit_increase_request")]
#[non_exhaustive]
pub struct IncreaseRequestApproveResponse {
    /// The `id` field.
    pub id: String,
    /// Who submitted the increase request.
    #[wire(lazy)]
    pub actor: BetaSpendLimitIncreaseRequestActor,
    /// The `created_at` field.
    pub created_at: Timestamp,
    /// The `period` field.
    pub period: BetaSpendLimitPeriod,
    /// How the request was resolved, or `null` while it is pending.
    #[wire(required, lazy)]
    pub resolution: Option<BetaSpendLimitIncreaseRequestResolution>,
    /// The `resolved_at` field.
    #[wire(required)]
    pub resolved_at: Option<Timestamp>,
    /// Who approved or denied the increase request.
    #[wire(required, lazy)]
    pub resolved_by: Option<BetaSpendLimitIncreaseRequestResolvedBy>,
    /// A configured spend limit: a cap on metered spend for one scope and period.
    #[wire(required, lazy)]
    pub spend_limit: Option<BetaSpendLimit>,
    /// Per-member effective-limit report row (`GET /spend_limits/effective`).
    #[wire(required, lazy)]
    pub spend_summary: Option<BetaSpendSummary>,
    /// The `status` field.
    pub status: BetaSpendLimitIncreaseRequestStatus,
    pub(crate) rest: Rest,
}

impl IncreaseRequestApproveResponse {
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

/// Parameters for [`IncreaseRequests::retrieve`](crate::resources::beta::organization::spend_limits::increase_requests::IncreaseRequests::retrieve).
///
/// `spend_limit_increase_request_id` is the only required value, so the method also accepts it alone:
/// `retrieve("…")`. This struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct IncreaseRequestRetrieveParams {
    /// ID of the spend limit increase request.
    pub spend_limit_increase_request_id: String,
}

impl IncreaseRequestRetrieveParams {
    /// Creates the params from the required `spend_limit_increase_request_id`.
    #[must_use]
    pub fn new(spend_limit_increase_request_id: impl Into<String>) -> Self {
        Self {
            spend_limit_increase_request_id: spend_limit_increase_request_id.into(),
        }
    }
}

impl IntoParams<IncreaseRequestRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<IncreaseRequestRetrieveParams> {
        IncreaseRequestRetrieveParams::new(self)
    }
}

impl IntoParams<IncreaseRequestRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<IncreaseRequestRetrieveParams> {
        IncreaseRequestRetrieveParams::new(self)
    }
}

impl IntoParams<IncreaseRequestRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<IncreaseRequestRetrieveParams> {
        IncreaseRequestRetrieveParams::new(self)
    }
}

/// Parameters for [`IncreaseRequests::list`](crate::resources::beta::organization::spend_limits::increase_requests::IncreaseRequests::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct IncreaseRequestListParams {
    /// Filter by requester, as `user_...` tagged IDs.
    ///
    /// Sent as the `actor_ids[]` query parameter, once for each item.
    pub actor_ids: Option<Vec<String>>,
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Opaque cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Filter by status. Omit to return all.
    ///
    /// Sent as the `status[]` query parameter, once for each item.
    pub status: Option<Vec<BetaSpendLimitIncreaseRequestStatus>>,
}

impl IncreaseRequestListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter by requester, as `user_...` tagged IDs.
    #[must_use]
    pub fn actor_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.actor_ids = value.into_option();
        self
    }

    /// Sets [`limit`](field@Self::limit).
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Filter by status. Omit to return all.
    #[must_use]
    pub fn status(
        mut self,
        value: impl crate::IntoOption<Vec<BetaSpendLimitIncreaseRequestStatus>>,
    ) -> Self {
        self.status = value.into_option();
        self
    }

    /// Appends to [`actor_ids`](field@Self::actor_ids).
    #[must_use]
    pub fn add_actor_id(mut self, value: impl Into<String>) -> Self {
        self.actor_ids.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`status`](field@Self::status).
    #[must_use]
    pub fn add_status(mut self, value: impl Into<BetaSpendLimitIncreaseRequestStatus>) -> Self {
        self.status.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`IncreaseRequests::approve`](crate::resources::beta::organization::spend_limits::increase_requests::IncreaseRequests::approve).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct IncreaseRequestApproveParams {
    /// ID of the spend limit increase request.
    #[wire(beside)]
    pub spend_limit_increase_request_id: String,
    /// New per-user spend limit as a non-negative integer decimal string (minor units).
    pub amount: String,
    /// The `period` field.
    pub period: Nullable<BetaSpendLimitPeriod>,
    /// The `suppress_notification` field.
    pub suppress_notification: Option<bool>,
    pub(crate) rest: Rest,
}

impl IncreaseRequestApproveParams {
    /// New per-user spend limit as a non-negative integer decimal string (minor units).
    #[must_use]
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = value.into();
        self.rest.reset(Self::SHAPE, "amount");
        self
    }

    /// Sets [`period`](field@Self::period).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn period(mut self, value: impl crate::IntoNullable<BetaSpendLimitPeriod>) -> Self {
        self.period = value.into();
        self
    }

    /// Sets [`suppress_notification`](field@Self::suppress_notification).
    #[must_use]
    pub fn suppress_notification(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.suppress_notification = value.into_option();
        self
    }
}

/// A builder for [`IncreaseRequestApproveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `spend_limit_increase_request_id`
/// - `amount`
#[must_use]
pub struct IncreaseRequestApproveParamsBuilder<_S>(
    IncreaseRequestApproveParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum spend_limit_increase_request_id {}

    #[derive(Debug)]
    pub enum amount {}

    impl IncreaseRequestApproveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](IncreaseRequestApproveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> IncreaseRequestApproveParamsBuilder<(
            Unset<spend_limit_increase_request_id>,
            Unset<amount>,
        )> {
            let blank = Self {
                spend_limit_increase_request_id: Wire::empty(),
                amount: Wire::empty(),
                period: Wire::empty(),
                suppress_notification: Wire::empty(),
                rest: Rest::NONE,
            };
            IncreaseRequestApproveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> IncreaseRequestApproveParamsBuilder<(_S1, _S2)> {
    /// Sets [`spend_limit_increase_request_id`](field@IncreaseRequestApproveParams::spend_limit_increase_request_id).
    #[inline]
    pub fn spend_limit_increase_request_id(
        mut self,
        value: impl Into<String>,
    ) -> IncreaseRequestApproveParamsBuilder<(Set, _S2)> {
        self.0.spend_limit_increase_request_id = value.into();
        IncreaseRequestApproveParamsBuilder(self.0, PhantomData)
    }

    /// New per-user spend limit as a non-negative integer decimal string (minor units).
    #[inline]
    pub fn amount(
        mut self,
        value: impl Into<String>,
    ) -> IncreaseRequestApproveParamsBuilder<(_S1, Set)> {
        self.0 = self.0.amount(value);
        IncreaseRequestApproveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> IncreaseRequestApproveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> IncreaseRequestApproveParamsBuilder<_S> {
    /// Sets [`period`](field@IncreaseRequestApproveParams::period).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn period(mut self, value: impl crate::IntoNullable<BetaSpendLimitPeriod>) -> Self {
        self.0 = self.0.period(value);
        self
    }

    /// Sets [`suppress_notification`](field@IncreaseRequestApproveParams::suppress_notification).
    #[inline]
    pub fn suppress_notification(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.0 = self.0.suppress_notification(value);
        self
    }

    /// Sets a field by its JSON name, as [`IncreaseRequestApproveParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for IncreaseRequestApproveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for IncreaseRequestApproveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("IncreaseRequestApproveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`IncreaseRequests::deny`](crate::resources::beta::organization::spend_limits::increase_requests::IncreaseRequests::deny).
///
/// `spend_limit_increase_request_id` is the only required value, so the method also accepts it alone:
/// `deny("…")`. Use this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct IncreaseRequestDenyParams {
    /// ID of the spend limit increase request.
    #[wire(beside)]
    pub spend_limit_increase_request_id: String,
    /// The `suppress_notification` field.
    pub suppress_notification: Option<bool>,
    pub(crate) rest: Rest,
}

impl IncreaseRequestDenyParams {
    /// Creates the params from the required `spend_limit_increase_request_id`.
    #[must_use]
    pub fn new(spend_limit_increase_request_id: impl Into<String>) -> Self {
        Self {
            spend_limit_increase_request_id: spend_limit_increase_request_id.into(),
            suppress_notification: None,
            rest: Rest::NONE,
        }
    }

    /// Sets [`suppress_notification`](field@Self::suppress_notification).
    #[must_use]
    pub fn suppress_notification(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.suppress_notification = value.into_option();
        self
    }
}

impl IntoParams<IncreaseRequestDenyParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<IncreaseRequestDenyParams> {
        IncreaseRequestDenyParams::new(self)
    }
}

impl IntoParams<IncreaseRequestDenyParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<IncreaseRequestDenyParams> {
        IncreaseRequestDenyParams::new(self)
    }
}

impl IntoParams<IncreaseRequestDenyParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<IncreaseRequestDenyParams> {
        IncreaseRequestDenyParams::new(self)
    }
}

impl IncreaseRequestRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/spend_limit_increase_requests/{}",
            crate::dispatch::path_segment(
                "spend_limit_increase_request_id",
                &self.spend_limit_increase_request_id
            )?
        );
        Ok(RequestParts::for_operation(&const { crate::telemetry::Operation::new("anthropic.organization.spend_limits.increase_requests.retrieve", "/v1/organizations/spend_limit_increase_requests/{spend_limit_increase_request_id}").path_ids(&["anthropic.organization.spend_limit_increase_request.id"]) }, http::Method::GET, path)
            .qualifiers(&[("beta", "true")]))
    }
}

impl IncreaseRequestListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.spend_limits.increase_requests.list",
                    "/v1/organizations/spend_limit_increase_requests",
                )
                .query(&["actor_ids", "limit", "page", "status"])
            },
            http::Method::GET,
            "/v1/organizations/spend_limit_increase_requests",
        )
        .query("actor_ids", &self.actor_ids)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .query("status", &self.status)
        .qualifiers(&[("beta", "true")])
    }
}

impl IncreaseRequestApproveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/spend_limit_increase_requests/{}/approve",
            crate::dispatch::path_segment(
                "spend_limit_increase_request_id",
                &self.spend_limit_increase_request_id
            )?
        );
        Ok(RequestParts::for_operation(&const { crate::telemetry::Operation::new("anthropic.organization.spend_limits.increase_requests.approve", "/v1/organizations/spend_limit_increase_requests/{spend_limit_increase_request_id}/approve").path_ids(&["anthropic.organization.spend_limit_increase_request.id"]) }, http::Method::POST, path)
            .qualifiers(&[("beta", "true")])
            .json(self))
    }
}

impl IncreaseRequestDenyParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/spend_limit_increase_requests/{}/deny",
            crate::dispatch::path_segment(
                "spend_limit_increase_request_id",
                &self.spend_limit_increase_request_id
            )?
        );
        Ok(RequestParts::for_operation(&const { crate::telemetry::Operation::new("anthropic.organization.spend_limits.increase_requests.deny", "/v1/organizations/spend_limit_increase_requests/{spend_limit_increase_request_id}/deny").path_ids(&["anthropic.organization.spend_limit_increase_request.id"]) }, http::Method::POST, path)
            .qualifiers(&[("beta", "true")])
            .json(self))
    }
}
