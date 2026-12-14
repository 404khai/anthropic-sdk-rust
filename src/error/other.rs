// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{error::Error as StdError, fmt, io};

use super::{
    ApiError, BodyError, BodyJsonError, CallError, ConfigError, ConnectionError, DecodeError,
    Error, ErrorEvent, ParseEnumError, ParseJsonError, ParseTimestampError, RequestError,
    StreamError, TimeoutError,
    network::may_be_received,
    shared::{Part, causes},
};
use crate::transport::{BoxError, TransportError};

/// An error that fits no other variant, such as a custom error from a
/// [middleware](crate::middleware) ([`CallError::Other`]).
///
/// It displays as the inner error and has the same [`source`](StdError::source).
pub struct OtherError {
    pub(super) inner: BoxError,
    pub(super) retryable: bool,
    /// Whether the request counts as not sent, so that even a non-idempotent method is retried.
    pub(super) unsent: bool,
    kept: Kept,
}

/// An error of the SDK in `inner`, for which the enum around it has no variant.
#[derive(Clone, Copy, PartialEq)]
enum Kept {
    Nothing,
    Call,
    Event,
}

impl CallError {
    /// Wraps a custom error, for example in a [middleware](crate::middleware).
    ///
    /// The result displays the same text as `error`, and [`downcast_ref`](Self::downcast_ref)
    /// returns `error`.
    ///
    /// The client retries the request only if the first error of the SDK in the
    /// [source](StdError::source) chain of `error`, not counting errors from the API, is
    /// [retryable](Self::is_retryable), such as a connection error or a timeout. The chain includes
    /// an error inside an `io::Error`, an `Arc` or a `Box`.
    ///
    /// The SDK's own errors are not wrapped. A plain `CallError` is returned unchanged. A [`TransportError`]
    /// or one of the error types inside the variants of `CallError`, such as a [`TimeoutError`], is
    /// converted to the matching variant, and so is a [`StreamError`]. An [`ErrorEvent`] has no
    /// variant here. It becomes `Other`, and `Event` again in a `StreamError` or an [`Error`].
    pub fn other(error: impl Into<BoxError>) -> Self {
        let inner = match Self::downcast_own(error.into()) {
            Ok(error) => return error,
            Err(inner) => inner,
        };
        let cause = causes(&*inner)
            .skip(1)
            .filter_map(Part::of)
            .find(|cause| !matches!(cause, Part::Api(_) | Part::Event(_)))
            .filter(|cause| cause.is_retryable());
        let (retryable, unsent) = (cause.is_some(), cause.is_some_and(Part::is_unsent));
        Self::Other(OtherError::new(inner, retryable, unsent))
    }

    /// Like [`other`](Self::other), but the client retries the request while it has retries left.
    ///
    /// Use this only if the API has not processed the request, because the client also retries API
    /// methods that are documented as not idempotent. It skips the retry of such a method only if
    /// it can tell that the API may have processed the request:
    ///
    /// - Earlier in the same attempt, [`Next::run`](crate::middleware::Next::run) sent the request
    ///   and got a success response, a redirect, a 5xx status or no response. A failure to
    ///   connect does not count.
    /// - `error` is a timeout or a connection error for which [`is_connect`](Self::is_connect) is
    ///   `false`.
    /// - The source chain of `error` contains such an error.
    ///
    /// Unlike `other`, this also wraps the SDK's own errors in [`CallError::Other`]. The exceptions are
    /// timeout and connection errors, which are converted to their own variants.
    ///
    /// The client does not retry an error from a [`Credentials`](crate::credentials::Credentials)
    /// source that you set on [`anthropic::ClientBuilder`](crate::ClientBuilder). A call that
    /// waits for the token fails, and [`is_retryable`](Self::is_retryable) says whether you may
    /// repeat it.
    pub fn retryable(error: impl Into<BoxError>) -> Self {
        let inner = match Self::other(error) {
            error @ (Self::Timeout(_) | Self::Connection(_)) => return error.with_retryable(true),
            error @ Self::Other(OtherError {
                retryable: true,
                kept: Kept::Nothing | Kept::Call,
                ..
            }) => return error,
            Self::Other(error) => error.inner,
            error => error.into(),
        };
        let unsent = causes(&*inner).find_map(may_be_received) != Some(true);
        Self::Other(OtherError::new(inner, true, unsent))
    }

    fn downcast_own(error: BoxError) -> Result<Self, BoxError> {
        fn downcast<E: StdError + Into<CallError> + 'static>(
            error: BoxError,
        ) -> Result<CallError, BoxError> {
            error.downcast::<E>().map(|error| (*error).into())
        }
        Self::downcast_enum(error)
            .or_else(downcast::<ApiError>)
            .or_else(|error| error.downcast().map(|error| Self::event(*error)))
            .or_else(downcast::<TimeoutError>)
            .or_else(downcast::<ConnectionError>)
            .or_else(downcast::<DecodeError>)
            .or_else(downcast::<RequestError>)
            .or_else(|error| {
                let error = error.downcast::<super::CredentialsError>();
                error.map(|error| RequestError::from(*error).into())
            })
            .or_else(downcast::<TransportError>)
            .or_else(|error| {
                error
                    .downcast()
                    .map(|error: Box<OtherError>| error.unwrap_call())
            })
    }
}

impl CallError {
    /// Holds an error event on its way to a wider enum, which has a variant for it.
    pub(crate) fn event(error: ErrorEvent) -> Self {
        let retryable = error.is_retryable();
        Self::Other(OtherError {
            kept: Kept::Event,
            ..OtherError::new(error.into(), retryable, false)
        })
    }

