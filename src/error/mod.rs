// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Error types: [`CallError`] for calls, [`StreamError`] for reading a response, the types inside
//! them, and [`Error`], which `CallError` and `StreamError` convert into.

mod api;
mod body;
mod call;
#[allow(
    clippy::doc_lazy_continuation,
    clippy::doc_overindented_list_items,
    clippy::match_same_arms,
    clippy::too_many_lines,
    reason = "the docs and the list come from the API's spec"
)]
mod code;
mod config;
mod custom;
mod decode;
mod event;
mod excerpt;
mod header;
mod kind;
mod network;
mod other;
mod parse_enum;
mod parse_json;
mod repr;
mod request;
mod shared;
mod stream;
#[cfg(test)]
mod tests;
mod typed_body;
mod webhook;

use std::{error::Error as StdError, io};

#[allow(unused_imports, reason = "only optional helpers and hosts use it")]
pub(crate) use self::repr::Detail;
pub use self::{
    api::ApiError,
    body::{BodyError, BodyJsonError},
    call::CallError,
    code::ErrorCode,
    config::ConfigError,
    decode::DecodeError,
    event::ErrorEvent,
    kind::ApiErrorKind,
    network::{ConnectionError, TimeoutError},
    other::OtherError,
    parse_enum::ParseEnumError,
    parse_json::ParseJsonError,
    request::{CredentialsError, RequestError},
    stream::StreamError,
    webhook::{SignatureError, WebhookError, WebhookKeyError},
};
pub(crate) use self::{
    api::Sent,
    custom::REQUEST_ID_HEADERS,
    excerpt::write_request_id,
    header::InvalidHeader,
    shared::{Part, cause_of},
};
use crate::transport::TransportError;
pub use crate::{
    helpers::messages::parsed::RefusalError, timestamp::ParseTimestampError,
    types::shared::ErrorDetails, wire::InvalidField,
};

