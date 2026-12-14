// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant},
    wire::Rest,
};

/// Returned by [`ApiKeys::retrieve`] and [`ApiKeys::update`].
///
/// Also the item type of pages returned by [`ApiKeys::list`].
///
/// On the wire: a JSON object with `"type": "api_key"`.
///
/// [`ApiKeys::retrieve`]: crate::resources::beta::organization::api_keys::ApiKeys::retrieve
/// [`ApiKeys::update`]: crate::resources::beta::organization::api_keys::ApiKeys::update
/// [`ApiKeys::list`]: crate::resources::beta::organization::api_keys::ApiKeys::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "api_key")]
#[non_exhaustive]
pub struct BetaApiKey {
    /// ID of the API key.
    pub id: String,
    /// RFC 3339 datetime string indicating when the API Key was created.
    pub created_at: Timestamp,
    /// The ID and type of the actor that created the API key, or `null` when the creator is not recorded
    /// (legacy, workload-identity-federated, or system-created keys).
    #[wire(required, lazy)]
    pub created_by: Option<BetaApiKeyCreatedBy>,
    /// RFC 3339 datetime string indicating when the API Key expires, or `null` if it never expires.
    #[wire(required)]
    pub expires_at: Option<Timestamp>,
    /// Type of the API key.
    ///
    /// - `"user"` or `"service_account"`: acts as the user or service account in `principal`.
    /// - `"legacy_workspace"`: has a Workspace and no `principal`.
    /// - `"legacy_admin"`: an Admin API key, which has no Workspace and no `principal`.
    ///
    /// No type will ever need more data, because `principal` and `scope` hold it.
    pub key_type: BetaApiKeyType,
    /// Name of the API key.
    pub name: String,
    /// Partially redacted hint for the API key.
    #[wire(required)]
    pub partial_key_hint: Option<String>,
    /// The principal the API key acts as (a User or a Service Account), or `null` if the API key is
    /// not bound to a principal.
    #[wire(required, lazy)]
    pub principal: Option<BetaApiKeyPrincipal>,
    /// Where the API key belongs: its Workspace (`{"type": "workspace", "workspace_id": "wrkspc_..."}`,
    /// with the Workspace's real ID even when it is the organization's default Workspace), or the organization
    /// (`{"type": "organization"}`) for an Admin API key or a principal-bound API key that has no Workspace.
    #[wire(lazy)]
    pub scope: BetaApiKeyScope,
    /// Status of the API key.
    pub status: BetaApiKeyStatus,
    pub(crate) rest: Rest,
}

