// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::client::{Builder, Client, ClientBuilder, Platform, env::non_blank};

impl Client {
    /// Creates a client with the default settings.
    ///
    /// Unlike [`from_env`](Self::from_env), it reads none of the SDK's environment variables. The
    /// [proxy settings](ClientBuilder::proxy) of the environment and the system still apply.
    ///
    /// # Errors
    ///
    /// Fails in the same cases as [`ClientBuilder::build`], for example if `api_key` is not a valid
    /// HTTP header value.
    #[cfg(feature = "reqwest")]
    pub fn new(api_key: impl Into<String>) -> Result<Self, crate::ConfigError> {
        Self::builder().api_key(api_key).build()
    }

    /// Creates a client from environment variables. [`ClientBuilder::from_env`] lists them.
    ///
    /// # Errors
    ///
    /// Fails in the same cases as [`ClientBuilder::build`], for example if a variable has an
    /// invalid value.
    #[cfg(feature = "reqwest")]
    pub fn from_env() -> Result<Self, crate::ConfigError> {
        ClientBuilder::from_env().build()
    }

    /// Creates a builder that reads none of the SDK's environment variables. To read them, use
    /// [`ClientBuilder::from_env`].
    pub fn builder() -> ClientBuilder {
        ClientBuilder::new()
    }

    /// Returns the API key that this client stores as a fixed string, if any. See
    /// [`ClientBuilder::api_key`].
    #[must_use]
    pub fn api_key(&self) -> Option<&str> {
        self.inner
            .tokens
            .key()
            .or(self.inner.keys.api_key.as_deref())
    }

    /// Returns the auth token that this client stores as a fixed string, if any. See
    /// [`ClientBuilder::auth_token`].
    #[must_use]
    pub fn auth_token(&self) -> Option<&str> {
        self.inner.keys.auth_token.as_deref()
    }

    /// Returns the webhook key that this client stores as a fixed string, if any. See
    /// [`ClientBuilder::webhook_key`].
    #[must_use]
    pub fn webhook_key(&self) -> Option<&str> {
        self.inner.keys.webhook_key.as_deref()
    }
}

impl ClientBuilder {
    /// Sets the API key, which is sent as `authorization: Bearer …`. [`from_env`](Self::from_env) reads
    /// it from `ANTHROPIC_API_KEY`.
    ///
    /// The value replaces any credential that was read from the environment or copied by [`Client::to_builder`].
    /// If you also call another method that sets a key or token, such as [`auth_token`](Self::auth_token),
    /// [`build`](Self::build) fails with [`ConfigError::ConflictingCredentials`](crate::error::ConfigError::ConflictingCredentials).
    ///
    /// A blank `api_key` is not sent and causes no conflict, but it still drops a credential that was
    /// read from the environment or copied by `to_builder`. If no other credential is set, calls then
    /// fail with [`RequestError::MissingCredentials`](crate::error::RequestError::MissingCredentials).
    pub fn api_key(self, api_key: impl Into<String>) -> Self {
        self.set_api_key(api_key)
    }

    /// Sets the auth token, which is sent as `authorization: Bearer …`. [`from_env`](Self::from_env)
    /// reads it from `ANTHROPIC_AUTH_TOKEN`.
    ///
    /// Use this method for a credential other than the API key, such as a token that a gateway issued.
    /// This method and [`api_key`](Self::api_key) send their value in the same way, so pick the method
    /// whose name matches your credential.
    ///
    /// The value replaces any credential that was read from the environment or copied by [`Client::to_builder`].
    /// If you also call another method that sets a key or token, such as [`api_key`](Self::api_key),
    /// [`build`](Self::build) fails with [`ConfigError::ConflictingCredentials`](crate::error::ConfigError::ConflictingCredentials).
    ///
    /// A blank `auth_token` is not sent and causes no conflict, but it still drops a credential that
    /// was read from the environment or copied by `to_builder`. If no other credential is set, calls
    /// then fail with [`RequestError::MissingCredentials`](crate::error::RequestError::MissingCredentials).
    pub fn auth_token(mut self, auth_token: impl Into<String>) -> Self {
        self.keys.auth_token = non_blank(auth_token.into());
        if self.keys.auth_token.is_some() {
            self.config.auth_omitted = false;
        }
        self.drop_found_credentials();
        self.drop_copied_credential_header();
        self
    }
}

impl<P: Platform> Builder<P> {
    /// Sets the webhook signing key, which is the secret of your webhook endpoint.
    ///
    /// The method `client.beta().webhooks().verify(…)` uses the key to verify the signature of an incoming
    /// webhook before parsing the payload. Pass the key as it was issued, with its `whsec_` prefix. The
    /// key is not a credential for requests and is never sent.
    ///
    /// [`ClientBuilder::from_env`] reads it from `ANTHROPIC_WEBHOOK_SIGNING_KEY`. A blank value counts
    /// as unset. A malformed key is not detected here. Instead, verifying a webhook fails with [`WebhookKeyError::Invalid`](crate::error::WebhookKeyError::Invalid).
    ///
    /// To verify a webhook with a different key, call `client.beta().webhooks().key(…)` first, and verify
    /// the webhook through the handle that `key` returns.
    pub fn webhook_key(mut self, webhook_key: impl Into<String>) -> Self {
        self.keys.webhook_key = non_blank(webhook_key.into());
        self
    }

    pub(crate) fn set_api_key(mut self, api_key: impl Into<String>) -> Self {
        self.keys.api_key = non_blank(api_key.into());
        if self.keys.api_key.is_some() {
            self.config.auth_omitted = false;
        }
        self.drop_found_credentials();
        self.drop_copied_credential_header();
        self
    }
}

/// The client options that are strings, such as credentials. `Debug` output redacts their values.
#[derive(Clone, Default)]
pub(crate) struct Keys {
    pub(crate) api_key: Option<String>,
    pub(crate) auth_token: Option<String>,
    pub(crate) webhook_key: Option<String>,
}

impl Keys {
    pub(super) fn fmt_fields(&self, debug: &mut std::fmt::DebugStruct<'_, '_>) {
        debug.field(
            "api_key",
            &crate::client::debug::redacted(self.api_key.as_ref()),
        );
        debug.field(
            "auth_token",
            &crate::client::debug::redacted(self.auth_token.as_ref()),
        );
        debug.field(
            "webhook_key",
            &crate::client::debug::redacted(self.webhook_key.as_ref()),
        );
    }

    pub(super) fn drop_credentials(&mut self) {
        self.api_key = None;
        self.auth_token = None;
    }

    /// Returns, for each mutually exclusive credential that is set, the name of its setter.
    pub(super) fn credentials_set(&self) -> Vec<&'static str> {
        [
            self.api_key.as_ref().map(|_| "api_key"),
            self.auth_token.as_ref().map(|_| "auth_token"),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// Moves the mutually exclusive credentials out of `self`.
    pub(super) fn take_credentials(&mut self) -> Self {
        Self {
            api_key: self.api_key.take(),
            auth_token: self.auth_token.take(),
            ..Self::default()
        }
    }

    /// Moves the first credential that is set in `from` to `self`. Returns `false` if none is set.
    pub(super) fn take_first_credential(&mut self, from: &mut Self) -> bool {
        if from.api_key.is_some() {
            self.api_key = from.api_key.take();
            return true;
        }
        if from.auth_token.is_some() {
            self.auth_token = from.auth_token.take();
            return true;
        }
        false
    }
}
