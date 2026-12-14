// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, collections::BTreeMap};

use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant},
    wire::Rest,
};

/// Params and responses of `client.organization().workspaces().members()`.
///
/// - [`retrieve`](crate::resources::organization::workspaces::members::Members::retrieve) takes [`MemberRetrieveParams`](crate::types::organization::workspaces::members::MemberRetrieveParams) and returns [`WorkspaceMember`](crate::types::organization::workspaces::WorkspaceMember).
/// - [`update`](crate::resources::organization::workspaces::members::Members::update) takes [`MemberUpdateParams`](crate::types::organization::workspaces::members::MemberUpdateParams) and returns [`WorkspaceMember`](crate::types::organization::workspaces::WorkspaceMember).
/// - [`list`](crate::resources::organization::workspaces::members::Members::list) takes [`MemberListParams`](crate::types::organization::workspaces::members::MemberListParams) and returns pages of [`WorkspaceMember`](crate::types::organization::workspaces::WorkspaceMember).
/// - [`add`](crate::resources::organization::workspaces::members::Members::add) takes [`MemberAddParams`](crate::types::organization::workspaces::members::MemberAddParams) and returns [`WorkspaceMember`](crate::types::organization::workspaces::WorkspaceMember).
/// - [`remove`](crate::resources::organization::workspaces::members::Members::remove) takes [`MemberRemoveParams`](crate::types::organization::workspaces::members::MemberRemoveParams) and returns [`MemberRemoveResponse`](crate::types::organization::workspaces::members::MemberRemoveResponse).
pub mod members;
/// Params and responses of `client.organization().workspaces().rate_limits()`.
///
/// - [`update`](crate::resources::organization::workspaces::rate_limits::RateLimits::update) takes [`RateLimitUpdateParams`](crate::types::organization::workspaces::rate_limits::RateLimitUpdateParams) and returns [`WorkspaceRateLimit`](crate::types::organization::workspaces::rate_limits::WorkspaceRateLimit).
/// - [`list`](crate::resources::organization::workspaces::rate_limits::RateLimits::list) takes [`RateLimitListParams`](crate::types::organization::workspaces::rate_limits::RateLimitListParams) and returns pages of [`WorkspaceRateLimit`](crate::types::organization::workspaces::rate_limits::WorkspaceRateLimit).
pub mod rate_limits;
/// Params and responses of `client.organization().workspaces().service_accounts()`.
///
/// - [`retrieve`](crate::resources::organization::workspaces::service_accounts::ServiceAccounts::retrieve) takes [`ServiceAccountRetrieveParams`](crate::types::organization::workspaces::service_accounts::ServiceAccountRetrieveParams) and returns [`ServiceAccountWorkspaceMember`](crate::types::organization::service_accounts::ServiceAccountWorkspaceMember).
/// - [`update`](crate::resources::organization::workspaces::service_accounts::ServiceAccounts::update) takes [`ServiceAccountUpdateParams`](crate::types::organization::workspaces::service_accounts::ServiceAccountUpdateParams) and returns [`ServiceAccountWorkspaceMember`](crate::types::organization::service_accounts::ServiceAccountWorkspaceMember).
/// - [`list`](crate::resources::organization::workspaces::service_accounts::ServiceAccounts::list) takes [`ServiceAccountListParams`](crate::types::organization::workspaces::service_accounts::ServiceAccountListParams) and returns pages of [`ServiceAccountWorkspaceMember`](crate::types::organization::service_accounts::ServiceAccountWorkspaceMember).
/// - [`add`](crate::resources::organization::workspaces::service_accounts::ServiceAccounts::add) takes [`ServiceAccountAddParams`](crate::types::organization::workspaces::service_accounts::ServiceAccountAddParams) and returns [`ServiceAccountWorkspaceMember`](crate::types::organization::service_accounts::ServiceAccountWorkspaceMember).
/// - [`remove`](crate::resources::organization::workspaces::service_accounts::ServiceAccounts::remove) takes [`ServiceAccountRemoveParams`](crate::types::organization::workspaces::service_accounts::ServiceAccountRemoveParams) and returns [`ServiceAccountRemoveResponse`](crate::types::organization::workspaces::service_accounts::ServiceAccountRemoveResponse).
pub mod service_accounts;

/// The element type carried by the [`DataResidencyCreateConfigAllowedInferenceGeos::Geos`], [`DataResidencyUpdateConfigAllowedInferenceGeos::Geos`],
/// and [`DataResidencyAllowedInferenceGeos::Geos`] variants.
///
/// [`DataResidencyCreateConfigAllowedInferenceGeos::Geos`]: variant@crate::types::organization::workspaces::DataResidencyCreateConfigAllowedInferenceGeos::Geos
/// [`DataResidencyAllowedInferenceGeos::Geos`]: variant@crate::types::organization::workspaces::DataResidencyAllowedInferenceGeos::Geos
/// [`DataResidencyUpdateConfigAllowedInferenceGeos::Geos`]: variant@crate::types::organization::workspaces::DataResidencyUpdateConfigAllowedInferenceGeos::Geos
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum AllowedInferenceGeo {
    /// Wire value: `global`.
    Global,
    /// Wire value: `us`.
    Us,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl AllowedInferenceGeo {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Global => "global",
            Self::Us => "us",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["global", "us"]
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
            "global" => Some(Self::Global),
            "us" => Some(Self::Us),
            _ => None,
        }
    }
}

