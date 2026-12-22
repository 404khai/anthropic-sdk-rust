// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownVariant, beta::AnthropicBeta},
    wire::{Rest, Wire},
};

/// A secret a Bundle holds for an outside service. Claude Tag adds it to the requests that a session
/// sends to that service, and does not give it to the session.
///
/// On the wire: a JSON object with `"type": "bundle_credential"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "bundle_credential")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredential {
    /// The credential's identifier. Starts with `apc_`.
    pub id: String,
    /// The hosts the credential is sent to. An entry is a hostname, or `*.` followed by a domain, which
    /// covers the hosts under that domain and not the domain itself. Never empty.
    pub allowed_hosts: Vec<String>,
    /// How the credential authenticates.
    #[wire(lazy)]
    pub auth: BetaClaudeTagBundleCredentialAuth,
    /// The Bundle's identifier. Starts with `capp_`.
    pub bundle_id: String,
    /// Time the credential was created.
    pub created_at: Timestamp,
    /// The credential's name. Always set.
    pub display_name: String,
    /// Time the credential was last sent. Null when it never was. It can trail the last use.
    #[wire(required)]
    pub last_used_at: Option<Timestamp>,
    /// The starts of the paths the credential is sent to. Empty when every path is allowed. Null when
    /// `read_only` is true.
    #[wire(required)]
    pub path_prefixes: Option<Vec<String>>,
    /// True when this API cannot update or delete the credential. A person changes it in claude.ai.
    pub read_only: bool,
    /// Time of the last change to the credential.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagBundleCredential {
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

/// A credential of the type `anthropic_oidc`, which is managed in claude.ai.
///
/// On the wire: a JSON object with `"type": "anthropic_oidc"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "anthropic_oidc")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialAnthropicOidcAuth {
    pub(crate) rest: Rest,
}

/// How a credential authenticates. A response can have a type that is not listed here.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaClaudeTagBundleCredentialAuth {
    /// The credential sends fixed headers.
    ///
    /// `"type": "bearer"`
    #[wire("bearer")]
    Bearer(BetaClaudeTagBundleCredentialBearerAuth),
    /// The credential sends a username and password by HTTP Basic authentication. Neither is returned.
    ///
    /// `"type": "basic"`
    #[wire("basic")]
    Basic(BetaClaudeTagBundleCredentialBasicAuth),
    /// A credential of the type `anthropic_oidc`, which is managed in claude.ai.
    ///
    /// `"type": "anthropic_oidc"`
    #[wire("anthropic_oidc")]
    AnthropicOidc(BetaClaudeTagBundleCredentialAnthropicOidcAuth),
    /// A credential of the type `aws_sigv4`, which is managed in claude.ai.
    ///
    /// `"type": "aws_sigv4"`
    #[wire("aws_sigv4", getter_name = "as_aws_sigv4")]
    AwsSigV4(BetaClaudeTagBundleCredentialAwsSigV4Auth),
    /// A credential of the type `body_param`, which is managed in claude.ai.
    ///
    /// `"type": "body_param"`
    #[wire("body_param")]
    BodyParam(BetaClaudeTagBundleCredentialBodyParamAuth),
    /// An access token that Claude Tag gets with a Google Cloud service-account key.
    ///
    /// `"type": "gcp_service_account_key"`
    #[wire("gcp_service_account_key")]
    GcpServiceAccountKey(BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuth),
    /// A credential of the type `mcp_oauth`, which is managed in claude.ai.
    ///
    /// `"type": "mcp_oauth"`
    #[wire("mcp_oauth", getter_name = "as_mcp_oauth")]
    McpOAuth(BetaClaudeTagBundleCredentialMcpOAuthAuth),
    /// A credential of the type `oauth2_authorization_code`, which is managed in claude.ai.
    ///
    /// `"type": "oauth2_authorization_code"`
    #[wire(
        "oauth2_authorization_code",
        getter_name = "as_oauth2_authorization_code"
    )]
    OAuth2AuthorizationCode(BetaClaudeTagBundleCredentialOAuth2AuthorizationCodeAuth),
    /// A credential of the type `oauth2_client_credentials`, which is managed in claude.ai.
    ///
    /// `"type": "oauth2_client_credentials"`
    #[wire(
        "oauth2_client_credentials",
        getter_name = "as_oauth2_client_credentials"
    )]
    OAuth2ClientCredentials(BetaClaudeTagBundleCredentialOAuth2ClientCredentialsAuth),
    /// An access token that Claude Tag gets with a signed JWT (RFC 7523).
    ///
    /// `"type": "oauth2_jwt_bearer"`
    #[wire("oauth2_jwt_bearer", getter_name = "as_oauth2_jwt_bearer")]
    OAuth2JwtBearer(BetaClaudeTagBundleCredentialOAuth2JwtBearerAuth),
    /// A credential of the type `gcp_iap`, which is managed in claude.ai.
    ///
    /// `"type": "gcp_iap"`
    #[wire("gcp_iap")]
    GcpIap(BetaClaudeTagBundleCredentialGcpIapAuth),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClaudeTagBundleCredentialAuth {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Bearer(_) => "bearer",
            Self::Basic(_) => "basic",
            Self::AnthropicOidc(_) => "anthropic_oidc",
            Self::AwsSigV4(_) => "aws_sigv4",
            Self::BodyParam(_) => "body_param",
            Self::GcpServiceAccountKey(_) => "gcp_service_account_key",
            Self::McpOAuth(_) => "mcp_oauth",
            Self::OAuth2AuthorizationCode(_) => "oauth2_authorization_code",
            Self::OAuth2ClientCredentials(_) => "oauth2_client_credentials",
            Self::OAuth2JwtBearer(_) => "oauth2_jwt_bearer",
            Self::GcpIap(_) => "gcp_iap",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `scope` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn scope(&self) -> Option<&str> {
        match self {
            Self::GcpServiceAccountKey(value) => Some(value.scope.as_str()),
            Self::OAuth2JwtBearer(value) => value.scope.as_deref(),
            Self::Unknown(value) => value.as_json()["scope"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `subject` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn subject(&self) -> Option<&str> {
        match self {
            Self::GcpServiceAccountKey(value) => value.subject.as_deref(),
            Self::OAuth2JwtBearer(value) => value.subject.as_deref(),
            Self::Unknown(value) => value.as_json()["subject"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaClaudeTagBundleCredentialBearerAuth> for BetaClaudeTagBundleCredentialAuth {
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialBearerAuth) -> Self {
        Self::Bearer(value)
    }
}

impl From<BetaClaudeTagBundleCredentialBasicAuth> for BetaClaudeTagBundleCredentialAuth {
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialBasicAuth) -> Self {
        Self::Basic(value)
    }
}

impl From<BetaClaudeTagBundleCredentialAnthropicOidcAuth> for BetaClaudeTagBundleCredentialAuth {
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialAnthropicOidcAuth) -> Self {
        Self::AnthropicOidc(value)
    }
}

impl From<BetaClaudeTagBundleCredentialAwsSigV4Auth> for BetaClaudeTagBundleCredentialAuth {
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialAwsSigV4Auth) -> Self {
        Self::AwsSigV4(value)
    }
}

impl From<BetaClaudeTagBundleCredentialBodyParamAuth> for BetaClaudeTagBundleCredentialAuth {
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialBodyParamAuth) -> Self {
        Self::BodyParam(value)
    }
}

impl From<BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuth>
    for BetaClaudeTagBundleCredentialAuth
{
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuth) -> Self {
        Self::GcpServiceAccountKey(value)
    }
}

impl From<BetaClaudeTagBundleCredentialMcpOAuthAuth> for BetaClaudeTagBundleCredentialAuth {
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialMcpOAuthAuth) -> Self {
        Self::McpOAuth(value)
    }
}