impl BetaApiKey {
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

/// The principal the API key acts as (a User or a Service Account), or `null` if the API key is not bound
/// to a principal.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaApiKeyPrincipal {
    /// `"type": "user_actor"`
    #[wire("user_actor")]
    UserActor(BetaApiKeyUserActor),
    /// `"type": "service_account_actor"`
    #[wire("service_account_actor")]
    ServiceAccountActor(BetaApiKeyServiceAccountActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaApiKeyPrincipal {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::UserActor(_) => "user_actor",
            Self::ServiceAccountActor(_) => "service_account_actor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaApiKeyUserActor> for BetaApiKeyPrincipal {
    #[inline]
    fn from(value: BetaApiKeyUserActor) -> Self {
        Self::UserActor(value)
    }
}

impl From<BetaApiKeyServiceAccountActor> for BetaApiKeyPrincipal {
    #[inline]
    fn from(value: BetaApiKeyServiceAccountActor) -> Self {
        Self::ServiceAccountActor(value)
    }
}

/// Where the API key belongs: its Workspace (`{"type": "workspace", "workspace_id": "wrkspc_..."}`,
/// with the Workspace's real ID even when it is the organization's default Workspace), or the organization
/// (`{"type": "organization"}`) for an Admin API key or a principal-bound API key that has no Workspace.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaApiKeyScope {
    /// `"type": "organization"`
    #[wire("organization")]
    Organization(BetaApiKeyOrganizationScope),
    /// `"type": "workspace"`
    #[wire("workspace")]
    Workspace(BetaApiKeyWorkspaceScope),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaApiKeyScope {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Organization(_) => "organization",
            Self::Workspace(_) => "workspace",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaApiKeyOrganizationScope> for BetaApiKeyScope {
    #[inline]
    fn from(value: BetaApiKeyOrganizationScope) -> Self {
        Self::Organization(value)
    }
}

impl From<BetaApiKeyWorkspaceScope> for BetaApiKeyScope {
    #[inline]
    fn from(value: BetaApiKeyWorkspaceScope) -> Self {
        Self::Workspace(value)
    }
}

/// Status of the API key.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaApiKeyStatus {
    /// Wire value: `active`.
    Active,
    /// Wire value: `archived`.
    Archived,
    /// Wire value: `expired`.
    Expired,
    /// Wire value: `inactive`.
    Inactive,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaApiKeyStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
            Self::Expired => "expired",
            Self::Inactive => "inactive",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["active", "archived", "expired", "inactive"]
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
            "active" => Some(Self::Active),
            "archived" => Some(Self::Archived),
            "expired" => Some(Self::Expired),
            "inactive" => Some(Self::Inactive),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaApiKeyStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaApiKeyStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaApiKeyStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaApiKeyStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaApiKeyStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaApiKeyStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The type of the [`BetaApiKey::created_by`] field.
///
/// [`BetaApiKey::created_by`]: field@crate::types::beta::organization::api_keys::BetaApiKey::created_by
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaApiKeyCreatedBy {
    /// ID of the actor that created the object.
    pub id: String,
    /// Type of the actor that created the object.
    #[wire(rename = "type")]
    pub creator_type: BetaApiKeyCreatedByType,
    pub(crate) rest: Rest,
}

/// Type of the actor that created the object.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaApiKeyCreatedByType {
    /// Wire value: `service_account`.
    ServiceAccount,
    /// Wire value: `user`.
    User,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaApiKeyCreatedByType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ServiceAccount => "service_account",
            Self::User => "user",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["service_account", "user"]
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
            "service_account" => Some(Self::ServiceAccount),
            "user" => Some(Self::User),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaApiKeyCreatedByType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaApiKeyCreatedByType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaApiKeyCreatedByType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaApiKeyCreatedByType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaApiKeyCreatedByType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaApiKeyCreatedByType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaApiKeyScope::Organization`] variant.
///
/// On the wire: a JSON object with `"type": "organization"`.
///
/// [`BetaApiKeyScope::Organization`]: variant@crate::types::beta::organization::api_keys::BetaApiKeyScope::Organization
#[derive(Clone, Object)]
#[wire(reply, tag = "organization")]
#[non_exhaustive]
pub struct BetaApiKeyOrganizationScope {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaApiKeyPrincipal::ServiceAccountActor`] variant.
///
/// On the wire: a JSON object with `"type": "service_account_actor"`.
///
/// [`BetaApiKeyPrincipal::ServiceAccountActor`]: variant@crate::types::beta::organization::api_keys::BetaApiKeyPrincipal::ServiceAccountActor
#[derive(Clone, Object)]
#[wire(reply, tag = "service_account_actor")]
#[non_exhaustive]
pub struct BetaApiKeyServiceAccountActor {
    /// ID of the Service Account the API key acts as.
    pub service_account_id: String,
    pub(crate) rest: Rest,
}

/// Type of an API key.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaApiKeyType {
    /// An Admin API key, which has no Workspace and no `principal`.
    ///
    /// Wire value: `legacy_admin`.
    LegacyAdmin,
    /// Has a Workspace and no `principal`.
    ///
    /// Wire value: `legacy_workspace`.
    LegacyWorkspace,
    /// Wire value: `service_account`.
    ServiceAccount,
    /// Wire value: `user`.
    User,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaApiKeyType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::LegacyAdmin => "legacy_admin",
            Self::LegacyWorkspace => "legacy_workspace",
            Self::ServiceAccount => "service_account",
            Self::User => "user",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "legacy_admin",
            "legacy_workspace",
            "service_account",
            "user",
        ]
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
            "legacy_admin" => Some(Self::LegacyAdmin),
            "legacy_workspace" => Some(Self::LegacyWorkspace),
            "service_account" => Some(Self::ServiceAccount),
            "user" => Some(Self::User),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaApiKeyType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaApiKeyType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaApiKeyType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaApiKeyType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaApiKeyType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaApiKeyType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaApiKeyPrincipal::UserActor`] variant.
///
/// On the wire: a JSON object with `"type": "user_actor"`.
///
/// [`BetaApiKeyPrincipal::UserActor`]: variant@crate::types::beta::organization::api_keys::BetaApiKeyPrincipal::UserActor
#[derive(Clone, Object)]
#[wire(reply, tag = "user_actor")]
#[non_exhaustive]
pub struct BetaApiKeyUserActor {
    /// ID of the User the API key acts as.
    pub user_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaApiKeyScope::Workspace`] variant.
