// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What the error enums have in common.

use std::{error::Error as StdError, io, sync::Arc};

use http::StatusCode;

use super::{
    ApiError, BodyError, BodyJsonError, CallError, ConfigError, ConnectionError, DecodeError,
    Error, ErrorEvent, OtherError, ParseJsonError, RequestError, StreamError, TimeoutError,
    network::Context, repr::SharedError, root_cause,
};
use crate::helpers::messages::parsed;

/// The error inside an enum, whichever enum and however deep.
#[derive(Clone, Copy)]
pub(crate) enum Part<'a> {
    Api(&'a ApiError),
    Event(&'a ErrorEvent),
    Timeout(&'a TimeoutError),
    Connection(&'a ConnectionError),
    Decode(&'a DecodeError),
    ParseJson(&'a ParseJsonError),
    Request(&'a RequestError),
    Credentials(&'a super::CredentialsError),
    Config(&'a ConfigError),
    Other(&'a OtherError),
    Plain(&'a (dyn StdError + 'static)),
}

impl<'a> Part<'a> {
    pub(crate) fn of(error: &'a (dyn StdError + 'static)) -> Option<Self> {
        (error.downcast_ref().map(CallError::part))
            .or_else(|| error.downcast_ref().map(StreamError::part))
            .or_else(|| error.downcast_ref().map(BodyError::part))
            .or_else(|| error.downcast_ref().map(Error::part))
            .or_else(|| error.downcast_ref().map(Self::Api))
            .or_else(|| error.downcast_ref().map(Self::Event))
            .or_else(|| error.downcast_ref().map(Self::Timeout))
            .or_else(|| error.downcast_ref().map(Self::Connection))
            .or_else(|| error.downcast_ref().map(BodyJsonError::part))
            .or_else(|| error.downcast_ref().map(Self::Decode))
            .or_else(|| error.downcast_ref().map(Self::ParseJson))
            .or_else(|| error.downcast_ref().map(Self::Request))
            .or_else(|| error.downcast_ref().map(Self::Credentials))
            .or_else(|| error.downcast_ref().map(OtherError::part))
    }

    fn status(self) -> Option<StatusCode> {
        match self {
            Self::Api(e) => Some(e.status()),
            _ => None,
        }
    }

    pub(crate) fn request_id(self) -> Option<&'a str> {
        match self {
            Self::Api(e) => e.request_id(),
            Self::Event(e) => e.request_id(),
            Self::Timeout(e) => e.request_id(),
            Self::Connection(e) => e.request_id(),
            Self::Decode(e) => e.request_id(),
            Self::ParseJson(e) => e.request_id(),
            Self::Other(e) => match Self::of(e.get_ref()) {
                Some(part @ (Self::ParseJson(_) | Self::Plain(_))) => part.request_id(),
                Some(_) => None,
                None => parsed::request_id(e.get_ref()),
            },
            Self::Plain(e) => parsed::request_id(e),
            Self::Request(RequestError::Credentials(e)) | Self::Credentials(e) => e.request_id(),
            Self::Request(_) | Self::Config(_) => None,
        }
    }

    pub(crate) fn is_timeout(self) -> bool {
        if let Self::Request(RequestError::Credentials(e)) | Self::Credentials(e) = self {
            return e.is_timeout();
        }
        matches!(self, Self::Timeout(_))
    }

    fn is_connect(self) -> bool {
        match self {
            Self::Timeout(e) => e.is_connect(),
            Self::Connection(e) => e.is_connect(),
            _ => false,
        }
    }

    fn is_incomplete_body(self) -> bool {
        matches!(self, Self::Connection(e) if e.is_incomplete_body())
    }

    pub(crate) fn is_retryable(self) -> bool {
        match self {
            Self::Api(e) => e.is_retryable(),
            Self::Event(e) => e.is_retryable(),
            Self::Request(RequestError::Credentials(e)) | Self::Credentials(e) => e.is_retryable(),
            Self::Other(e) => e.retryable,
            _ => self.network().is_some_and(|context| context.retryable),
        }
    }

    /// Whether the request cannot have reached the API.
    pub(super) fn is_unsent(self) -> bool {
        match self {
            Self::Request(RequestError::Credentials(e)) | Self::Credentials(e) => e.is_retryable(),
            Self::Other(e) => e.unsent,
            _ => self.is_connect() && !self.network().is_some_and(|context| context.sent_earlier),
        }
    }

    pub(super) fn network(self) -> Option<&'a Context> {
        match self {
            Self::Timeout(error) => Some(error.context()),
            Self::Connection(error) => Some(error.context()),
            _ => None,
        }
    }

    fn inner(self) -> &'a (dyn StdError + 'static) {
        match self {
            Self::Api(e) => e,
            Self::Event(e) => e,
            Self::Timeout(e) => e,
            Self::Connection(e) => e,
            Self::Decode(e) => e,
            Self::ParseJson(e) => e,
            Self::Request(e) => e,
            Self::Credentials(e) => e,
            Self::Config(e) => e,
            Self::Other(e) => e,
            Self::Plain(e) => e,
        }
    }

    pub(super) fn cause(self) -> Option<&'a (dyn StdError + 'static)> {
        match self {
            Self::Api(_) | Self::Event(_) => None,
            Self::Timeout(_) | Self::Connection(_) => self.network()?.cause(),
            Self::Decode(e) => Some(e.json()?),
            Self::ParseJson(e) => e.cause(),
            Self::Request(e) => e.cause(),
            Self::Credentials(e) => e.cause(),
            Self::Config(e) => e.cause(),
            Self::Other(e) => Some(e.get_ref()),
            Self::Plain(e) => cause_of(e),
        }
    }

    pub(super) fn downcast_ref<T: StdError + 'static>(self) -> Option<&'a T> {
        match self {
            Self::Other(e) => e
                .inner
                .downcast_ref()
                .or_else(|| Self::of(e.get_ref())?.downcast_ref()),
            Self::Request(RequestError::Credentials(e)) => self
                .inner()
                .downcast_ref()
                .or_else(|| Self::Credentials(e).downcast_ref()),
            _ => self
                .inner()
                .downcast_ref()
                .or_else(|| causes(self.cause()?).find_map(<dyn StdError>::downcast_ref)),
        }
    }

    /// Whether a cause is a lost connection or a timeout.
    #[allow(dead_code, reason = "only optional helpers use it")]
    pub(crate) fn has_network_cause(self) -> bool {
        let causes = self.cause().into_iter().flat_map(causes);
        causes
            .filter_map(Self::of)
            .any(|part| matches!(part, Self::Connection(_)) || part.is_timeout())
    }

    fn io_kind(self) -> io::ErrorKind {
        if self.is_timeout() {
            io::ErrorKind::TimedOut
        } else if let Some(cause) = root_cause(self.inner())
            .downcast_ref::<io::Error>()
            .or_else(|| self.downcast_ref())
            .filter(|cause| cause.kind() != io::ErrorKind::Other)
        {
            cause.kind()
        } else if self.is_incomplete_body() {
            io::ErrorKind::UnexpectedEof
        } else {
            io::ErrorKind::Other
        }
    }
}

/// Iterates over the error and its causes, with those that `source` skips.
pub(super) fn causes<'a>(
    error: &'a (dyn StdError + 'static),
) -> impl Iterator<Item = &'a (dyn StdError + 'static)> {
    std::iter::successors(Some(error), |&error| match Part::of(error) {
        Some(part) => part.cause(),
        None => cause_of(error),
    })
}