impl From<BetaClaudeTagBundleCredentialOAuth2AuthorizationCodeAuth>
    for BetaClaudeTagBundleCredentialAuth
{
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialOAuth2AuthorizationCodeAuth) -> Self {
        Self::OAuth2AuthorizationCode(value)
    }
}

impl From<BetaClaudeTagBundleCredentialOAuth2ClientCredentialsAuth>
    for BetaClaudeTagBundleCredentialAuth
{
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialOAuth2ClientCredentialsAuth) -> Self {
        Self::OAuth2ClientCredentials(value)
    }
}

impl From<BetaClaudeTagBundleCredentialOAuth2JwtBearerAuth> for BetaClaudeTagBundleCredentialAuth {
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialOAuth2JwtBearerAuth) -> Self {
        Self::OAuth2JwtBearer(value)
    }
}

impl From<BetaClaudeTagBundleCredentialGcpIapAuth> for BetaClaudeTagBundleCredentialAuth {
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialGcpIapAuth) -> Self {
        Self::GcpIap(value)
    }
}

/// How the credential authenticates, with its secret.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaClaudeTagBundleCredentialAuthParam {
    /// Send fixed headers. Each replaces a header of the same name that the session sent.
    ///
    /// `"type": "bearer"`
    #[wire("bearer")]
    Bearer(BetaClaudeTagBundleCredentialBearerAuthParam),
    /// Send a username and password by HTTP Basic authentication.
    ///
    /// `"type": "basic"`
    #[wire("basic")]
    Basic(BetaClaudeTagBundleCredentialBasicAuthParam),
    /// Send an access token that Claude Tag gets with a Google Cloud service-account key.
    ///
    /// `"type": "gcp_service_account_key"`
    #[wire("gcp_service_account_key")]
    GcpServiceAccountKey(BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParam),
    /// Send an access token that Claude Tag gets with a signed JWT (RFC 7523).
    ///
    /// `"type": "oauth2_jwt_bearer"`
    #[wire("oauth2_jwt_bearer")]
    OAuth2JwtBearer(BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClaudeTagBundleCredentialAuthParam {
    /// Creates a value whose `type` field is `bearer`.
    ///
    /// Send fixed headers. Each replaces a header of the same name that the session sent.
    #[must_use]
    pub fn bearer(
        headers: impl IntoIterator<Item = BetaClaudeTagBundleCredentialHeaderParam>,
    ) -> Self {
        Self::Bearer(BetaClaudeTagBundleCredentialBearerAuthParam::new(headers))
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Bearer(_) => "bearer",
            Self::Basic(_) => "basic",
            Self::GcpServiceAccountKey(_) => "gcp_service_account_key",
            Self::OAuth2JwtBearer(_) => "oauth2_jwt_bearer",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `scope` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn scope(&self) -> Option<&str> {
        match self {
            Self::GcpServiceAccountKey(value) => Some(value.scope.as_str()),
            Self::OAuth2JwtBearer(value) => value.scope.as_deref().into_option(),
            Self::Unknown(value) => value.as_json()["scope"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `subject` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn subject(&self) -> Option<&str> {
        match self {
            Self::GcpServiceAccountKey(value) => value.subject.as_deref().into_option(),
            Self::OAuth2JwtBearer(value) => value.subject.as_deref().into_option(),
            Self::Unknown(value) => value.as_json()["subject"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaClaudeTagBundleCredentialBearerAuthParam> for BetaClaudeTagBundleCredentialAuthParam {
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialBearerAuthParam) -> Self {
        Self::Bearer(value)
    }
}

impl From<BetaClaudeTagBundleCredentialBasicAuthParam> for BetaClaudeTagBundleCredentialAuthParam {
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialBasicAuthParam) -> Self {
        Self::Basic(value)
    }
}

impl From<BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParam>
    for BetaClaudeTagBundleCredentialAuthParam
{
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParam) -> Self {
        Self::GcpServiceAccountKey(value)
    }
}

impl From<BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParam>
    for BetaClaudeTagBundleCredentialAuthParam
{
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParam) -> Self {
        Self::OAuth2JwtBearer(value)
    }
}

impl TryFrom<Value> for BetaClaudeTagBundleCredentialAuthParam {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// How the credential authenticates.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaClaudeTagBundleCredentialAuthUpdate {
    /// Send fixed headers. Each replaces a header of the same name that the session sent.
    ///
    /// `"type": "bearer"`
    #[wire("bearer")]
    Bearer(BetaClaudeTagBundleCredentialBearerAuthParam),
    /// Send a username and password by HTTP Basic authentication.
    ///
    /// `"type": "basic"`
    #[wire("basic")]
    Basic(BetaClaudeTagBundleCredentialBasicAuthParam),
    /// Send an access token that Claude Tag gets with a Google Cloud service-account key. A field left
    /// out is unchanged.
    ///
    /// `"type": "gcp_service_account_key"`
    #[wire("gcp_service_account_key")]
    GcpServiceAccountKey(BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthUpdate),
    /// Send an access token that Claude Tag gets with a signed JWT (RFC 7523). A field left out is unchanged.
    ///
    /// `"type": "oauth2_jwt_bearer"`
    #[wire("oauth2_jwt_bearer")]
    OAuth2JwtBearer(BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthUpdate),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClaudeTagBundleCredentialAuthUpdate {
    /// Creates a value whose `type` field is `bearer`.
    ///
    /// Send fixed headers. Each replaces a header of the same name that the session sent.
    #[must_use]
    pub fn bearer(
        headers: impl IntoIterator<Item = BetaClaudeTagBundleCredentialHeaderParam>,
    ) -> Self {
        Self::Bearer(BetaClaudeTagBundleCredentialBearerAuthParam::new(headers))
    }

    /// Creates a value whose `type` field is `gcp_service_account_key`.
    ///
    /// Send an access token that Claude Tag gets with a Google Cloud service-account key. A field left
    /// out is unchanged.
    #[must_use]
    #[inline]
    pub fn gcp_service_account_key() -> Self {
        Self::GcpServiceAccountKey(
            BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthUpdate::new(),
        )
    }

    /// Creates a value whose `type` field is `oauth2_jwt_bearer`.
    ///
    /// Send an access token that Claude Tag gets with a signed JWT (RFC 7523). A field left out is unchanged.
    #[must_use]
    #[inline]
    pub fn oauth2_jwt_bearer() -> Self {
        Self::OAuth2JwtBearer(BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthUpdate::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Bearer(_) => "bearer",
            Self::Basic(_) => "basic",
            Self::GcpServiceAccountKey(_) => "gcp_service_account_key",
            Self::OAuth2JwtBearer(_) => "oauth2_jwt_bearer",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `scope` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn scope(&self) -> Option<&str> {
        match self {
            Self::GcpServiceAccountKey(value) => value.scope.as_deref(),
            Self::OAuth2JwtBearer(value) => value.scope.as_deref().into_option(),
            Self::Unknown(value) => value.as_json()["scope"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `subject` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn subject(&self) -> Option<&str> {
        match self {
            Self::GcpServiceAccountKey(value) => value.subject.as_deref().into_option(),
            Self::OAuth2JwtBearer(value) => value.subject.as_deref().into_option(),
            Self::Unknown(value) => value.as_json()["subject"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaClaudeTagBundleCredentialBearerAuthParam>
    for BetaClaudeTagBundleCredentialAuthUpdate
{
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialBearerAuthParam) -> Self {
        Self::Bearer(value)
    }
}

impl From<BetaClaudeTagBundleCredentialBasicAuthParam> for BetaClaudeTagBundleCredentialAuthUpdate {
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialBasicAuthParam) -> Self {
        Self::Basic(value)
    }
}

impl From<BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthUpdate>
    for BetaClaudeTagBundleCredentialAuthUpdate
{
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthUpdate) -> Self {
        Self::GcpServiceAccountKey(value)
    }
}

impl From<BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthUpdate>
    for BetaClaudeTagBundleCredentialAuthUpdate
{
    #[inline]
    fn from(value: BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthUpdate) -> Self {
        Self::OAuth2JwtBearer(value)
    }
}

impl TryFrom<Value> for BetaClaudeTagBundleCredentialAuthUpdate {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

crate::optional::values!(BetaClaudeTagBundleCredentialAuthUpdate);

/// A credential of the type `aws_sigv4`, which is managed in claude.ai.
///
/// On the wire: a JSON object with `"type": "aws_sigv4"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "aws_sigv4")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialAwsSigV4Auth {
    pub(crate) rest: Rest,
}

/// The credential sends a username and password by HTTP Basic authentication. Neither is returned.
///
/// On the wire: a JSON object with `"type": "basic"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "basic")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialBasicAuth {
    pub(crate) rest: Rest,
}

/// Send a username and password by HTTP Basic authentication.
///
/// On the wire: a JSON object with `"type": "basic"`.
#[derive(Clone, Object)]
#[wire(request, tag = "basic")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialBasicAuthParam {
    /// The password, up to 8,192 bytes. It can be empty. Never returned.
    #[wire(secret)]
    pub password: String,
    /// The username, 1 to 512 bytes. Never returned.
    #[wire(secret)]
    pub username: String,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaClaudeTagBundleCredentialBasicAuthParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `username`
/// - `password`
#[must_use]
pub struct BetaClaudeTagBundleCredentialBasicAuthParamBuilder<_S>(
    BetaClaudeTagBundleCredentialBasicAuthParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum username {}

    #[derive(Debug)]
    pub enum password {}

    impl BetaClaudeTagBundleCredentialBasicAuthParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaClaudeTagBundleCredentialBasicAuthParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaClaudeTagBundleCredentialBasicAuthParamBuilder<(Unset<username>, Unset<password>)>
        {
            let blank = Self {
                password: Wire::empty(),
                username: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaClaudeTagBundleCredentialBasicAuthParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaClaudeTagBundleCredentialBasicAuthParamBuilder<(_S1, _S2)> {
    /// The password, up to 8,192 bytes. It can be empty. Never returned.
    #[inline]
    pub fn password(
        mut self,
        value: impl Into<String>,
    ) -> BetaClaudeTagBundleCredentialBasicAuthParamBuilder<(_S1, Set)> {
        self.0.password = value.into();
        BetaClaudeTagBundleCredentialBasicAuthParamBuilder(self.0, PhantomData)
    }

    /// The username, 1 to 512 bytes. Never returned.
    #[inline]
    pub fn username(
        mut self,
        value: impl Into<String>,
    ) -> BetaClaudeTagBundleCredentialBasicAuthParamBuilder<(Set, _S2)> {
        self.0.username = value.into();
        BetaClaudeTagBundleCredentialBasicAuthParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaClaudeTagBundleCredentialBasicAuthParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaClaudeTagBundleCredentialBasicAuthParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaClaudeTagBundleCredentialBasicAuthParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaClaudeTagBundleCredentialBasicAuthParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaClaudeTagBundleCredentialBasicAuthParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaClaudeTagBundleCredentialBasicAuthParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// The credential sends fixed headers.
///
/// On the wire: a JSON object with `"type": "bearer"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "bearer")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialBearerAuth {
    /// The headers it sends. Their values are never returned.
    #[wire(lazy)]
    pub headers: Vec<BetaClaudeTagBundleCredentialHeader>,
    pub(crate) rest: Rest,
}

/// Send fixed headers. Each replaces a header of the same name that the session sent.
///
/// On the wire: a JSON object with `"type": "bearer"`.
#[derive(Clone, Object)]
#[wire(request, tag = "bearer")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialBearerAuthParam {
    /// The headers to send, 1 to 16\.
    pub headers: Vec<BetaClaudeTagBundleCredentialHeaderParam>,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagBundleCredentialBearerAuthParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        headers: impl IntoIterator<Item = BetaClaudeTagBundleCredentialHeaderParam>,
    ) -> Self {
        Self {
            headers: headers.into_iter().collect(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`headers`](field@Self::headers).
    #[must_use]
    pub fn add_header(
        mut self,
        value: impl Into<BetaClaudeTagBundleCredentialHeaderParam>,
    ) -> Self {
        self.headers.push(value.into());
        self
    }
}

/// A credential of the type `body_param`, which is managed in claude.ai.
///
/// On the wire: a JSON object with `"type": "body_param"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "body_param")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialBodyParamAuth {
    pub(crate) rest: Rest,
}

/// A credential of the type `gcp_iap`, which is managed in claude.ai.
///
/// On the wire: a JSON object with `"type": "gcp_iap"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "gcp_iap")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialGcpIapAuth {
    pub(crate) rest: Rest,
}

/// An access token that Claude Tag gets with a Google Cloud service-account key.
///
/// On the wire: a JSON object with `"type": "gcp_service_account_key"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "gcp_service_account_key")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuth {
    /// The scope of its access tokens.
    pub scope: String,
    /// The email address of the Google Workspace user it acts as. Null when it acts as the service account.
    #[wire(required)]
    pub subject: Option<String>,
    pub(crate) rest: Rest,
}

/// Send an access token that Claude Tag gets with a Google Cloud service-account key.
///
/// On the wire: a JSON object with `"type": "gcp_service_account_key"`.
#[derive(Clone, Object)]
#[wire(request, tag = "gcp_service_account_key")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParam {
    /// The JSON key file of a Google Cloud service account. Never returned.
    #[wire(secret)]
    pub key: String,
    /// One or more OAuth scopes, separated by spaces.
    pub scope: String,
    /// The email address of the Google Workspace user to act as. Null acts as the service account.
    pub subject: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParam {
    /// The email address of the Google Workspace user to act as. Null acts as the service account.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn subject(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.subject = value.into();
        self
    }
}

/// A builder for [`BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `key`
/// - `scope`
#[must_use]
pub struct BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParamBuilder<_S>(
    BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum key {}

    #[derive(Debug)]
    pub enum scope {}

    impl BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParamBuilder<(
            Unset<key>,
            Unset<scope>,
        )> {
            let blank = Self {
                key: Wire::empty(),
                scope: Wire::empty(),
                subject: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParamBuilder<(_S1, _S2)> {
    /// The JSON key file of a Google Cloud service account. Never returned.
    #[inline]
    pub fn key(
        mut self,
        value: impl Into<String>,
    ) -> BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParamBuilder<(Set, _S2)> {
        self.0.key = value.into();
        BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParamBuilder(self.0, PhantomData)
    }

    /// One or more OAuth scopes, separated by spaces.
    #[inline]
    pub fn scope(
        mut self,
        value: impl Into<String>,
    ) -> BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParamBuilder<(_S1, Set)> {
        self.0.scope = value.into();
        BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParamBuilder<_S> {
    /// The email address of the Google Workspace user to act as. Null acts as the service account.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn subject(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.subject(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone
    for BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParamBuilder<_S>
{
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Send an access token that Claude Tag gets with a Google Cloud service-account key. A field left out
/// is unchanged.
///
/// On the wire: a JSON object with `"type": "gcp_service_account_key"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "gcp_service_account_key")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthUpdate {
    /// The JSON key file of a Google Cloud service account. Required when the update changes another
    /// field of `auth` or lets the credential match requests that it did not match before. Never returned.
    #[wire(secret)]
    pub key: Option<String>,
    /// One or more OAuth scopes, separated by spaces.
    pub scope: Option<String>,
    /// The email address of the Google Workspace user to act as. Null acts as the service account.
    pub subject: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagBundleCredentialGcpServiceAccountKeyAuthUpdate {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The JSON key file of a Google Cloud service account. Required when the update changes another
    /// field of `auth` or lets the credential match requests that it did not match before. Never returned.
    #[must_use]
    pub fn key(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.key = value.into_option();
        self
    }

    /// One or more OAuth scopes, separated by spaces.
    #[must_use]
    pub fn scope(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.scope = value.into_option();
        self
    }

    /// The email address of the Google Workspace user to act as. Null acts as the service account.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn subject(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.subject = value.into();
        self
    }
}

/// A header a credential sends.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialHeader {
    /// The header's name.
    pub name: String,
    pub(crate) rest: Rest,
}

/// A header for a credential to send.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialHeaderParam {
    /// An HTTP header name, up to 128 bytes.
    pub name: String,
    /// The header's whole value, with any scheme, as in `Bearer sk_...`. Up to 8,192 bytes. Never returned.
    #[wire(secret)]
    pub value: String,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaClaudeTagBundleCredentialHeaderParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `name`
/// - `value`
#[must_use]
pub struct BetaClaudeTagBundleCredentialHeaderParamBuilder<_S>(
    BetaClaudeTagBundleCredentialHeaderParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum name {}

    #[derive(Debug)]
    pub enum value {}

    impl BetaClaudeTagBundleCredentialHeaderParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaClaudeTagBundleCredentialHeaderParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaClaudeTagBundleCredentialHeaderParamBuilder<(Unset<name>, Unset<value>)> {
            let blank = Self {
                name: Wire::empty(),
                value: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaClaudeTagBundleCredentialHeaderParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaClaudeTagBundleCredentialHeaderParamBuilder<(_S1, _S2)> {
    /// An HTTP header name, up to 128 bytes.
    #[inline]
    pub fn name(
        mut self,
        value: impl Into<String>,
    ) -> BetaClaudeTagBundleCredentialHeaderParamBuilder<(Set, _S2)> {
        self.0.name = value.into();
        BetaClaudeTagBundleCredentialHeaderParamBuilder(self.0, PhantomData)
    }

    /// The header's whole value, with any scheme, as in `Bearer sk_...`. Up to 8,192 bytes. Never returned.
    #[inline]
    pub fn value(
        mut self,
        value: impl Into<String>,
    ) -> BetaClaudeTagBundleCredentialHeaderParamBuilder<(_S1, Set)> {
        self.0.value = value.into();
        BetaClaudeTagBundleCredentialHeaderParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaClaudeTagBundleCredentialHeaderParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaClaudeTagBundleCredentialHeaderParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaClaudeTagBundleCredentialHeaderParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaClaudeTagBundleCredentialHeaderParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaClaudeTagBundleCredentialHeaderParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaClaudeTagBundleCredentialHeaderParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// A credential of the type `mcp_oauth`, which is managed in claude.ai.
///
/// On the wire: a JSON object with `"type": "mcp_oauth"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "mcp_oauth")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialMcpOAuthAuth {
    pub(crate) rest: Rest,
}

/// A credential of the type `oauth2_authorization_code`, which is managed in claude.ai.
///
/// On the wire: a JSON object with `"type": "oauth2_authorization_code"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "oauth2_authorization_code")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialOAuth2AuthorizationCodeAuth {
    pub(crate) rest: Rest,
}

/// A credential of the type `oauth2_client_credentials`, which is managed in claude.ai.
///
/// On the wire: a JSON object with `"type": "oauth2_client_credentials"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "oauth2_client_credentials")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialOAuth2ClientCredentialsAuth {
    pub(crate) rest: Rest,
}

/// An access token that Claude Tag gets with a signed JWT (RFC 7523).
///
/// On the wire: a JSON object with `"type": "oauth2_jwt_bearer"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "oauth2_jwt_bearer")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialOAuth2JwtBearerAuth {
    /// The JWT's `aud` claim.
    pub audience: String,
    /// The JWT's `iss` claim.
    pub issuer: String,
    /// How many seconds each JWT is valid.
    pub jwt_lifetime_seconds: i32,
    /// The JWT's `scope` claim. Null when it has none.
    #[wire(required)]
    pub scope: Option<String>,
    /// The JWT's `sub` claim. Null when it has none.
    #[wire(required)]
    pub subject: Option<String>,
    /// The URL that exchanges the JWT for an access token.
    #[wire(secret)]
    pub token_endpoint: String,
    pub(crate) rest: Rest,
}

/// Send an access token that Claude Tag gets with a signed JWT (RFC 7523).
///
/// On the wire: a JSON object with `"type": "oauth2_jwt_bearer"`.
#[derive(Clone, Object)]
#[wire(request, tag = "oauth2_jwt_bearer")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParam {
    /// The JWT's `aud` claim.
    pub audience: String,
    /// The JWT's `iss` claim.
    pub issuer: String,
    /// An unencrypted RSA private key in PEM format. Never returned.
    #[wire(secret)]
    pub private_key: String,
    /// The HTTPS URL that exchanges the JWT for an access token.
    #[wire(secret)]
    pub token_endpoint: String,
    /// How many seconds each JWT is valid, 1 to 3,600. Defaults to 300\.
    pub jwt_lifetime_seconds: Nullable<i32>,
    /// The JWT's `scope` claim. Null sends none.
    pub scope: Nullable<String>,
    /// The JWT's `sub` claim. Null sends none.
    pub subject: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParam {
    /// How many seconds each JWT is valid, 1 to 3,600. Defaults to 300\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn jwt_lifetime_seconds(mut self, value: impl crate::IntoNullable<i32>) -> Self {
        self.jwt_lifetime_seconds = value.into();
        self
    }

    /// The JWT's `scope` claim. Null sends none.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn scope(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.scope = value.into();
        self
    }

    /// The JWT's `sub` claim. Null sends none.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn subject(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.subject = value.into();
        self
    }
}

/// A builder for [`BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `private_key`
/// - `token_endpoint`
/// - `issuer`
/// - `audience`
#[must_use]
pub struct BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder<_S>(
    BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum private_key {}

    #[derive(Debug)]
    pub enum token_endpoint {}

    #[derive(Debug)]
    pub enum issuer {}

    #[derive(Debug)]
    pub enum audience {}

    impl BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder<(
            Unset<private_key>,
            Unset<token_endpoint>,
            Unset<issuer>,
            Unset<audience>,
        )> {
            let blank = Self {
                audience: Wire::empty(),
                issuer: Wire::empty(),
                private_key: Wire::empty(),
                token_endpoint: Wire::empty(),
                jwt_lifetime_seconds: Wire::empty(),
                scope: Wire::empty(),
                subject: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4>
    BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder<(_S1, _S2, _S3, _S4)>
{
    /// The JWT's `aud` claim.
    #[inline]
    pub fn audience(
        mut self,
        value: impl Into<String>,
    ) -> BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder<(_S1, _S2, _S3, Set)> {
        self.0.audience = value.into();
        BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder(self.0, PhantomData)
    }

    /// The JWT's `iss` claim.
    #[inline]
    pub fn issuer(
        mut self,
        value: impl Into<String>,
    ) -> BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder<(_S1, _S2, Set, _S4)> {
        self.0.issuer = value.into();
        BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder(self.0, PhantomData)
    }

    /// An unencrypted RSA private key in PEM format. Never returned.
    #[inline]
    pub fn private_key(
        mut self,
        value: impl Into<String>,
    ) -> BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder<(Set, _S2, _S3, _S4)> {
        self.0.private_key = value.into();
        BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder(self.0, PhantomData)
    }

    /// The HTTPS URL that exchanges the JWT for an access token.
    #[inline]
    pub fn token_endpoint(
        mut self,
        value: impl Into<String>,
    ) -> BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder<(_S1, Set, _S3, _S4)> {
        self.0.token_endpoint = value.into();
        BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
    {
        self.0
    }
}

impl<_S> BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder<_S> {
    /// How many seconds each JWT is valid, 1 to 3,600. Defaults to 300\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn jwt_lifetime_seconds(mut self, value: impl crate::IntoNullable<i32>) -> Self {
        self.0 = self.0.jwt_lifetime_seconds(value);
        self
    }

    /// The JWT's `scope` claim. Null sends none.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn scope(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.scope(value);
        self
    }

    /// The JWT's `sub` claim. Null sends none.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn subject(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.subject(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Send an access token that Claude Tag gets with a signed JWT (RFC 7523). A field left out is unchanged.
///
/// On the wire: a JSON object with `"type": "oauth2_jwt_bearer"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "oauth2_jwt_bearer")]
#[non_exhaustive]
pub struct BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthUpdate {
    /// The JWT's `aud` claim.
    pub audience: Option<String>,
    /// The JWT's `iss` claim.
    pub issuer: Option<String>,
    /// How many seconds each JWT is valid, 1 to 3,600. Null resets it to 300\.
    pub jwt_lifetime_seconds: Nullable<i32>,
    /// An unencrypted RSA private key in PEM format. Required when the update changes another field of
    /// `auth` or lets the credential match requests that it did not match before. A new key sent alone
    /// keeps the current `token_endpoint`, so check that URL first. Never returned.
    #[wire(secret)]
    pub private_key: Option<String>,
    /// The JWT's `scope` claim. Null sends none.
    pub scope: Nullable<String>,
    /// The JWT's `sub` claim. Null sends none.
    pub subject: Nullable<String>,
    /// The HTTPS URL that exchanges the JWT for an access token.
    #[wire(secret)]
    pub token_endpoint: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagBundleCredentialOAuth2JwtBearerAuthUpdate {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The JWT's `aud` claim.
    #[must_use]
    pub fn audience(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.audience = value.into_option();
        self
    }

    /// The JWT's `iss` claim.
    #[must_use]
    pub fn issuer(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.issuer = value.into_option();
        self
    }

    /// How many seconds each JWT is valid, 1 to 3,600. Null resets it to 300\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn jwt_lifetime_seconds(mut self, value: impl crate::IntoNullable<i32>) -> Self {
        self.jwt_lifetime_seconds = value.into();
        self
    }

    /// An unencrypted RSA private key in PEM format. Required when the update changes another field of
    /// `auth` or lets the credential match requests that it did not match before. A new key sent alone
    /// keeps the current `token_endpoint`, so check that URL first. Never returned.
    #[must_use]
    pub fn private_key(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.private_key = value.into_option();
        self
    }

    /// The JWT's `scope` claim. Null sends none.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn scope(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.scope = value.into();
        self
    }

    /// The JWT's `sub` claim. Null sends none.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn subject(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.subject = value.into();
        self
    }

    /// The HTTPS URL that exchanges the JWT for an access token.
    #[must_use]
    pub fn token_endpoint(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.token_endpoint = value.into_option();
        self
    }
}

/// Confirms that a credential was deleted.
///
/// On the wire: a JSON object with `"type": "bundle_credential_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "bundle_credential_deleted")]
#[non_exhaustive]
pub struct BetaClaudeTagDeletedBundleCredential {
    /// The identifier the credential had.
    pub bundle_credential_id: String,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagDeletedBundleCredential {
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

/// Parameters for [`Credentials::create`](crate::resources::beta::organization::claude_tag::bundles::credentials::Credentials::create).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct CredentialCreateParams {
    /// The Bundle's identifier, starting with `capp_`.
    #[wire(beside)]
    pub bundle_id: String,
    /// A single-line name, up to 255 characters.
    pub display_name: String,
    /// The hosts to send the credential to. 1 to 100 entries. An entry is a hostname, or `*.` followed
    /// by a domain.
    pub allowed_hosts: Vec<String>,
    /// How the credential authenticates.
    pub auth: BetaClaudeTagBundleCredentialAuthParam,
    /// The starts of the paths to send the credential to. Up to 8 entries of up to 128 bytes, each starting
    /// with `/`. Null or an empty list allows every path.
    pub path_prefixes: Nullable<Vec<String>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl CredentialCreateParams {
    /// A single-line name, up to 255 characters.
    #[must_use]
    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = value.into();
        self.rest.reset(Self::SHAPE, "display_name");
        self
    }

    /// The hosts to send the credential to. 1 to 100 entries. An entry is a hostname, or `*.` followed
    /// by a domain.
    #[must_use]
    pub fn allowed_hosts(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.allowed_hosts = value.into_iter().map(Into::into).collect();
        self.rest.reset(Self::SHAPE, "allowed_hosts");
        self
    }

    /// How the credential authenticates.
    #[must_use]
    pub fn auth(mut self, value: impl Into<BetaClaudeTagBundleCredentialAuthParam>) -> Self {
        self.auth = value.into();
        self.rest.reset(Self::SHAPE, "auth");
        self
    }

    /// The starts of the paths to send the credential to. Up to 8 entries of up to 128 bytes, each starting
    /// with `/`. Null or an empty list allows every path.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn path_prefixes(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.path_prefixes = value.into();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`allowed_hosts`](field@Self::allowed_hosts).
    #[must_use]
    pub fn add_allowed_host(mut self, value: impl Into<String>) -> Self {
        self.allowed_hosts.push(value.into());
        self
    }

    /// Appends to [`path_prefixes`](field@Self::path_prefixes).
    #[must_use]
    pub fn add_path_prefix(mut self, value: impl Into<String>) -> Self {
        self.path_prefixes
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`CredentialCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `bundle_id`
/// - `display_name`
/// - `allowed_hosts`
/// - `auth`
#[must_use]
pub struct CredentialCreateParamsBuilder<_S>(CredentialCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum bundle_id {}

    #[derive(Debug)]
    pub enum display_name {}

    #[derive(Debug)]
    pub enum allowed_hosts {}

    #[derive(Debug)]
    pub enum auth {}

    impl CredentialCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CredentialCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CredentialCreateParamsBuilder<(
            Unset<bundle_id>,
            Unset<display_name>,
            Unset<allowed_hosts>,
            Unset<auth>,
        )> {
            let blank = Self {
                bundle_id: Wire::empty(),
                display_name: Wire::empty(),
                allowed_hosts: Wire::empty(),
                auth: Wire::empty(),
                path_prefixes: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            CredentialCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4> CredentialCreateParamsBuilder<(_S1, _S2, _S3, _S4)> {
    /// Sets [`bundle_id`](field@CredentialCreateParams::bundle_id).
    #[inline]
    pub fn bundle_id(
        mut self,
        value: impl Into<String>,
    ) -> CredentialCreateParamsBuilder<(Set, _S2, _S3, _S4)> {
        self.0.bundle_id = value.into();
        CredentialCreateParamsBuilder(self.0, PhantomData)
    }

    /// A single-line name, up to 255 characters.
    #[inline]
    pub fn display_name(
        mut self,
        value: impl Into<String>,
    ) -> CredentialCreateParamsBuilder<(_S1, Set, _S3, _S4)> {
        self.0 = self.0.display_name(value);
        CredentialCreateParamsBuilder(self.0, PhantomData)
    }

    /// The hosts to send the credential to. 1 to 100 entries. An entry is a hostname, or `*.` followed
    /// by a domain.
    #[inline]
    pub fn allowed_hosts(
        mut self,
        value: impl IntoIterator<Item = impl Into<String>>,
    ) -> CredentialCreateParamsBuilder<(_S1, _S2, Set, _S4)> {
        self.0 = self.0.allowed_hosts(value);
        CredentialCreateParamsBuilder(self.0, PhantomData)
    }

    /// How the credential authenticates.
    #[inline]
    pub fn auth(
        mut self,
        value: impl Into<BetaClaudeTagBundleCredentialAuthParam>,
    ) -> CredentialCreateParamsBuilder<(_S1, _S2, _S3, Set)> {
        self.0 = self.0.auth(value);
        CredentialCreateParamsBuilder(self.0, PhantomData)
    }

    /// Appends to [`allowed_hosts`](field@CredentialCreateParams::allowed_hosts).
    #[inline]
    pub fn add_allowed_host(
        mut self,
        value: impl Into<String>,
    ) -> CredentialCreateParamsBuilder<(_S1, _S2, Set, _S4)> {
        self.0 = self.0.add_allowed_host(value);
        CredentialCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CredentialCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
    {
        self.0
    }
}

impl<_S> CredentialCreateParamsBuilder<_S> {
    /// The starts of the paths to send the credential to. Up to 8 entries of up to 128 bytes, each starting
    /// with `/`. Null or an empty list allows every path.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn path_prefixes(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.0 = self.0.path_prefixes(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`path_prefixes`](field@CredentialCreateParams::path_prefixes).
    #[inline]
    pub fn add_path_prefix(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_path_prefix(value);
        self
    }

    /// Appends to [`betas`](field@CredentialCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`CredentialCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for CredentialCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CredentialCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CredentialCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Credentials::retrieve`](crate::resources::beta::organization::claude_tag::bundles::credentials::Credentials::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CredentialRetrieveParams {
    /// The Bundle's identifier, starting with `capp_`.
    pub bundle_id: String,
    /// The credential's identifier, starting with `apc_`.
    pub credential_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl CredentialRetrieveParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`CredentialRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `bundle_id`
/// - `credential_id`
#[must_use]
pub struct CredentialRetrieveParamsBuilder<_S>(CredentialRetrieveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum bundle_id {}

    #[derive(Debug)]
    pub enum credential_id {}

    impl CredentialRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CredentialRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CredentialRetrieveParamsBuilder<(Unset<bundle_id>, Unset<credential_id>)>
        {
            let blank = Self {
                bundle_id: Wire::empty(),
                credential_id: Wire::empty(),
                betas: Wire::empty(),
            };
            CredentialRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> CredentialRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`bundle_id`](field@CredentialRetrieveParams::bundle_id).
    #[inline]
    pub fn bundle_id(
        mut self,
        value: impl Into<String>,
    ) -> CredentialRetrieveParamsBuilder<(Set, _S2)> {
        self.0.bundle_id = value.into();
        CredentialRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`credential_id`](field@CredentialRetrieveParams::credential_id).
    #[inline]
    pub fn credential_id(
        mut self,
        value: impl Into<String>,
    ) -> CredentialRetrieveParamsBuilder<(_S1, Set)> {
        self.0.credential_id = value.into();
        CredentialRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CredentialRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> CredentialRetrieveParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@CredentialRetrieveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for CredentialRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CredentialRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CredentialRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Credentials::update`](crate::resources::beta::organization::claude_tag::bundles::credentials::Credentials::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct CredentialUpdateParams {
    /// The Bundle's identifier, starting with `capp_`.
    #[wire(beside)]
    pub bundle_id: String,
    /// The credential's identifier, starting with `apc_`.
    #[wire(beside)]
    pub credential_id: String,
    /// The hosts to send the credential to, as the whole list. 1 to 100 entries. An entry is a hostname,
    /// or `*.` followed by a domain.
    pub allowed_hosts: Option<Vec<String>>,
    /// How the credential authenticates. Its `type` must match the credential's. For `bearer` and `basic`,
    /// it replaces the whole object. For `gcp_service_account_key` and `oauth2_jwt_bearer`, a field left
    /// out is unchanged.
    pub auth: Option<BetaClaudeTagBundleCredentialAuthUpdate>,
    /// A single-line name, up to 255 characters.
    pub display_name: Option<String>,
    /// The starts of the paths to send the credential to, as the whole list. Up to 8 entries of up to
    /// 128 bytes, each starting with `/`. Null or an empty list allows every path.
    pub path_prefixes: Nullable<Vec<String>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl CredentialUpdateParams {
    /// The hosts to send the credential to, as the whole list. 1 to 100 entries. An entry is a hostname,
    /// or `*.` followed by a domain.
    #[must_use]
    pub fn allowed_hosts(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.allowed_hosts = value.into_option();
        self
    }

    /// How the credential authenticates. Its `type` must match the credential's. For `bearer` and `basic`,
    /// it replaces the whole object. For `gcp_service_account_key` and `oauth2_jwt_bearer`, a field left
    /// out is unchanged.
    #[must_use]
    pub fn auth(
        mut self,
        value: impl crate::IntoOption<BetaClaudeTagBundleCredentialAuthUpdate>,
    ) -> Self {
        self.auth = value.into_option();
        self
    }

    /// A single-line name, up to 255 characters.
    #[must_use]
    pub fn display_name(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.display_name = value.into_option();
        self
    }

    /// The starts of the paths to send the credential to, as the whole list. Up to 8 entries of up to
    /// 128 bytes, each starting with `/`. Null or an empty list allows every path.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn path_prefixes(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.path_prefixes = value.into();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`allowed_hosts`](field@Self::allowed_hosts).
    #[must_use]
    pub fn add_allowed_host(mut self, value: impl Into<String>) -> Self {
        self.allowed_hosts
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`path_prefixes`](field@Self::path_prefixes).
    #[must_use]
    pub fn add_path_prefix(mut self, value: impl Into<String>) -> Self {
        self.path_prefixes
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`CredentialUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `bundle_id`
/// - `credential_id`
#[must_use]
pub struct CredentialUpdateParamsBuilder<_S>(CredentialUpdateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum bundle_id {}

    #[derive(Debug)]
    pub enum credential_id {}

    impl CredentialUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CredentialUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CredentialUpdateParamsBuilder<(Unset<bundle_id>, Unset<credential_id>)>
        {
            let blank = Self {
                bundle_id: Wire::empty(),
                credential_id: Wire::empty(),
                allowed_hosts: Wire::empty(),
                auth: Wire::empty(),
                display_name: Wire::empty(),
                path_prefixes: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            CredentialUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> CredentialUpdateParamsBuilder<(_S1, _S2)> {
    /// Sets [`bundle_id`](field@CredentialUpdateParams::bundle_id).
    #[inline]
    pub fn bundle_id(
        mut self,
        value: impl Into<String>,
    ) -> CredentialUpdateParamsBuilder<(Set, _S2)> {
        self.0.bundle_id = value.into();
        CredentialUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`credential_id`](field@CredentialUpdateParams::credential_id).
    #[inline]
    pub fn credential_id(
        mut self,
        value: impl Into<String>,
    ) -> CredentialUpdateParamsBuilder<(_S1, Set)> {
        self.0.credential_id = value.into();
        CredentialUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CredentialUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> CredentialUpdateParamsBuilder<_S> {
    /// The hosts to send the credential to, as the whole list. 1 to 100 entries. An entry is a hostname,
    /// or `*.` followed by a domain.
    #[inline]
    pub fn allowed_hosts(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.allowed_hosts(value);
        self
    }

    /// How the credential authenticates. Its `type` must match the credential's. For `bearer` and `basic`,
    /// it replaces the whole object. For `gcp_service_account_key` and `oauth2_jwt_bearer`, a field left
    /// out is unchanged.
    #[inline]
    pub fn auth(
        mut self,
        value: impl crate::IntoOption<BetaClaudeTagBundleCredentialAuthUpdate>,
    ) -> Self {
        self.0 = self.0.auth(value);
        self
    }

    /// A single-line name, up to 255 characters.
    #[inline]
    pub fn display_name(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.display_name(value);
        self
    }

    /// The starts of the paths to send the credential to, as the whole list. Up to 8 entries of up to
    /// 128 bytes, each starting with `/`. Null or an empty list allows every path.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn path_prefixes(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.0 = self.0.path_prefixes(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`allowed_hosts`](field@CredentialUpdateParams::allowed_hosts).
    #[inline]
    pub fn add_allowed_host(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_allowed_host(value);
        self
    }

    /// Appends to [`path_prefixes`](field@CredentialUpdateParams::path_prefixes).
    #[inline]
    pub fn add_path_prefix(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_path_prefix(value);
        self
    }

    /// Appends to [`betas`](field@CredentialUpdateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`CredentialUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for CredentialUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CredentialUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CredentialUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Credentials::list`](crate::resources::beta::organization::claude_tag::bundles::credentials::Credentials::list).
///
/// `bundle_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CredentialListParams {
    /// The Bundle's identifier, starting with `capp_`.
    pub bundle_id: String,
    /// Number of items to return per page, between 1 and 100\. Defaults to 20\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl CredentialListParams {
    /// Creates the params from the required `bundle_id`.
    #[must_use]
    pub fn new(bundle_id: impl Into<String>) -> Self {
        Self {
            bundle_id: bundle_id.into(),
            limit: None,
            page: None,
            betas: None,
        }
    }

    /// Number of items to return per page, between 1 and 100\. Defaults to 20\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<CredentialListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<CredentialListParams> {
        CredentialListParams::new(self)
    }
}

impl IntoParams<CredentialListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<CredentialListParams> {
        CredentialListParams::new(self)
    }
}

impl IntoParams<CredentialListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<CredentialListParams> {
        CredentialListParams::new(self)
    }
}

/// Parameters for [`Credentials::delete`](crate::resources::beta::organization::claude_tag::bundles::credentials::Credentials::delete).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CredentialDeleteParams {
    /// The Bundle's identifier, starting with `capp_`.
    pub bundle_id: String,
    /// The credential's identifier, starting with `apc_`.
    pub credential_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl CredentialDeleteParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`CredentialDeleteParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `bundle_id`
/// - `credential_id`
#[must_use]
pub struct CredentialDeleteParamsBuilder<_S>(CredentialDeleteParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum bundle_id {}

    #[derive(Debug)]
    pub enum credential_id {}

    impl CredentialDeleteParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CredentialDeleteParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CredentialDeleteParamsBuilder<(Unset<bundle_id>, Unset<credential_id>)>
        {
            let blank = Self {
                bundle_id: Wire::empty(),
                credential_id: Wire::empty(),
                betas: Wire::empty(),
            };
            CredentialDeleteParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> CredentialDeleteParamsBuilder<(_S1, _S2)> {
    /// Sets [`bundle_id`](field@CredentialDeleteParams::bundle_id).
    #[inline]
    pub fn bundle_id(
        mut self,
        value: impl Into<String>,
    ) -> CredentialDeleteParamsBuilder<(Set, _S2)> {
        self.0.bundle_id = value.into();
        CredentialDeleteParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`credential_id`](field@CredentialDeleteParams::credential_id).
    #[inline]
    pub fn credential_id(
        mut self,
        value: impl Into<String>,
    ) -> CredentialDeleteParamsBuilder<(_S1, Set)> {
        self.0.credential_id = value.into();
        CredentialDeleteParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CredentialDeleteParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> CredentialDeleteParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@CredentialDeleteParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for CredentialDeleteParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CredentialDeleteParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CredentialDeleteParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl CredentialCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/credentials",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.credentials.create",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/credentials",
                )
                .path_ids(&["anthropic.organization.claude_tag.bundle.id"])
                .created_id(
                    "anthropic.organization.claude_tag.bundle.credential.id",
                    "id",
                )
            },
            http::Method::POST,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl CredentialRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/credentials/{}",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?,
            crate::dispatch::path_segment("credential_id", &self.credential_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.credentials.retrieve",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/credentials/{credential_id}",
                )
                .path_ids(&[
                    "anthropic.organization.claude_tag.bundle.id",
                    "anthropic.organization.claude_tag.bundle.credential.id",
                ])
            },
            http::Method::GET,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl CredentialUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/credentials/{}",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?,
            crate::dispatch::path_segment("credential_id", &self.credential_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.credentials.update",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/credentials/{credential_id}",
                )
                .path_ids(&[
                    "anthropic.organization.claude_tag.bundle.id",
                    "anthropic.organization.claude_tag.bundle.credential.id",
                ])
            },
            http::Method::POST,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl CredentialListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/credentials",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.credentials.list",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/credentials",
                )
                .query(&["limit", "page"])
                .path_ids(&["anthropic.organization.claude_tag.bundle.id"])
            },
            http::Method::GET,
            path,
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl CredentialDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/credentials/{}",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?,
            crate::dispatch::path_segment("credential_id", &self.credential_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.credentials.delete",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/credentials/{credential_id}",
                )
                .path_ids(&[
                    "anthropic.organization.claude_tag.bundle.id",
                    "anthropic.organization.claude_tag.bundle.credential.id",
                ])
            },
            http::Method::DELETE,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")]))
    }
}