///
/// On the wire: a JSON object with `"type": "workspace"`.
///
/// [`BetaApiKeyScope::Workspace`]: variant@crate::types::beta::organization::api_keys::BetaApiKeyScope::Workspace
#[derive(Clone, Object)]
#[wire(reply, tag = "workspace")]
#[non_exhaustive]
pub struct BetaApiKeyWorkspaceScope {
    /// ID of the Workspace the API key belongs to, including when it is the organization's default Workspace.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// A deleted Admin API key.
///
/// On the wire: a JSON object with `"type": "api_key_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "api_key_deleted")]
#[non_exhaustive]
pub struct BetaDeletedApiKey {
    /// ID of the deleted API key.
    pub api_key_id: String,
    pub(crate) rest: Rest,
}

impl BetaDeletedApiKey {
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

/// Parameters for [`ApiKeys::retrieve`](crate::resources::beta::organization::api_keys::ApiKeys::retrieve).
///
/// `api_key_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. This
/// struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ApiKeyRetrieveParams {
    /// ID of the API key.
    pub api_key_id: String,
}

impl ApiKeyRetrieveParams {
    /// Creates the params from the required `api_key_id`.
    #[must_use]
    pub fn new(api_key_id: impl Into<String>) -> Self {
        Self {
            api_key_id: api_key_id.into(),
        }
    }
}

impl IntoParams<ApiKeyRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ApiKeyRetrieveParams> {
        ApiKeyRetrieveParams::new(self)
    }
}

impl IntoParams<ApiKeyRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ApiKeyRetrieveParams> {
        ApiKeyRetrieveParams::new(self)
    }
}

impl IntoParams<ApiKeyRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ApiKeyRetrieveParams> {
        ApiKeyRetrieveParams::new(self)
    }
}

/// Status of the API key.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ApiKeyUpdateStatus {
    /// Wire value: `active`.
    Active,
    /// Wire value: `archived`.
    Archived,
    /// Wire value: `inactive`.
    Inactive,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl ApiKeyUpdateStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
            Self::Inactive => "inactive",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["active", "archived", "inactive"]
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
            "active" => Some(Self::Active),
            "archived" => Some(Self::Archived),
            "inactive" => Some(Self::Inactive),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ApiKeyUpdateStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ApiKeyUpdateStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ApiKeyUpdateStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ApiKeyUpdateStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ApiKeyUpdateStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ApiKeyUpdateStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<ApiKeyUpdateStatus>> From<T> for Nullable<ApiKeyUpdateStatus> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Parameters for [`ApiKeys::update`](crate::resources::beta::organization::api_keys::ApiKeys::update).
///
/// `api_key_id` is the only required value, so the method also accepts it alone: `update("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct ApiKeyUpdateParams {
    /// ID of the API key.
    #[wire(beside)]
    pub api_key_id: String,
    /// Name of the API key.
    pub name: Nullable<String>,
    /// Status of the API key.
    pub status: Nullable<ApiKeyUpdateStatus>,
    pub(crate) rest: Rest,
}

impl ApiKeyUpdateParams {
    /// Creates the params from the required `api_key_id`.
    #[must_use]
    pub fn new(api_key_id: impl Into<String>) -> Self {
        Self {
            api_key_id: api_key_id.into(),
            name: Nullable::Unset,
            status: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Name of the API key.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.name = value.into();
        self
    }

    /// Status of the API key.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn status(mut self, value: impl crate::IntoNullable<ApiKeyUpdateStatus>) -> Self {
        self.status = value.into();
        self
    }
}

impl IntoParams<ApiKeyUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ApiKeyUpdateParams> {
        ApiKeyUpdateParams::new(self)
    }
}

impl IntoParams<ApiKeyUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ApiKeyUpdateParams> {
        ApiKeyUpdateParams::new(self)
    }
}

impl IntoParams<ApiKeyUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ApiKeyUpdateParams> {
        ApiKeyUpdateParams::new(self)
    }
}

/// Filter by API key status.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ApiKeyListStatus {
    /// Wire value: `active`.
    Active,
    /// Wire value: `archived`.
    Archived,
    /// Wire value: `expired`.
    Expired,
    /// Wire value: `inactive`.
    Inactive,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl ApiKeyListStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
            Self::Expired => "expired",
            Self::Inactive => "inactive",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["active", "archived", "expired", "inactive"]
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
            "active" => Some(Self::Active),
            "archived" => Some(Self::Archived),
            "expired" => Some(Self::Expired),
            "inactive" => Some(Self::Inactive),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ApiKeyListStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ApiKeyListStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ApiKeyListStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ApiKeyListStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ApiKeyListStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ApiKeyListStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(ApiKeyListStatus);

/// Parameters for [`ApiKeys::list`](crate::resources::beta::organization::api_keys::ApiKeys::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ApiKeyListParams {
    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately after this object.
    ///
    /// Sent as the `after_id` query parameter.
    pub after_id: Option<String>,
    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately before this object.
    ///
    /// Sent as the `before_id` query parameter.
    pub before_id: Option<String>,
    /// Filter by the ID of the User who created the object.
    ///
    /// Sent as the `created_by_user_id` query parameter.
    pub created_by_user_id: Option<String>,
    /// Filter by type of API key. Admin API keys are listed only if you ask for them.
    ///
    /// Sent as the `key_types[]` query parameter, once for each item.
    pub key_types: Option<Vec<BetaApiKeyType>>,
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `1000`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Filter by the ID of the user or service account that the API key acts as. An empty value matches
    /// the API keys that act as neither.
    ///
    /// Sent as the `principal_ids[]` query parameter, once for each item.
    pub principal_ids: Option<Vec<String>>,
    /// Filter by API key status.
    ///
    /// Sent as the `status` query parameter.
    pub status: Option<ApiKeyListStatus>,
    /// Filter by Workspace ID.
    ///
    /// Sent as the `workspace_id` query parameter.
    pub workspace_id: Option<String>,
}