/// Returns the `T` inside an `Arc<T>` or a `Box<T>`.
fn inside<'a, T: StdError + 'static>(
    error: &'a (dyn StdError + 'static),
) -> Option<&'a (dyn StdError + 'static)> {
    let shared = error.downcast_ref().map(Arc::<T>::as_ref);
    let inner = shared.or_else(|| error.downcast_ref().map(Box::<T>::as_ref));
    inner.map(|inner| inner as _)
}

/// Returns the error inside an `Arc` or a `Box`, which the pointer's `source` skips.
fn behind_pointer<'a>(error: &'a (dyn StdError + 'static)) -> Option<&'a (dyn StdError + 'static)> {
    let shared = error.downcast_ref::<SharedError>();
    (shared.map(|inner| &**inner as _))
        .or_else(|| inside::<io::Error>(error))
        .or_else(|| inside::<CallError>(error))
        .or_else(|| inside::<StreamError>(error))
        .or_else(|| inside::<BodyError>(error))
        .or_else(|| inside::<Error>(error))
        .or_else(|| inside::<ApiError>(error))
        .or_else(|| inside::<ErrorEvent>(error))
        .or_else(|| inside::<TimeoutError>(error))
        .or_else(|| inside::<ConnectionError>(error))
        .or_else(|| inside::<DecodeError>(error))
        .or_else(|| inside::<BodyJsonError>(error))
        .or_else(|| inside::<ParseJsonError>(error))
        .or_else(|| inside::<RequestError>(error))
        .or_else(|| inside::<super::CredentialsError>(error))
        .or_else(|| inside::<OtherError>(error))
}

/// Returns the error's source, or the error that it wraps if `source` skips that one.
pub(crate) fn cause_of<'a>(
    error: &'a (dyn StdError + 'static),
) -> Option<&'a (dyn StdError + 'static)> {
    if let Some(wrapped) = error.downcast_ref().and_then(io::Error::get_ref) {
        return Some(wrapped);
    }
    if let Some(pointed_to) = behind_pointer(error) {
        return Some(pointed_to);
    }
    if let Some(inner) = super::webhook::inner(error) {
        return Some(inner);
    }
    if let Some(error) = error.downcast_ref::<crate::credentials::SignInError>() {
        return error.cause();
    }
    error.source()
}

