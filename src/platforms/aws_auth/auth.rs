// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use aws_credential_types::provider::{ProvideCredentials, SharedCredentialsProvider};

use crate::credentials::{Credentials, SharedCredentials};

/// The credential of an AWS client, for the builder method `auth`.
///
/// A client uses the first of these that it has:
///
/// 1. The value passed to `auth`, or the credentials provider of the config passed to `sdk_config`.
///    If you call both, the last call counts.
/// 1. With `from_env`, the API key in the variable that the docs of the platform's module list.
/// 1. With `from_env`, the credentials of [`Auth::Default`], unless a default header holds a
///    credential.
///
/// With none of them, `build` fails, unless a default header holds a credential.
///
/// With AWS credentials, the client signs each request with Signature Version 4. The signature
/// replaces any `authorization` header. It covers the body, so a streamed upload is read into
/// memory first. Credential headers that you set are not signed. A `+` in the query is sent as
/// `%20`, and an empty session token is not sent. If an access key is blank, the request fails.
///
/// In the body of an error response, the client replaces the values of credential headers with
/// `[redacted]`, the session token among them. A body above 1 MiB is dropped. The values of other
/// headers can show in the body. They and the query can also show in the `trace` logs of the AWS
/// crates.
#[derive(Clone)]
#[non_exhaustive]
pub enum Auth {
    /// Signs requests with the credentials that the `aws-config` crate finds. It looks in
    /// `AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY`, the profile that `AWS_PROFILE` names (SSO, a
    /// role and `credential_process` too), web identity, the container and the EC2 instance.
    ///
    /// `aws-config` needs a Tokio runtime, and is not available on wasm. It has its own HTTP client,
    /// which brings rustls whatever TLS feature you chose, and ignores the builder's `proxy`.
    ///
    /// If AWS rejects a role, only the `trace` logs of the AWS crates say why.
    ///
    /// If `aws-config` finds no credentials, or can't reach the EC2 metadata server, the request is
    /// not retried.
    #[cfg(not(target_family = "wasm"))]
    Default,
    /// Signs requests with the credentials of this AWS profile, also found by `aws-config`. Access
    /// keys in environment variables don't outrank it. If no other region is set, the client uses
    /// the profile's. If the name is blank, `build` returns an error.
    #[cfg(not(target_family = "wasm"))]
    Profile(String),
    /// Signs requests with AWS credentials from this provider. An access key converts into it:
    ///
    /// ```
    /// # #[cfg(feature = "aws")]
    /// use anthropic::platforms::{aws::Auth, aws_credential_types::Credentials};
    ///
    /// # #[cfg(feature = "aws")]
    /// let auth = Auth::from(Credentials::new("my-key-id", "my-secret", None, None, "my-program"));
    /// ```
    ///
    /// The client caches the credentials and refreshes them before they expire, or after 15 minutes
    /// if they have no expiry. Its clones and copies share them, so the provider must not choose
    /// them by who is calling. The provider uses its own HTTP client, not the builder's `proxy` or
    /// `http_client`. If it fails, the error hides the provider's message, which can contain a
    /// secret. The client retries the failure, unless the provider found no credentials or has an
    /// invalid configuration. If `aws-config` can't reach the EC2 metadata server, that counts as
    /// having no credentials.
    Provider(SharedCredentialsProvider),
    /// Sends an API key for the platform as a bearer token. Middleware sees it.
    ApiKey(String),
    /// Sends the API key that this source returns. It is called before every request, as with
    /// [`anthropic::ClientBuilder::api_key_provider`](crate::ClientBuilder::api_key_provider).
    ApiKeyProvider(SharedCredentials),
    /// Sends no credential, for a gateway that adds its own. Default headers are still sent.
    None,
}

impl Auth {
    /// Creates [`Auth::Provider`].
    pub fn provider(provider: impl ProvideCredentials + 'static) -> Self {
        Self::Provider(SharedCredentialsProvider::new(provider))
    }

    /// Creates [`Auth::ApiKeyProvider`], for example from an async function.
    pub fn api_key_provider(key: impl Credentials) -> Self {
        Self::ApiKeyProvider(SharedCredentials::new(key))
    }
}

impl From<aws_credential_types::Credentials> for Auth {
    fn from(credentials: aws_credential_types::Credentials) -> Self {
        Self::provider(credentials)
    }
}

impl fmt::Debug for Auth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            #[cfg(not(target_family = "wasm"))]
            Self::Default => f.write_str("Default"),
            #[cfg(not(target_family = "wasm"))]
            Self::Profile(name) => f.debug_tuple("Profile").field(name).finish(),
            Self::Provider(_) => f.write_str("Provider(..)"),
            Self::ApiKey(_) => f.write_str("ApiKey(..)"),
            Self::ApiKeyProvider(_) => f.write_str("ApiKeyProvider(..)"),
            Self::None => f.write_str("None"),
        }
    }
}
