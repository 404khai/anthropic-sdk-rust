// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::error::Error as StdError;

use super::ParseJsonError;

/// The error of verifying a webhook delivery and parsing its payload.
#[derive(Clone, Debug, thiserror::Error)]
#[non_exhaustive]
pub enum WebhookError {
    /// The signature could not be verified.
    #[error(transparent)]
    Signature(#[from] SignatureError),
    /// The delivery is authentic, but its payload could not be deserialized as an event.
    #[error("invalid webhook payload: {0}")]
    Payload(ParseJsonError),
}

impl WebhookError {
    /// Returns whether the delivery failed verification. See
    /// [`SignatureError::is_verification_failure`].
    #[must_use]
    pub fn is_verification_failure(&self) -> bool {
        matches!(self, Self::Signature(error) if error.is_verification_failure())
    }
}

impl From<WebhookKeyError> for WebhookError {
    fn from(error: WebhookKeyError) -> Self {
        Self::Signature(error.into())
    }
}

/// Returns the error inside a variant, which `source` skips.
pub(super) fn inner<'a>(
    error: &'a (dyn StdError + 'static),
) -> Option<&'a (dyn StdError + 'static)> {
    match (error.downcast_ref(), error.downcast_ref()) {
        (Some(WebhookError::Signature(inner)), _) => Some(inner),
        (Some(WebhookError::Payload(inner)), _) => Some(inner),
        (_, Some(SignatureError::Key(inner))) => Some(inner),
        _ => None,
    }
}

/// The error of verifying the signature of a webhook delivery.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SignatureError {
    /// The signing key can't be used.
    #[error(transparent)]
    Key(#[from] WebhookKeyError),
    /// The `webhook-id`, `webhook-timestamp` or `webhook-signature` header is missing or empty.
    #[error("webhook delivery rejected: missing required header {0}")]
    MissingHeader(&'static str),
    /// `webhook-timestamp` is not a Unix timestamp in whole seconds, written with digits only.
    #[error("webhook delivery rejected: invalid webhook-timestamp header")]
    InvalidTimestamp,
    /// The signature matches, but `webhook-timestamp` is more than five minutes in the past.
    #[doc(alias("stale", "tolerance"))]
    #[error(
        "webhook delivery rejected: it was signed {seconds} seconds ago, more than the {allowed} seconds allowed"
    )]
    #[non_exhaustive]
    TimestampTooOld {
        /// The age of the delivery.
        seconds: u64,
        /// The highest age that is accepted.
        allowed: u64,
    },
    /// The signature matches, but `webhook-timestamp` is more than five minutes in the future.
    #[error(
        "webhook delivery rejected: it is dated {seconds} seconds in the future, more than the {allowed} seconds allowed"
    )]
    #[non_exhaustive]
    TimestampTooNew {
        /// How far the delivery is ahead of the current time.
        seconds: u64,
        /// The highest distance that is accepted.
        allowed: u64,
    },
    /// No signature matches: the body was modified, the key belongs to another endpoint, or the
    /// delivery is forged.
    #[error("webhook signature verification failed: no matching signature found")]
    NoMatchingSignature,
}

impl SignatureError {
    /// Returns whether the delivery failed verification and must not be trusted. In that case a
    /// handler should respond with status 400.
    ///
    /// If this returns `false`, the signing key is missing or invalid, so nothing was verified.
    #[must_use]
    pub fn is_verification_failure(&self) -> bool {
        !matches!(self, Self::Key(_))
    }
}

/// The error for a webhook signing key that can't be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum WebhookKeyError {
    /// No signing key was set on the client or passed to the `key` method of the webhooks
    /// [resource](crate::resources).
    #[error("{}", concat!(
    "no webhook signing key is configured; set ",
    "ANTHROPIC_WEBHOOK_SIGNING_KEY (read by Client::from_env), ",
    "call ClientBuilder::webhook_key or pass one to key() on the ",
    "webhooks resource",
))]
    Missing,
    /// The signing key is empty or malformed.
    #[error("{}", concat!(
    "the webhook signing key is malformed: expected the secret ",
    "as issued (padded base64 after an optional whsec_ prefix)",
))]
    Invalid,
}
