// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::{ApiError, api::Report};

/// The kind of an [`ApiError`] or an [`ErrorEvent`](super::ErrorEvent).
///
/// A status that is not listed here may get its own variant in a later version, so handle it in a
/// `_` arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ApiErrorKind {
    /// HTTP status 400.
    BadRequest,
    /// HTTP status 401.
    Authentication,
    /// HTTP status 402.
    PaymentRequired,
    /// HTTP status 403.
    PermissionDenied,
    /// HTTP status 404.
    NotFound,
    /// HTTP status 408.
    RequestTimeout,
    /// HTTP status 409.
    Conflict,
    /// HTTP status 412.
    PreconditionFailed,
    /// HTTP status 413.
    ContentTooLarge,
    /// HTTP status 422.
    UnprocessableEntity,
    /// HTTP status 429.
    RateLimit,
    /// HTTP status 431.
    RequestHeaderFieldsTooLarge,
    /// HTTP status 499.
    ClientClosedRequest,
    /// HTTP status 500.
    InternalServerError,
    /// HTTP status 501.
    NotImplemented,
    /// HTTP status 503.
    ServiceUnavailable,
    /// HTTP status 504.
    GatewayTimeout,
    /// HTTP status 529.
    Overloaded,
    #[doc(hidden)]
    #[non_exhaustive]
    Other,
}

impl ApiErrorKind {
    pub(super) fn from_status(status: u16) -> Self {
        match status {
            400 => Self::BadRequest,
            401 => Self::Authentication,
            402 => Self::PaymentRequired,
            403 => Self::PermissionDenied,
            404 => Self::NotFound,
            408 => Self::RequestTimeout,
            409 => Self::Conflict,
            412 => Self::PreconditionFailed,
            413 => Self::ContentTooLarge,
            422 => Self::UnprocessableEntity,
            429 => Self::RateLimit,
            431 => Self::RequestHeaderFieldsTooLarge,
            499 => Self::ClientClosedRequest,
            500 => Self::InternalServerError,
            501 => Self::NotImplemented,
            503 => Self::ServiceUnavailable,
            504 => Self::GatewayTimeout,
            529 => Self::Overloaded,
            _ => Self::Other,
        }
    }
}

impl ApiError {
    /// Returns the kind of this error, based on its HTTP status.
    ///
    /// For an error that is the body of a successful response, the kind is based on the
    /// [error code](Self::error_code) or the [error type](Self::error_type).
    /// If the SDK does not know which status the error stands for, the returned kind is none of the
    /// listed variants, and only a `_` arm matches it.
    #[must_use]
    pub fn kind(&self) -> ApiErrorKind {
        self.0.kind(self.error_status())
    }

    /// Returns whether the status is 4xx. An error in a successful response is classified as in
    /// [`kind`](Self::kind).
    #[must_use]
    pub fn is_client_error(&self) -> bool {
        matches!(self.effective_status(), Some(400..500))
    }

    /// Returns whether the status is 5xx. An error in a successful response is classified as in
    /// [`kind`](Self::kind).
    #[must_use]
    #[doc(alias = "is_internal_server_error")]
    pub fn is_server_error(&self) -> bool {
        matches!(self.effective_status(), Some(500..))
    }

    fn effective_status(&self) -> Option<u16> {
        let status = self.error_status().map(|status| status.as_u16());
        status.or_else(|| self.0.implied_status())
    }
}

impl<O> Report<O> {
    pub(super) fn kind(&self, status: Option<http::StatusCode>) -> ApiErrorKind {
        let status = status.map(|status| status.as_u16());
        (status.or_else(|| self.implied_status()))
            .map_or(ApiErrorKind::Other, ApiErrorKind::from_status)
    }

    /// Returns the status that the error code or type implies.
    pub(super) fn implied_status(&self) -> Option<u16> {
        if let Some(status) = self.error_code().and_then(super::ErrorCode::status) {
            return Some(status.as_u16());
        }
        super::custom::status_of(self.error_type.as_ref()?)
    }
}