impl TryFrom<&str> for AllowedInferenceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for AllowedInferenceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for AllowedInferenceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for AllowedInferenceGeo {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for AllowedInferenceGeo {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for AllowedInferenceGeo {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The type of the [`Workspace::data_residency`] field.
///
/// [`Workspace::data_residency`]: field@crate::types::organization::workspaces::Workspace::data_residency
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct DataResidency {
    /// Permitted inference geo values. 'unrestricted' means all geos are allowed.
    #[wire(lazy)]
    pub allowed_inference_geos: DataResidencyAllowedInferenceGeos,
    /// Default inference geo applied when requests omit the parameter.
    pub default_inference_geo: InferenceGeo,
    /// Geographic region for workspace data storage. Immutable after creation.
    pub workspace_geo: WorkspaceGeo,
    pub(crate) rest: Rest,
}

/// Permitted inference geo values. 'unrestricted' means all geos are allowed.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum DataResidencyAllowedInferenceGeos {
    /// A JSON array.
    Geos(Vec<AllowedInferenceGeo>),
    /// Wire value: `unrestricted`.
    #[wire("unrestricted")]
    Unrestricted,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl From<Vec<AllowedInferenceGeo>> for DataResidencyAllowedInferenceGeos {
    #[inline]
    fn from(value: Vec<AllowedInferenceGeo>) -> Self {
        Self::Geos(value)
    }
}

/// The `data_residency` parameter of [`WorkspaceCreateParams`].
///
/// [`WorkspaceCreateParams`]: crate::types::organization::workspaces::WorkspaceCreateParams
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct DataResidencyCreateConfig {
    /// Permitted inference geo values. Defaults to 'unrestricted' if omitted, which allows all geos.
    /// Use the string 'unrestricted' to allow all geos, or a list of specific geos.
    pub allowed_inference_geos: Nullable<DataResidencyCreateConfigAllowedInferenceGeos>,
    /// Default inference geo applied when requests omit the parameter. Defaults to 'global' if omitted.
    /// Must be a member of `allowed_inference_geos` unless `allowed_inference_geos` is `"unrestricted"`.
    pub default_inference_geo: Nullable<InferenceGeo>,
    /// Geographic region for workspace data storage. Immutable after creation. Defaults to 'us' if omitted.
    pub workspace_geo: Nullable<WorkspaceGeo>,
    pub(crate) rest: Rest,
}

impl DataResidencyCreateConfig {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Permitted inference geo values. Defaults to 'unrestricted' if omitted, which allows all geos.
    /// Use the string 'unrestricted' to allow all geos, or a list of specific geos.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn allowed_inference_geos(
        mut self,
        value: impl crate::IntoNullable<DataResidencyCreateConfigAllowedInferenceGeos>,
    ) -> Self {
        self.allowed_inference_geos = value.into();
        self
    }

    /// Default inference geo applied when requests omit the parameter. Defaults to 'global' if omitted.
    /// Must be a member of `allowed_inference_geos` unless `allowed_inference_geos` is `"unrestricted"`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn default_inference_geo(mut self, value: impl crate::IntoNullable<InferenceGeo>) -> Self {
        self.default_inference_geo = value.into();
        self
    }

    /// Geographic region for workspace data storage. Immutable after creation. Defaults to 'us' if omitted.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn workspace_geo(mut self, value: impl crate::IntoNullable<WorkspaceGeo>) -> Self {
        self.workspace_geo = value.into();
        self
    }
}

impl<T: Into<DataResidencyCreateConfig>> From<T> for Nullable<DataResidencyCreateConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Permitted inference geo values. Defaults to 'unrestricted' if omitted, which allows all geos. Use
/// the string 'unrestricted' to allow all geos, or a list of specific geos.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum DataResidencyCreateConfigAllowedInferenceGeos {
    /// A JSON array.
    Geos(Vec<AllowedInferenceGeo>),
    /// Wire value: `unrestricted`.
    #[wire("unrestricted")]
    Unrestricted,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl DataResidencyCreateConfigAllowedInferenceGeos {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }
}

impl From<Vec<AllowedInferenceGeo>> for DataResidencyCreateConfigAllowedInferenceGeos {
    #[inline]
    fn from(value: Vec<AllowedInferenceGeo>) -> Self {
        Self::Geos(value)
    }
}

