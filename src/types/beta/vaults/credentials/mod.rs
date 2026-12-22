// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, collections::BTreeMap, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant, beta::AnthropicBeta},
    wire::{Rest, Wire},
};

mod credential;
mod environment;
mod mcp;
mod token;

pub use credential::*;
pub use environment::*;
pub use mcp::*;
pub use token::*;

/// Confirmation of a deleted credential.
///
/// On the wire: a JSON object with `"type": "vault_credential_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "vault_credential_deleted")]
#[non_exhaustive]
pub struct BetaManagedAgentsDeletedCredential {
    /// The unique ID of the deleted credential (`vcrd_...`).
    #[deprecated(note = "Use `vault_credential_id` instead; `id` always has the same value.")]
    pub id: String,
    /// The unique ID of the deleted credential (`vcrd_...`).
    pub vault_credential_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsDeletedCredential {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// Where in the outbound request the secret value may be substituted.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaManagedAgentsInjectionLocationParams {
    /// Substitute when the placeholder appears in the request body.
    pub body: Option<bool>,
    /// Substitute when the placeholder appears in a request header value.
    pub header: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsInjectionLocationParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Substitute when the placeholder appears in the request body.
    #[must_use]
    pub fn body(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.body = value.into_option();
        self
    }

    /// Substitute when the placeholder appears in a request header value.
    #[must_use]
    pub fn header(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.header = value.into_option();
        self
    }
}

crate::optional::values!(BetaManagedAgentsInjectionLocationParams);

/// Where in the outbound request the secret value is substituted.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsInjectionLocationResponse {
    /// Whether the placeholder is substituted in the request body.
    pub body: bool,
    /// Whether the placeholder is substituted in request header values.
    pub header: bool,
    pub(crate) rest: Rest,
}

/// Changes which parts of an outbound request the secret is substituted into. A location you leave out
/// keeps its current setting.
///
/// After the change, at least one location must be enabled.
///
/// See [Authenticate with vaults](https://platform.claude.com/docs/en/managed-agents/vaults#add-a-credential)
/// to learn more about injection locations.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaManagedAgentsInjectionLocationUpdateParams {
    /// Substitute when the placeholder appears in the request body.
    pub body: Option<bool>,
    /// Substitute when the placeholder appears in a request header value.
    pub header: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsInjectionLocationUpdateParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Substitute when the placeholder appears in the request body.
    #[must_use]
    pub fn body(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.body = value.into_option();
        self
    }

    /// Substitute when the placeholder appears in a request header value.
    #[must_use]
    pub fn header(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.header = value.into_option();
        self
    }
}

crate::optional::values!(BetaManagedAgentsInjectionLocationUpdateParams);

/// Substitute the secret only on requests to the listed hosts.
///
/// On the wire: a JSON object with `"type": "limited"`.
#[derive(Clone, Object)]
#[wire(request, tag = "limited")]
#[non_exhaustive]
pub struct BetaManagedAgentsLimitedCredentialNetworkingParams {
    /// The destination hosts of the outbound requests that the credential's secret is substituted into.
    ///
    /// Each entry is a bare hostname (`api.example.com`), an IPv4 address (`192.0.2.1`), or a `*.` wildcard
    /// (`*.example.com`). URLs, ports, paths, and IPv6 addresses aren't accepted. The list can have
    /// up to 16 entries.
    pub allowed_hosts: Vec<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsLimitedCredentialNetworkingParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(allowed_hosts: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            allowed_hosts: allowed_hosts.into_iter().map(Into::into).collect(),
            rest: Rest::NONE,
        }
    }
}

/// The secret is substituted only on requests to the listed hosts.
///
/// On the wire: a JSON object with `"type": "limited"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "limited")]
#[non_exhaustive]
pub struct BetaManagedAgentsLimitedCredentialNetworkingResponse {
    /// The destination hosts of the outbound requests that the credential's secret is substituted into.
    ///
    /// An entry matches the request host exactly. An entry such as `*.example.com` matches any subdomain
    /// of `example.com` but not `example.com` itself.
    pub allowed_hosts: Vec<String>,
    pub(crate) rest: Rest,
}

