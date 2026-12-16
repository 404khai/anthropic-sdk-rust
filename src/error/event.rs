// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{fmt, sync::Arc, time::Duration};

use http::HeaderMap;

use super::{
    ApiErrorKind, Sent,
    api::{Report, written},
};
use crate::{dispatch::Target, types::shared::ErrorType};

/// An error that the API reported inside a successful response, such as an error event in a
/// stream. It has no HTTP status of its own.
///
/// It displays like an [`ApiError`](super::ApiError), without the status.
#[derive(Clone)]
pub struct ErrorEvent(pub(super) Box<Report<Option<Arc<Target>>>>);

impl ErrorEvent {
    /// Returns the kind of this error, based on the
    /// [error code](Self::error_code) or the [error type](Self::error_type).
    /// If the SDK does not know which kind that is, only a `_` arm matches it.
    #[must_use]
    pub fn kind(&self) -> ApiErrorKind {
        self.0.kind(None)
    }

    /// Returns whether an error response of this [`kind`](Self::kind) has a 4xx status.
    #[must_use]
    pub fn is_client_error(&self) -> bool {
        matches!(self.0.implied_status(), Some(400..500))
    }

    /// Returns whether an error response of this [`kind`](Self::kind) has a 5xx status.
    #[must_use]
    pub fn is_server_error(&self) -> bool {
        matches!(self.0.implied_status(), Some(500..))
    }

    /// Returns the error type. See [`ApiError::error_type`](super::ApiError::error_type).
    #[must_use]
    pub fn error_type(&self) -> Option<&ErrorType> {
        self.0.error_type.as_ref()
    }

    /// Returns the error message. See [`ApiError::message`](super::ApiError::message).
    #[must_use]
    pub fn message(&self) -> Option<&str> {
        self.0.message()
    }

    /// Returns the request id, if the response or the error has one.
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        self.0.request_id()
    }

    /// Returns the `anthropic-workspace-id` header of the response.
    #[doc(alias = "workspace_id")]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        self.header("anthropic-workspace-id")
    }

    /// Returns the error as the API sent it.
    #[must_use]
    pub fn raw_body(&self) -> &str {
        &self.0.raw_body
    }

    /// Returns whether a retry may succeed. See
    /// [`CallError::is_retryable`](super::CallError::is_retryable).
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        self.0.retryable
    }

    /// Returns how long the server asked to wait before a retry. See
    /// [`ApiError::retry_after`](super::ApiError::retry_after).
    #[must_use]
    pub fn retry_after(&self) -> Option<Duration> {
        self.0.retry_after()
    }

    pub(crate) fn new(sent: &Sent, headers: HeaderMap, raw_body: String) -> Self {
        let report = Report::new(sent.target.clone(), sent, headers, raw_body);
        Self(Box::new(report))
    }

    #[allow(dead_code, reason = "only the accessors of headers use it")]
    fn header(&self, name: &str) -> Option<&str> {
        self.0.header(name)
    }
}

impl ErrorEvent {
    fn write_headline(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = self.0.origin.as_deref().map(Target::path);
        self.0.write(f, None, path, "the Debug output")
    }
}

impl fmt::Display for ErrorEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_headline(f)?;
        self.0.write_details(f)
    }
}

impl fmt::Debug for ErrorEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let target = self.0.origin.as_deref();
        let headline = written(|f| self.write_headline(f));
        self.0.debug(f, "ErrorEvent", &headline, target)
    }
}

impl std::error::Error for ErrorEvent {}