impl TryFrom<serde_json::Value> for DataResidencyCreateConfigAllowedInferenceGeos {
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

impl<T: Into<AllowedInferenceGeo>, const N: usize> From<[T; N]>
    for DataResidencyCreateConfigAllowedInferenceGeos
{
    fn from(values: [T; N]) -> Self {
        Self::Geos(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<DataResidencyCreateConfigAllowedInferenceGeos>> From<T>
    for Nullable<DataResidencyCreateConfigAllowedInferenceGeos>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The `data_residency` parameter of [`WorkspaceUpdateParams`].
///
/// [`WorkspaceUpdateParams`]: crate::types::organization::workspaces::WorkspaceUpdateParams
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct DataResidencyUpdateConfig {
    /// Permitted inference geo values. Use 'unrestricted' to allow all geos, or a list of specific geos.
    pub allowed_inference_geos: Nullable<DataResidencyUpdateConfigAllowedInferenceGeos>,
    /// Default inference geo applied when requests omit the parameter. Must be a member of `allowed_inference_geos`
    /// unless `allowed_inference_geos` is `"unrestricted"`.
    pub default_inference_geo: Nullable<InferenceGeo>,
    pub(crate) rest: Rest,
}

impl DataResidencyUpdateConfig {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Permitted inference geo values. Use 'unrestricted' to allow all geos, or a list of specific geos.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn allowed_inference_geos(
        mut self,
        value: impl crate::IntoNullable<DataResidencyUpdateConfigAllowedInferenceGeos>,
    ) -> Self {
        self.allowed_inference_geos = value.into();
        self
    }

    /// Default inference geo applied when requests omit the parameter. Must be a member of `allowed_inference_geos`
    /// unless `allowed_inference_geos` is `"unrestricted"`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn default_inference_geo(mut self, value: impl crate::IntoNullable<InferenceGeo>) -> Self {
        self.default_inference_geo = value.into();
        self
    }
}

impl<T: Into<DataResidencyUpdateConfig>> From<T> for Nullable<DataResidencyUpdateConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Permitted inference geo values. Use 'unrestricted' to allow all geos, or a list of specific geos.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum DataResidencyUpdateConfigAllowedInferenceGeos {
    /// A JSON array.
    Geos(Vec<AllowedInferenceGeo>),
    /// Wire value: `unrestricted`.
    #[wire("unrestricted")]
    Unrestricted,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl DataResidencyUpdateConfigAllowedInferenceGeos {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }
}

impl From<Vec<AllowedInferenceGeo>> for DataResidencyUpdateConfigAllowedInferenceGeos {
    #[inline]
    fn from(value: Vec<AllowedInferenceGeo>) -> Self {
        Self::Geos(value)
    }
}

impl TryFrom<serde_json::Value> for DataResidencyUpdateConfigAllowedInferenceGeos {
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

impl<T: Into<AllowedInferenceGeo>, const N: usize> From<[T; N]>
    for DataResidencyUpdateConfigAllowedInferenceGeos
{
    fn from(values: [T; N]) -> Self {
        Self::Geos(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<DataResidencyUpdateConfigAllowedInferenceGeos>> From<T>
    for Nullable<DataResidencyUpdateConfigAllowedInferenceGeos>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The type of the [`DataResidencyCreateConfig::default_inference_geo`], [`DataResidencyUpdateConfig::default_inference_geo`],
/// and [`DataResidency::default_inference_geo`] fields.
///
/// [`DataResidencyCreateConfig::default_inference_geo`]: field@crate::types::organization::workspaces::DataResidencyCreateConfig::default_inference_geo
/// [`DataResidency::default_inference_geo`]: field@crate::types::organization::workspaces::DataResidency::default_inference_geo
/// [`DataResidencyUpdateConfig::default_inference_geo`]: field@crate::types::organization::workspaces::DataResidencyUpdateConfig::default_inference_geo
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum InferenceGeo {
    /// Wire value: `global`.
    Global,
    /// Wire value: `us`.
    Us,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl InferenceGeo {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Global => "global",
            Self::Us => "us",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["global", "us"]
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
            "global" => Some(Self::Global),
            "us" => Some(Self::Us),
            _ => None,
        }
    }
}

impl TryFrom<&str> for InferenceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for InferenceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for InferenceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for InferenceGeo {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for InferenceGeo {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for InferenceGeo {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<InferenceGeo>> From<T> for Nullable<InferenceGeo> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The `workspace_role` parameter of [`WorkspaceAddParams`], [`MemberAddParams`], and 2 other params structs.
///
/// [`WorkspaceAddParams`]: crate::types::organization::service_accounts::workspaces::WorkspaceAddParams
/// [`MemberAddParams`]: crate::types::organization::workspaces::members::MemberAddParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum NoBillingWorkspaceRole {
    /// Wire value: `workspace_admin`.
    WorkspaceAdmin,
    /// Wire value: `workspace_developer`.
    WorkspaceDeveloper,
    /// Wire value: `workspace_restricted_developer`.
    WorkspaceRestrictedDeveloper,
    /// Wire value: `workspace_user`.
    WorkspaceUser,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl NoBillingWorkspaceRole {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::WorkspaceAdmin => "workspace_admin",
            Self::WorkspaceDeveloper => "workspace_developer",
            Self::WorkspaceRestrictedDeveloper => "workspace_restricted_developer",
            Self::WorkspaceUser => "workspace_user",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "workspace_admin",
            "workspace_developer",
            "workspace_restricted_developer",
            "workspace_user",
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
            "workspace_admin" => Some(Self::WorkspaceAdmin),
            "workspace_developer" => Some(Self::WorkspaceDeveloper),
            "workspace_restricted_developer" => Some(Self::WorkspaceRestrictedDeveloper),
            "workspace_user" => Some(Self::WorkspaceUser),
            _ => None,
        }
    }
}

impl TryFrom<&str> for NoBillingWorkspaceRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for NoBillingWorkspaceRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for NoBillingWorkspaceRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for NoBillingWorkspaceRole {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for NoBillingWorkspaceRole {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for NoBillingWorkspaceRole {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Returned by [`Workspaces::create`], [`Workspaces::retrieve`], and 2 other methods.
///
/// Also the item type of pages returned by [`Workspaces::list`].
///
/// On the wire: a JSON object with `"type": "workspace"`.
///
/// [`Workspaces::create`]: crate::resources::organization::workspaces::Workspaces::create
/// [`Workspaces::retrieve`]: crate::resources::organization::workspaces::Workspaces::retrieve
/// [`Workspaces::list`]: crate::resources::organization::workspaces::Workspaces::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "workspace")]
#[non_exhaustive]
pub struct Workspace {
    /// ID of the Workspace.
    pub id: String,
    /// RFC 3339 datetime string indicating when the Workspace was archived, or `null` if the Workspace
    /// is not archived.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// Identifier for this Workspace's encryption compartment. When you configure an AWS KMS customer-managed
    /// encryption key (CMEK) that isn't bound to a user profile, reference this value in your KMS key-policy
    /// condition so the key is scoped to this compartment. On GCP and Azure, Anthropic enforces the
    /// compartment binding automatically; you do not need to reference this value in your key configuration.
    /// See the CMEK integration guide for the required key configuration; unless your organization is
    /// on Claude Platform on AWS, it includes a separate value used during key validation. On Claude
    /// Platform on AWS there is no separate validation value: your organization's own key is validated
    /// against this Workspace's own value when it is attached, so if its key policy uses the compartment
    /// condition, add this value to it before attaching the key.
    pub compartment_id: String,
    /// RFC 3339 datetime string indicating when the Workspace was created.
    pub created_at: Timestamp,
    /// Data residency configuration.
    #[wire(lazy)]
    pub data_residency: DataResidency,
    /// Hex color code representing the Workspace in the Anthropic Console.
    pub display_color: String,
    /// ID of the customer-managed encryption key (CMEK) configuration to use for this Workspace. Setting
    /// this field requires CMEK to be enabled for your organization. When set, data stored for this
    /// Workspace is encrypted with the referenced key. Create key configurations with the External Keys
    /// API. On Claude Platform on AWS the value for an AWS KMS key is the key's ARN, and your organization's
    /// own key must be a single-Region key in the same Region as the Workspace. If that key is outside
    /// the Workspace's AWS account, it can be attached only by updating an active Workspace. On that
    /// platform the key is validated against this Workspace when it is attached, so a key-policy problem
    /// is reported as an error on this request. This field is write-once: once a key is attached to a
    /// Workspace it cannot be detached or replaced. To rotate key material, rotate the underlying key
    /// on your cloud KMS; the `external_key_id` stays the same.
    #[wire(required)]
    pub external_key_id: Option<String>,
    /// Name of the Workspace.
    pub name: String,
    /// User-defined tags as string key-value pairs. Keys may not begin with `anthropic`.
    pub tags: BTreeMap<String, String>,
    /// ID of the user profile attached to the Workspace, or null if it has none. Every inference request
    /// through a Workspace that has a user profile must name that profile.
    #[wire(required)]
    pub user_profile_id: Option<String>,
    pub(crate) rest: Rest,
}

impl Workspace {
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

/// The type of the [`DataResidencyCreateConfig::workspace_geo`] and [`DataResidency::workspace_geo`] fields.
///
/// [`DataResidencyCreateConfig::workspace_geo`]: field@crate::types::organization::workspaces::DataResidencyCreateConfig::workspace_geo
/// [`DataResidency::workspace_geo`]: field@crate::types::organization::workspaces::DataResidency::workspace_geo
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum WorkspaceGeo {
    /// Wire value: `us`.
    Us,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl WorkspaceGeo {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Us => "us",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["us"]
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
            "us" => Some(Self::Us),
            _ => None,
        }
    }
}

impl TryFrom<&str> for WorkspaceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for WorkspaceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for WorkspaceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for WorkspaceGeo {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for WorkspaceGeo {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for WorkspaceGeo {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<WorkspaceGeo>> From<T> for Nullable<WorkspaceGeo> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Returned by [`Members::retrieve`], [`Members::update`], and [`Members::add`].
///
/// Also the item type of pages returned by [`Members::list`].
///
/// On the wire: a JSON object with `"type": "workspace_member"`.
///
/// [`Members::retrieve`]: crate::resources::organization::workspaces::members::Members::retrieve
/// [`Members::update`]: crate::resources::organization::workspaces::members::Members::update
/// [`Members::add`]: crate::resources::organization::workspaces::members::Members::add
/// [`Members::list`]: crate::resources::organization::workspaces::members::Members::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "workspace_member")]
#[non_exhaustive]
pub struct WorkspaceMember {
    /// ID of the User.
    pub user_id: String,
    /// ID of the Workspace.
    pub workspace_id: String,
    /// Role of the Workspace Member.
    pub workspace_role: WorkspaceRole,
    pub(crate) rest: Rest,
}

impl WorkspaceMember {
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

/// The `workspace_role` parameter of [`MemberUpdateParams`].
///
/// Also the type of the [`WorkspaceMember::workspace_role`] and [`ServiceAccountWorkspaceMember::workspace_role`] fields.
///
/// [`MemberUpdateParams`]: crate::types::organization::workspaces::members::MemberUpdateParams
/// [`ServiceAccountWorkspaceMember::workspace_role`]: field@crate::types::organization::service_accounts::ServiceAccountWorkspaceMember::workspace_role
/// [`WorkspaceMember::workspace_role`]: field@crate::types::organization::workspaces::WorkspaceMember::workspace_role
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum WorkspaceRole {
    /// Wire value: `workspace_admin`.
    WorkspaceAdmin,
    /// Wire value: `workspace_billing`.
    WorkspaceBilling,
    /// Wire value: `workspace_developer`.
    WorkspaceDeveloper,
    /// Wire value: `workspace_restricted_developer`.
    WorkspaceRestrictedDeveloper,
    /// Wire value: `workspace_user`.
    WorkspaceUser,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl WorkspaceRole {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::WorkspaceAdmin => "workspace_admin",
            Self::WorkspaceBilling => "workspace_billing",
            Self::WorkspaceDeveloper => "workspace_developer",
            Self::WorkspaceRestrictedDeveloper => "workspace_restricted_developer",
            Self::WorkspaceUser => "workspace_user",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "workspace_admin",
            "workspace_billing",
            "workspace_developer",
            "workspace_restricted_developer",
            "workspace_user",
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
            "workspace_admin" => Some(Self::WorkspaceAdmin),
            "workspace_billing" => Some(Self::WorkspaceBilling),
            "workspace_developer" => Some(Self::WorkspaceDeveloper),
            "workspace_restricted_developer" => Some(Self::WorkspaceRestrictedDeveloper),
            "workspace_user" => Some(Self::WorkspaceUser),
            _ => None,
        }
    }
}

impl TryFrom<&str> for WorkspaceRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for WorkspaceRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for WorkspaceRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for WorkspaceRole {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for WorkspaceRole {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for WorkspaceRole {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`Workspaces::create`](crate::resources::organization::workspaces::Workspaces::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Unknown keys in deserialized
/// JSON are kept and sent with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct WorkspaceCreateParams {
    /// Name of the Workspace.
    pub name: String,
    /// Data residency configuration for the workspace. If omitted, defaults to `workspace_geo: "us"`,
    /// `allowed_inference_geos: "unrestricted"`, and `default_inference_geo: "global"`.
    pub data_residency: Nullable<DataResidencyCreateConfig>,
    /// Hex color code representing the Workspace in the Anthropic Console.
    pub display_color: Nullable<String>,
    /// ID of the customer-managed encryption key (CMEK) configuration to use for this Workspace. Setting
    /// this field requires CMEK to be enabled for your organization. When set, data stored for this
    /// Workspace is encrypted with the referenced key. Create key configurations with the External Keys
    /// API. On Claude Platform on AWS the value for an AWS KMS key is the key's ARN, and your organization's
    /// own key must be a single-Region key in the same Region as the Workspace. If that key is outside
    /// the Workspace's AWS account, it can be attached only by updating an active Workspace. On that
    /// platform the key is validated against this Workspace when it is attached, so a key-policy problem
    /// is reported as an error on this request. This field is write-once: once a key is attached to a
    /// Workspace it cannot be detached or replaced. To rotate key material, rotate the underlying key
    /// on your cloud KMS; the `external_key_id` stays the same.
    pub external_key_id: Nullable<String>,
    /// User-defined tags as string key-value pairs. Keys may not begin with `anthropic`.
    pub tags: Nullable<BTreeMap<String, String>>,
    /// ID of a user profile to attach to the Workspace. Every inference request through the Workspace
    /// must then name this user profile; the API rejects a request that names none or a different one.
    /// The user profile can't be replaced or removed later, and it can't be deleted until every Workspace
    /// that has it is archived.
    pub user_profile_id: Nullable<String>,
    pub(crate) rest: Rest,
}

impl WorkspaceCreateParams {
    /// Creates the params from the required `name`.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            data_residency: Nullable::Unset,
            display_color: Nullable::Unset,
            external_key_id: Nullable::Unset,
            tags: Nullable::Unset,
            user_profile_id: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Name of the Workspace.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self.rest.reset(Self::SHAPE, "name");
        self
    }

    /// Data residency configuration for the workspace. If omitted, defaults to `workspace_geo: "us"`,
    /// `allowed_inference_geos: "unrestricted"`, and `default_inference_geo: "global"`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn data_residency(
        mut self,
        value: impl crate::IntoNullable<DataResidencyCreateConfig>,
    ) -> Self {
        self.data_residency = value.into();
        self
    }

    /// Hex color code representing the Workspace in the Anthropic Console.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn display_color(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.display_color = value.into();
        self
    }

    /// ID of the customer-managed encryption key (CMEK) configuration to use for this Workspace. Setting
    /// this field requires CMEK to be enabled for your organization. When set, data stored for this
    /// Workspace is encrypted with the referenced key. Create key configurations with the External Keys
    /// API. On Claude Platform on AWS the value for an AWS KMS key is the key's ARN, and your organization's
    /// own key must be a single-Region key in the same Region as the Workspace. If that key is outside
    /// the Workspace's AWS account, it can be attached only by updating an active Workspace. On that
    /// platform the key is validated against this Workspace when it is attached, so a key-policy problem
    /// is reported as an error on this request. This field is write-once: once a key is attached to a
    /// Workspace it cannot be detached or replaced. To rotate key material, rotate the underlying key
    /// on your cloud KMS; the `external_key_id` stays the same.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn external_key_id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.external_key_id = value.into();
        self
    }

    /// User-defined tags as string key-value pairs. Keys may not begin with `anthropic`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn tags(mut self, value: impl crate::IntoNullable<BTreeMap<String, String>>) -> Self {
        self.tags = value.into();
        self
    }

    /// ID of a user profile to attach to the Workspace. Every inference request through the Workspace
    /// must then name this user profile; the API rejects a request that names none or a different one.
    /// The user profile can't be replaced or removed later, and it can't be deleted until every Workspace
    /// that has it is archived.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn user_profile_id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.user_profile_id = value.into();
        self
    }
}

/// Parameters for [`Workspaces::retrieve`](crate::resources::organization::workspaces::Workspaces::retrieve).
///
/// `workspace_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// This struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WorkspaceRetrieveParams {
    /// ID of the Workspace.
    pub workspace_id: String,
}

impl WorkspaceRetrieveParams {
    /// Creates the params from the required `workspace_id`.
    #[must_use]
    pub fn new(workspace_id: impl Into<String>) -> Self {
        Self {
            workspace_id: workspace_id.into(),
        }
    }
}

impl IntoParams<WorkspaceRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkspaceRetrieveParams> {
        WorkspaceRetrieveParams::new(self)
    }
}

impl IntoParams<WorkspaceRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkspaceRetrieveParams> {
        WorkspaceRetrieveParams::new(self)
    }
}

impl IntoParams<WorkspaceRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkspaceRetrieveParams> {
        WorkspaceRetrieveParams::new(self)
    }
}

/// Parameters for [`Workspaces::update`](crate::resources::organization::workspaces::Workspaces::update).
///
/// `workspace_id` is the only required value, so the method also accepts it alone: `update("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct WorkspaceUpdateParams {
    /// The `workspace_id` field.
    #[wire(beside)]
    pub workspace_id: String,
    /// Data residency configuration for the workspace.
    pub data_residency: Nullable<DataResidencyUpdateConfig>,
    /// Hex color code representing the Workspace in the Anthropic Console.
    pub display_color: Option<String>,
    /// ID of the customer-managed encryption key (CMEK) configuration to use for this Workspace. Setting
    /// this field requires CMEK to be enabled for your organization. When set, data stored for this
    /// Workspace is encrypted with the referenced key. Create key configurations with the External Keys
    /// API. On Claude Platform on AWS the value for an AWS KMS key is the key's ARN, and your organization's
    /// own key must be a single-Region key in the same Region as the Workspace. If that key is outside
    /// the Workspace's AWS account, it can be attached only by updating an active Workspace. On that
    /// platform the key is validated against this Workspace when it is attached, so a key-policy problem
    /// is reported as an error on this request. This field is write-once: once a key is attached to a
    /// Workspace it cannot be detached or replaced. To rotate key material, rotate the underlying key
    /// on your cloud KMS; the `external_key_id` stays the same.
    pub external_key_id: Option<String>,
    /// Name of the Workspace.
    pub name: Option<String>,
    /// User-defined tags as string key-value pairs. Keys may not begin with `anthropic`.
    pub tags: Nullable<BTreeMap<String, Option<String>>>,
    /// ID of a user profile to attach to the Workspace. Every inference request through the Workspace
    /// must then name this user profile; the API rejects a request that names none or a different one.
    /// Once set, it can't be replaced or removed (sending the same ID again changes nothing), and the
    /// user profile can't be deleted until every Workspace that has it is archived. It can't be set
    /// on a Workspace whose External Key isn't bound to this user profile. The default Workspace can't
    /// have a user profile.
    pub user_profile_id: Option<String>,
    pub(crate) rest: Rest,
}

impl WorkspaceUpdateParams {
    /// Creates the params from the required `workspace_id`.
    #[must_use]
    pub fn new(workspace_id: impl Into<String>) -> Self {
        Self {
            workspace_id: workspace_id.into(),
            data_residency: Nullable::Unset,
            display_color: None,
            external_key_id: None,
            name: None,
            tags: Nullable::Unset,
            user_profile_id: None,
            rest: Rest::NONE,
        }
    }

    /// Data residency configuration for the workspace.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn data_residency(
        mut self,
        value: impl crate::IntoNullable<DataResidencyUpdateConfig>,
    ) -> Self {
        self.data_residency = value.into();
        self
    }

    /// Hex color code representing the Workspace in the Anthropic Console.
    #[must_use]
    pub fn display_color(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.display_color = value.into_option();
        self
    }

    /// ID of the customer-managed encryption key (CMEK) configuration to use for this Workspace. Setting
    /// this field requires CMEK to be enabled for your organization. When set, data stored for this
    /// Workspace is encrypted with the referenced key. Create key configurations with the External Keys
    /// API. On Claude Platform on AWS the value for an AWS KMS key is the key's ARN, and your organization's
    /// own key must be a single-Region key in the same Region as the Workspace. If that key is outside
    /// the Workspace's AWS account, it can be attached only by updating an active Workspace. On that
    /// platform the key is validated against this Workspace when it is attached, so a key-policy problem
    /// is reported as an error on this request. This field is write-once: once a key is attached to a
    /// Workspace it cannot be detached or replaced. To rotate key material, rotate the underlying key
    /// on your cloud KMS; the `external_key_id` stays the same.
    #[must_use]
    pub fn external_key_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.external_key_id = value.into_option();
        self
    }

    /// Name of the Workspace.
    #[must_use]
    pub fn name(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.name = value.into_option();
        self
    }

    /// User-defined tags as string key-value pairs. Keys may not begin with `anthropic`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn tags(
        mut self,
        value: impl crate::IntoNullable<BTreeMap<String, Option<String>>>,
    ) -> Self {
        self.tags = value.into();
        self
    }

    /// ID of a user profile to attach to the Workspace. Every inference request through the Workspace
    /// must then name this user profile; the API rejects a request that names none or a different one.
    /// Once set, it can't be replaced or removed (sending the same ID again changes nothing), and the
    /// user profile can't be deleted until every Workspace that has it is archived. It can't be set
    /// on a Workspace whose External Key isn't bound to this user profile. The default Workspace can't
    /// have a user profile.
    #[must_use]
    pub fn user_profile_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.user_profile_id = value.into_option();
        self
    }
}