/// An HTTP response captured during a credential validation probe.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsRefreshHttpResponse {
    /// Response body. May be truncated and has sensitive values scrubbed.
    pub body: String,
    /// Whether `body` was truncated.
    pub body_truncated: bool,
    /// Value of the `Content-Type` response header.
    pub content_type: String,
    /// HTTP status code.
    pub status_code: i32,
    pub(crate) rest: Rest,
}

/// Outcome of a refresh-token exchange attempted during credential validation.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsRefreshObject {
    /// The captured HTTP error response from the token endpoint. Populated only when `status` is `failed`.
    #[wire(required, lazy)]
    pub http_response: Option<BetaManagedAgentsRefreshHttpResponse>,
    /// Outcome of the refresh attempt.
    pub status: BetaManagedAgentsCredentialRefreshStatus,
    pub(crate) rest: Rest,
}

/// Static bearer token credential details for an MCP server.
///
/// On the wire: a JSON object with `"type": "static_bearer"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "static_bearer")]
#[non_exhaustive]
pub struct BetaManagedAgentsStaticBearerAuthResponse {
    /// URL of the MCP server this credential authenticates against.
    #[wire(secret)]
    pub mcp_server_url: String,
    pub(crate) rest: Rest,
}

/// Parameters for creating a static bearer token credential.
///
/// On the wire: a JSON object with `"type": "static_bearer"`.
#[derive(Clone, Object)]
#[wire(request, tag = "static_bearer")]
#[non_exhaustive]
pub struct BetaManagedAgentsStaticBearerCreateParams {
    /// The static bearer token to send to the MCP server, such as an API key or personal access token.
    #[wire(secret)]
    pub token: String,
    /// URL of the MCP server this credential authenticates against.
    #[wire(secret)]
    pub mcp_server_url: String,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaManagedAgentsStaticBearerCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `token`
/// - `mcp_server_url`
#[must_use]
pub struct BetaManagedAgentsStaticBearerCreateParamsBuilder<_S>(
    BetaManagedAgentsStaticBearerCreateParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum token {}

    #[derive(Debug)]
    pub enum mcp_server_url {}

    impl BetaManagedAgentsStaticBearerCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsStaticBearerCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaManagedAgentsStaticBearerCreateParamsBuilder<(Unset<token>, Unset<mcp_server_url>)>
        {
            let blank = Self {
                token: Wire::empty(),
                mcp_server_url: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsStaticBearerCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaManagedAgentsStaticBearerCreateParamsBuilder<(_S1, _S2)> {
    /// The static bearer token to send to the MCP server, such as an API key or personal access token.
    #[inline]
    pub fn token(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsStaticBearerCreateParamsBuilder<(Set, _S2)> {
        self.0.token = value.into();
        BetaManagedAgentsStaticBearerCreateParamsBuilder(self.0, PhantomData)
    }

    /// URL of the MCP server this credential authenticates against.
    #[inline]
    pub fn mcp_server_url(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsStaticBearerCreateParamsBuilder<(_S1, Set)> {
        self.0.mcp_server_url = value.into();
        BetaManagedAgentsStaticBearerCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsStaticBearerCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsStaticBearerCreateParamsBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaManagedAgentsStaticBearerCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsStaticBearerCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsStaticBearerCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsStaticBearerCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for updating a static bearer token credential. The `mcp_server_url` is immutable.
///
/// On the wire: a JSON object with `"type": "static_bearer"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "static_bearer")]
#[non_exhaustive]
pub struct BetaManagedAgentsStaticBearerUpdateParams {
    /// The new static bearer token to replace the stored one.
    #[wire(secret)]
    pub token: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsStaticBearerUpdateParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The new static bearer token to replace the stored one.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn token(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.token = value.into();
        self
    }
}

/// Substitute the secret on any host the session's Environment network policy permits egress to. The
/// Environment's network policy is the only boundary on where the secret can reach.
///
/// On the wire: a JSON object with `"type": "unrestricted"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "unrestricted")]
#[non_exhaustive]
pub struct BetaManagedAgentsUnrestrictedCredentialNetworkingParams {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsUnrestrictedCredentialNetworkingParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The secret is substituted on any host the session's Environment network policy permits egress to.
///
/// On the wire: a JSON object with `"type": "unrestricted"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "unrestricted")]
#[non_exhaustive]
pub struct BetaManagedAgentsUnrestrictedCredentialNetworkingResponse {
    pub(crate) rest: Rest,
}
