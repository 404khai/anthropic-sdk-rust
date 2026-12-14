// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Token endpoint uses HTTP Basic authentication with client credentials.
///
/// On the wire: a JSON object with `"type": "client_secret_basic"`.
#[derive(Clone, Object)]
#[wire(request, tag = "client_secret_basic")]
#[non_exhaustive]
pub struct BetaManagedAgentsTokenEndpointAuthBasicParam {
    /// The OAuth client secret, sent to `token_endpoint` with HTTP Basic authentication.
    #[wire(secret)]
    pub client_secret: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsTokenEndpointAuthBasicParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(client_secret: impl Into<String>) -> Self {
        Self {
            client_secret: client_secret.into(),
            rest: Rest::NONE,
        }
    }
}

/// Token endpoint uses HTTP Basic authentication with client credentials.
///
/// On the wire: a JSON object with `"type": "client_secret_basic"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "client_secret_basic")]
#[non_exhaustive]
pub struct BetaManagedAgentsTokenEndpointAuthBasicResponse {
    pub(crate) rest: Rest,
}

/// Updated HTTP Basic authentication parameters for the token endpoint.
///
/// On the wire: a JSON object with `"type": "client_secret_basic"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "client_secret_basic")]
#[non_exhaustive]
pub struct BetaManagedAgentsTokenEndpointAuthBasicUpdateParam {
    /// A new OAuth client secret to replace the stored one.
    ///
    /// The credential must already use `client_secret_basic` or `client_secret_post`. It keeps its current
    /// `token_endpoint_auth` type, even if the `type` sent with this secret is the other one.
    #[wire(secret)]
    pub client_secret: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsTokenEndpointAuthBasicUpdateParam {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// A new OAuth client secret to replace the stored one.
    ///
    /// See the [`client_secret`](field@Self::client_secret) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn client_secret(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.client_secret = value.into();
        self
    }
}

/// Token endpoint requires no client authentication.
///
/// On the wire: a JSON object with `"type": "none"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "none")]
#[non_exhaustive]
pub struct BetaManagedAgentsTokenEndpointAuthNoneParam {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsTokenEndpointAuthNoneParam {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Token endpoint requires no client authentication.
///
/// On the wire: a JSON object with `"type": "none"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "none")]
#[non_exhaustive]
pub struct BetaManagedAgentsTokenEndpointAuthNoneResponse {
    pub(crate) rest: Rest,
}

/// Token endpoint uses POST body authentication with client credentials.
///
/// On the wire: a JSON object with `"type": "client_secret_post"`.
#[derive(Clone, Object)]
#[wire(request, tag = "client_secret_post")]
#[non_exhaustive]
pub struct BetaManagedAgentsTokenEndpointAuthPostParam {
    /// The OAuth client secret, sent to `token_endpoint` in the POST body.
    #[wire(secret)]
    pub client_secret: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsTokenEndpointAuthPostParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(client_secret: impl Into<String>) -> Self {
        Self {
            client_secret: client_secret.into(),
            rest: Rest::NONE,
        }
    }
}

/// Token endpoint uses POST body authentication with client credentials.
///
/// On the wire: a JSON object with `"type": "client_secret_post"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "client_secret_post")]
#[non_exhaustive]
pub struct BetaManagedAgentsTokenEndpointAuthPostResponse {
    pub(crate) rest: Rest,
}

/// Updated POST body authentication parameters for the token endpoint.
///
/// On the wire: a JSON object with `"type": "client_secret_post"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "client_secret_post")]
#[non_exhaustive]
pub struct BetaManagedAgentsTokenEndpointAuthPostUpdateParam {
    /// A new OAuth client secret to replace the stored one.
    ///
    /// The credential must already use `client_secret_basic` or `client_secret_post`. It keeps its current
    /// `token_endpoint_auth` type, even if the `type` sent with this secret is the other one.
    #[wire(secret)]
    pub client_secret: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsTokenEndpointAuthPostUpdateParam {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// A new OAuth client secret to replace the stored one.
    ///
    /// See the [`client_secret`](field@Self::client_secret) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn client_secret(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.client_secret = value.into();
        self
    }
}