impl IntoParams<WorkspaceUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkspaceUpdateParams> {
        WorkspaceUpdateParams::new(self)
    }
}

impl IntoParams<WorkspaceUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkspaceUpdateParams> {
        WorkspaceUpdateParams::new(self)
    }
}

impl IntoParams<WorkspaceUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkspaceUpdateParams> {
        WorkspaceUpdateParams::new(self)
    }
}

/// Parameters for [`Workspaces::list`](crate::resources::organization::workspaces::Workspaces::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct WorkspaceListParams {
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
    /// Only the Workspaces with these IDs, at most 100\. `include_archived` and `include_default` still
    /// apply, and IDs of Workspaces the caller can't list are left out.
    ///
    /// Sent as the `ids[]` query parameter, once for each item.
    pub ids: Option<Vec<String>>,
    /// Whether to include Workspaces that have been archived in the response
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// Whether to include the organization's default Workspace in the response
    ///
    /// Sent as the `include_default` query parameter.
    pub include_default: Option<bool>,
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `1000`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Only the Workspaces with one of these user profiles (`uprof_...`) attached. At most 10 IDs. `before_id`
    /// isn't accepted with this filter; page forward with `after_id`.
    ///
    /// Sent as the `user_profile_ids[]` query parameter, once for each item.
    pub user_profile_ids: Option<Vec<String>>,
}

