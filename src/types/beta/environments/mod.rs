// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, collections::BTreeMap};

use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable,
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant, beta::AnthropicBeta},
    wire::Rest,
};

/// Params and responses of `client.beta().environments().work()`.
///
/// - [`retrieve`](crate::resources::beta::environments::work::Work::retrieve) takes [`WorkRetrieveParams`](crate::types::beta::environments::work::WorkRetrieveParams) and returns [`BetaSelfHostedWork`](crate::types::beta::environments::work::BetaSelfHostedWork).
/// - [`update`](crate::resources::beta::environments::work::Work::update) takes [`WorkUpdateParams`](crate::types::beta::environments::work::WorkUpdateParams) and returns [`BetaSelfHostedWork`](crate::types::beta::environments::work::BetaSelfHostedWork).
/// - [`list`](crate::resources::beta::environments::work::Work::list) takes [`WorkListParams`](crate::types::beta::environments::work::WorkListParams) and returns pages of [`BetaSelfHostedWork`](crate::types::beta::environments::work::BetaSelfHostedWork).
/// - [`ack`](crate::resources::beta::environments::work::Work::ack) takes [`WorkAckParams`](crate::types::beta::environments::work::WorkAckParams) and returns [`BetaSelfHostedWork`](crate::types::beta::environments::work::BetaSelfHostedWork).
/// - [`heartbeat`](crate::resources::beta::environments::work::Work::heartbeat) takes [`WorkHeartbeatParams`](crate::types::beta::environments::work::WorkHeartbeatParams) and returns [`BetaSelfHostedWorkHeartbeatResponse`](crate::types::beta::environments::work::BetaSelfHostedWorkHeartbeatResponse).
/// - [`poll`](crate::resources::beta::environments::work::Work::poll) takes [`WorkPollParams`](crate::types::beta::environments::work::WorkPollParams) and returns [`BetaSelfHostedWork`](crate::types::beta::environments::work::BetaSelfHostedWork).
/// - [`stats`](crate::resources::beta::environments::work::Work::stats) takes [`WorkStatsParams`](crate::types::beta::environments::work::WorkStatsParams) and returns [`BetaSelfHostedWorkQueueStats`](crate::types::beta::environments::work::BetaSelfHostedWorkQueueStats).
/// - [`stop`](crate::resources::beta::environments::work::Work::stop) takes [`WorkStopParams`](crate::types::beta::environments::work::WorkStopParams) and returns [`BetaSelfHostedWork`](crate::types::beta::environments::work::BetaSelfHostedWork).
pub mod work;

/// `cloud` environment configuration.
///
/// On the wire: a JSON object with `"type": "cloud"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "cloud")]
#[non_exhaustive]
pub struct BetaCloudConfig {
    /// Network configuration policy.
    #[wire(lazy)]
    pub networking: BetaCloudConfigNetworking,
    /// Package manager configuration.
    #[wire(lazy)]
    pub packages: BetaPackages,
    pub(crate) rest: Rest,
}

/// Network configuration policy.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaCloudConfigNetworking {
    /// Unrestricted network access.
    ///
    /// `"type": "unrestricted"`
    #[wire("unrestricted")]
    Unrestricted(BetaUnrestrictedNetwork),
    /// Limited network access.
    ///
    /// `"type": "limited"`
    #[wire("limited")]
    Limited(BetaLimitedNetwork),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaCloudConfigNetworking {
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

impl From<BetaUnrestrictedNetwork> for BetaCloudConfigNetworking {
    #[inline]
    fn from(value: BetaUnrestrictedNetwork) -> Self {
        Self::Unrestricted(value)
    }
}

impl From<BetaLimitedNetwork> for BetaCloudConfigNetworking {
    #[inline]
    fn from(value: BetaLimitedNetwork) -> Self {
        Self::Limited(value)
    }
}

/// Request params for `cloud` environment configuration.
///
/// Fields default to null; on update, omitted fields preserve the existing value.
///
/// On the wire: a JSON object with `"type": "cloud"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "cloud")]
#[non_exhaustive]
pub struct BetaCloudConfigParams {
    /// Network configuration policy. Omit on update to preserve the existing value.
    pub networking: Nullable<BetaCloudConfigParamsNetworking>,
    /// Package manager configuration. Under `limited` networking, requires `networking.allow_package_managers`
    /// to be `true`. Omit on update to preserve the existing value.
    pub packages: Nullable<BetaPackagesParams>,
    pub(crate) rest: Rest,
}

impl BetaCloudConfigParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Network configuration policy. Omit on update to preserve the existing value.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn networking(
        mut self,
        value: impl crate::IntoNullable<BetaCloudConfigParamsNetworking>,
    ) -> Self {
        self.networking = value.into();
        self
    }

    /// Package manager configuration. Under `limited` networking, requires `networking.allow_package_managers`
    /// to be `true`. Omit on update to preserve the existing value.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn packages(mut self, value: impl crate::IntoNullable<BetaPackagesParams>) -> Self {
        self.packages = value.into();
        self
    }
}

