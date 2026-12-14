// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;

use super::BoxError;

/// The category of a [`TransportError`].
///
/// The kind decides which [`CallError`](crate::CallError) the call returns, and whether the SDK retries the
/// request.
///
/// | Kind | `CallError` variant | Retried |
/// |---|---|---|
/// | `Connect` | `Connection` | always |
/// | `ConnectTimeout` | `Timeout` | always |
/// | `Timeout` | `Timeout` | unless the API method is documented as not idempotent |
/// | `Io`, `Other` | `Connection` | unless the API method is documented as not idempotent |
///
/// The table applies to errors that `send` returns, with these exceptions:
///
/// - A request whose body can be sent only once, such as an upload from a stream, is never retried.
/// - After a redirect, `Connect` and `ConnectTimeout` follow the retry rule of `Io`, because the
///   server that sent the redirect has already seen the request.
/// - If the cause is a [`CallError`](crate::CallError), the call returns that error, and the error decides
///   whether the request is retried.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TransportErrorKind {
    /// No connection was made, so the server has not seen the request. Examples are a DNS failure,
    /// a refused connection and a failure to set up TLS.
    Connect,
    /// The transport's own timeout elapsed, not one that the SDK enforces. The request may have
    /// been sent.
    Timeout,
    /// The transport's own timeout elapsed before a connection was made.
    ConnectTimeout,
    /// The connection failed after the transport began to send the request.
    Io,
    /// Any other failure.
    Other,
}

impl TransportErrorKind {
    fn describe(self) -> &'static str {
        match self {
            Self::Connect => "connection failed",
            Self::Timeout => "timed out",
            Self::ConnectTimeout => "connection timed out",
            Self::Io => "transport I/O error",
            Self::Other => "transport error",
        }
    }
}

/// An error from an [`HttpClient`](super::HttpClient).
///
/// The `Display` output describes the [kind](Self::kind), and
/// [`source`](std::error::Error::source) returns the cause.
#[derive(Debug, thiserror::Error)]
#[error("{}", .kind.describe())]
pub struct TransportError {
    kind: TransportErrorKind,
    source: BoxError,
    /// The limit that elapsed, if the client's `connect_timeout` set it.
    pub(crate) connect_timeout: Option<Duration>,
}

impl TransportError {
    /// Creates an error of the given kind. `source` is an error or a message.
    pub fn new(kind: TransportErrorKind, source: impl Into<BoxError>) -> Self {
        Self {
            kind,
            source: source.into(),
            connect_timeout: None,
        }
    }

    /// Creates an error of kind [`Connect`](TransportErrorKind::Connect).
    pub fn connect(source: impl Into<BoxError>) -> Self {
        Self::new(TransportErrorKind::Connect, source)
    }

    /// Creates an error of kind [`Timeout`](TransportErrorKind::Timeout).
    pub fn timeout(source: impl Into<BoxError>) -> Self {
        Self::new(TransportErrorKind::Timeout, source)
    }

    /// Creates an error of kind [`ConnectTimeout`](TransportErrorKind::ConnectTimeout).
    pub fn connect_timeout(source: impl Into<BoxError>) -> Self {
        Self::new(TransportErrorKind::ConnectTimeout, source)
    }

    /// Creates an error of kind [`Io`](TransportErrorKind::Io).
    pub fn io(source: impl Into<BoxError>) -> Self {
        Self::new(TransportErrorKind::Io, source)
    }

    /// Creates an error of kind [`Other`](TransportErrorKind::Other).
    pub fn other(source: impl Into<BoxError>) -> Self {
        Self::new(TransportErrorKind::Other, source)
    }

    /// Returns the category of the error.
    #[must_use]
    pub fn kind(&self) -> TransportErrorKind {
        self.kind
    }

    /// Consumes the error and returns its cause.
    #[must_use]
    pub fn into_inner(self) -> BoxError {
        self.source
    }
}