impl CallError {
    /// Returns the HTTP status of an API error. See [`ApiError::status`].
    ///
    /// For a response that could not be deserialized, use [`DecodeError::status`].
    #[must_use]
    pub fn status(&self) -> Option<StatusCode> {
        self.part().status()
    }

    /// Returns the request id, if a response arrived with one.
    ///
    /// If the call failed because fetching an [access token](crate::credentials::AccessToken)
    /// failed, this is the id of the token request, if that request got a response with an id.
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        self.part().request_id()
    }

    /// Returns the `anthropic-workspace-id` response header of an API error or a decode error.
    #[doc(alias = "workspace_id")]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        match self.part() {
            Part::Api(e) => e.request_workspace_id(),
            Part::Event(e) => e.request_workspace_id(),
            Part::Decode(e) => e.request_workspace_id(),
            _ => None,
        }
    }

    /// Returns whether the call timed out: this is a [`TimeoutError`], or a [`RequestError`]
    /// for a timeout while fetching a credential.
    #[must_use]
    pub fn is_timeout(&self) -> bool {
        self.part().is_timeout()
    }

    /// Returns whether no connection could be established, for example because it was refused or
    /// timed out.
    ///
    /// In that case the last attempt did not reach the API. The API may still have received the
    /// request if an earlier attempt reached it, or if the client was following a redirect that the
    /// API sent.
    ///
    /// The [`Connection`](Self::Connection) variant differs: it covers a lost connection too, and
    /// a connect timeout is a [`Timeout`](Self::Timeout).
    #[must_use]
    pub fn is_connect(&self) -> bool {
        self.part().is_connect()
    }

    /// Returns whether a retry may succeed. The API may have processed the request already, so a
    /// retry can run it twice.
    ///
    /// This is usually `true` for a connection error, a timeout, and status 408, 409, 429 or 5xx.
    /// An `x-should-retry` response header overrides the status. Two more rules apply:
    ///
    /// - If the request has a body that cannot be sent again, such as an upload from a stream,
    ///   this is `false`.
    /// - For a method that is documented as not idempotent, this is `true` only after a 429
    ///   response or if the request cannot have reached the API.
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        self.part().is_retryable()
    }

    /// Returns the error inside the variant if it has type `T`, or else the first cause of type
    /// `T`.
    ///
    /// The search includes the causes that [`source`](StdError::source) skips. For a custom error
    /// in an [`OtherError`], it finds the custom error itself but does not search its sources.
    #[must_use]
    pub fn downcast_ref<T: StdError + 'static>(&self) -> Option<&T> {
        self.part().downcast_ref()
    }

    /// Returns whether [`downcast_ref`](Self::downcast_ref) finds a `T`.
    #[must_use]
    pub fn is<T: StdError + 'static>(&self) -> bool {
        self.downcast_ref::<T>().is_some()
    }
}

impl StreamError {
    /// Returns the request id, if a response arrived with one. See [`CallError::request_id`].
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        self.part().request_id()
    }

    /// Returns the `anthropic-workspace-id` response header of an API error or a decode error.
    #[doc(alias = "workspace_id")]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        match self.part() {
            Part::Api(e) => e.request_workspace_id(),
            Part::Event(e) => e.request_workspace_id(),
            Part::Decode(e) => e.request_workspace_id(),
            _ => None,
        }
    }

    /// Returns whether this is a [`TimeoutError`], or a request that a middleware sent timed out
    /// while it waited for a credential.
    #[must_use]
    pub fn is_timeout(&self) -> bool {
        self.part().is_timeout()
    }

    /// Returns whether no connection could be established. See [`CallError::is_connect`].
    #[must_use]
    pub fn is_connect(&self) -> bool {
        self.part().is_connect()
    }

    /// Returns whether a retry may succeed. The API may have processed the request already, so a
    /// retry can run it twice. See [`CallError::is_retryable`].
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        self.part().is_retryable()
    }

    /// Returns the error inside the variant if it has type `T`, or else the first cause of type
    /// `T`. See [`CallError::downcast_ref`].
    #[must_use]
    pub fn downcast_ref<T: StdError + 'static>(&self) -> Option<&T> {
        self.part().downcast_ref()
    }

    /// Returns whether [`downcast_ref`](Self::downcast_ref) finds a `T`.
    #[must_use]
    pub fn is<T: StdError + 'static>(&self) -> bool {
        self.downcast_ref::<T>().is_some()
    }
}