/// Network configuration policy. Omit on update to preserve the existing value.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaCloudConfigParamsNetworking {
    /// Unrestricted network access.
    ///
    /// `"type": "unrestricted"`
    #[wire("unrestricted")]
    Unrestricted(BetaUnrestrictedNetwork),
    /// Limited network request params.
    ///
    /// `"type": "limited"`
    #[wire("limited")]
    Limited(BetaLimitedNetworkParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaCloudConfigParamsNetworking {
    /// Creates a value whose `type` field is `unrestricted`.
    ///
    /// Unrestricted network access.
    #[must_use]
    #[inline]
    pub fn unrestricted() -> Self {
        Self::Unrestricted(BetaUnrestrictedNetwork::new())
    }

    /// Creates a value whose `type` field is `limited`.
    ///
    /// Limited network request params.
    #[must_use]
    #[inline]
    pub fn limited() -> Self {
        Self::Limited(BetaLimitedNetworkParams::new())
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

impl From<BetaUnrestrictedNetwork> for BetaCloudConfigParamsNetworking {
    #[inline]
    fn from(value: BetaUnrestrictedNetwork) -> Self {
        Self::Unrestricted(value)
    }
}

impl From<BetaLimitedNetworkParams> for BetaCloudConfigParamsNetworking {
    #[inline]
    fn from(value: BetaLimitedNetworkParams) -> Self {
        Self::Limited(value)
    }
}

impl TryFrom<serde_json::Value> for BetaCloudConfigParamsNetworking {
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

impl<T: Into<BetaCloudConfigParamsNetworking>> From<T>
    for Nullable<BetaCloudConfigParamsNetworking>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Unified Environment resource for both cloud and self-hosted environments.
///
/// On the wire: a JSON object with `"type": "environment"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "environment")]
#[non_exhaustive]
pub struct BetaEnvironment {
    /// Environment identifier (e.g., 'env_...')
    pub id: String,
    /// RFC 3339 timestamp when environment was archived, or null if not archived
    #[wire(required)]
    pub archived_at: Option<String>,
    /// Environment configuration (either Anthropic Cloud or self-hosted)
    #[wire(lazy)]
    pub config: BetaEnvironmentConfig,
    /// RFC 3339 timestamp when environment was created
    pub created_at: String,
    /// User-provided description for the environment; null when unset
    #[wire(required)]
    pub description: Option<String>,
    /// User-provided metadata key-value pairs
    pub metadata: BTreeMap<String, String>,
    /// Human-readable name for the environment
    pub name: String,
    /// RFC 3339 timestamp when environment was last updated
    pub updated_at: String,
    /// The visibility scope for this environment. 'organization' means visible to all accounts. 'account'
    /// means visible only to the owning account.
    pub scope: Option<BetaEnvironmentScope>,
    pub(crate) rest: Rest,
}

impl BetaEnvironment {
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

/// Environment configuration (either Anthropic Cloud or self-hosted)
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaEnvironmentConfig {
    /// `cloud` environment configuration.
    ///
    /// `"type": "cloud"`
    #[wire("cloud")]
    Cloud(BetaCloudConfig),
    /// Configuration for self-hosted environments.
    ///
    /// `"type": "self_hosted"`
    #[wire("self_hosted")]
    SelfHosted(BetaSelfHostedConfig),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaEnvironmentConfig {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Cloud(_) => "cloud",
            Self::SelfHosted(_) => "self_hosted",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaCloudConfig> for BetaEnvironmentConfig {
    #[inline]
    fn from(value: BetaCloudConfig) -> Self {
        Self::Cloud(value)
    }
}

impl From<BetaSelfHostedConfig> for BetaEnvironmentConfig {
    #[inline]
    fn from(value: BetaSelfHostedConfig) -> Self {
        Self::SelfHosted(value)
    }
}

/// The visibility scope for this environment. 'organization' means visible to all accounts. 'account'
/// means visible only to the owning account.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaEnvironmentScope {
    /// Wire value: `organization`.
    Organization,
    /// Wire value: `account`.
    Account,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaEnvironmentScope {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Organization => "organization",
            Self::Account => "account",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["organization", "account"]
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
            "organization" => Some(Self::Organization),
            "account" => Some(Self::Account),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaEnvironmentScope {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaEnvironmentScope {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaEnvironmentScope {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaEnvironmentScope {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaEnvironmentScope {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaEnvironmentScope {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Response after deleting an environment.
///
/// On the wire: a JSON object with `"type": "environment_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "environment_deleted")]
#[non_exhaustive]
pub struct BetaEnvironmentDeleteResponse {
    /// Environment identifier
    #[deprecated(note = "Use `environment_id` instead; `id` always has the same value.")]
    pub id: String,
    /// Environment identifier
    pub environment_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaEnvironmentDeleteResponse {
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

/// Limited network access.
///
/// On the wire: a JSON object with `"type": "limited"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "limited")]
#[non_exhaustive]
pub struct BetaLimitedNetwork {
    /// Permits outbound access to MCP server endpoints configured on the agent, beyond those listed
    /// in the `allowed_hosts` array.
    pub allow_mcp_servers: bool,
    /// Permits outbound access to public package registries (PyPI, npm, etc.) beyond those listed in
    /// the `allowed_hosts` array.
    pub allow_package_managers: bool,
    /// Specifies domains the container can reach.
    pub allowed_hosts: Vec<String>,
    pub(crate) rest: Rest,
}

/// Limited network request params.
///
/// Fields default to null; on update, omitted fields preserve the existing value.
///
/// On the wire: a JSON object with `"type": "limited"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "limited")]
#[non_exhaustive]
pub struct BetaLimitedNetworkParams {
    /// Permits outbound access to MCP server endpoints configured on the agent, beyond those listed
    /// in the `allowed_hosts` array. Defaults to `false`.
    pub allow_mcp_servers: Nullable<bool>,
    /// Permits outbound access to public package registries (PyPI, npm, etc.) beyond those listed in
    /// the `allowed_hosts` array. Defaults to `false` on creation. Must be `true` when `packages` are specified.
    pub allow_package_managers: Nullable<bool>,
    /// Specifies domains the container can reach.
    pub allowed_hosts: Nullable<Vec<String>>,
    pub(crate) rest: Rest,
}

impl BetaLimitedNetworkParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Permits outbound access to MCP server endpoints configured on the agent, beyond those listed
    /// in the `allowed_hosts` array. Defaults to `false`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn allow_mcp_servers(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.allow_mcp_servers = value.into();
        self
    }

    /// Permits outbound access to public package registries (PyPI, npm, etc.) beyond those listed in
    /// the `allowed_hosts` array. Defaults to `false` on creation. Must be `true` when `packages` are specified.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn allow_package_managers(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.allow_package_managers = value.into();
        self
    }

    /// Specifies domains the container can reach.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn allowed_hosts(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.allowed_hosts = value.into();
        self
    }
}

/// Packages (and their versions) available in this environment.
///
/// On the wire: a JSON object with `"type": "packages"`.
#[derive(Clone, Object)]
#[wire(reply, optional_tag = "packages")]
#[non_exhaustive]
pub struct BetaPackages {
    /// Ubuntu/Debian packages to install
    pub apt: Vec<String>,
    /// Rust packages to install
    pub cargo: Vec<String>,
    /// Ruby packages to install
    pub gem: Vec<String>,
    /// Go packages to install
    pub go: Vec<String>,
    /// Node.js packages to install
    pub npm: Vec<String>,
    /// Python packages to install
    pub pip: Vec<String>,
    pub(crate) rest: Rest,
}

/// Specify packages (and optionally their versions) available in this environment.
///
/// When versioning, use the version semantics relevant for the package manager, e.g. for `pip` use `package==1.0.0`.
/// You are responsible for validating the package and version exist. Unversioned installs the latest.
///
/// Under `limited` networking, requires `networking.allow_package_managers` to be `true`.
///
/// On the wire: a JSON object with `"type": "packages"`.
#[derive(Clone, Default, Object)]
#[wire(request, optional_tag = "packages")]
#[non_exhaustive]
pub struct BetaPackagesParams {
    /// Ubuntu/Debian packages to install
    pub apt: Nullable<Vec<String>>,
    /// Rust packages to install
    pub cargo: Nullable<Vec<String>>,
    /// Ruby packages to install
    pub gem: Nullable<Vec<String>>,
    /// Go packages to install
    pub go: Nullable<Vec<String>>,
    /// Node.js packages to install
    pub npm: Nullable<Vec<String>>,
    /// Python packages to install
    pub pip: Nullable<Vec<String>>,
    pub(crate) rest: Rest,
}

impl BetaPackagesParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Ubuntu/Debian packages to install
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn apt(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.apt = value.into();
        self
    }

    /// Rust packages to install
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cargo(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.cargo = value.into();
        self
    }

    /// Ruby packages to install
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn gem(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.gem = value.into();
        self
    }

    /// Go packages to install
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn go(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.go = value.into();
        self
    }

    /// Node.js packages to install
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn npm(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.npm = value.into();
        self
    }

    /// Python packages to install
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn pip(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.pip = value.into();
        self
    }
}

impl<T: Into<BetaPackagesParams>> From<T> for Nullable<BetaPackagesParams> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Configuration for self-hosted environments.
///
/// On the wire: a JSON object with `"type": "self_hosted"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "self_hosted")]
#[non_exhaustive]
pub struct BetaSelfHostedConfig {
    pub(crate) rest: Rest,
}

/// Request params for `self_hosted` environment configuration.
///
/// On the wire: a JSON object with `"type": "self_hosted"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "self_hosted")]
#[non_exhaustive]
pub struct BetaSelfHostedConfigParams {
    pub(crate) rest: Rest,
}

impl BetaSelfHostedConfigParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Unrestricted network access.
///
/// On the wire: a JSON object with `"type": "unrestricted"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "unrestricted")]
#[non_exhaustive]
pub struct BetaUnrestrictedNetwork {
    pub(crate) rest: Rest,
}

impl BetaUnrestrictedNetwork {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Environment configuration
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum EnvironmentCreateConfig {
    /// Request params for `cloud` environment configuration.
    ///
    /// `"type": "cloud"`
    #[wire("cloud")]
    Cloud(BetaCloudConfigParams),
    /// Request params for `self_hosted` environment configuration.
    ///
    /// `"type": "self_hosted"`
    #[wire("self_hosted")]
    SelfHosted(BetaSelfHostedConfigParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl EnvironmentCreateConfig {
    /// Creates a value whose `type` field is `cloud`.
    ///
    /// Request params for `cloud` environment configuration.
    #[must_use]
    #[inline]
    pub fn cloud() -> Self {
        Self::Cloud(BetaCloudConfigParams::new())
    }

    /// Creates a value whose `type` field is `self_hosted`.
    ///
    /// Request params for `self_hosted` environment configuration.
    #[must_use]
    #[inline]
    pub fn self_hosted() -> Self {
        Self::SelfHosted(BetaSelfHostedConfigParams::new())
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
            Self::Cloud(_) => "cloud",
            Self::SelfHosted(_) => "self_hosted",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaCloudConfigParams> for EnvironmentCreateConfig {
    #[inline]
    fn from(value: BetaCloudConfigParams) -> Self {
        Self::Cloud(value)
    }
}

impl From<BetaSelfHostedConfigParams> for EnvironmentCreateConfig {
    #[inline]
    fn from(value: BetaSelfHostedConfigParams) -> Self {
        Self::SelfHosted(value)
    }
}

impl TryFrom<serde_json::Value> for EnvironmentCreateConfig {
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

impl<T: Into<EnvironmentCreateConfig>> From<T> for Nullable<EnvironmentCreateConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The visibility scope for this environment. 'organization' makes the environment visible to all accounts.
/// 'account' restricts visibility to the owning account only. API organizations support only 'organization';
/// 'account' is rejected. If not specified, defaults based on organization type.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum EnvironmentCreateScope {
    /// Wire value: `organization`.
    Organization,
    /// Wire value: `account`.
    Account,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl EnvironmentCreateScope {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Organization => "organization",
            Self::Account => "account",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["organization", "account"]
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
            "organization" => Some(Self::Organization),
            "account" => Some(Self::Account),
            _ => None,
        }
    }
}

impl TryFrom<&str> for EnvironmentCreateScope {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for EnvironmentCreateScope {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for EnvironmentCreateScope {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for EnvironmentCreateScope {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for EnvironmentCreateScope {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for EnvironmentCreateScope {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<EnvironmentCreateScope>> From<T> for Nullable<EnvironmentCreateScope> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Parameters for [`Environments::create`](crate::resources::beta::environments::Environments::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct EnvironmentCreateParams {
    /// Human-readable name for the environment
    pub name: String,
    /// Environment configuration
    pub config: Nullable<EnvironmentCreateConfig>,
    /// Optional description of the environment
    pub description: Nullable<String>,
    /// User-provided metadata key-value pairs
    pub metadata: Option<BTreeMap<String, String>>,
    /// The visibility scope for this environment. 'organization' makes the environment visible to all
    /// accounts. 'account' restricts visibility to the owning account only. API organizations support
    /// only 'organization'; 'account' is rejected. If not specified, defaults based on organization type.
    pub scope: Nullable<EnvironmentCreateScope>,
    /// Optional header to specify the beta version(s) you want to use.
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

impl EnvironmentCreateParams {
    /// Creates the params from the required `name`.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            config: Nullable::Unset,
            description: Nullable::Unset,
            metadata: None,
            scope: Nullable::Unset,
            betas: None,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// Human-readable name for the environment
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self.rest.reset(Self::SHAPE, "name");
        self
    }

    /// Environment configuration
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn config(mut self, value: impl crate::IntoNullable<EnvironmentCreateConfig>) -> Self {
        self.config = value.into();
        self
    }

    /// Optional description of the environment
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }

    /// User-provided metadata key-value pairs
    #[must_use]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.metadata = value.into_option();
        self
    }

    /// The visibility scope for this environment. 'organization' makes the environment visible to all
    /// accounts. 'account' restricts visibility to the owning account only. API organizations support
    /// only 'organization'; 'account' is rejected. If not specified, defaults based on organization type.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn scope(mut self, value: impl crate::IntoNullable<EnvironmentCreateScope>) -> Self {
        self.scope = value.into();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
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

/// Parameters for [`Environments::retrieve`](crate::resources::beta::environments::Environments::retrieve).
///
/// `environment_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EnvironmentRetrieveParams {
    /// The `environment_id` field.
    pub environment_id: String,
    /// Optional header to specify the beta version(s) you want to use.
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

impl EnvironmentRetrieveParams {
    /// Creates the params from the required `environment_id`.
    #[must_use]
    pub fn new(environment_id: impl Into<String>) -> Self {
        Self {
            environment_id: environment_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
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

impl IntoParams<EnvironmentRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<EnvironmentRetrieveParams> {
        EnvironmentRetrieveParams::new(self)
    }
}

impl IntoParams<EnvironmentRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<EnvironmentRetrieveParams> {
        EnvironmentRetrieveParams::new(self)
    }
}

impl IntoParams<EnvironmentRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<EnvironmentRetrieveParams> {
        EnvironmentRetrieveParams::new(self)
    }
}

/// Updated environment configuration
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum EnvironmentUpdateConfig {
    /// Request params for `cloud` environment configuration.
    ///
    /// `"type": "cloud"`
    #[wire("cloud")]
    Cloud(BetaCloudConfigParams),
    /// Request params for `self_hosted` environment configuration.
    ///
    /// `"type": "self_hosted"`
    #[wire("self_hosted")]
    SelfHosted(BetaSelfHostedConfigParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl EnvironmentUpdateConfig {
    /// Creates a value whose `type` field is `cloud`.
    ///
    /// Request params for `cloud` environment configuration.
    #[must_use]
    #[inline]
    pub fn cloud() -> Self {
        Self::Cloud(BetaCloudConfigParams::new())
    }

    /// Creates a value whose `type` field is `self_hosted`.
    ///
    /// Request params for `self_hosted` environment configuration.
    #[must_use]
    #[inline]
    pub fn self_hosted() -> Self {
        Self::SelfHosted(BetaSelfHostedConfigParams::new())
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
            Self::Cloud(_) => "cloud",
            Self::SelfHosted(_) => "self_hosted",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaCloudConfigParams> for EnvironmentUpdateConfig {
    #[inline]
    fn from(value: BetaCloudConfigParams) -> Self {
        Self::Cloud(value)
    }
}

impl From<BetaSelfHostedConfigParams> for EnvironmentUpdateConfig {
    #[inline]
    fn from(value: BetaSelfHostedConfigParams) -> Self {
        Self::SelfHosted(value)
    }
}

impl TryFrom<serde_json::Value> for EnvironmentUpdateConfig {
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

impl<T: Into<EnvironmentUpdateConfig>> From<T> for Nullable<EnvironmentUpdateConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The visibility scope for this environment. 'organization' makes the environment visible to all accounts.
/// 'account' restricts visibility to the owning account only.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum EnvironmentUpdateScope {
    /// Wire value: `organization`.
    Organization,
    /// Wire value: `account`.
    Account,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl EnvironmentUpdateScope {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Organization => "organization",
            Self::Account => "account",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["organization", "account"]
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
            "organization" => Some(Self::Organization),
            "account" => Some(Self::Account),
            _ => None,
        }
    }
}

impl TryFrom<&str> for EnvironmentUpdateScope {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for EnvironmentUpdateScope {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for EnvironmentUpdateScope {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for EnvironmentUpdateScope {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for EnvironmentUpdateScope {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for EnvironmentUpdateScope {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<EnvironmentUpdateScope>> From<T> for Nullable<EnvironmentUpdateScope> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Parameters for [`Environments::update`](crate::resources::beta::environments::Environments::update).
///
/// `environment_id` is the only required value, so the method also accepts it alone: `update("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct EnvironmentUpdateParams {
    /// The `environment_id` field.
    #[wire(beside)]
    pub environment_id: String,
    /// Updated environment configuration
    pub config: Nullable<EnvironmentUpdateConfig>,
    /// Updated description of the environment. Omit to preserve; null clears to null; an empty string
    /// is stored as an empty string.
    pub description: Nullable<String>,
    /// User-provided metadata key-value pairs. Set a value to null or empty string to delete the key.
    pub metadata: Option<BTreeMap<String, Option<String>>>,
    /// Updated name for the environment
    pub name: Nullable<String>,
    /// The visibility scope for this environment. 'organization' makes the environment visible to all
    /// accounts. 'account' restricts visibility to the owning account only.
    pub scope: Nullable<EnvironmentUpdateScope>,
    /// Optional header to specify the beta version(s) you want to use.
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

impl EnvironmentUpdateParams {
    /// Creates the params from the required `environment_id`.
    #[must_use]
    pub fn new(environment_id: impl Into<String>) -> Self {
        Self {
            environment_id: environment_id.into(),
            config: Nullable::Unset,
            description: Nullable::Unset,
            metadata: None,
            name: Nullable::Unset,
            scope: Nullable::Unset,
            betas: None,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// Updated environment configuration
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn config(mut self, value: impl crate::IntoNullable<EnvironmentUpdateConfig>) -> Self {
        self.config = value.into();
        self
    }

    /// Updated description of the environment. Omit to preserve; null clears to null; an empty string
    /// is stored as an empty string.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }

    /// User-provided metadata key-value pairs. Set a value to null or empty string to delete the key.
    #[must_use]
    pub fn metadata(
        mut self,
        value: impl IntoIterator<Item = (impl Into<String>, impl crate::types::TextOrNull)>,
    ) -> Self {
        self.metadata = Some(
            value
                .into_iter()
                .map(|(key, value)| (key.into(), value.into_option()))
                .collect(),
        );
        self
    }

    /// Updated name for the environment
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.name = value.into();
        self
    }

    /// The visibility scope for this environment. 'organization' makes the environment visible to all
    /// accounts. 'account' restricts visibility to the owning account only.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn scope(mut self, value: impl crate::IntoNullable<EnvironmentUpdateScope>) -> Self {
        self.scope = value.into();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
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

impl IntoParams<EnvironmentUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<EnvironmentUpdateParams> {
        EnvironmentUpdateParams::new(self)
    }
}

impl IntoParams<EnvironmentUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<EnvironmentUpdateParams> {
        EnvironmentUpdateParams::new(self)
    }
}

impl IntoParams<EnvironmentUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<EnvironmentUpdateParams> {
        EnvironmentUpdateParams::new(self)
    }
}

/// Parameters for [`Environments::list`](crate::resources::beta::environments::Environments::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct EnvironmentListParams {
    /// Include archived environments in the response
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// Maximum number of environments to return
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Opaque cursor from previous response for pagination. Pass the `next_page` value from the previous response.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Optional header to specify the beta version(s) you want to use.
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

impl EnvironmentListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Include archived environments in the response
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// Maximum number of environments to return
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from previous response for pagination. Pass the `next_page` value from the previous response.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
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

/// Parameters for [`Environments::delete`](crate::resources::beta::environments::Environments::delete).
///
/// `environment_id` is the only required value, so the method also accepts it alone: `delete("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EnvironmentDeleteParams {
    /// The `environment_id` field.
    pub environment_id: String,
    /// Optional header to specify the beta version(s) you want to use.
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

impl EnvironmentDeleteParams {
    /// Creates the params from the required `environment_id`.
    #[must_use]
    pub fn new(environment_id: impl Into<String>) -> Self {
        Self {
            environment_id: environment_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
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

impl IntoParams<EnvironmentDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<EnvironmentDeleteParams> {
        EnvironmentDeleteParams::new(self)
    }
}

impl IntoParams<EnvironmentDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<EnvironmentDeleteParams> {
        EnvironmentDeleteParams::new(self)
    }
}

impl IntoParams<EnvironmentDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<EnvironmentDeleteParams> {
        EnvironmentDeleteParams::new(self)
    }
}

/// Parameters for [`Environments::archive`](crate::resources::beta::environments::Environments::archive).
///
/// `environment_id` is the only required value, so the method also accepts it alone: `archive("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EnvironmentArchiveParams {
    /// The `environment_id` field.
    pub environment_id: String,
    /// Optional header to specify the beta version(s) you want to use.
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

impl EnvironmentArchiveParams {
    /// Creates the params from the required `environment_id`.
    #[must_use]
    pub fn new(environment_id: impl Into<String>) -> Self {
        Self {
            environment_id: environment_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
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

impl IntoParams<EnvironmentArchiveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<EnvironmentArchiveParams> {
        EnvironmentArchiveParams::new(self)
    }
}

impl IntoParams<EnvironmentArchiveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<EnvironmentArchiveParams> {
        EnvironmentArchiveParams::new(self)
    }
}

impl IntoParams<EnvironmentArchiveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<EnvironmentArchiveParams> {
        EnvironmentArchiveParams::new(self)
    }
}

impl EnvironmentCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.environments.create",
                    "/v1/environments",
                )
                .created_id("anthropic.environment.id", "id")
            },
            http::Method::POST,
            "/v1/environments",
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self)
    }
}

impl EnvironmentRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/environments/{}",
            crate::dispatch::path_segment("environment_id", &self.environment_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.environments.retrieve",
                    "/v1/environments/{environment_id}",
                )
                .path_ids(&["anthropic.environment.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl EnvironmentUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/environments/{}",
            crate::dispatch::path_segment("environment_id", &self.environment_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.environments.update",
                    "/v1/environments/{environment_id}",
                )
                .path_ids(&["anthropic.environment.id"])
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

impl EnvironmentListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.environments.list", "/v1/environments")
                    .query(&["include_archived", "limit", "page"])
            },
            http::Method::GET,
            "/v1/environments",
        )
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
    }
}

impl EnvironmentDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/environments/{}",
            crate::dispatch::path_segment("environment_id", &self.environment_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.environments.delete",
                    "/v1/environments/{environment_id}",
                )
                .path_ids(&["anthropic.environment.id"])
            },
            http::Method::DELETE,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl EnvironmentArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/environments/{}/archive",
            crate::dispatch::path_segment("environment_id", &self.environment_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.environments.archive",
                    "/v1/environments/{environment_id}/archive",
                )
                .path_ids(&["anthropic.environment.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

#[doc(no_inline)]
pub use crate::types::beta::BetaEnvironmentArchivedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaEnvironmentCreateDisabledErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaEnvironmentNotFoundErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaEnvironmentUpdateDisabledErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaInvalidConfigTypeChangeErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaInvalidMetadataErrorDetails;
