// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// OAuth credential details for an MCP server.
///
/// On the wire: a JSON object with `"type": "mcp_oauth"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "mcp_oauth")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpOAuthAuthResponse {
    /// URL of the MCP server this credential authenticates against.
    #[wire(secret)]
    pub mcp_server_url: String,
    /// When the credential's access token expires, in RFC 3339\. Absent if the expiry isn't known.
    pub expires_at: Option<Timestamp>,
    /// Refresh token configuration, if the credential supports token refresh.
    #[wire(lazy)]
    pub refresh: Option<BetaManagedAgentsMcpOAuthRefreshResponse>,
    pub(crate) rest: Rest,
}

/// Parameters for creating an MCP OAuth credential.
///
/// On the wire: a JSON object with `"type": "mcp_oauth"`.
#[derive(Clone, Object)]
#[wire(request, tag = "mcp_oauth")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpOAuthCreateParams {
    /// The OAuth access token to send to the MCP server.
    #[wire(secret)]
    pub access_token: String,
    /// URL of the MCP server this credential authenticates against.
    #[wire(secret)]
    pub mcp_server_url: String,
    /// When `access_token` expires, in RFC 3339\.
    ///
    /// Must be in the future.
    pub expires_at: Nullable<Timestamp>,
    /// Refresh token configuration, if the credential supports token refresh.
    pub refresh: Nullable<BetaManagedAgentsMcpOAuthRefreshParams>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMcpOAuthCreateParams {
    /// When `access_token` expires, in RFC 3339\.
    ///
    /// See the [`expires_at`](field@Self::expires_at) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn expires_at(mut self, value: impl crate::IntoNullable<Timestamp>) -> Self {
        self.expires_at = value.into();
        self
    }

    /// Refresh token configuration, if the credential supports token refresh.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn refresh(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMcpOAuthRefreshParams>,
    ) -> Self {
        self.refresh = value.into();
        self
    }
}

