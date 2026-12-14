// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The type of the [`BetaErrorResponse::error`] field.
///
/// [`BetaErrorResponse::error`]: field@crate::types::beta::BetaErrorResponse::error
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaErrorObject {
    /// `"type": "invalid_request_error"`
    #[doc(alias = "invalid_request_error")]
    #[wire("invalid_request_error")]
    InvalidRequest(BetaInvalidRequestErrorObject),
    /// `"type": "authentication_error"`
    #[doc(alias = "authentication_error")]
    #[wire("authentication_error")]
    Authentication(BetaAuthenticationErrorObject),
    /// `"type": "billing_error"`
    #[doc(alias = "billing_error")]
    #[wire("billing_error")]
    Billing(BetaBillingErrorObject),
    /// `"type": "permission_error"`
    #[doc(alias = "permission_error")]
    #[wire("permission_error")]
    Permission(BetaPermissionErrorObject),
    /// `"type": "not_found_error"`
    #[doc(alias = "not_found_error")]
    #[wire("not_found_error")]
    NotFound(BetaNotFoundErrorObject),
    /// `"type": "rate_limit_error"`
    #[doc(alias = "rate_limit_error")]
    #[wire("rate_limit_error")]
    RateLimit(BetaRateLimitErrorObject),
    /// `"type": "timeout_error"`
    #[doc(alias = "timeout_error")]
    #[wire("timeout_error")]
    Timeout(BetaGatewayTimeoutErrorObject),
    /// `"type": "api_error"`
    #[doc(alias = "api_error")]
    #[wire("api_error")]
    Api(BetaApiErrorObject),
    /// `"type": "overloaded_error"`
    #[doc(alias = "overloaded_error")]
    #[wire("overloaded_error")]
    Overloaded(BetaOverloadedErrorObject),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaErrorObject {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::InvalidRequest(_) => "invalid_request_error",
            Self::Authentication(_) => "authentication_error",
            Self::Billing(_) => "billing_error",
            Self::Permission(_) => "permission_error",
            Self::NotFound(_) => "not_found_error",
            Self::RateLimit(_) => "rate_limit_error",
            Self::Timeout(_) => "timeout_error",
            Self::Api(_) => "api_error",
            Self::Overloaded(_) => "overloaded_error",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `message` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn message(&self) -> Option<&str> {
        match self {
            Self::InvalidRequest(value) => Some(value.message.as_str()),
            Self::Authentication(value) => Some(value.message.as_str()),
            Self::Billing(value) => Some(value.message.as_str()),
            Self::Permission(value) => Some(value.message.as_str()),
            Self::NotFound(value) => Some(value.message.as_str()),
            Self::RateLimit(value) => Some(value.message.as_str()),
            Self::Timeout(value) => Some(value.message.as_str()),
            Self::Api(value) => Some(value.message.as_str()),
            Self::Overloaded(value) => Some(value.message.as_str()),
            Self::Unknown(value) => value.as_json()["message"].as_str(),
        }
    }
}

impl From<BetaInvalidRequestErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaInvalidRequestErrorObject) -> Self {
        Self::InvalidRequest(value)
    }
}

impl From<BetaAuthenticationErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaAuthenticationErrorObject) -> Self {
        Self::Authentication(value)
    }
}

impl From<BetaBillingErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaBillingErrorObject) -> Self {
        Self::Billing(value)
    }
}

impl From<BetaPermissionErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaPermissionErrorObject) -> Self {
        Self::Permission(value)
    }
}

impl From<BetaNotFoundErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaNotFoundErrorObject) -> Self {
        Self::NotFound(value)
    }
}

impl From<BetaRateLimitErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaRateLimitErrorObject) -> Self {
        Self::RateLimit(value)
    }
}

impl From<BetaGatewayTimeoutErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaGatewayTimeoutErrorObject) -> Self {
        Self::Timeout(value)
    }
}

impl From<BetaApiErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaApiErrorObject) -> Self {
        Self::Api(value)
    }
}

impl From<BetaOverloadedErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaOverloadedErrorObject) -> Self {
        Self::Overloaded(value)
    }
}

/// The type of the [`BetaMessageBatchErroredResult::error`] field.
///
/// On the wire: a JSON object with `"type": "error"`.
///
/// [`BetaMessageBatchErroredResult::error`]: field@crate::types::beta::messages::batches::BetaMessageBatchErroredResult::error
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "error")]
#[non_exhaustive]
pub struct BetaErrorResponse {
    /// The `error` field.
    #[wire(lazy)]
    pub error: BetaErrorObject,
    /// The `request_id` field.
    #[wire(required, getter_name = "request_id_")]
    pub request_id: Option<String>,
    pub(crate) rest: Rest,
}