/// Any error of the SDK.
///
/// Each function returns an error that has only the variants that it can fail with. `?` converts
/// all of them into this type, so one function can build a client, send requests and read streams.
///
/// In a `Box<dyn Error>` or an `anyhow::Error`, a [`CallError`] does not downcast to `Error`. Convert
/// it before you box it.
///
/// ```
/// use anthropic::{Error, error::ApiErrorKind};
///
/// fn explain(error: &Error) -> String {
///     match error {
///         Error::Api(error) if error.kind() == ApiErrorKind::RateLimit => "slow down".to_owned(),
///         error if error.is_timeout() => "no response in time".to_owned(),
///         error => error.to_string(),
///     }
/// }
/// ```
///
/// # In an error type of your own
///
/// `?` applies one `From` conversion, not a chain of them, so `#[from] Error` alone does not
/// accept a [`CallError`]. Add an impl for each error that you use `?` on, such as `CallError` and
/// [`StreamError`].
///
/// ```
/// use anthropic::{CallError, Error};
///
/// #[derive(Debug, thiserror::Error)]
/// enum AppError {
///     #[error(transparent)]
///     Api(#[from] Error),
///     #[error(transparent)]
///     Io(#[from] std::io::Error),
/// }
///
/// impl From<CallError> for AppError {
///     fn from(error: CallError) -> Self {
///         Self::Api(error.into())
///     }
/// }
/// ```
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
#[non_exhaustive]
pub enum Error {
    /// The API returned an error response.
    Api(#[from] ApiError),
    /// The API sent an error inside a successful response, such as an error event in a stream.
    Event(#[from] ErrorEvent),
    /// A request, or the wait for more of a response, timed out.
    Timeout(#[from] TimeoutError),
    /// The API could not be reached, or the connection was lost before the response was complete.
    Connection(#[from] ConnectionError),
    /// A response could not be deserialized, or is [too large](DecodeError::is_too_large).
    Decode(#[from] DecodeError),
    /// The SDK refused to send the request, or aborted it.
    Request(#[from] RequestError),
    /// The client's configuration is invalid.
    Config(#[from] ConfigError),
    /// A webhook delivery was refused.
    Webhook(#[from] WebhookError),
    /// Text is none of an enum's values.
    ParseEnum(#[from] ParseEnumError),
    /// A function of this crate could not parse JSON outside a call, or the JSON does not fit its
    /// type. A `serde_json::Error` converts into `Other` instead.
    ParseJson(#[from] ParseJsonError),
    /// A value is not a timestamp or a date.
    ParseTimestamp(#[from] ParseTimestampError),
    /// The model refused, so its reply has no structured output.
    Refusal(#[from] RefusalError),
    /// A [middleware](crate::middleware) or a helper failed, or an error of another type was
    /// converted into `Error`, for example by `?`. Use [`downcast_ref`](Self::downcast_ref)
    /// to get it.
    Other(OtherError),
}

impl Error {
    pub(super) fn part(&self) -> Part<'_> {
        match self {
            Self::Api(e) => Part::Api(e),
            Self::Event(e) => Part::Event(e),
            Self::Timeout(e) => Part::Timeout(e),
            Self::Connection(e) => Part::Connection(e),
            Self::Decode(e) => Part::Decode(e),
            Self::Request(e) => Part::Request(e),
            Self::Config(e) => Part::Config(e),
            Self::Webhook(e) => Part::Plain(e),
            Self::ParseEnum(e) => Part::Plain(e),
            Self::ParseJson(e) => Part::ParseJson(e),
            Self::ParseTimestamp(e) => Part::Plain(e),
            Self::Refusal(e) => Part::Plain(e),
            Self::Other(e) => e.event().map_or(Part::Other(e), Part::Event),
        }
    }
}

/// Converts into [`Error::Webhook`].
impl From<SignatureError> for Error {
    fn from(error: SignatureError) -> Self {
        Self::Webhook(error.into())
    }
}

/// Converts into [`Error::Webhook`].
impl From<WebhookKeyError> for Error {
    fn from(error: WebhookKeyError) -> Self {
        Self::Webhook(error.into())
    }
}

/// Converts into the variant of the same name.
impl From<CallError> for Error {
    fn from(error: CallError) -> Self {
        match error {
            CallError::Api(e) => Self::Api(e),
            CallError::Request(e) => Self::Request(e),
            CallError::Timeout(e) => Self::Timeout(e),
            CallError::Connection(e) => Self::Connection(e),
            CallError::Decode(e) => Self::Decode(e),
            CallError::Other(e) => e.into_event().map_or_else(Self::Other, Self::Event),
        }
    }
}

/// Converts into the variant of the same name.
impl From<StreamError> for Error {
    fn from(error: StreamError) -> Self {
        error.into_call().into()
    }
}

/// Converts into [`Error::Connection`] or [`Error::Timeout`].
impl From<TransportError> for Error {
    fn from(error: TransportError) -> Self {
        CallError::from(error).into()
    }
}

/// Converts into [`Error::Other`], or into the SDK's error that the `io::Error` wraps. For example,
/// the errors from [`ByteStream::into_async_read`](crate::streaming::ByteStream::into_async_read)
/// wrap a [`BodyError`].
impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        other::unwrap_io(error).map_or_else(Self::other, Self::other)
    }
}

/// Converts into [`Error::Other`].
impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::other(error)
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<Error>();
    assert_send_sync::<CallError>();
    assert_send_sync::<StreamError>();
    assert_send_sync::<WebhookError>();
    assert!(size_of::<CallError>() <= 40);
    assert!(size_of::<Error>() <= 48);
};

/// Iterates over the error and then its sources.
pub(crate) fn chain<'a>(
    error: &'a (dyn StdError + 'static),
) -> impl Iterator<Item = &'a (dyn StdError + 'static)> {
    std::iter::successors(Some(error), |&error| error.source())
}

/// Returns the first error in `cause`'s chain with a line of text that `message` does not contain.
/// Control characters are escaped first, because a message may show them either way.
pub(crate) fn source_after<'a>(
    message: &str,
    cause: &'a (dyn StdError + 'static),
) -> Option<&'a (dyn StdError + 'static)> {
    let escape = |text: String| {
        let whole = text.len();
        crate::dispatch::escape_controls_within(text, whole)
    };
    let message = escape(message.to_owned());
    let is_shown = |line: &str| message.contains(&escape(line.trim().to_owned()));
    chain(cause).find(|error| !error.to_string().lines().all(is_shown))
}

fn root_cause<'a>(error: &'a (dyn StdError + 'static)) -> &'a (dyn StdError + 'static) {
    chain(error).last().unwrap_or(error)
}

fn invalid_url(url: &str, reason: &str) -> String {
    format!("invalid URL `{url}`: {reason}")
}