impl WorkspaceListParams {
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

    /// Only the Workspaces with these IDs, at most 100\. `include_archived` and `include_default` still
    /// apply, and IDs of Workspaces the caller can't list are left out.
    #[must_use]
    pub fn ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.ids = value.into_option();
        self
    }

    /// Whether to include Workspaces that have been archived in the response
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// Whether to include the organization's default Workspace in the response
    #[must_use]
    pub fn include_default(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_default = value.into_option();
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

    /// Only the Workspaces with one of these user profiles (`uprof_...`) attached. At most 10 IDs. `before_id`
    /// isn't accepted with this filter; page forward with `after_id`.
    #[must_use]
    pub fn user_profile_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.user_profile_ids = value.into_option();
        self
    }

    /// Appends to [`ids`](field@Self::ids).
    #[must_use]
    pub fn add_id(mut self, value: impl Into<String>) -> Self {
        self.ids.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`user_profile_ids`](field@Self::user_profile_ids).
    #[must_use]
    pub fn add_user_profile_id(mut self, value: impl Into<String>) -> Self {
        self.user_profile_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }
}

/// Parameters for [`Workspaces::archive`](crate::resources::organization::workspaces::Workspaces::archive).
///
/// `workspace_id` is the only required value, so the method also accepts it alone: `archive("…")`. This
/// struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WorkspaceArchiveParams {
    /// The `workspace_id` field.
    pub workspace_id: String,
}

