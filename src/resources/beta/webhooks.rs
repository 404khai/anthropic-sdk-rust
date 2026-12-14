// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{client::Client, types::beta::webhooks::BetaWebhookEvent};

/// The `beta.webhooks` resource.
///
/// This handle is returned by `client.beta().webhooks()`.
#[derive(Clone)]
pub struct Webhooks {
    client: Client,
    /// Overrides the client's signing key.
    key: Option<String>,
}

impl std::fmt::Debug for Webhooks {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Webhooks")
            .field("client", &self.client)
            .field("key", &self.key.as_ref().map(|_| crate::wire::Redacted))
            .finish()
    }
}

impl Webhooks {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client, key: None }
    }

    /// Sets the signing key to use instead of the client's.
    ///
    /// If the key is empty or malformed, verifying or signing a delivery fails with
    /// [`WebhookKeyError::Invalid`](crate::error::WebhookKeyError::Invalid).
    #[must_use]
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Verifies the webhook signature from the `webhook-id`, `webhook-timestamp` and `webhook-signature`
    /// headers using your webhook signing key, then parses the payload into an event. Fails if the signature
    /// is missing or invalid.
    ///
    /// The signing key is the one set with [`Self::key`]. If none is set, it is the client's [`webhook_key`](crate::ClientBuilder::webhook_key),
    /// which [`Client::from_env`](crate::Client::from_env) reads from `ANTHROPIC_WEBHOOK_SIGNING_KEY`.
    ///
    /// `payload` must be the raw request body, because verification fails for JSON that was parsed and
    /// serialized again. `headers` is any collection of `(name, value)` pairs, such as a `&http::HeaderMap`.
    /// [`WebhookHeader`](crate::webhooks::WebhookHeader) describes the accepted types.
    ///
    /// To verify a delivery without parsing it, use [`Self::verify_signature`].
    ///
    /// ```no_run
    /// # use anthropic::{Client, WebhookError};
    /// # fn handle(client: &Client, body: &[u8], headers: &[(String, String)]) -> Result<(), WebhookError> {
    /// let event = client.beta().webhooks().verify(body, headers)?;
    /// println!("{event:?}");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error if:
    ///
    /// - the signing key is missing or invalid,
    /// - verification fails
    ///   ([`is_verification_failure`](crate::WebhookError::is_verification_failure) returns `true`), or
    /// - the verified payload is not a valid event
    ///   ([`WebhookError::Payload`](crate::WebhookError::Payload)).
    pub fn verify<H>(
        &self,
        payload: impl AsRef<[u8]>,
        headers: H,
    ) -> Result<BetaWebhookEvent, crate::WebhookError>
    where
        H: IntoIterator,
        H::Item: crate::webhooks::WebhookHeader,
    {
        self.verify_signature(&payload, headers)?;
        crate::webhooks::parse(&self.client, payload.as_ref()).map_err(crate::WebhookError::Payload)
    }

    /// An alias of [`verify`](Self::verify). It returns an error and does not panic.
    ///
    /// # Errors
    ///
    /// Fails in the same cases as [`verify`](Self::verify).
    pub fn unwrap<H>(
        &self,
        payload: impl AsRef<[u8]>,
        headers: H,
    ) -> Result<BetaWebhookEvent, crate::WebhookError>
    where
        H: IntoIterator,
        H::Item: crate::webhooks::WebhookHeader,
    {
        self.verify(payload, headers)
    }

    /// Verifies the signature of a webhook delivery without parsing its payload.
    ///
    /// `payload` must be the raw request body, because verification fails for JSON that was parsed and
    /// serialized again. `headers` is any collection of `(name, value)` pairs, such as a `&http::HeaderMap`.
    /// [`WebhookHeader`](crate::webhooks::WebhookHeader) describes the accepted types.
    ///
    /// Verification follows the [standard-webhooks](https://www.standardwebhooks.com/) scheme, and rejects
    /// a timestamp that is more than five minutes from the current time. It does not detect a delivery
    /// that is replayed within that time, so deduplicate deliveries by their `webhook-id` header.
    ///
    /// # Errors
    ///
    /// Returns an error if the signing key is missing or invalid, or if verification fails
    /// ([`is_verification_failure`](crate::error::SignatureError::is_verification_failure)).
    pub fn verify_signature<H>(
        &self,
        payload: impl AsRef<[u8]>,
        headers: H,
    ) -> Result<(), crate::error::SignatureError>
    where
        H: IntoIterator,
        H::Item: crate::webhooks::WebhookHeader,
    {
        let secret = self
            .key
            .as_deref()
            .or(self.client.inner.keys.webhook_key.as_deref())
            .ok_or(crate::error::WebhookKeyError::Missing)?;
        let key = crate::webhooks::SigningKey::from_base64(secret)?;
        crate::webhooks::verify(&key, payload.as_ref(), headers, crate::webhooks::now())
    }

    /// Signs `payload` as a delivery with the ID `id` and the time `signed_at`, for testing your
    /// webhook handler.
    ///
    /// Returns the delivery's `webhook-id`, `webhook-timestamp` and `webhook-signature` headers.
    ///
    /// # Errors
    ///
    /// Returns an error if the signing key is missing or invalid.
    ///
    /// # Panics
    ///
    /// Panics if `id` is not a valid header value.
    #[cfg(feature = "test-util")]
    pub fn sign(
        &self,
        id: &str,
        signed_at: std::time::SystemTime,
        payload: impl AsRef<[u8]>,
    ) -> Result<::http::HeaderMap, crate::error::WebhookKeyError> {
        let secret = self
            .key
            .as_deref()
            .or(self.client.inner.keys.webhook_key.as_deref())
            .ok_or(crate::error::WebhookKeyError::Missing)?;
        let key = crate::webhooks::SigningKey::from_base64(secret)?;
        Ok(crate::webhooks::signed_headers(
            &key,
            id,
            signed_at,
            payload.as_ref(),
        ))
    }

    /// Parses a webhook payload into an event without verifying its signature. Prefer `verify()` unless
    /// you have already verified the signature yourself.
    ///
    /// This method does **not** verify the signature. Authenticate the request by other means before
    /// trusting the event.
    ///
    /// # Errors
    ///
    /// Returns an error if the payload is not a valid event.
    pub fn parse_unverified(
        &self,
        payload: impl AsRef<[u8]>,
    ) -> Result<BetaWebhookEvent, crate::error::ParseJsonError> {
        crate::webhooks::parse(&self.client, payload.as_ref())
    }
}
