// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::io;

use super::{
    ApiError, ConnectionError, DecodeError, OtherError, RequestError, TimeoutError, shared::Part,
};
use crate::transport::TransportError;

/// The error of a [call](crate::Call). `?` converts it into [`Error`](crate::Error).
///
/// In a `Box<dyn Error>` or an `anyhow::Error`, it does not downcast to [`Error`](crate::Error).
/// Convert it before you box it.
///
/// The message often includes the text of the error's causes. To avoid repeating that text,
/// [`source`](std::error::Error::source) returns the first cause whose text is not already part of
/// the message. [`downcast_ref`](Self::downcast_ref) finds a cause by type, even if `source` skips
/// it.
///
/// ```
/// use anthropic::{CallError, error::ApiErrorKind};
///
/// fn explain(error: &CallError) -> String {
///     match error {
///         CallError::Api(error) if error.kind() == ApiErrorKind::RateLimit => "slow down".to_owned(),
///         CallError::Timeout(_) => "no response in time".to_owned(),
///         error => error.to_string(),
///     }
/// }
/// ```
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
#[non_exhaustive]
pub enum CallError {
    /// The API returned an error: an error status, or an error inside a successful response.
    Api(#[from] ApiError),
    /// The SDK refused to send the request, or aborted it, for example at a redirect from `https`
    /// to `http`. [`RequestError`] lists the causes.
    Request(#[from] RequestError),
    /// The request timed out. The timeout can come from the [`Client`](crate::Client), from the
    /// options of the [`Call`](crate::Call) or from the underlying HTTP client.
    Timeout(#[from] TimeoutError),
    /// The API could not be reached, or the connection was lost before the response was complete.
    /// A timeout is [`CallError::Timeout`], also while connecting.
    Connection(#[from] ConnectionError),
    /// The response could not be deserialized, or is [too large](DecodeError::is_too_large).
    Decode(#[from] DecodeError),
    /// A [middleware](crate::middleware) or a helper (SDK code built on top of the API methods)
    /// failed. Use [`downcast_ref`](Self::downcast_ref) to get the inner error.
    Other(OtherError),
}

impl CallError {
    pub(crate) fn part(&self) -> Part<'_> {
        match self {
            Self::Api(e) => Part::Api(e),
            Self::Request(e) => Part::Request(e),
            Self::Timeout(e) => Part::Timeout(e),
            Self::Connection(e) => Part::Connection(e),
            Self::Decode(e) => Part::Decode(e),
            Self::Other(e) => e.event().map_or(Part::Other(e), Part::Event),
        }
    }

    pub(crate) fn is_from_api(&self) -> bool {
        matches!(self.part(), Part::Api(_) | Part::Event(_))
    }

    /// Makes an error from the API the error of a token request.
    pub(crate) fn hide_text(&mut self) {
        match self {
            Self::Api(e) => e.0.hide_text(),
            Self::Other(e) => e.hide_text(),
            _ => {}
        }
    }

    /// Whether the request cannot have reached the API.
    pub(crate) fn is_unsent(&self) -> bool {
        self.part().is_unsent()
    }

    pub(crate) fn retryable_if(self, allowed: bool) -> Self {
        let retryable = allowed && self.is_retryable();
        self.with_retryable(retryable)
    }

    pub(crate) fn with_retryable(mut self, retryable: bool) -> Self {
        match &mut self {
            Self::Api(e) => e.0.retryable = retryable,
            Self::Request(RequestError::Credentials(e)) => e.set_retryable(retryable),
            Self::Other(e) => e.set_retryable(retryable),
            _ => {
                if let Some(context) = self.network_mut() {
                    context.retryable = retryable;
                }
            }
        }
        self
    }
}

/// Converts into [`CallError::Connection`] or [`CallError::Timeout`].
impl From<TransportError> for CallError {
    fn from(error: TransportError) -> Self {
        Self::from_transport("", error)
    }
}

/// Converts into [`CallError::Other`], or into the SDK's error that the `io::Error` wraps.
impl From<io::Error> for CallError {
    fn from(error: io::Error) -> Self {
        super::other::unwrap_io(error).map_or_else(Self::other, Self::other)
    }
}

/// Converts into [`CallError::Other`].
impl From<serde_json::Error> for CallError {
    fn from(error: serde_json::Error) -> Self {
        Self::other(error)
    }
}