impl WorkspaceArchiveParams {
    /// Creates the params from the required `workspace_id`.
    #[must_use]
    pub fn new(workspace_id: impl Into<String>) -> Self {
        Self {
            workspace_id: workspace_id.into(),
        }
    }
}

impl IntoParams<WorkspaceArchiveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkspaceArchiveParams> {
        WorkspaceArchiveParams::new(self)
    }
}

impl IntoParams<WorkspaceArchiveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkspaceArchiveParams> {
        WorkspaceArchiveParams::new(self)
    }
}

impl IntoParams<WorkspaceArchiveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkspaceArchiveParams> {
        WorkspaceArchiveParams::new(self)
    }
}

impl WorkspaceCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.workspaces.create",
                    "/v1/organizations/workspaces",
                )
                .created_id("anthropic.organization.workspace.id", "id")
            },
            http::Method::POST,
            "/v1/organizations/workspaces",
        )
        .non_idempotent()
        .json(self)
    }
}

impl WorkspaceRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/workspaces/{}",
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.workspaces.retrieve",
                    "/v1/organizations/workspaces/{workspace_id}",
                )
                .path_ids(&["anthropic.organization.workspace.id"])
            },
            http::Method::GET,
            path,
        ))
    }
}

impl WorkspaceUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/workspaces/{}",
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.workspaces.update",
                    "/v1/organizations/workspaces/{workspace_id}",
                )
                .path_ids(&["anthropic.organization.workspace.id"])
            },
            http::Method::POST,
            path,
        )
        .json(self))
    }
}