/// A builder for [`BetaManagedAgentsMcpOAuthCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `mcp_server_url`
/// - `access_token`
#[must_use]
pub struct BetaManagedAgentsMcpOAuthCreateParamsBuilder<_S>(
    BetaManagedAgentsMcpOAuthCreateParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum mcp_server_url {}

    #[derive(Debug)]
    pub enum access_token {}

    impl BetaManagedAgentsMcpOAuthCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsMcpOAuthCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaManagedAgentsMcpOAuthCreateParamsBuilder<(
            Unset<mcp_server_url>,
            Unset<access_token>,
        )> {
            let blank = Self {
                access_token: Wire::empty(),
                mcp_server_url: Wire::empty(),
                expires_at: Wire::empty(),
                refresh: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsMcpOAuthCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaManagedAgentsMcpOAuthCreateParamsBuilder<(_S1, _S2)> {
    /// The OAuth access token to send to the MCP server.
    #[inline]
    pub fn access_token(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsMcpOAuthCreateParamsBuilder<(_S1, Set)> {
        self.0.access_token = value.into();
        BetaManagedAgentsMcpOAuthCreateParamsBuilder(self.0, PhantomData)
    }

    /// URL of the MCP server this credential authenticates against.
    #[inline]
    pub fn mcp_server_url(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsMcpOAuthCreateParamsBuilder<(Set, _S2)> {
        self.0.mcp_server_url = value.into();
        BetaManagedAgentsMcpOAuthCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsMcpOAuthCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsMcpOAuthCreateParamsBuilder<_S> {
    /// When `access_token` expires, in RFC 3339\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn expires_at(mut self, value: impl crate::IntoNullable<Timestamp>) -> Self {
        self.0 = self.0.expires_at(value);
        self
    }

    /// Refresh token configuration, if the credential supports token refresh.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn refresh(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMcpOAuthRefreshParams>,
    ) -> Self {
        self.0 = self.0.refresh(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaManagedAgentsMcpOAuthCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsMcpOAuthCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsMcpOAuthCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsMcpOAuthCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// OAuth refresh token parameters for creating a credential with refresh support.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpOAuthRefreshParams {
    /// The OAuth client ID to use when refreshing the access token. It can't be changed after the credential
    /// is created.
    pub client_id: String,
    /// The OAuth refresh token that the API uses to get a new access token when the current one expires.
    #[wire(secret)]
    pub refresh_token: String,
    /// Token endpoint URL used to refresh the access token.
    #[wire(secret)]
    pub token_endpoint: String,
    /// The `token_endpoint_auth` field.
    pub token_endpoint_auth: BetaManagedAgentsMcpOAuthRefreshParamsTokenEndpointAuth,
    /// OAuth resource indicator.
    #[wire(secret)]
    pub resource: Nullable<String>,
    /// OAuth scope for the refresh request.
    pub scope: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMcpOAuthRefreshParams {
    /// OAuth resource indicator.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn resource(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.resource = value.into();
        self
    }

    /// OAuth scope for the refresh request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn scope(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.scope = value.into();
        self
    }
}

/// A builder for [`BetaManagedAgentsMcpOAuthRefreshParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `refresh_token`
/// - `token_endpoint`
/// - `client_id`
/// - `token_endpoint_auth`
#[must_use]
pub struct BetaManagedAgentsMcpOAuthRefreshParamsBuilder<_S>(
    BetaManagedAgentsMcpOAuthRefreshParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum refresh_token {}

    #[derive(Debug)]
    pub enum token_endpoint {}

    #[derive(Debug)]
    pub enum client_id {}

    #[derive(Debug)]
    pub enum token_endpoint_auth {}

    impl BetaManagedAgentsMcpOAuthRefreshParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsMcpOAuthRefreshParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaManagedAgentsMcpOAuthRefreshParamsBuilder<(
            Unset<refresh_token>,
            Unset<token_endpoint>,
            Unset<client_id>,
            Unset<token_endpoint_auth>,
        )> {
            let blank = Self {
                client_id: Wire::empty(),
                refresh_token: Wire::empty(),
                token_endpoint: Wire::empty(),
                token_endpoint_auth: Wire::empty(),
                resource: Wire::empty(),
                scope: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsMcpOAuthRefreshParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4> BetaManagedAgentsMcpOAuthRefreshParamsBuilder<(_S1, _S2, _S3, _S4)> {
    /// The OAuth client ID to use when refreshing the access token. It can't be changed after the credential
    /// is created.
    #[inline]
    pub fn client_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsMcpOAuthRefreshParamsBuilder<(_S1, _S2, Set, _S4)> {
        self.0.client_id = value.into();
        BetaManagedAgentsMcpOAuthRefreshParamsBuilder(self.0, PhantomData)
    }

    /// The OAuth refresh token that the API uses to get a new access token when the current one expires.
    #[inline]
    pub fn refresh_token(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsMcpOAuthRefreshParamsBuilder<(Set, _S2, _S3, _S4)> {
        self.0.refresh_token = value.into();
        BetaManagedAgentsMcpOAuthRefreshParamsBuilder(self.0, PhantomData)
    }

    /// Token endpoint URL used to refresh the access token.
    #[inline]
    pub fn token_endpoint(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsMcpOAuthRefreshParamsBuilder<(_S1, Set, _S3, _S4)> {
        self.0.token_endpoint = value.into();
        BetaManagedAgentsMcpOAuthRefreshParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`token_endpoint_auth`](field@BetaManagedAgentsMcpOAuthRefreshParams::token_endpoint_auth).
    #[inline]
    pub fn token_endpoint_auth(
        mut self,
        value: impl Into<BetaManagedAgentsMcpOAuthRefreshParamsTokenEndpointAuth>,
    ) -> BetaManagedAgentsMcpOAuthRefreshParamsBuilder<(_S1, _S2, _S3, Set)> {
        self.0.token_endpoint_auth = value.into();
        BetaManagedAgentsMcpOAuthRefreshParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsMcpOAuthRefreshParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsMcpOAuthRefreshParamsBuilder<_S> {
    /// OAuth resource indicator.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn resource(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.resource(value);
        self
    }

    /// OAuth scope for the refresh request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn scope(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.scope(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaManagedAgentsMcpOAuthRefreshParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsMcpOAuthRefreshParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsMcpOAuthRefreshParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsMcpOAuthRefreshParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl<T: Into<BetaManagedAgentsMcpOAuthRefreshParams>> From<T>
    for Nullable<BetaManagedAgentsMcpOAuthRefreshParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The type of the [`BetaManagedAgentsMcpOAuthRefreshParams::token_endpoint_auth`] field.
///
/// [`BetaManagedAgentsMcpOAuthRefreshParams::token_endpoint_auth`]: field@crate::types::beta::vaults::credentials::BetaManagedAgentsMcpOAuthRefreshParams::token_endpoint_auth
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMcpOAuthRefreshParamsTokenEndpointAuth {
    /// Token endpoint requires no client authentication.
    ///
    /// `"type": "none"`
    #[wire("none")]
    None(BetaManagedAgentsTokenEndpointAuthNoneParam),
    /// Token endpoint uses HTTP Basic authentication with client credentials.
    ///
    /// `"type": "client_secret_basic"`
    #[wire("client_secret_basic")]
    ClientSecretBasic(BetaManagedAgentsTokenEndpointAuthBasicParam),
    /// Token endpoint uses POST body authentication with client credentials.
    ///
    /// `"type": "client_secret_post"`
    #[wire("client_secret_post")]
    ClientSecretPost(BetaManagedAgentsTokenEndpointAuthPostParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMcpOAuthRefreshParamsTokenEndpointAuth {
    /// Creates a value whose `type` field is `none`.
    ///
    /// Token endpoint requires no client authentication.
    #[must_use]
    #[inline]
    pub fn none() -> Self {
        Self::None(BetaManagedAgentsTokenEndpointAuthNoneParam::new())
    }

    /// Creates a value whose `type` field is `client_secret_basic`.
    ///
    /// Token endpoint uses HTTP Basic authentication with client credentials.
    #[must_use]
    pub fn client_secret_basic(client_secret: impl Into<String>) -> Self {
        Self::ClientSecretBasic(BetaManagedAgentsTokenEndpointAuthBasicParam::new(
            client_secret,
        ))
    }

    /// Creates a value whose `type` field is `client_secret_post`.
    ///
    /// Token endpoint uses POST body authentication with client credentials.
    #[must_use]
    pub fn client_secret_post(client_secret: impl Into<String>) -> Self {
        Self::ClientSecretPost(BetaManagedAgentsTokenEndpointAuthPostParam::new(
            client_secret,
        ))
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::None(_) => "none",
            Self::ClientSecretBasic(_) => "client_secret_basic",
            Self::ClientSecretPost(_) => "client_secret_post",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `client_secret` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn client_secret(&self) -> Option<&str> {
        match self {
            Self::ClientSecretBasic(value) => Some(value.client_secret.as_str()),
            Self::ClientSecretPost(value) => Some(value.client_secret.as_str()),
            Self::Unknown(value) => value.as_json()["client_secret"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsTokenEndpointAuthNoneParam>
    for BetaManagedAgentsMcpOAuthRefreshParamsTokenEndpointAuth
{
    #[inline]
    fn from(value: BetaManagedAgentsTokenEndpointAuthNoneParam) -> Self {
        Self::None(value)
    }
}

impl From<BetaManagedAgentsTokenEndpointAuthBasicParam>
    for BetaManagedAgentsMcpOAuthRefreshParamsTokenEndpointAuth
{
    #[inline]
    fn from(value: BetaManagedAgentsTokenEndpointAuthBasicParam) -> Self {
        Self::ClientSecretBasic(value)
    }
}

impl From<BetaManagedAgentsTokenEndpointAuthPostParam>
    for BetaManagedAgentsMcpOAuthRefreshParamsTokenEndpointAuth
{
    #[inline]
    fn from(value: BetaManagedAgentsTokenEndpointAuthPostParam) -> Self {
        Self::ClientSecretPost(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsMcpOAuthRefreshParamsTokenEndpointAuth {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// OAuth refresh token configuration returned in credential responses.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpOAuthRefreshResponse {
    /// The OAuth client ID used when refreshing the access token.
    pub client_id: String,
    /// Token endpoint URL used to refresh the access token.
    #[wire(secret)]
    pub token_endpoint: String,
    /// The `token_endpoint_auth` field.
    #[wire(lazy)]
    pub token_endpoint_auth: BetaManagedAgentsMcpOAuthRefreshResponseTokenEndpointAuth,
    /// OAuth resource indicator.
    #[wire(secret)]
    pub resource: Option<String>,
    /// OAuth scope for the refresh request.
    pub scope: Option<String>,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaManagedAgentsMcpOAuthRefreshResponse::token_endpoint_auth`] field.
///
/// [`BetaManagedAgentsMcpOAuthRefreshResponse::token_endpoint_auth`]: field@crate::types::beta::vaults::credentials::BetaManagedAgentsMcpOAuthRefreshResponse::token_endpoint_auth
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMcpOAuthRefreshResponseTokenEndpointAuth {
    /// Token endpoint requires no client authentication.
    ///
    /// `"type": "none"`
    #[wire("none")]
    None(BetaManagedAgentsTokenEndpointAuthNoneResponse),
    /// Token endpoint uses HTTP Basic authentication with client credentials.
    ///
    /// `"type": "client_secret_basic"`
    #[wire("client_secret_basic")]
    ClientSecretBasic(BetaManagedAgentsTokenEndpointAuthBasicResponse),
    /// Token endpoint uses POST body authentication with client credentials.
    ///
    /// `"type": "client_secret_post"`
    #[wire("client_secret_post")]
    ClientSecretPost(BetaManagedAgentsTokenEndpointAuthPostResponse),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMcpOAuthRefreshResponseTokenEndpointAuth {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::None(_) => "none",
            Self::ClientSecretBasic(_) => "client_secret_basic",
            Self::ClientSecretPost(_) => "client_secret_post",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsTokenEndpointAuthNoneResponse>
    for BetaManagedAgentsMcpOAuthRefreshResponseTokenEndpointAuth
{
    #[inline]
    fn from(value: BetaManagedAgentsTokenEndpointAuthNoneResponse) -> Self {
        Self::None(value)
    }
}

impl From<BetaManagedAgentsTokenEndpointAuthBasicResponse>
    for BetaManagedAgentsMcpOAuthRefreshResponseTokenEndpointAuth
{
    #[inline]
    fn from(value: BetaManagedAgentsTokenEndpointAuthBasicResponse) -> Self {
        Self::ClientSecretBasic(value)
    }
}

impl From<BetaManagedAgentsTokenEndpointAuthPostResponse>
    for BetaManagedAgentsMcpOAuthRefreshResponseTokenEndpointAuth
{
    #[inline]
    fn from(value: BetaManagedAgentsTokenEndpointAuthPostResponse) -> Self {
        Self::ClientSecretPost(value)
    }
}

/// Parameters for updating OAuth refresh token configuration.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpOAuthRefreshUpdateParams {
    /// The new OAuth refresh token to replace the stored one.
    #[wire(secret)]
    pub refresh_token: Nullable<String>,
    /// The new OAuth scope for refresh requests. Send an empty string to clear the stored scope.
    pub scope: Nullable<String>,
    /// The `token_endpoint_auth` field.
    pub token_endpoint_auth: Option<BetaManagedAgentsMcpOAuthRefreshUpdateParamsTokenEndpointAuth>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMcpOAuthRefreshUpdateParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The new OAuth refresh token to replace the stored one.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn refresh_token(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.refresh_token = value.into();
        self
    }

    /// The new OAuth scope for refresh requests. Send an empty string to clear the stored scope.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn scope(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.scope = value.into();
        self
    }

    /// Sets [`token_endpoint_auth`](field@Self::token_endpoint_auth).
    #[must_use]
    pub fn token_endpoint_auth(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsMcpOAuthRefreshUpdateParamsTokenEndpointAuth>,
    ) -> Self {
        self.token_endpoint_auth = value.into_option();
        self
    }
}

impl<T: Into<BetaManagedAgentsMcpOAuthRefreshUpdateParams>> From<T>
    for Nullable<BetaManagedAgentsMcpOAuthRefreshUpdateParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The type of the [`BetaManagedAgentsMcpOAuthRefreshUpdateParams::token_endpoint_auth`] field.
///
/// [`BetaManagedAgentsMcpOAuthRefreshUpdateParams::token_endpoint_auth`]: field@crate::types::beta::vaults::credentials::BetaManagedAgentsMcpOAuthRefreshUpdateParams::token_endpoint_auth
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMcpOAuthRefreshUpdateParamsTokenEndpointAuth {
    /// Updated HTTP Basic authentication parameters for the token endpoint.
    ///
    /// `"type": "client_secret_basic"`
    #[wire("client_secret_basic")]
    ClientSecretBasic(BetaManagedAgentsTokenEndpointAuthBasicUpdateParam),
    /// Updated POST body authentication parameters for the token endpoint.
    ///
    /// `"type": "client_secret_post"`
    #[wire("client_secret_post")]
    ClientSecretPost(BetaManagedAgentsTokenEndpointAuthPostUpdateParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMcpOAuthRefreshUpdateParamsTokenEndpointAuth {
    /// Creates a value whose `type` field is `client_secret_basic`.
    ///
    /// Updated HTTP Basic authentication parameters for the token endpoint.
    #[must_use]
    #[inline]
    pub fn client_secret_basic() -> Self {
        Self::ClientSecretBasic(BetaManagedAgentsTokenEndpointAuthBasicUpdateParam::new())
    }

    /// Creates a value whose `type` field is `client_secret_post`.
    ///
    /// Updated POST body authentication parameters for the token endpoint.
    #[must_use]
    #[inline]
    pub fn client_secret_post() -> Self {
        Self::ClientSecretPost(BetaManagedAgentsTokenEndpointAuthPostUpdateParam::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::ClientSecretBasic(_) => "client_secret_basic",
            Self::ClientSecretPost(_) => "client_secret_post",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `client_secret` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn client_secret(&self) -> Option<&str> {
        match self {
            Self::ClientSecretBasic(value) => value.client_secret.as_deref().into_option(),
            Self::ClientSecretPost(value) => value.client_secret.as_deref().into_option(),
            Self::Unknown(value) => value.as_json()["client_secret"].as_str(),
        }
    }
}

impl From<BetaManagedAgentsTokenEndpointAuthBasicUpdateParam>
    for BetaManagedAgentsMcpOAuthRefreshUpdateParamsTokenEndpointAuth
{
    #[inline]
    fn from(value: BetaManagedAgentsTokenEndpointAuthBasicUpdateParam) -> Self {
        Self::ClientSecretBasic(value)
    }
}

impl From<BetaManagedAgentsTokenEndpointAuthPostUpdateParam>
    for BetaManagedAgentsMcpOAuthRefreshUpdateParamsTokenEndpointAuth
{
    #[inline]
    fn from(value: BetaManagedAgentsTokenEndpointAuthPostUpdateParam) -> Self {
        Self::ClientSecretPost(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsMcpOAuthRefreshUpdateParamsTokenEndpointAuth {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

crate::optional::values!(BetaManagedAgentsMcpOAuthRefreshUpdateParamsTokenEndpointAuth);

/// Parameters for updating an MCP OAuth credential. The `mcp_server_url` is immutable.
///
/// On the wire: a JSON object with `"type": "mcp_oauth"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "mcp_oauth")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpOAuthUpdateParams {
    /// The new OAuth access token to replace the stored one.
    #[wire(secret)]
    pub access_token: Nullable<String>,
    /// When the credential's access token expires, in RFC 3339\. Leave it out to keep the stored expiry.
    ///
    /// If you send a new `access_token`, send its `expires_at` too, or the new token keeps the old expiry.
    ///
    /// Must be in the future.
    pub expires_at: Nullable<Timestamp>,
    /// Updated refresh token configuration.
    pub refresh: Nullable<BetaManagedAgentsMcpOAuthRefreshUpdateParams>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMcpOAuthUpdateParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The new OAuth access token to replace the stored one.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn access_token(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.access_token = value.into();
        self
    }

    /// When the credential's access token expires, in RFC 3339\. Leave it out to keep the stored expiry.
    ///
    /// See the [`expires_at`](field@Self::expires_at) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn expires_at(mut self, value: impl crate::IntoNullable<Timestamp>) -> Self {
        self.expires_at = value.into();
        self
    }

    /// Updated refresh token configuration.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn refresh(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMcpOAuthRefreshUpdateParams>,
    ) -> Self {
        self.refresh = value.into();
        self
    }
}

/// The failing step of an MCP validation probe.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpProbe {
    /// The HTTP error response from the MCP server, or `null` if the MCP server didn't return one for
    /// the failing step, for example after a timeout or a DNS or TLS failure.
    #[wire(required, lazy)]
    pub http_response: Option<BetaManagedAgentsRefreshHttpResponse>,
    /// The MCP method that failed (for example `initialize` or `tools/list`).
    pub method: String,
    pub(crate) rest: Rest,
}
