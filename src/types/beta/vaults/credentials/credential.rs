// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// A credential stored in a vault. Sensitive fields are never returned in responses.
///
/// On the wire: a JSON object with `"type": "vault_credential"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "vault_credential")]
#[non_exhaustive]
pub struct BetaManagedAgentsCredential {
    /// The unique ID of the credential (`vcrd_...`).
    pub id: String,
    /// When the credential was archived. Null if not archived.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// Authentication configuration for this credential.
    #[wire(lazy)]
    pub auth: BetaManagedAgentsCredentialAuth,
    /// A timestamp in RFC 3339 format
    pub created_at: Timestamp,
    /// Arbitrary key-value metadata attached to the credential.
    pub metadata: BTreeMap<String, String>,
    /// A timestamp in RFC 3339 format
    pub updated_at: Timestamp,
    /// Identifier of the vault this credential belongs to.
    pub vault_id: String,
    /// Human-readable name for the credential.
    pub display_name: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsCredential {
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

/// Authentication details for a credential.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsCredentialAuth {
    /// OAuth credential details for an MCP server.
    ///
    /// `"type": "mcp_oauth"`
    #[wire("mcp_oauth", getter_name = "as_mcp_oauth")]
    McpOAuth(BetaManagedAgentsMcpOAuthAuthResponse),
    /// Static bearer token credential details for an MCP server.
    ///
    /// `"type": "static_bearer"`
    #[wire("static_bearer")]
    StaticBearer(BetaManagedAgentsStaticBearerAuthResponse),
    /// Environment variable credential details. The secret value is never returned.
    ///
    /// `"type": "environment_variable"`
    #[wire("environment_variable")]
    EnvironmentVariable(BetaManagedAgentsEnvironmentVariableAuthResponse),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsCredentialAuth {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::McpOAuth(_) => "mcp_oauth",
            Self::StaticBearer(_) => "static_bearer",
            Self::EnvironmentVariable(_) => "environment_variable",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `mcp_server_url` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mcp_server_url(&self) -> Option<&str> {
        match self {
            Self::McpOAuth(value) => Some(value.mcp_server_url.as_str()),
            Self::StaticBearer(value) => Some(value.mcp_server_url.as_str()),
            Self::Unknown(value) => value.as_json()["mcp_server_url"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsMcpOAuthAuthResponse> for BetaManagedAgentsCredentialAuth {
    #[inline]
    fn from(value: BetaManagedAgentsMcpOAuthAuthResponse) -> Self {
        Self::McpOAuth(value)
    }
}

impl From<BetaManagedAgentsStaticBearerAuthResponse> for BetaManagedAgentsCredentialAuth {
    #[inline]
    fn from(value: BetaManagedAgentsStaticBearerAuthResponse) -> Self {
        Self::StaticBearer(value)
    }
}

impl From<BetaManagedAgentsEnvironmentVariableAuthResponse> for BetaManagedAgentsCredentialAuth {
    #[inline]
    fn from(value: BetaManagedAgentsEnvironmentVariableAuthResponse) -> Self {
        Self::EnvironmentVariable(value)
    }
}

/// Authentication details for creating a credential.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsCredentialCreateAuth {
    /// Parameters for creating an MCP OAuth credential.
    ///
    /// `"type": "mcp_oauth"`
    #[wire("mcp_oauth")]
    McpOAuth(BetaManagedAgentsMcpOAuthCreateParams),
    /// Parameters for creating a static bearer token credential.
    ///
    /// `"type": "static_bearer"`
    #[wire("static_bearer")]
    StaticBearer(BetaManagedAgentsStaticBearerCreateParams),
    /// Parameters for creating an environment variable credential.
    ///
    /// `"type": "environment_variable"`
    #[wire("environment_variable")]
    EnvironmentVariable(BetaManagedAgentsEnvironmentVariableCreateParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsCredentialCreateAuth {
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
            Self::McpOAuth(_) => "mcp_oauth",
            Self::StaticBearer(_) => "static_bearer",
            Self::EnvironmentVariable(_) => "environment_variable",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `mcp_server_url` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mcp_server_url(&self) -> Option<&str> {
        match self {
            Self::McpOAuth(value) => Some(value.mcp_server_url.as_str()),
            Self::StaticBearer(value) => Some(value.mcp_server_url.as_str()),
            Self::Unknown(value) => value.as_json()["mcp_server_url"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsMcpOAuthCreateParams> for BetaManagedAgentsCredentialCreateAuth {
    #[inline]
    fn from(value: BetaManagedAgentsMcpOAuthCreateParams) -> Self {
        Self::McpOAuth(value)
    }
}

impl From<BetaManagedAgentsStaticBearerCreateParams> for BetaManagedAgentsCredentialCreateAuth {
    #[inline]
    fn from(value: BetaManagedAgentsStaticBearerCreateParams) -> Self {
        Self::StaticBearer(value)
    }
}

impl From<BetaManagedAgentsEnvironmentVariableCreateParams>
    for BetaManagedAgentsCredentialCreateAuth
{
    #[inline]
    fn from(value: BetaManagedAgentsEnvironmentVariableCreateParams) -> Self {
        Self::EnvironmentVariable(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsCredentialCreateAuth {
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

/// The type of the [`BetaManagedAgentsEnvironmentVariableCreateParams::networking`] and [`BetaManagedAgentsEnvironmentVariableUpdateParams::networking`] fields.
///
/// [`BetaManagedAgentsEnvironmentVariableCreateParams::networking`]: field@crate::types::beta::vaults::credentials::BetaManagedAgentsEnvironmentVariableCreateParams::networking
/// [`BetaManagedAgentsEnvironmentVariableUpdateParams::networking`]: field@crate::types::beta::vaults::credentials::BetaManagedAgentsEnvironmentVariableUpdateParams::networking
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsCredentialNetworkingParams {
    /// Substitute the secret on any host the session's Environment network policy permits egress to.
    /// The Environment's network policy is the only boundary on where the secret can reach.
    ///
    /// `"type": "unrestricted"`
    #[wire("unrestricted")]
    Unrestricted(BetaManagedAgentsUnrestrictedCredentialNetworkingParams),
    /// Substitute the secret only on requests to the listed hosts.
    ///
    /// `"type": "limited"`
    #[wire("limited")]
    Limited(BetaManagedAgentsLimitedCredentialNetworkingParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsCredentialNetworkingParams {
    /// Creates a value whose `type` field is `unrestricted`.
    ///
    /// Substitute the secret on any host the session's Environment network policy permits egress to.
    /// The Environment's network policy is the only boundary on where the secret can reach.
    #[must_use]
    #[inline]
    pub fn unrestricted() -> Self {
        Self::Unrestricted(BetaManagedAgentsUnrestrictedCredentialNetworkingParams::new())
    }

    /// Creates a value whose `type` field is `limited`.
    ///
    /// Substitute the secret only on requests to the listed hosts.
    #[must_use]
    pub fn limited(allowed_hosts: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self::Limited(BetaManagedAgentsLimitedCredentialNetworkingParams::new(
            allowed_hosts,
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
            Self::Unrestricted(_) => "unrestricted",
            Self::Limited(_) => "limited",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsUnrestrictedCredentialNetworkingParams>
    for BetaManagedAgentsCredentialNetworkingParams
{
    #[inline]
    fn from(value: BetaManagedAgentsUnrestrictedCredentialNetworkingParams) -> Self {
        Self::Unrestricted(value)
    }
}

impl From<BetaManagedAgentsLimitedCredentialNetworkingParams>
    for BetaManagedAgentsCredentialNetworkingParams
{
    #[inline]
    fn from(value: BetaManagedAgentsLimitedCredentialNetworkingParams) -> Self {
        Self::Limited(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsCredentialNetworkingParams {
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

impl<T: Into<BetaManagedAgentsCredentialNetworkingParams>> From<T>
    for Nullable<BetaManagedAgentsCredentialNetworkingParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The type of the [`BetaManagedAgentsEnvironmentVariableAuthResponse::networking`] field.
///
/// [`BetaManagedAgentsEnvironmentVariableAuthResponse::networking`]: field@crate::types::beta::vaults::credentials::BetaManagedAgentsEnvironmentVariableAuthResponse::networking
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsCredentialNetworkingResponse {
    /// The secret is substituted on any host the session's Environment network policy permits egress to.
    ///
    /// `"type": "unrestricted"`
    #[wire("unrestricted")]
    Unrestricted(BetaManagedAgentsUnrestrictedCredentialNetworkingResponse),
    /// The secret is substituted only on requests to the listed hosts.
    ///
    /// `"type": "limited"`
    #[wire("limited")]
    Limited(BetaManagedAgentsLimitedCredentialNetworkingResponse),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsCredentialNetworkingResponse {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Unrestricted(_) => "unrestricted",
            Self::Limited(_) => "limited",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsUnrestrictedCredentialNetworkingResponse>
    for BetaManagedAgentsCredentialNetworkingResponse
{
    #[inline]
    fn from(value: BetaManagedAgentsUnrestrictedCredentialNetworkingResponse) -> Self {
        Self::Unrestricted(value)
    }
}

impl From<BetaManagedAgentsLimitedCredentialNetworkingResponse>
    for BetaManagedAgentsCredentialNetworkingResponse
{
    #[inline]
    fn from(value: BetaManagedAgentsLimitedCredentialNetworkingResponse) -> Self {
        Self::Limited(value)
    }
}

/// Outcome of a refresh-token exchange attempted during credential validation.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsCredentialRefreshStatus {
    /// The token endpoint returned a new access token.
    ///
    /// Wire value: `succeeded`.
    Succeeded,
    /// The token endpoint returned an error response. See `http_response` for detail.
    ///
    /// Wire value: `failed`.
    Failed,
    /// The token endpoint could not be reached (DNS, TLS, or connection error).
    ///
    /// Wire value: `connect_error`.
    ConnectError,
    /// No refresh token is stored for the credential, so no exchange was attempted.
    ///
    /// Wire value: `no_refresh_token`.
    NoRefreshToken,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsCredentialRefreshStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::ConnectError => "connect_error",
            Self::NoRefreshToken => "no_refresh_token",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["succeeded", "failed", "connect_error", "no_refresh_token"]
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
            "succeeded" => Some(Self::Succeeded),
            "failed" => Some(Self::Failed),
            "connect_error" => Some(Self::ConnectError),
            "no_refresh_token" => Some(Self::NoRefreshToken),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsCredentialRefreshStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsCredentialRefreshStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsCredentialRefreshStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsCredentialRefreshStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsCredentialRefreshStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsCredentialRefreshStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Updated authentication details for a credential.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsCredentialUpdateAuth {
    /// Parameters for updating an MCP OAuth credential. The `mcp_server_url` is immutable.
    ///
    /// `"type": "mcp_oauth"`
    #[wire("mcp_oauth")]
    McpOAuth(BetaManagedAgentsMcpOAuthUpdateParams),
    /// Parameters for updating a static bearer token credential. The `mcp_server_url` is immutable.
    ///
    /// `"type": "static_bearer"`
    #[wire("static_bearer")]
    StaticBearer(BetaManagedAgentsStaticBearerUpdateParams),
    /// Parameters for updating an environment variable credential. `secret_name` is immutable.
    ///
    /// `"type": "environment_variable"`
    #[wire("environment_variable")]
    EnvironmentVariable(BetaManagedAgentsEnvironmentVariableUpdateParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsCredentialUpdateAuth {
    /// Creates a value whose `type` field is `mcp_oauth`.
    ///
    /// Parameters for updating an MCP OAuth credential. The `mcp_server_url` is immutable.
    #[must_use]
    #[inline]
    pub fn mcp_oauth() -> Self {
        Self::McpOAuth(BetaManagedAgentsMcpOAuthUpdateParams::new())
    }

    /// Creates a value whose `type` field is `static_bearer`.
    ///
    /// Parameters for updating a static bearer token credential. The `mcp_server_url` is immutable.
    #[must_use]
    #[inline]
    pub fn static_bearer() -> Self {
        Self::StaticBearer(BetaManagedAgentsStaticBearerUpdateParams::new())
    }

    /// Creates a value whose `type` field is `environment_variable`.
    ///
    /// Parameters for updating an environment variable credential. `secret_name` is immutable.
    #[must_use]
    #[inline]
    pub fn environment_variable() -> Self {
        Self::EnvironmentVariable(BetaManagedAgentsEnvironmentVariableUpdateParams::new())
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
            Self::McpOAuth(_) => "mcp_oauth",
            Self::StaticBearer(_) => "static_bearer",
            Self::EnvironmentVariable(_) => "environment_variable",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsMcpOAuthUpdateParams> for BetaManagedAgentsCredentialUpdateAuth {
    #[inline]
    fn from(value: BetaManagedAgentsMcpOAuthUpdateParams) -> Self {
        Self::McpOAuth(value)
    }
}

impl From<BetaManagedAgentsStaticBearerUpdateParams> for BetaManagedAgentsCredentialUpdateAuth {
    #[inline]
    fn from(value: BetaManagedAgentsStaticBearerUpdateParams) -> Self {
        Self::StaticBearer(value)
    }
}

impl From<BetaManagedAgentsEnvironmentVariableUpdateParams>
    for BetaManagedAgentsCredentialUpdateAuth
{
    #[inline]
    fn from(value: BetaManagedAgentsEnvironmentVariableUpdateParams) -> Self {
        Self::EnvironmentVariable(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsCredentialUpdateAuth {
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

crate::optional::values!(BetaManagedAgentsCredentialUpdateAuth);

/// Result of live-probing a credential against its configured MCP server.
///
/// On the wire: a JSON object with `"type": "vault_credential_validation"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "vault_credential_validation")]
#[non_exhaustive]
pub struct BetaManagedAgentsCredentialValidation {
    /// Unique identifier of the credential that was validated.
    pub credential_id: String,
    /// Whether the credential has a refresh token configured.
    pub has_refresh_token: bool,
    /// Details of the MCP probe step that failed, or `null` if the probe succeeded or there was no access
    /// token to test.
    #[wire(required, lazy)]
    pub mcp_probe: Option<BetaManagedAgentsMcpProbe>,
    /// Details of the refresh-token exchange attempted on a 401\. Null when no refresh was attempted.
    #[wire(required, lazy)]
    pub refresh: Option<BetaManagedAgentsRefreshObject>,
    /// Overall verdict of the validation probe.
    pub status: BetaManagedAgentsCredentialValidationStatus,
    /// When the validation probe was performed.
    pub validated_at: Timestamp,
    /// Identifier of the vault containing the credential.
    pub vault_id: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsCredentialValidation {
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

/// Overall verdict of a credential validation probe.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsCredentialValidationStatus {
    /// The credential successfully authenticated against its MCP server.
    ///
    /// Wire value: `valid`.
    Valid,
    /// The probe reached the MCP server and the server rejected the credential, or no access token is
    /// stored. A refresh, if one was tried, didn't recover it. Usually the end user needs to authorize again.
    ///
    /// Wire value: `invalid`.
    Invalid,
    /// The probe couldn't tell whether the credential works, for example because of a network error or
    /// because a refresh succeeded but the new access token wasn't tested. Validate the credential again
    /// to find out.
    ///
    /// Wire value: `unknown`.
    UnknownValue,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsCredentialValidationStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Valid => "valid",
            Self::Invalid => "invalid",
            Self::UnknownValue => "unknown",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["valid", "invalid", "unknown"]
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
            "valid" => Some(Self::Valid),
            "invalid" => Some(Self::Invalid),
            "unknown" => Some(Self::UnknownValue),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsCredentialValidationStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsCredentialValidationStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsCredentialValidationStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsCredentialValidationStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsCredentialValidationStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsCredentialValidationStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`Credentials::create`](crate::resources::beta::vaults::credentials::Credentials::create).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct CredentialCreateParams {
    /// Identifier of the vault to create the credential in.
    #[wire(beside)]
    pub vault_id: String,
    /// Authentication configuration for the credential.
    pub auth: BetaManagedAgentsCredentialCreateAuth,
    /// Human-readable name for the credential. Up to 255 characters.
    pub display_name: Nullable<String>,
    /// Arbitrary key-value metadata to attach to the credential. Maximum 16 pairs, keys up to 64 chars,
    /// values up to 512 chars.
    pub metadata: Option<BTreeMap<String, String>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    #[wire(beside)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl CredentialCreateParams {
    /// Authentication configuration for the credential.
    #[must_use]
    pub fn auth(mut self, value: impl Into<BetaManagedAgentsCredentialCreateAuth>) -> Self {
        self.auth = value.into();
        self.rest.reset(Self::SHAPE, "auth");
        self
    }

    /// Human-readable name for the credential. Up to 255 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn display_name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.display_name = value.into();
        self
    }

    /// Arbitrary key-value metadata to attach to the credential. Maximum 16 pairs, keys up to 64 chars,
    /// values up to 512 chars.
    #[must_use]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.metadata = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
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
/// - `vault_id`
/// - `auth`
#[must_use]
pub struct CredentialCreateParamsBuilder<_S>(CredentialCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum vault_id {}

    #[derive(Debug)]
    pub enum auth {}

    impl CredentialCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CredentialCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CredentialCreateParamsBuilder<(Unset<vault_id>, Unset<auth>)> {
            let blank = Self {
                vault_id: Wire::empty(),
                auth: Wire::empty(),
                display_name: Wire::empty(),
                metadata: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            CredentialCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> CredentialCreateParamsBuilder<(_S1, _S2)> {
    /// Sets [`vault_id`](field@CredentialCreateParams::vault_id).
    #[inline]
    pub fn vault_id(
        mut self,
        value: impl Into<String>,
    ) -> CredentialCreateParamsBuilder<(Set, _S2)> {
        self.0.vault_id = value.into();
        CredentialCreateParamsBuilder(self.0, PhantomData)
    }

    /// Authentication configuration for the credential.
    #[inline]
    pub fn auth(
        mut self,
        value: impl Into<BetaManagedAgentsCredentialCreateAuth>,
    ) -> CredentialCreateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.auth(value);
        CredentialCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CredentialCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> CredentialCreateParamsBuilder<_S> {
    /// Human-readable name for the credential. Up to 255 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn display_name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.display_name(value);
        self
    }

    /// Arbitrary key-value metadata to attach to the credential. Maximum 16 pairs, keys up to 64 chars,
    /// values up to 512 chars.
    #[inline]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.0 = self.0.metadata(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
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

/// Parameters for [`Credentials::retrieve`](crate::resources::beta::vaults::credentials::Credentials::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CredentialRetrieveParams {
    /// Identifier of the vault containing the credential.
    pub vault_id: String,
    /// Unique identifier of the credential to retrieve.
    pub credential_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl CredentialRetrieveParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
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
/// - `vault_id`
/// - `credential_id`
#[must_use]
pub struct CredentialRetrieveParamsBuilder<_S>(CredentialRetrieveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum vault_id {}

    #[derive(Debug)]
    pub enum credential_id {}

    impl CredentialRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CredentialRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CredentialRetrieveParamsBuilder<(Unset<vault_id>, Unset<credential_id>)>
        {
            let blank = Self {
                vault_id: Wire::empty(),
                credential_id: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            CredentialRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> CredentialRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`vault_id`](field@CredentialRetrieveParams::vault_id).
    #[inline]
    pub fn vault_id(
        mut self,
        value: impl Into<String>,
    ) -> CredentialRetrieveParamsBuilder<(Set, _S2)> {
        self.0.vault_id = value.into();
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
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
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

/// Parameters for [`Credentials::update`](crate::resources::beta::vaults::credentials::Credentials::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct CredentialUpdateParams {
    /// Identifier of the vault containing the credential.
    #[wire(beside)]
    pub vault_id: String,
    /// Unique identifier of the credential to update.
    #[wire(beside)]
    pub credential_id: String,
    /// New authentication settings for the credential. The `type` must match the credential's current
    /// type, which can't be changed.
    pub auth: Option<BetaManagedAgentsCredentialUpdateAuth>,
    /// Updated human-readable name for the credential. 1-255 characters.
    pub display_name: Nullable<String>,
    /// Metadata patch. Set a key to a string to upsert it, or to null to delete it. Omitted keys are preserved.
    pub metadata: Nullable<BTreeMap<String, Option<String>>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    #[wire(beside)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl CredentialUpdateParams {
    /// New authentication settings for the credential. The `type` must match the credential's current
    /// type, which can't be changed.
    #[must_use]
    pub fn auth(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsCredentialUpdateAuth>,
    ) -> Self {
        self.auth = value.into_option();
        self
    }

    /// Updated human-readable name for the credential. 1-255 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn display_name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.display_name = value.into();
        self
    }

    /// Metadata patch. Set a key to a string to upsert it, or to null to delete it. Omitted keys are preserved.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn metadata(
        mut self,
        value: impl crate::IntoNullable<BTreeMap<String, Option<String>>>,
    ) -> Self {
        self.metadata = value.into();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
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
/// - `vault_id`
/// - `credential_id`
#[must_use]
pub struct CredentialUpdateParamsBuilder<_S>(CredentialUpdateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum vault_id {}

    #[derive(Debug)]
    pub enum credential_id {}

    impl CredentialUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CredentialUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CredentialUpdateParamsBuilder<(Unset<vault_id>, Unset<credential_id>)> {
            let blank = Self {
                vault_id: Wire::empty(),
                credential_id: Wire::empty(),
                auth: Wire::empty(),
                display_name: Wire::empty(),
                metadata: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            CredentialUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> CredentialUpdateParamsBuilder<(_S1, _S2)> {
    /// Sets [`vault_id`](field@CredentialUpdateParams::vault_id).
    #[inline]
    pub fn vault_id(
        mut self,
        value: impl Into<String>,
    ) -> CredentialUpdateParamsBuilder<(Set, _S2)> {
        self.0.vault_id = value.into();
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
    /// New authentication settings for the credential. The `type` must match the credential's current
    /// type, which can't be changed.
    #[inline]
    pub fn auth(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsCredentialUpdateAuth>,
    ) -> Self {
        self.0 = self.0.auth(value);
        self
    }

    /// Updated human-readable name for the credential. 1-255 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn display_name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.display_name(value);
        self
    }

    /// Metadata patch. Set a key to a string to upsert it, or to null to delete it. Omitted keys are preserved.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn metadata(
        mut self,
        value: impl crate::IntoNullable<BTreeMap<String, Option<String>>>,
    ) -> Self {
        self.0 = self.0.metadata(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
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

/// Parameters for [`Credentials::list`](crate::resources::beta::vaults::credentials::Credentials::list).
///
/// `vault_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CredentialListParams {
    /// Identifier of the vault to list credentials for.
    pub vault_id: String,
    /// Whether to include archived credentials in the results. Defaults to `false`.
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// Maximum number of credentials to return per page. Defaults to 20, maximum 100\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// The `next_page` value from a previous [List Credentials](https://platform.claude.com/docs/en/api/beta/vaults/credentials/list)
    /// response, to get the next page. Leave it out to get the first page.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl CredentialListParams {
    /// Creates the params from the required `vault_id`.
    #[must_use]
    pub fn new(vault_id: impl Into<String>) -> Self {
        Self {
            vault_id: vault_id.into(),
            include_archived: None,
            limit: None,
            page: None,
            betas: None,
            workspace_id: None,
        }
    }

    /// Whether to include archived credentials in the results. Defaults to `false`.
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// Maximum number of credentials to return per page. Defaults to 20, maximum 100\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// The `next_page` value from a previous [List Credentials](https://platform.claude.com/docs/en/api/beta/vaults/credentials/list)
    /// response, to get the next page. Leave it out to get the first page.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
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

/// Parameters for [`Credentials::delete`](crate::resources::beta::vaults::credentials::Credentials::delete).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CredentialDeleteParams {
    /// Identifier of the vault containing the credential.
    pub vault_id: String,
    /// Unique identifier of the credential to delete.
    pub credential_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl CredentialDeleteParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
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
/// - `vault_id`
/// - `credential_id`
#[must_use]
pub struct CredentialDeleteParamsBuilder<_S>(CredentialDeleteParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum vault_id {}

    #[derive(Debug)]
    pub enum credential_id {}

    impl CredentialDeleteParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CredentialDeleteParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CredentialDeleteParamsBuilder<(Unset<vault_id>, Unset<credential_id>)> {
            let blank = Self {
                vault_id: Wire::empty(),
                credential_id: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            CredentialDeleteParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> CredentialDeleteParamsBuilder<(_S1, _S2)> {
    /// Sets [`vault_id`](field@CredentialDeleteParams::vault_id).
    #[inline]
    pub fn vault_id(
        mut self,
        value: impl Into<String>,
    ) -> CredentialDeleteParamsBuilder<(Set, _S2)> {
        self.0.vault_id = value.into();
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
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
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

/// Parameters for [`Credentials::archive`](crate::resources::beta::vaults::credentials::Credentials::archive).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CredentialArchiveParams {
    /// Identifier of the vault containing the credential.
    pub vault_id: String,
    /// Unique identifier of the credential to archive.
    pub credential_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl CredentialArchiveParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`CredentialArchiveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `vault_id`
/// - `credential_id`
#[must_use]
pub struct CredentialArchiveParamsBuilder<_S>(CredentialArchiveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum vault_id {}

    #[derive(Debug)]
    pub enum credential_id {}

    impl CredentialArchiveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CredentialArchiveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CredentialArchiveParamsBuilder<(Unset<vault_id>, Unset<credential_id>)>
        {
            let blank = Self {
                vault_id: Wire::empty(),
                credential_id: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            CredentialArchiveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> CredentialArchiveParamsBuilder<(_S1, _S2)> {
    /// Sets [`vault_id`](field@CredentialArchiveParams::vault_id).
    #[inline]
    pub fn vault_id(
        mut self,
        value: impl Into<String>,
    ) -> CredentialArchiveParamsBuilder<(Set, _S2)> {
        self.0.vault_id = value.into();
        CredentialArchiveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`credential_id`](field@CredentialArchiveParams::credential_id).
    #[inline]
    pub fn credential_id(
        mut self,
        value: impl Into<String>,
    ) -> CredentialArchiveParamsBuilder<(_S1, Set)> {
        self.0.credential_id = value.into();
        CredentialArchiveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CredentialArchiveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> CredentialArchiveParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Appends to [`betas`](field@CredentialArchiveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for CredentialArchiveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CredentialArchiveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CredentialArchiveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Credentials::mcp_oauth_validate`](crate::resources::beta::vaults::credentials::Credentials::mcp_oauth_validate).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CredentialMcpOAuthValidateParams {
    /// Identifier of the vault containing the credential.
    pub vault_id: String,
    /// Unique identifier of the credential to validate.
    pub credential_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl CredentialMcpOAuthValidateParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`CredentialMcpOAuthValidateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `vault_id`
/// - `credential_id`
#[must_use]
pub struct CredentialMcpOAuthValidateParamsBuilder<_S>(
    CredentialMcpOAuthValidateParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum vault_id {}

    #[derive(Debug)]
    pub enum credential_id {}

    impl CredentialMcpOAuthValidateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CredentialMcpOAuthValidateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> CredentialMcpOAuthValidateParamsBuilder<(Unset<vault_id>, Unset<credential_id>)>
        {
            let blank = Self {
                vault_id: Wire::empty(),
                credential_id: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            CredentialMcpOAuthValidateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> CredentialMcpOAuthValidateParamsBuilder<(_S1, _S2)> {
    /// Sets [`vault_id`](field@CredentialMcpOAuthValidateParams::vault_id).
    #[inline]
    pub fn vault_id(
        mut self,
        value: impl Into<String>,
    ) -> CredentialMcpOAuthValidateParamsBuilder<(Set, _S2)> {
        self.0.vault_id = value.into();
        CredentialMcpOAuthValidateParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`credential_id`](field@CredentialMcpOAuthValidateParams::credential_id).
    #[inline]
    pub fn credential_id(
        mut self,
        value: impl Into<String>,
    ) -> CredentialMcpOAuthValidateParamsBuilder<(_S1, Set)> {
        self.0.credential_id = value.into();
        CredentialMcpOAuthValidateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CredentialMcpOAuthValidateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> CredentialMcpOAuthValidateParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Appends to [`betas`](field@CredentialMcpOAuthValidateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for CredentialMcpOAuthValidateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CredentialMcpOAuthValidateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CredentialMcpOAuthValidateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl CredentialCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/vaults/{}/credentials",
            crate::dispatch::path_segment("vault_id", &self.vault_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.vaults.credentials.create",
                    "/v1/vaults/{vault_id}/credentials",
                )
                .path_ids(&["anthropic.vault.id"])
                .created_id("anthropic.vault.credential.id", "id")
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self))
    }
}

impl CredentialRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/vaults/{}/credentials/{}",
            crate::dispatch::path_segment("vault_id", &self.vault_id)?,
            crate::dispatch::path_segment("credential_id", &self.credential_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.vaults.credentials.retrieve",
                    "/v1/vaults/{vault_id}/credentials/{credential_id}",
                )
                .path_ids(&["anthropic.vault.id", "anthropic.vault.credential.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl CredentialUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/vaults/{}/credentials/{}",
            crate::dispatch::path_segment("vault_id", &self.vault_id)?,
            crate::dispatch::path_segment("credential_id", &self.credential_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.vaults.credentials.update",
                    "/v1/vaults/{vault_id}/credentials/{credential_id}",
                )
                .path_ids(&["anthropic.vault.id", "anthropic.vault.credential.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl CredentialListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/vaults/{}/credentials",
            crate::dispatch::path_segment("vault_id", &self.vault_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.vaults.credentials.list",
                    "/v1/vaults/{vault_id}/credentials",
                )
                .query(&["include_archived", "limit", "page"])
                .path_ids(&["anthropic.vault.id"])
            },
            http::Method::GET,
            path,
        )
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl CredentialDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/vaults/{}/credentials/{}",
            crate::dispatch::path_segment("vault_id", &self.vault_id)?,
            crate::dispatch::path_segment("credential_id", &self.credential_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.vaults.credentials.delete",
                    "/v1/vaults/{vault_id}/credentials/{credential_id}",
                )
                .path_ids(&["anthropic.vault.id", "anthropic.vault.credential.id"])
            },
            http::Method::DELETE,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl CredentialArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/vaults/{}/credentials/{}/archive",
            crate::dispatch::path_segment("vault_id", &self.vault_id)?,
            crate::dispatch::path_segment("credential_id", &self.credential_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.vaults.credentials.archive",
                    "/v1/vaults/{vault_id}/credentials/{credential_id}/archive",
                )
                .path_ids(&["anthropic.vault.id", "anthropic.vault.credential.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl CredentialMcpOAuthValidateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/vaults/{}/credentials/{}/mcp_oauth_validate",
            crate::dispatch::path_segment("vault_id", &self.vault_id)?,
            crate::dispatch::path_segment("credential_id", &self.credential_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.vaults.credentials.mcp_oauth_validate",
                    "/v1/vaults/{vault_id}/credentials/{credential_id}/mcp_oauth_validate",
                )
                .path_ids(&["anthropic.vault.id", "anthropic.vault.credential.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}