impl WorkspaceListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.workspaces.list",
                    "/v1/organizations/workspaces",
                )
                .query(&[
                    "after_id",
                    "before_id",
                    "ids",
                    "include_archived",
                    "include_default",
                    "limit",
                    "user_profile_ids",
                ])
            },
            http::Method::GET,
            "/v1/organizations/workspaces",
        )
        .query("after_id", &self.after_id)
        .query("before_id", &self.before_id)
        .query("ids", &self.ids)
        .query("include_archived", &self.include_archived)
        .query("include_default", &self.include_default)
        .query("limit", &self.limit)
        .query("user_profile_ids", &self.user_profile_ids)
    }
}

impl WorkspaceArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/workspaces/{}/archive",
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.workspaces.archive",
                    "/v1/organizations/workspaces/{workspace_id}/archive",
                )
                .path_ids(&["anthropic.organization.workspace.id"])
            },
            http::Method::POST,
            path,
        ))
    }
}

#[doc(no_inline)]
pub use crate::types::shared::BaaConfirmationRequiredErrorDetails;

#[doc(no_inline)]
pub use crate::types::shared::KeyProfileMismatchErrorDetails;

#[doc(no_inline)]
pub use crate::types::shared::StorageAttachedDuringArchiveErrorDetails;

#[doc(no_inline)]
pub use crate::types::shared::StorageProfileMismatchErrorDetails;

#[doc(no_inline)]
pub use crate::types::shared::UserProfileClearedErrorDetails;

#[doc(no_inline)]
pub use crate::types::shared::WorkspaceCreatedIncompleteErrorDetails;

#[doc(no_inline)]
pub use crate::types::shared::WorkspaceMemberLimitExceededErrorDetails;

#[doc(no_inline)]
pub use crate::types::shared::WorkspacePolicyField;

#[doc(no_inline)]
pub use crate::types::shared::WorkspacePolicyViolationErrorDetails;