impl ApiKeyListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately after this object.
    #[must_use]
    pub fn after_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.after_id = value.into_option();
        self
    }

    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately before this object.
    #[must_use]
    pub fn before_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.before_id = value.into_option();
        self
    }

    /// Filter by the ID of the User who created the object.
    #[must_use]
    pub fn created_by_user_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.created_by_user_id = value.into_option();
        self
    }

    /// Filter by type of API key. Admin API keys are listed only if you ask for them.
    #[must_use]
    pub fn key_types(mut self, value: impl crate::IntoOption<Vec<BetaApiKeyType>>) -> Self {
        self.key_types = value.into_option();
        self
    }

    /// Number of items to return per page.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Filter by the ID of the user or service account that the API key acts as. An empty value matches
    /// the API keys that act as neither.
    #[must_use]
    pub fn principal_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.principal_ids = value.into_option();
        self
    }

    /// Filter by API key status.
    #[must_use]
    pub fn status(mut self, value: impl crate::IntoOption<ApiKeyListStatus>) -> Self {
        self.status = value.into_option();
        self
    }

    /// Filter by Workspace ID.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`key_types`](field@Self::key_types).
    #[must_use]
    pub fn add_key_type(mut self, value: impl Into<BetaApiKeyType>) -> Self {
        self.key_types.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`principal_ids`](field@Self::principal_ids).
    #[must_use]
    pub fn add_principal_id(mut self, value: impl Into<String>) -> Self {
        self.principal_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }
}

/// Parameters for [`ApiKeys::delete`](crate::resources::beta::organization::api_keys::ApiKeys::delete).
///
/// `api_key_id` is the only required value, so the method also accepts it alone: `delete("…")`. This
/// struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ApiKeyDeleteParams {
    /// ID of the API key.
    pub api_key_id: String,
}

impl ApiKeyDeleteParams {
    /// Creates the params from the required `api_key_id`.
    #[must_use]
    pub fn new(api_key_id: impl Into<String>) -> Self {
        Self {
            api_key_id: api_key_id.into(),
        }
    }
}

impl IntoParams<ApiKeyDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ApiKeyDeleteParams> {
        ApiKeyDeleteParams::new(self)
    }
}

impl IntoParams<ApiKeyDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ApiKeyDeleteParams> {
        ApiKeyDeleteParams::new(self)
    }
}

impl IntoParams<ApiKeyDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ApiKeyDeleteParams> {
        ApiKeyDeleteParams::new(self)
    }
}

impl ApiKeyRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/api_keys/{}",
            crate::dispatch::path_segment("api_key_id", &self.api_key_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.api_keys.retrieve",
                    "/v1/organizations/api_keys/{api_key_id}",
                )
                .path_ids(&["anthropic.organization.api_key.id"])
            },
            http::Method::GET,
            path,
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl ApiKeyUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/api_keys/{}",
            crate::dispatch::path_segment("api_key_id", &self.api_key_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.api_keys.update",
                    "/v1/organizations/api_keys/{api_key_id}",
                )
                .path_ids(&["anthropic.organization.api_key.id"])
            },
            http::Method::POST,
            path,
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl ApiKeyListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.api_keys.list",
                    "/v1/organizations/api_keys",
                )
                .query(&[
                    "after_id",
                    "before_id",
                    "created_by_user_id",
                    "key_types",
                    "limit",
                    "principal_ids",
                    "status",
                    "workspace_id",
                ])
            },
            http::Method::GET,
            "/v1/organizations/api_keys",
        )
        .query("after_id", &self.after_id)
        .query("before_id", &self.before_id)
        .query("created_by_user_id", &self.created_by_user_id)
        .query("key_types", &self.key_types)
        .query("limit", &self.limit)
        .query("principal_ids", &self.principal_ids)
        .query("status", &self.status)
        .query("workspace_id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
    }
}

impl ApiKeyDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/api_keys/{}",
            crate::dispatch::path_segment("api_key_id", &self.api_key_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.api_keys.delete",
                    "/v1/organizations/api_keys/{api_key_id}",
                )
                .path_ids(&["anthropic.organization.api_key.id"])
            },
            http::Method::DELETE,
            path,
        )
        .qualifiers(&[("beta", "true")]))
    }
}
