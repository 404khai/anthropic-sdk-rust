// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The body of an error response. See [`ApiError::body`].
///
/// The type of the [`MessageBatchErroredResult::error`] field.
///
/// On the wire: a JSON object with `"type": "error"`.
///
/// [`ApiError::body`]: crate::ApiError::body
/// [`MessageBatchErroredResult::error`]: field@crate::types::messages::batches::MessageBatchErroredResult::error
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "error")]
#[non_exhaustive]
pub struct ErrorResponse {
    /// The `error` field.
    #[wire(lazy)]
    pub error: ErrorObject,
    /// The `request_id` field.
    #[wire(required, getter_name = "request_id_")]
    pub request_id: Option<String>,
    pub(crate) rest: Rest,
}

/// The type of an API error. See [`ApiError::error_type`].
///
/// [`ApiError::error_type`]: crate::ApiError::error_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ErrorType {
    /// Wire value: `invalid_request_error`.
    InvalidRequest,
    /// Wire value: `authentication_error`.
    Authentication,
    /// Wire value: `billing_error`.
    Billing,
    /// Wire value: `permission_error`.
    Permission,
    /// Wire value: `not_found_error`.
    NotFound,
    /// Wire value: `rate_limit_error`.
    RateLimit,
    /// Wire value: `timeout_error`.
    Timeout,
    /// Wire value: `api_error`.
    Api,
    /// Wire value: `overloaded_error`.
    Overloaded,
    /// Wire value: `memory_precondition_failed_error`.
    MemoryPreconditionFailed,
    /// Wire value: `memory_path_conflict_error`.
    MemoryPathConflict,
    /// Wire value: `conflict_error`.
    Conflict,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl ErrorType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::InvalidRequest => "invalid_request_error",
            Self::Authentication => "authentication_error",
            Self::Billing => "billing_error",
            Self::Permission => "permission_error",
            Self::NotFound => "not_found_error",
            Self::RateLimit => "rate_limit_error",
            Self::Timeout => "timeout_error",
            Self::Api => "api_error",
            Self::Overloaded => "overloaded_error",
            Self::MemoryPreconditionFailed => "memory_precondition_failed_error",
            Self::MemoryPathConflict => "memory_path_conflict_error",
            Self::Conflict => "conflict_error",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "invalid_request_error",
            "authentication_error",
            "billing_error",
            "permission_error",
            "not_found_error",
            "rate_limit_error",
            "timeout_error",
            "api_error",
            "overloaded_error",
            "memory_precondition_failed_error",
            "memory_path_conflict_error",
            "conflict_error",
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
            "invalid_request_error" => Some(Self::InvalidRequest),
            "authentication_error" => Some(Self::Authentication),
            "billing_error" => Some(Self::Billing),
            "permission_error" => Some(Self::Permission),
            "not_found_error" => Some(Self::NotFound),
            "rate_limit_error" => Some(Self::RateLimit),
            "timeout_error" => Some(Self::Timeout),
            "api_error" => Some(Self::Api),
            "overloaded_error" => Some(Self::Overloaded),
            "memory_precondition_failed_error" => Some(Self::MemoryPreconditionFailed),
            "memory_path_conflict_error" => Some(Self::MemoryPathConflict),
            "conflict_error" => Some(Self::Conflict),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ErrorType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ErrorType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ErrorType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ErrorType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ErrorType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ErrorType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
