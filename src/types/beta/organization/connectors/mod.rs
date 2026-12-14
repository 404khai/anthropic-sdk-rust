// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Timestamp,
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant, beta::AnthropicBeta},
    wire::Rest,
};

/// Params and responses of `client.beta().organization().connectors().rbac_roles()`.
///
/// - [`list`](crate::resources::beta::organization::connectors::rbac_roles::RbacRoles::list) takes [`RbacRoleListParams`](crate::types::beta::organization::connectors::rbac_roles::RbacRoleListParams) and returns pages of [`BetaConnectorRbacRole`](crate::types::beta::organization::connectors::rbac_roles::BetaConnectorRbacRole).
pub mod rbac_roles;

/// A remote MCP server the organization has added. `enabled` is false exactly when `tool_policies` has
/// a `*` entry of `blocked`, and `installation_source` is `directory` exactly when `directory_connector`
/// is set.
///
/// On the wire: a JSON object with `"type": "connector"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "connector")]
#[non_exhaustive]
pub struct BetaConnector {
    /// Tagged ID of the connector (`mcpsrv_` prefix).
    pub id: String,
    /// RFC 3339 datetime string: when the organization added the connector.
    pub created_at: Timestamp,
    /// Who added the connector: a `user_actor` for a member, an `api_actor` for an Admin API key, or
    /// a `system_actor` for an automated Anthropic process (see its `service`). null when this is not
    /// known: a connector at the URL of one of the default connectors Anthropic adds to organizations,
    /// added before 2026-07-01 UTC, when either Anthropic or a member may have added it; or, rarely,
    /// one added by an account that no longer exists. A `user_actor`'s `name` and `email_address` are
    /// null once the person has left the organization or deleted their account.
    #[wire(required, lazy)]
    pub created_by: Option<BetaConnectorCreatedBy>,
    /// The directory listing the connector was added from; null for a custom connector.
    #[wire(required, lazy)]
    pub directory_connector: Option<BetaDirectoryConnector>,
    /// The owner's on/off switch: false exactly when `tool_policies` has a `*` entry of `blocked`.
    pub enabled: bool,
    /// `directory` when added from a directory listing, otherwise `custom`.
    pub installation_source: BetaConnectorInstallationSource,
    /// Whether managed sign-in through the organization's identity provider is on.
    pub managed_auth: bool,
    /// Display name; null when it cannot currently be read.
    #[wire(required)]
    pub name: Option<String>,
    /// The most the owner lets members allow for each tool. A tool without an entry is unrestricted;
    /// `*` comes first, then entries by `tool_name`, each name once.
    #[wire(lazy)]
    pub tool_policies: Vec<BetaConnectorToolPolicy>,
    /// RFC 3339 datetime string: when the connector's name, URL or other settings last changed. Setting
    /// a tool restriction alone does not change it.
    pub updated_at: Timestamp,
    /// Who last changed the connector's own settings; null until someone has, or when the last change
    /// was Anthropic's. A `user_actor`'s `name` and `email_address` follow the same rule as on `created_by`.
    #[wire(required, lazy)]
    pub updated_by: Option<BetaConnectorUpdatedBy>,
    /// The origin (scheme://host\[:port\]) of the connector's URL, never its path or query; null when
    /// the stored URL has no publishable origin.
    #[wire(required)]
    pub url: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaConnector {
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

/// Who added the connector: a `user_actor` for a member, an `api_actor` for an Admin API key, or a `system_actor`
/// for an automated Anthropic process (see its `service`). null when this is not known: a connector at
/// the URL of one of the default connectors Anthropic adds to organizations, added before 2026-07-01
/// UTC, when either Anthropic or a member may have added it; or, rarely, one added by an account that
/// no longer exists. A `user_actor`'s `name` and `email_address` are null once the person has left the
/// organization or deleted their account.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaConnectorCreatedBy {
    /// A member of the organization, by identity only: their user ID, name and email address.
    ///
    /// `"type": "user_actor"`
    #[wire("user_actor")]
    UserActor(BetaConnectorUserActor),
    /// The Admin API key that acted, identified by its ID.
    ///
    /// `"type": "api_actor"`
    #[wire("api_actor")]
    ApiActor(BetaConnectorApiActor),
    /// An automated Anthropic process, acting without a member or an API key.
    ///
    /// `"type": "system_actor"`
    #[wire("system_actor")]
    SystemActor(BetaConnectorSystemActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaConnectorCreatedBy {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::UserActor(_) => "user_actor",
            Self::ApiActor(_) => "api_actor",
            Self::SystemActor(_) => "system_actor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaConnectorUserActor> for BetaConnectorCreatedBy {
    #[inline]
    fn from(value: BetaConnectorUserActor) -> Self {
        Self::UserActor(value)
    }
}

impl From<BetaConnectorApiActor> for BetaConnectorCreatedBy {
    #[inline]
    fn from(value: BetaConnectorApiActor) -> Self {
        Self::ApiActor(value)
    }
}

impl From<BetaConnectorSystemActor> for BetaConnectorCreatedBy {
    #[inline]
    fn from(value: BetaConnectorSystemActor) -> Self {
        Self::SystemActor(value)
    }
}

/// `directory` when added from a directory listing, otherwise `custom`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaConnectorInstallationSource {
    /// Wire value: `custom`.
    Custom,
    /// Wire value: `directory`.
    Directory,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaConnectorInstallationSource {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Custom => "custom",
            Self::Directory => "directory",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["custom", "directory"]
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
            "custom" => Some(Self::Custom),
            "directory" => Some(Self::Directory),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaConnectorInstallationSource {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaConnectorInstallationSource {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaConnectorInstallationSource {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaConnectorInstallationSource {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaConnectorInstallationSource {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaConnectorInstallationSource {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Who last changed the connector's own settings; null until someone has, or when the last change was
/// Anthropic's. A `user_actor`'s `name` and `email_address` follow the same rule as on `created_by`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaConnectorUpdatedBy {
    /// A member of the organization, by identity only: their user ID, name and email address.
    ///
    /// `"type": "user_actor"`
    #[wire("user_actor")]
    UserActor(BetaConnectorUserActor),
    /// The Admin API key that acted, identified by its ID.
    ///
    /// `"type": "api_actor"`
    #[wire("api_actor")]
    ApiActor(BetaConnectorApiActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaConnectorUpdatedBy {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::UserActor(_) => "user_actor",
            Self::ApiActor(_) => "api_actor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaConnectorUserActor> for BetaConnectorUpdatedBy {
    #[inline]
    fn from(value: BetaConnectorUserActor) -> Self {
        Self::UserActor(value)
    }
}

impl From<BetaConnectorApiActor> for BetaConnectorUpdatedBy {
    #[inline]
    fn from(value: BetaConnectorApiActor) -> Self {
        Self::ApiActor(value)
    }
}

/// The Admin API key that acted, identified by its ID.
///
/// On the wire: a JSON object with `"type": "api_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "api_actor")]
#[non_exhaustive]
pub struct BetaConnectorApiActor {
    /// Tagged ID of the API key (`apikey_` prefix).
    pub api_key_id: String,
    pub(crate) rest: Rest,
}

/// An automated Anthropic process, acting without a member or an API key.
///
/// On the wire: a JSON object with `"type": "system_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "system_actor")]
#[non_exhaustive]
pub struct BetaConnectorSystemActor {
    /// Which Anthropic process acted: `default-connectors`, which adds an organization's default connectors,
    /// or `connector-migration`, which turned the organization's earlier Google integrations (Gmail,
    /// Google Calendar, Google Drive) into connectors. Always set on a Connector.
    #[wire(required)]
    pub service: Option<String>,
    pub(crate) rest: Rest,
}

/// The most that members may allow for one tool, set by an owner. The `*` entry applies to tools without
/// their own entry.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaConnectorToolPolicy {
    /// The most a member may choose for the tool: `allow` (Claude calls it without asking), `ask` (the
    /// member approves each call) or `blocked` (the tool cannot be used).
    pub max_permission: BetaConnectorToolPolicyMaxPermission,
    /// The tool's name, or `*` for the connector-wide default.
    pub tool_name: String,
    pub(crate) rest: Rest,
}

/// The most a member may choose for the tool: `allow` (Claude calls it without asking), `ask` (the member
/// approves each call) or `blocked` (the tool cannot be used).
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaConnectorToolPolicyMaxPermission {
    /// Wire value: `allow`.
    Allow,
    /// Wire value: `ask`.
    Ask,
    /// Wire value: `blocked`.
    Blocked,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaConnectorToolPolicyMaxPermission {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Allow => "allow",
            Self::Ask => "ask",
            Self::Blocked => "blocked",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["allow", "ask", "blocked"]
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
            "allow" => Some(Self::Allow),
            "ask" => Some(Self::Ask),
            "blocked" => Some(Self::Blocked),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaConnectorToolPolicyMaxPermission {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaConnectorToolPolicyMaxPermission {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaConnectorToolPolicyMaxPermission {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaConnectorToolPolicyMaxPermission {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaConnectorToolPolicyMaxPermission {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaConnectorToolPolicyMaxPermission {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// A member of the organization, by identity only: their user ID, name and email address.
///
/// On the wire: a JSON object with `"type": "user_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user_actor")]
#[non_exhaustive]
pub struct BetaConnectorUserActor {
    /// The member's email address; null if the account was deleted.
    #[wire(required)]
    pub email_address: Option<String>,
    /// The member's full name; null if not set or the account was deleted.
    #[wire(required)]
    pub name: Option<String>,
    /// Tagged ID of the user (`user_` prefix).
    pub user_id: String,
    pub(crate) rest: Rest,
}

/// A connector's listing in the connector directory, embedded to identify a Connector Request, a Connector
/// Request Block or the listing a Connector was added from. Not a resource of this API.
///
/// On the wire: a JSON object with `"type": "directory_connector"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "directory_connector")]
#[non_exhaustive]
pub struct BetaDirectoryConnector {
    /// Tagged ID of the directory listing (`mcpd_` prefix). The same for every organization; distinct
    /// from the `mcpsrv_` ID an organization's enabled connector has.
    pub id: String,
    /// The listing's one-line description; null when the listing gives none, or once delisted.
    #[wire(required)]
    pub description: Option<String>,
    /// The listing's page in the connector directory on claude.ai; null when the listing has no page
    /// yet, or once delisted.
    #[wire(required)]
    pub directory_url: Option<String>,
    /// The listing's display name as members see it; when the directory no longer lists the connector,
    /// the name it last gave it, or null.
    #[wire(required)]
    pub name: Option<String>,
    /// The origin (scheme://host\[:port\]) of the server's URL, never its path or query; null when the
    /// listing has no fixed URL (none, or one chosen at enable time), or once delisted.
    #[wire(required)]
    pub url: Option<String>,
    pub(crate) rest: Rest,
}

/// Parameters for [`Connectors::retrieve`](crate::resources::beta::organization::connectors::Connectors::retrieve).
///
/// `connector_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ConnectorRetrieveParams {
    /// ID of the Connector (prefixed `mcpsrv_`).
    pub connector_id: String,
    /// For a `read:compliance_org_data` or `read:org_audit` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Connectors API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    ///
    /// Sent as the `organization_id` query parameter.
    pub organization_id: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ConnectorRetrieveParams {
    /// Creates the params from the required `connector_id`.
    #[must_use]
    pub fn new(connector_id: impl Into<String>) -> Self {
        Self {
            connector_id: connector_id.into(),
            organization_id: None,
            betas: None,
        }
    }

    /// For a `read:compliance_org_data` or `read:org_audit` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Connectors API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    #[must_use]
    pub fn organization_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.organization_id = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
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

impl IntoParams<ConnectorRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRetrieveParams> {
        ConnectorRetrieveParams::new(self)
    }
}

impl IntoParams<ConnectorRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRetrieveParams> {
        ConnectorRetrieveParams::new(self)
    }
}

impl IntoParams<ConnectorRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ConnectorRetrieveParams> {
        ConnectorRetrieveParams::new(self)
    }
}

/// Only connectors added this way: `directory` or `custom`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ConnectorListInstallationSource {
    /// Wire value: `custom`.
    Custom,
    /// Wire value: `directory`.
    Directory,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl ConnectorListInstallationSource {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Custom => "custom",
            Self::Directory => "directory",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["custom", "directory"]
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
            "custom" => Some(Self::Custom),
            "directory" => Some(Self::Directory),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ConnectorListInstallationSource {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ConnectorListInstallationSource {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ConnectorListInstallationSource {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ConnectorListInstallationSource {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ConnectorListInstallationSource {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ConnectorListInstallationSource {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(ConnectorListInstallationSource);

/// Parameters for [`Connectors::list`](crate::resources::beta::organization::connectors::Connectors::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ConnectorListParams {
    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    ///
    /// Sent as the `created_at[gt]` query parameter.
    pub created_at_gt: Option<Timestamp>,
    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    ///
    /// Sent as the `created_at[gte]` query parameter.
    pub created_at_gte: Option<Timestamp>,
    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    ///
    /// Sent as the `created_at[lt]` query parameter.
    pub created_at_lt: Option<Timestamp>,
    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    ///
    /// Sent as the `created_at[lte]` query parameter.
    pub created_at_lte: Option<Timestamp>,
    /// Only connectors added from these directory listings (prefixed `mcpd_`); at most 100\.
    ///
    /// Sent as the `directory_connector_ids[]` query parameter, once for each item.
    pub directory_connector_ids: Option<Vec<String>>,
    /// Only connectors whose `enabled` switch has this value.
    ///
    /// Sent as the `enabled` query parameter.
    pub enabled: Option<bool>,
    /// Only connectors added this way: `directory` or `custom`.
    ///
    /// Sent as the `installation_source` query parameter.
    pub installation_source: Option<ConnectorListInstallationSource>,
    /// Page size; default 20, max 100\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// For a `read:compliance_org_data` or `read:org_audit` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Connectors API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    ///
    /// Sent as the `organization_id` query parameter.
    pub organization_id: Option<String>,
    /// Opaque cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ConnectorListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    #[must_use]
    pub fn created_at_gt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gt = value.into_option();
        self
    }

    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    #[must_use]
    pub fn created_at_gte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gte = value.into_option();
        self
    }

    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    #[must_use]
    pub fn created_at_lt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lt = value.into_option();
        self
    }

    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    #[must_use]
    pub fn created_at_lte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lte = value.into_option();
        self
    }

    /// Only connectors added from these directory listings (prefixed `mcpd_`); at most 100\.
    #[must_use]
    pub fn directory_connector_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.directory_connector_ids = value.into_option();
        self
    }

    /// Only connectors whose `enabled` switch has this value.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.enabled = value.into_option();
        self
    }

    /// Only connectors added this way: `directory` or `custom`.
    #[must_use]
    pub fn installation_source(
        mut self,
        value: impl crate::IntoOption<ConnectorListInstallationSource>,
    ) -> Self {
        self.installation_source = value.into_option();
        self
    }

    /// Page size; default 20, max 100\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// For a `read:compliance_org_data` or `read:org_audit` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Connectors API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    #[must_use]
    pub fn organization_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.organization_id = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`directory_connector_ids`](field@Self::directory_connector_ids).
    #[must_use]
    pub fn add_directory_connector_id(mut self, value: impl Into<String>) -> Self {
        self.directory_connector_ids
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

impl ConnectorRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/connectors/{}",
            crate::dispatch::path_segment("connector_id", &self.connector_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.connectors.retrieve",
                    "/v1/organizations/connectors/{connector_id}",
                )
                .query(&["organization_id"])
                .path_ids(&["anthropic.organization.connector.id"])
            },
            http::Method::GET,
            path,
        )
        .query("organization_id", &self.organization_id)
        .list_header("anthropic-beta", &self.betas, "ce-connectors-2026-09-16")
        .qualifiers(&[("beta", "true")]))
    }
}

impl ConnectorListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.connectors.list",
                    "/v1/organizations/connectors",
                )
                .query(&[
                    "created_at[gt]",
                    "created_at[gte]",
                    "created_at[lt]",
                    "created_at[lte]",
                    "directory_connector_ids",
                    "enabled",
                    "installation_source",
                    "limit",
                    "organization_id",
                    "page",
                ])
            },
            http::Method::GET,
            "/v1/organizations/connectors",
        )
        .query("created_at[gt]", &self.created_at_gt)
        .query("created_at[gte]", &self.created_at_gte)
        .query("created_at[lt]", &self.created_at_lt)
        .query("created_at[lte]", &self.created_at_lte)
        .query("directory_connector_ids", &self.directory_connector_ids)
        .query("enabled", &self.enabled)
        .query("installation_source", &self.installation_source)
        .query("limit", &self.limit)
        .query("organization_id", &self.organization_id)
        .query("page", &self.page)
        .list_header("anthropic-beta", &self.betas, "ce-connectors-2026-09-16")
        .qualifiers(&[("beta", "true")])
    }
}

#[doc(no_inline)]
pub use crate::types::beta::BetaConnectorPreviouslyRemovedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaConnectorRequiresSetupErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaConnectorRequiresSetupErrorDetailsSetup;

#[doc(no_inline)]
pub use crate::types::beta::BetaConnectorUnavailableErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaTooManyConnectorsErrorDetails;
