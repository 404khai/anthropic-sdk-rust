// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The response that `previous_message_id` names has already been continued, and each response can be
/// continued only once. Continue from the Thread's most recent response `id`.
///
/// On the wire: a JSON object with `"error_code": "thread_already_continued"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "thread_already_continued"))]
#[non_exhaustive]
pub struct ThreadAlreadyContinuedErrorDetails {
    pub(crate) rest: Rest,
}

impl ThreadAlreadyContinuedErrorDetails {
    /// Returns the `error_code` field. It is normally `thread_already_continued`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Another request is still continuing from the same `previous_message_id`. Wait for it to complete
/// and continue from its response `id`, or replay the full conversation with `thread: {"type": "create"}`.
///
/// On the wire: a JSON object with `"error_code": "thread_continue_in_flight"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "thread_continue_in_flight"))]
#[non_exhaustive]
pub struct ThreadContinueInFlightErrorDetails {
    pub(crate) rest: Rest,
}

impl ThreadContinueInFlightErrorDetails {
    /// Returns the `error_code` field. It is normally `thread_continue_in_flight`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// A field that must stay the same across a Thread's turns differs from the value stored with the Thread;
/// the message names each such field. Send the stored values, or replay the full conversation with `thread: {"type": "create"}`
/// to change them.
///
/// On the wire: a JSON object with `"error_code": "thread_fingerprint_mismatch"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "thread_fingerprint_mismatch"))]
#[non_exhaustive]
pub struct ThreadFingerprintMismatchErrorDetails {
    pub(crate) rest: Rest,
}

impl ThreadFingerprintMismatchErrorDetails {
    /// Returns the `error_code` field. It is normally `thread_fingerprint_mismatch`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// No usable Thread state was found for `previous_message_id`. Replay the full conversation with `thread: {"type": "create"}`
/// to start a new Thread.
///
/// On the wire: a JSON object with `"error_code": "thread_not_found"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "thread_not_found"))]
#[non_exhaustive]
pub struct ThreadNotFoundErrorDetails {
    pub(crate) rest: Rest,
}

impl ThreadNotFoundErrorDetails {
    /// Returns the `error_code` field. It is normally `thread_not_found`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The element type of the [`ThreadUnsupportedRequestErrorDetails::unsupported`] field.
///
/// [`ThreadUnsupportedRequestErrorDetails::unsupported`]: field@crate::types::messages::ThreadUnsupportedRequestErrorDetails::unsupported
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ThreadUnsupportedFeatureName {
    /// Wire value: `cache_control`.
    CacheControl,
    /// Wire value: `context_management`.
    ContextManagement,
    /// Wire value: `fallbacks`.
    Fallbacks,
    /// Wire value: `hipaa`.
    Hipaa,
    /// Wire value: `inference_hooks`.
    InferenceHooks,
    /// Wire value: `thinking`.
    Thinking,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl ThreadUnsupportedFeatureName {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::CacheControl => "cache_control",
            Self::ContextManagement => "context_management",
            Self::Fallbacks => "fallbacks",
            Self::Hipaa => "hipaa",
            Self::InferenceHooks => "inference_hooks",
            Self::Thinking => "thinking",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "cache_control",
            "context_management",
            "fallbacks",
            "hipaa",
            "inference_hooks",
            "thinking",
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
            "cache_control" => Some(Self::CacheControl),
            "context_management" => Some(Self::ContextManagement),
            "fallbacks" => Some(Self::Fallbacks),
            "hipaa" => Some(Self::Hipaa),
            "inference_hooks" => Some(Self::InferenceHooks),
            "thinking" => Some(Self::Thinking),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ThreadUnsupportedFeatureName {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ThreadUnsupportedFeatureName {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ThreadUnsupportedFeatureName {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ThreadUnsupportedFeatureName {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ThreadUnsupportedFeatureName {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ThreadUnsupportedFeatureName {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The request combines `thread` with a request field or an organization setting that Threads do not
/// support; `unsupported`, when present, names it. Send the full conversation without `thread`, or change
/// that field.
///
/// On the wire: a JSON object with `"error_code": "thread_unsupported_request"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "thread_unsupported_request"))]
#[non_exhaustive]
pub struct ThreadUnsupportedRequestErrorDetails {
    /// Each entry names a request field or an organization setting that Threads do not support. On a
    /// value you do not recognize, send the full conversation without `thread`.
    pub unsupported: Option<Vec<ThreadUnsupportedFeatureName>>,
    pub(crate) rest: Rest,
}

impl ThreadUnsupportedRequestErrorDetails {
    /// Returns the `error_code` field. It is normally `thread_unsupported_request`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}