    pub(crate) fn is_enum(error: &(dyn StdError + 'static)) -> bool {
        error.is::<Self>()
            || error.is::<StreamError>()
            || error.is::<BodyError>()
            || error.is::<BodyJsonError>()
            || error.is::<Error>()
    }

    /// Takes the error out of the box if it is one of the enums and says why a call failed.
    pub(super) fn downcast_enum(error: BoxError) -> Result<Self, BoxError> {
        let error = match error.downcast().map(|error| *error) {
            Ok(Error::Api(error)) => return Ok(error.into()),
            Ok(Error::Event(error)) => return Ok(Self::event(error)),
            Ok(Error::Timeout(error)) => return Ok(error.into()),
            Ok(Error::Connection(error)) => return Ok(error.into()),
            Ok(Error::Request(error)) => return Ok(error.into()),
            Ok(Error::Decode(error)) => return Ok(error.into()),
            Ok(Error::Other(error)) => return Ok(error.unwrap_call()),
            Ok(error) => return Ok(Self::Other(OtherError::new(error.into(), false, false))),
            Err(error) => error,
        };
        (error.downcast::<Self>().map(|error| *error))
            .or_else(|error| {
                error
                    .downcast()
                    .map(|error: Box<StreamError>| error.into_call())
            })
            .or_else(|error| error.downcast::<BodyError>().map(|error| (*error).into()))
            .or_else(|error| {
                error
                    .downcast::<BodyJsonError>()
                    .map(|error| (*error).into())
            })
    }
}

impl Error {
    /// Wraps a custom error. The result displays the same text as `error`, and
    /// [`downcast_ref`](Self::downcast_ref) returns `error`.
    ///
    /// The SDK's own errors are not wrapped, but converted to the matching variant.
    pub fn other(error: impl Into<BoxError>) -> Self {
        fn downcast<E: StdError + Into<Error> + 'static>(
            error: BoxError,
        ) -> Result<Error, BoxError> {
            error.downcast::<E>().map(|error| (*error).into())
        }
        downcast::<Self>(error.into())
            .or_else(downcast::<ConfigError>)
            .or_else(downcast::<super::WebhookError>)
            .or_else(downcast::<super::SignatureError>)
            .or_else(downcast::<super::WebhookKeyError>)
            .or_else(downcast::<ParseEnumError>)
            .or_else(downcast::<ParseJsonError>)
            .or_else(downcast::<BodyJsonError>)
            .or_else(downcast::<ParseTimestampError>)
            .or_else(downcast::<super::RefusalError>)
            .or_else(downcast::<crate::types::messages::OutputError>)
            .or_else(downcast::<crate::types::beta::messages::BetaOutputError>)
            .unwrap_or_else(|error| CallError::other(error).into())
    }
}

/// The SDK's error inside an `io::Error`, if there is one.
pub(super) fn unwrap_io(error: io::Error) -> Result<BoxError, io::Error> {
    if error
        .get_ref()
        .is_some_and(|inner| Part::of(inner).is_some())
    {
        Ok(error.into_inner().expect("it has an inner error"))
    } else {
        Err(error)
    }
}

impl OtherError {
    fn new(inner: BoxError, retryable: bool, unsent: bool) -> Self {
        Self {
            inner,
            retryable,
            unsent,
            kept: Kept::Nothing,
        }
    }

    /// Keeps an error for which a narrower enum has no variant.
    pub(super) fn of_call(error: CallError) -> Self {
        Self {
            retryable: error.is_retryable(),
            unsent: error.is_unsent(),
            inner: Box::new(error),
            kept: Kept::Call,
        }
    }

    /// Undoes `of_call`.
    pub(super) fn unwrap_call(self) -> CallError {
        if self.kept_call().is_some() {
            CallError::other(self.inner)
        } else {
            CallError::Other(self)
        }
    }

    pub(super) fn part(&self) -> Part<'_> {
        (self.kept_call().map(CallError::part))
            .or_else(|| self.event().map(Part::Event))
            .unwrap_or(Part::Other(self))
    }

    fn kept_call(&self) -> Option<&CallError> {
        let inner = self.inner.downcast_ref();
        inner.filter(|_| self.kept == Kept::Call)
    }

    pub(super) fn event(&self) -> Option<&ErrorEvent> {
        let inner = self.inner.downcast_ref();
        inner.filter(|_| self.kept == Kept::Event)
    }

    pub(super) fn into_event(self) -> Result<ErrorEvent, Self> {
        if self.kept != Kept::Event {
            return Err(self);
        }
        let event = self.inner.downcast().map(|event| *event);
        event.map_err(|inner| Self { inner, ..self })
    }

    pub(super) fn set_retryable(&mut self, retryable: bool) {
        self.retryable = retryable;
        if let Some(event) = self.event_mut() {
            event.0.retryable = retryable;
        }
    }

    pub(super) fn hide_text(&mut self) {
        if let Some(event) = self.event_mut() {
            event.0.hide_text();
        }
    }

    fn event_mut(&mut self) -> Option<&mut ErrorEvent> {
        let is_event = self.kept == Kept::Event;
        self.inner.downcast_mut().filter(|_| is_event)
    }

    /// Returns a reference to the inner error.
    #[must_use]
    pub fn get_ref(&self) -> &(dyn StdError + Send + Sync + 'static) {
        &*self.inner
    }

    /// Returns the inner error.
    #[must_use]
    pub fn into_inner(self) -> BoxError {
        self.inner
    }
}

impl fmt::Display for OtherError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}

impl fmt::Debug for OtherError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("OtherError").field(&self.inner).finish()
    }
}

impl StdError for OtherError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.inner.source()
    }
}
