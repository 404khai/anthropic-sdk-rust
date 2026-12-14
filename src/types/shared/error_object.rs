// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The type of the [`ErrorResponse::error`] field.
///
/// [`ErrorResponse::error`]: field@crate::types::shared::ErrorResponse::error
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum ErrorObject {
    /// `"type": "invalid_request_error"`
    #[doc(alias = "invalid_request_error")]
    #[wire("invalid_request_error")]
    InvalidRequest(InvalidRequestErrorObject),
    /// `"type": "authentication_error"`
    #[doc(alias = "authentication_error")]
    #[wire("authentication_error")]
    Authentication(AuthenticationErrorObject),
    /// `"type": "billing_error"`
    #[doc(alias = "billing_error")]
    #[wire("billing_error")]
    Billing(BillingErrorObject),
    /// `"type": "permission_error"`
    #[doc(alias = "permission_error")]
    #[wire("permission_error")]
    Permission(PermissionErrorObject),
    /// `"type": "not_found_error"`
    #[doc(alias = "not_found_error")]
    #[wire("not_found_error")]
    NotFound(NotFoundErrorObject),
    /// `"type": "rate_limit_error"`
    #[doc(alias = "rate_limit_error")]
    #[wire("rate_limit_error")]
    RateLimit(RateLimitErrorObject),
    /// `"type": "timeout_error"`
    #[doc(alias = "timeout_error")]
    #[wire("timeout_error")]
    Timeout(GatewayTimeoutErrorObject),
    /// `"type": "api_error"`
    #[doc(alias = "api_error")]
    #[wire("api_error")]
    Api(ApiErrorObject),
    /// `"type": "overloaded_error"`
    #[doc(alias = "overloaded_error")]
    #[wire("overloaded_error")]
    Overloaded(OverloadedErrorObject),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ErrorObject {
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

impl From<InvalidRequestErrorObject> for ErrorObject {
    #[inline]
    fn from(value: InvalidRequestErrorObject) -> Self {
        Self::InvalidRequest(value)
    }
}

impl From<AuthenticationErrorObject> for ErrorObject {
    #[inline]
    fn from(value: AuthenticationErrorObject) -> Self {
        Self::Authentication(value)
    }
}

impl From<BillingErrorObject> for ErrorObject {
    #[inline]
    fn from(value: BillingErrorObject) -> Self {
        Self::Billing(value)
    }
}

impl From<PermissionErrorObject> for ErrorObject {
    #[inline]
    fn from(value: PermissionErrorObject) -> Self {
        Self::Permission(value)
    }
}

impl From<NotFoundErrorObject> for ErrorObject {
    #[inline]
    fn from(value: NotFoundErrorObject) -> Self {
        Self::NotFound(value)
    }
}

impl From<RateLimitErrorObject> for ErrorObject {
    #[inline]
    fn from(value: RateLimitErrorObject) -> Self {
        Self::RateLimit(value)
    }
}

impl From<GatewayTimeoutErrorObject> for ErrorObject {
    #[inline]
    fn from(value: GatewayTimeoutErrorObject) -> Self {
        Self::Timeout(value)
    }
}

impl From<ApiErrorObject> for ErrorObject {
    #[inline]
    fn from(value: ApiErrorObject) -> Self {
        Self::Api(value)
    }
}

impl From<OverloadedErrorObject> for ErrorObject {
    #[inline]
    fn from(value: OverloadedErrorObject) -> Self {
        Self::Overloaded(value)
    }
}