impl Error {
    /// Returns the HTTP status of an API error. See [`ApiError::status`].
    ///
    /// For a response that could not be deserialized, use [`DecodeError::status`].
    #[must_use]
    pub fn status(&self) -> Option<StatusCode> {
        self.part().status()
    }

    /// Returns the request id, if a response arrived with one.
    ///
    /// If the call failed because fetching an [access token](crate::credentials::AccessToken)
    /// failed, this is the id of the token request, if that request got a response with an id.
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        self.part().request_id()
    }

    /// Returns the `anthropic-workspace-id` response header of an API error or a decode error.
    #[doc(alias = "workspace_id")]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        match self.part() {
            Part::Api(e) => e.request_workspace_id(),
            Part::Event(e) => e.request_workspace_id(),
            Part::Decode(e) => e.request_workspace_id(),
            _ => None,
        }
    }

    /// Returns whether a call timed out: this is a [`TimeoutError`], or a [`RequestError`]
    /// for a timeout while fetching a credential.
    #[must_use]
    pub fn is_timeout(&self) -> bool {
        self.part().is_timeout()
    }

    /// Returns whether no connection could be established, for example because it was refused or
    /// timed out.
    ///
    /// In that case the last attempt did not reach the API. The API may still have received the
    /// request if an earlier attempt reached it, or if the client was following a redirect that the
    /// API sent.
    ///
    /// The [`Connection`](Self::Connection) variant differs: it covers a lost connection too, and
    /// a connect timeout is a [`Timeout`](Self::Timeout).
    #[must_use]
    pub fn is_connect(&self) -> bool {
        self.part().is_connect()
    }

    /// Returns whether a retry may succeed. The API may have processed the request already, so a
    /// retry can run it twice.
    ///
    /// This is usually `true` for a connection error, a timeout, and status 408, 409, 429 or 5xx.
    /// An `x-should-retry` response header overrides the status. Two more rules apply:
    ///
    /// - If the request has a body that cannot be sent again, such as an upload from a stream,
    ///   this is `false`.
    /// - For a method that is documented as not idempotent, this is `true` only after a 429
    ///   response or if the request cannot have reached the API.
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        self.part().is_retryable()
    }

    /// Returns the error inside the variant if it has type `T`, or else the first cause of type
    /// `T`.
    ///
    /// The search includes the causes that [`source`](StdError::source) skips. For a custom error
    /// in an [`OtherError`], it finds the custom error itself but does not search its sources.
    #[must_use]
    pub fn downcast_ref<T: StdError + 'static>(&self) -> Option<&T> {
        self.part().downcast_ref()
    }

    /// Returns whether [`downcast_ref`](Self::downcast_ref) finds a `T`.
    #[must_use]
    pub fn is<T: StdError + 'static>(&self) -> bool {
        self.downcast_ref::<T>().is_some()
    }
}

/// Wraps the error in an `io::Error`, whose kind is:
///
/// - `TimedOut` for a timeout,
/// - the kind of the I/O error that caused the error, if there is one and its kind is not
///   `Other`,
/// - `UnexpectedEof` for any other incomplete body, and
/// - `Other` otherwise.
impl From<BodyError> for io::Error {
    fn from(error: BodyError) -> Self {
        Self::new(error.part().io_kind(), error)
    }
}

impl BodyJsonError {
    /// Returns the error inside the variant if it has type `T`, or else the first cause of type
    /// `T`. See [`CallError::downcast_ref`].
    #[must_use]
    pub fn downcast_ref<T: StdError + 'static>(&self) -> Option<&T> {
        self.part().downcast_ref()
    }
}

impl BodyError {
    /// Returns whether no data arrived in time.
    #[must_use]
    pub fn is_timeout(&self) -> bool {
        self.part().is_timeout()
    }

    /// Returns the request id, if a response arrived with one.
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        self.part().request_id()
    }

    /// Returns whether sending the request again may succeed. See [`CallError::is_retryable`].
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        self.part().is_retryable()
    }

    /// Returns the error inside the variant if it has type `T`, or else the first cause of type
    /// `T`. See [`CallError::downcast_ref`].
    #[must_use]
    pub fn downcast_ref<T: StdError + 'static>(&self) -> Option<&T> {
        self.part().downcast_ref()
    }
}
