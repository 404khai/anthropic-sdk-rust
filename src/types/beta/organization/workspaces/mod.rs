// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, collections::BTreeMap};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant, beta::AnthropicBeta},
    wire::Rest,
};

#[doc(no_inline)]
pub use crate::types::beta::BetaWorkspaceChangedConcurrentlyErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaWorkspaceChangedConcurrentlyField;

/// Params and responses of `client.beta().organization().workspaces().members()`.
///
/// - [`retrieve`](crate::resources::beta::organization::workspaces::members::Members::retrieve) takes [`MemberRetrieveParams`](crate::types::beta::organization::workspaces::members::MemberRetrieveParams) and returns [`BetaWorkspaceMember`](crate::types::beta::organization::workspaces::BetaWorkspaceMember).
/// - [`update`](crate::resources::beta::organization::workspaces::members::Members::update) takes [`MemberUpdateParams`](crate::types::beta::organization::workspaces::members::MemberUpdateParams) and returns [`BetaWorkspaceMember`](crate::types::beta::organization::workspaces::BetaWorkspaceMember).
/// - [`list`](crate::resources::beta::organization::workspaces::members::Members::list) takes [`MemberListParams`](crate::types::beta::organization::workspaces::members::MemberListParams) and returns pages of [`BetaWorkspaceMember`](crate::types::beta::organization::workspaces::BetaWorkspaceMember).
/// - [`add`](crate::resources::beta::organization::workspaces::members::Members::add) takes [`MemberAddParams`](crate::types::beta::organization::workspaces::members::MemberAddParams) and returns [`BetaWorkspaceMember`](crate::types::beta::organization::workspaces::BetaWorkspaceMember).
/// - [`remove`](crate::resources::beta::organization::workspaces::members::Members::remove) takes [`MemberRemoveParams`](crate::types::beta::organization::workspaces::members::MemberRemoveParams) and returns [`MemberRemoveResponse`](crate::types::beta::organization::workspaces::members::MemberRemoveResponse).
pub mod members;
/// Params and responses of `client.beta().organization().workspaces().rate_limits()`.
///
/// - [`update`](crate::resources::beta::organization::workspaces::rate_limits::RateLimits::update) takes [`RateLimitUpdateParams`](crate::types::beta::organization::workspaces::rate_limits::RateLimitUpdateParams) and returns [`BetaWorkspaceRateLimit`](crate::types::beta::organization::workspaces::rate_limits::BetaWorkspaceRateLimit).
/// - [`list`](crate::resources::beta::organization::workspaces::rate_limits::RateLimits::list) takes [`RateLimitListParams`](crate::types::beta::organization::workspaces::rate_limits::RateLimitListParams) and returns pages of [`BetaWorkspaceRateLimit`](crate::types::beta::organization::workspaces::rate_limits::BetaWorkspaceRateLimit).
pub mod rate_limits;
/// Params and responses of `client.beta().organization().workspaces().service_accounts()`.
///
/// - [`retrieve`](crate::resources::beta::organization::workspaces::service_accounts::ServiceAccounts::retrieve) takes [`ServiceAccountRetrieveParams`](crate::types::beta::organization::workspaces::service_accounts::ServiceAccountRetrieveParams) and returns [`BetaServiceAccountWorkspaceMember`](crate::types::beta::organization::service_accounts::BetaServiceAccountWorkspaceMember).
/// - [`update`](crate::resources::beta::organization::workspaces::service_accounts::ServiceAccounts::update) takes [`ServiceAccountUpdateParams`](crate::types::beta::organization::workspaces::service_accounts::ServiceAccountUpdateParams) and returns [`BetaServiceAccountWorkspaceMember`](crate::types::beta::organization::service_accounts::BetaServiceAccountWorkspaceMember).
/// - [`list`](crate::resources::beta::organization::workspaces::service_accounts::ServiceAccounts::list) takes [`ServiceAccountListParams`](crate::types::beta::organization::workspaces::service_accounts::ServiceAccountListParams) and returns pages of [`BetaServiceAccountWorkspaceMember`](crate::types::beta::organization::service_accounts::BetaServiceAccountWorkspaceMember).
/// - [`add`](crate::resources::beta::organization::workspaces::service_accounts::ServiceAccounts::add) takes [`ServiceAccountAddParams`](crate::types::beta::organization::workspaces::service_accounts::ServiceAccountAddParams) and returns [`BetaServiceAccountWorkspaceMember`](crate::types::beta::organization::service_accounts::BetaServiceAccountWorkspaceMember).
/// - [`remove`](crate::resources::beta::organization::workspaces::service_accounts::ServiceAccounts::remove) takes [`ServiceAccountRemoveParams`](crate::types::beta::organization::workspaces::service_accounts::ServiceAccountRemoveParams) and returns [`ServiceAccountRemoveResponse`](crate::types::beta::organization::workspaces::service_accounts::ServiceAccountRemoveResponse).
pub mod service_accounts;

/// The element type carried by the [`BetaDataResidencyCreateConfigAllowedInferenceGeos::Geos`], [`BetaDataResidencyUpdateConfigAllowedInferenceGeos::Geos`],
/// and [`BetaDataResidencyAllowedInferenceGeos::Geos`] variants.
///
/// [`BetaDataResidencyCreateConfigAllowedInferenceGeos::Geos`]: variant@crate::types::beta::organization::workspaces::BetaDataResidencyCreateConfigAllowedInferenceGeos::Geos
/// [`BetaDataResidencyAllowedInferenceGeos::Geos`]: variant@crate::types::beta::organization::workspaces::BetaDataResidencyAllowedInferenceGeos::Geos
/// [`BetaDataResidencyUpdateConfigAllowedInferenceGeos::Geos`]: variant@crate::types::beta::organization::workspaces::BetaDataResidencyUpdateConfigAllowedInferenceGeos::Geos
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAllowedInferenceGeo {
    /// Wire value: `global`.
    Global,
    /// Wire value: `us`.
    Us,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAllowedInferenceGeo {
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

impl TryFrom<&str> for BetaAllowedInferenceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAllowedInferenceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAllowedInferenceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAllowedInferenceGeo {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAllowedInferenceGeo {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAllowedInferenceGeo {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The Workspace's human review setting.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnthropicHumanReview {
    /// The `type` field.
    #[wire(rename = "type")]
    pub review_type: BetaAnthropicHumanReviewType,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaAnthropicHumanReview::review_type`] field.
///
/// [`BetaAnthropicHumanReview::review_type`]: field@crate::types::beta::organization::workspaces::BetaAnthropicHumanReview::review_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnthropicHumanReviewType {
    /// Wire value: `disabled`.
    Disabled,
    /// Wire value: `enabled`.
    Enabled,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnthropicHumanReviewType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Disabled => "disabled",
            Self::Enabled => "enabled",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["disabled", "enabled"]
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
            "disabled" => Some(Self::Disabled),
            "enabled" => Some(Self::Enabled),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnthropicHumanReviewType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnthropicHumanReviewType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnthropicHumanReviewType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnthropicHumanReviewType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnthropicHumanReviewType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnthropicHumanReviewType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Whether Anthropic's human review applies to the Workspace's inference data.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaAnthropicHumanReviewParam {
    /// The `type` field.
    #[wire(rename = "type")]
    pub review_type: BetaAnthropicHumanReviewParamType,
    pub(crate) rest: Rest,
}

impl BetaAnthropicHumanReviewParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(review_type: impl Into<BetaAnthropicHumanReviewParamType>) -> Self {
        Self {
            review_type: review_type.into(),
            rest: Rest::NONE,
        }
    }
}

crate::optional::values!(BetaAnthropicHumanReviewParam);

/// The type of the [`BetaAnthropicHumanReviewParam::review_type`] field.
///
/// [`BetaAnthropicHumanReviewParam::review_type`]: field@crate::types::beta::organization::workspaces::BetaAnthropicHumanReviewParam::review_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnthropicHumanReviewParamType {
    /// Wire value: `disabled`.
    Disabled,
    /// Wire value: `enabled`.
    Enabled,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnthropicHumanReviewParamType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Disabled => "disabled",
            Self::Enabled => "enabled",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["disabled", "enabled"]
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
            "disabled" => Some(Self::Disabled),
            "enabled" => Some(Self::Enabled),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnthropicHumanReviewParamType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnthropicHumanReviewParamType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnthropicHumanReviewParamType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnthropicHumanReviewParamType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnthropicHumanReviewParamType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnthropicHumanReviewParamType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The type of the [`BetaWorkspace::data_residency`] field.
///
/// [`BetaWorkspace::data_residency`]: field@crate::types::beta::organization::workspaces::BetaWorkspace::data_residency
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaDataResidency {
    /// Permitted inference geo values. 'unrestricted' means all geos are allowed.
    #[wire(lazy)]
    pub allowed_inference_geos: BetaDataResidencyAllowedInferenceGeos,
    /// Default inference geo applied when requests omit the parameter.
    pub default_inference_geo: BetaInferenceGeo,
    /// Geographic region for workspace data storage. Immutable after creation.
    pub workspace_geo: BetaWorkspaceGeo,
    pub(crate) rest: Rest,
}

/// Permitted inference geo values. 'unrestricted' means all geos are allowed.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum BetaDataResidencyAllowedInferenceGeos {
    /// A JSON array.
    Geos(Vec<BetaAllowedInferenceGeo>),
    /// Wire value: `unrestricted`.
    #[wire("unrestricted")]
    Unrestricted,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl From<Vec<BetaAllowedInferenceGeo>> for BetaDataResidencyAllowedInferenceGeos {
    #[inline]
    fn from(value: Vec<BetaAllowedInferenceGeo>) -> Self {
        Self::Geos(value)
    }
}

/// The `data_residency` parameter of [`WorkspaceCreateParams`].
///
/// [`WorkspaceCreateParams`]: crate::types::beta::organization::workspaces::WorkspaceCreateParams
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaDataResidencyCreateConfig {
    /// Permitted inference geo values. Defaults to 'unrestricted' if omitted, which allows all geos.
    /// Use the string 'unrestricted' to allow all geos, or a list of specific geos.
    pub allowed_inference_geos: Nullable<BetaDataResidencyCreateConfigAllowedInferenceGeos>,
    /// Default inference geo applied when requests omit the parameter. Defaults to 'global' if omitted.
    /// Must be a member of `allowed_inference_geos` unless `allowed_inference_geos` is `"unrestricted"`.
    pub default_inference_geo: Nullable<BetaInferenceGeo>,
    /// Geographic region for workspace data storage. Immutable after creation. Defaults to 'us' if omitted.
    pub workspace_geo: Nullable<BetaWorkspaceGeo>,
    pub(crate) rest: Rest,
}

impl BetaDataResidencyCreateConfig {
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
        value: impl crate::IntoNullable<BetaDataResidencyCreateConfigAllowedInferenceGeos>,
    ) -> Self {
        self.allowed_inference_geos = value.into();
        self
    }

    /// Default inference geo applied when requests omit the parameter. Defaults to 'global' if omitted.
    /// Must be a member of `allowed_inference_geos` unless `allowed_inference_geos` is `"unrestricted"`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn default_inference_geo(
        mut self,
        value: impl crate::IntoNullable<BetaInferenceGeo>,
    ) -> Self {
        self.default_inference_geo = value.into();
        self
    }

    /// Geographic region for workspace data storage. Immutable after creation. Defaults to 'us' if omitted.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn workspace_geo(mut self, value: impl crate::IntoNullable<BetaWorkspaceGeo>) -> Self {
        self.workspace_geo = value.into();
        self
    }
}

impl<T: Into<BetaDataResidencyCreateConfig>> From<T> for Nullable<BetaDataResidencyCreateConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Permitted inference geo values. Defaults to 'unrestricted' if omitted, which allows all geos. Use
/// the string 'unrestricted' to allow all geos, or a list of specific geos.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaDataResidencyCreateConfigAllowedInferenceGeos {
    /// A JSON array.
    Geos(Vec<BetaAllowedInferenceGeo>),
    /// Wire value: `unrestricted`.
    #[wire("unrestricted")]
    Unrestricted,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaDataResidencyCreateConfigAllowedInferenceGeos {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }
}

impl From<Vec<BetaAllowedInferenceGeo>> for BetaDataResidencyCreateConfigAllowedInferenceGeos {
    #[inline]
    fn from(value: Vec<BetaAllowedInferenceGeo>) -> Self {
        Self::Geos(value)
    }
}

impl TryFrom<Value> for BetaDataResidencyCreateConfigAllowedInferenceGeos {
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

impl<T: Into<BetaAllowedInferenceGeo>, const N: usize> From<[T; N]>
    for BetaDataResidencyCreateConfigAllowedInferenceGeos
{
    fn from(values: [T; N]) -> Self {
        Self::Geos(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaDataResidencyCreateConfigAllowedInferenceGeos>> From<T>
    for Nullable<BetaDataResidencyCreateConfigAllowedInferenceGeos>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The `data_residency` parameter of [`WorkspaceUpdateParams`].
///
/// [`WorkspaceUpdateParams`]: crate::types::beta::organization::workspaces::WorkspaceUpdateParams
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaDataResidencyUpdateConfig {
    /// Permitted inference geo values. Use 'unrestricted' to allow all geos, or a list of specific geos.
    pub allowed_inference_geos: Nullable<BetaDataResidencyUpdateConfigAllowedInferenceGeos>,
    /// Default inference geo applied when requests omit the parameter. Must be a member of `allowed_inference_geos`
    /// unless `allowed_inference_geos` is `"unrestricted"`.
    pub default_inference_geo: Nullable<BetaInferenceGeo>,
    pub(crate) rest: Rest,
}

impl BetaDataResidencyUpdateConfig {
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
        value: impl crate::IntoNullable<BetaDataResidencyUpdateConfigAllowedInferenceGeos>,
    ) -> Self {
        self.allowed_inference_geos = value.into();
        self
    }

    /// Default inference geo applied when requests omit the parameter. Must be a member of `allowed_inference_geos`
    /// unless `allowed_inference_geos` is `"unrestricted"`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn default_inference_geo(
        mut self,
        value: impl crate::IntoNullable<BetaInferenceGeo>,
    ) -> Self {
        self.default_inference_geo = value.into();
        self
    }
}

impl<T: Into<BetaDataResidencyUpdateConfig>> From<T> for Nullable<BetaDataResidencyUpdateConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Permitted inference geo values. Use 'unrestricted' to allow all geos, or a list of specific geos.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaDataResidencyUpdateConfigAllowedInferenceGeos {
    /// A JSON array.
    Geos(Vec<BetaAllowedInferenceGeo>),
    /// Wire value: `unrestricted`.
    #[wire("unrestricted")]
    Unrestricted,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaDataResidencyUpdateConfigAllowedInferenceGeos {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }
}

impl From<Vec<BetaAllowedInferenceGeo>> for BetaDataResidencyUpdateConfigAllowedInferenceGeos {
    #[inline]
    fn from(value: Vec<BetaAllowedInferenceGeo>) -> Self {
        Self::Geos(value)
    }
}

impl TryFrom<Value> for BetaDataResidencyUpdateConfigAllowedInferenceGeos {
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

impl<T: Into<BetaAllowedInferenceGeo>, const N: usize> From<[T; N]>
    for BetaDataResidencyUpdateConfigAllowedInferenceGeos
{
    fn from(values: [T; N]) -> Self {
        Self::Geos(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaDataResidencyUpdateConfigAllowedInferenceGeos>> From<T>
    for Nullable<BetaDataResidencyUpdateConfigAllowedInferenceGeos>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The organization's External Storage that `external_storage_id` names.
///
/// On the wire: a JSON object with `"type": "external"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "external")]
#[non_exhaustive]
pub struct BetaExternalStorageMember {
    /// The External Storage ID, which starts with `estrg_`. Through Claude Platform on AWS, storage
    /// whose `provider_config.type` is `aws` has its bucket ARN as its ID instead: `arn:<partition>:s3:::<bucket_name>`,
    /// where `<partition>` is the partition of the bucket's region.
    pub external_storage_id: String,
    pub(crate) rest: Rest,
}

/// The organization's External Storage that `external_storage_id` names.
///
/// On the wire: a JSON object with `"type": "external"`.
#[derive(Clone, Object)]
#[wire(request, tag = "external")]
#[non_exhaustive]
pub struct BetaExternalStorageMemberParam {
    /// The External Storage ID, which starts with `estrg_`. Through Claude Platform on AWS, storage
    /// whose `provider_config.type` is `aws` has its bucket ARN as its ID instead: `arn:<partition>:s3:::<bucket_name>`,
    /// where `<partition>` is the partition of the bucket's region.
    pub external_storage_id: String,
    pub(crate) rest: Rest,
}

impl BetaExternalStorageMemberParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(external_storage_id: impl Into<String>) -> Self {
        Self {
            external_storage_id: external_storage_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// The type of the [`BetaWorkspace::inference_data_privacy`] field.
///
/// [`BetaWorkspace::inference_data_privacy`]: field@crate::types::beta::organization::workspaces::BetaWorkspace::inference_data_privacy
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaInferenceDataPrivacy {
    /// The Workspace's human review setting. Human review is off only while this is `disabled` and Anthropic's
    /// approval stands.
    #[wire(lazy)]
    pub human_review: Option<BetaAnthropicHumanReview>,
    /// Where the data Anthropic's safeguards systems retain for the Workspace goes. `external` sends
    /// it to the External Storage that `external_storage_id` names. `internal` means no External Storage:
    /// it goes to Anthropic's storage or, on a cloud provider's platform, to that provider's storage.
    /// `none` means that the organization's zero data retention applies, even if External Storage is
    /// still attached. A recent change may not have taken effect yet.
    #[wire(lazy)]
    pub safeguards_storage: Option<BetaStorageMember>,
    /// Where copies of the Workspace's transcripts and its cases (Anthropic's safety findings about those
    /// transcripts) go. `external` sends them to the External Storage that `external_storage_id` names.
    /// `internal` means no External Storage, so no copies are made. A recent change may not have taken
    /// effect yet.
    #[wire(lazy)]
    pub transcripts_storage: Option<BetaStorageMember>,
    pub(crate) rest: Rest,
}

/// Where the Workspace's retained inference data and transcript copies go, and whether Anthropic's human
/// review applies. A member cannot be null; omit it instead.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaInferenceDataPrivacyCreateParam {
    /// Whether Anthropic's human review applies to the Workspace. `disabled` needs Anthropic's approval.
    /// When omitted, `enabled`. Cannot be null.
    pub human_review: Option<BetaAnthropicHumanReviewParam>,
    /// Where the data Anthropic's safeguards systems retain for the Workspace goes. `external` sends
    /// it, once the attach takes effect, to the External Storage that `external_storage_id` names. `internal`
    /// means no External Storage: it goes to Anthropic's storage or, on a cloud provider's platform,
    /// to that provider's storage. Organizations with zero data retention must use the Console to change
    /// to `internal`. For these organizations, `none` turns retention off and detaches this field's
    /// External Storage, while changing to `external` turns retention on. If an existing Workspace can't
    /// change to `external`, create a new one with that storage. When omitted, `internal`, or `none`
    /// with zero data retention. Cannot be null.
    pub safeguards_storage: Option<BetaStorageMemberParam>,
    /// Where copies of the Workspace's transcripts and its cases (Anthropic's safety findings about those
    /// transcripts) go. `external` sends them, once the attach takes effect, to the External Storage
    /// that `external_storage_id` names. `internal` means no External Storage, so no copies are made.
    /// When omitted, `internal`. Cannot be null.
    pub transcripts_storage: Option<BetaStorageMemberParam>,
    pub(crate) rest: Rest,
}

impl BetaInferenceDataPrivacyCreateParam {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether Anthropic's human review applies to the Workspace. `disabled` needs Anthropic's approval.
    /// When omitted, `enabled`. Cannot be null.
    #[must_use]
    pub fn human_review(
        mut self,
        value: impl crate::IntoOption<BetaAnthropicHumanReviewParam>,
    ) -> Self {
        self.human_review = value.into_option();
        self
    }

    /// Where the data Anthropic's safeguards systems retain for the Workspace goes. `external` sends
    /// it, once the attach takes effect, to the External Storage that `external_storage_id` names. `internal`
    /// means no External Storage: it goes to Anthropic's storage or, on a cloud provider's platform,
    /// to that provider's storage. Organizations with zero data retention must use the Console to change
    /// to `internal`. For these organizations, `none` turns retention off and detaches this field's
    /// External Storage, while changing to `external` turns retention on. If an existing Workspace can't
    /// change to `external`, create a new one with that storage. When omitted, `internal`, or `none`
    /// with zero data retention. Cannot be null.
    #[must_use]
    pub fn safeguards_storage(
        mut self,
        value: impl crate::IntoOption<BetaStorageMemberParam>,
    ) -> Self {
        self.safeguards_storage = value.into_option();
        self
    }

    /// Where copies of the Workspace's transcripts and its cases (Anthropic's safety findings about those
    /// transcripts) go. `external` sends them, once the attach takes effect, to the External Storage
    /// that `external_storage_id` names. `internal` means no External Storage, so no copies are made.
    /// When omitted, `internal`. Cannot be null.
    #[must_use]
    pub fn transcripts_storage(
        mut self,
        value: impl crate::IntoOption<BetaStorageMemberParam>,
    ) -> Self {
        self.transcripts_storage = value.into_option();
        self
    }
}

impl<T: Into<BetaInferenceDataPrivacyCreateParam>> From<T>
    for Nullable<BetaInferenceDataPrivacyCreateParam>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Changes to where the Workspace's retained inference data and transcript copies go, and to whether
/// Anthropic's human review applies. An omitted member is unchanged; a member cannot be null.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaInferenceDataPrivacyUpdateParam {
    /// Whether Anthropic's human review applies to the Workspace from now on. `disabled` needs Anthropic's
    /// approval. When omitted, unchanged. Cannot be null.
    pub human_review: Option<BetaAnthropicHumanReviewParam>,
    /// Where the data Anthropic's safeguards systems retain for the Workspace goes once the change takes
    /// effect. `external` sends it to the External Storage that `external_storage_id` names. `internal`
    /// means no External Storage: it goes to Anthropic's storage or, on a cloud provider's platform,
    /// to that provider's storage. Organizations with zero data retention must use the Console to change
    /// to `internal`. For these organizations, `none` turns retention off and detaches this field's
    /// External Storage, while changing to `external` turns retention on. If an existing Workspace can't
    /// change to `external`, create a new one with that storage. When omitted, unchanged. Cannot be null.
    pub safeguards_storage: Option<BetaStorageMemberParam>,
    /// Where copies of the Workspace's transcripts and its cases (Anthropic's safety findings about those
    /// transcripts) go once the change takes effect. `external` sends them to the External Storage that
    /// `external_storage_id` names. `internal` means no External Storage, so no more copies are made.
    /// When omitted, unchanged. Cannot be null.
    pub transcripts_storage: Option<BetaStorageMemberParam>,
    pub(crate) rest: Rest,
}

impl BetaInferenceDataPrivacyUpdateParam {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether Anthropic's human review applies to the Workspace from now on. `disabled` needs Anthropic's
    /// approval. When omitted, unchanged. Cannot be null.
    #[must_use]
    pub fn human_review(
        mut self,
        value: impl crate::IntoOption<BetaAnthropicHumanReviewParam>,
    ) -> Self {
        self.human_review = value.into_option();
        self
    }

    /// Where the data Anthropic's safeguards systems retain for the Workspace goes once the change takes
    /// effect. `external` sends it to the External Storage that `external_storage_id` names. `internal`
    /// means no External Storage: it goes to Anthropic's storage or, on a cloud provider's platform,
    /// to that provider's storage. Organizations with zero data retention must use the Console to change
    /// to `internal`. For these organizations, `none` turns retention off and detaches this field's
    /// External Storage, while changing to `external` turns retention on. If an existing Workspace can't
    /// change to `external`, create a new one with that storage. When omitted, unchanged. Cannot be null.
    #[must_use]
    pub fn safeguards_storage(
        mut self,
        value: impl crate::IntoOption<BetaStorageMemberParam>,
    ) -> Self {
        self.safeguards_storage = value.into_option();
        self
    }

    /// Where copies of the Workspace's transcripts and its cases (Anthropic's safety findings about those
    /// transcripts) go once the change takes effect. `external` sends them to the External Storage that
    /// `external_storage_id` names. `internal` means no External Storage, so no more copies are made.
    /// When omitted, unchanged. Cannot be null.
    #[must_use]
    pub fn transcripts_storage(
        mut self,
        value: impl crate::IntoOption<BetaStorageMemberParam>,
    ) -> Self {
        self.transcripts_storage = value.into_option();
        self
    }
}

impl<T: Into<BetaInferenceDataPrivacyUpdateParam>> From<T>
    for Nullable<BetaInferenceDataPrivacyUpdateParam>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The type of the [`BetaAnalyticsCostUsersItem::inference_geo`], [`BetaAnalyticsUsageUsersItem::inference_geo`],
/// and 5 other fields.
///
/// [`BetaAnalyticsCostUsersItem::inference_geo`]: field@crate::types::beta::organization::analytics::BetaAnalyticsCostUsersItem::inference_geo
/// [`BetaAnalyticsUsageUsersItem::inference_geo`]: field@crate::types::beta::organization::analytics::BetaAnalyticsUsageUsersItem::inference_geo
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaInferenceGeo {
    /// Wire value: `global`.
    Global,
    /// Wire value: `us`.
    Us,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaInferenceGeo {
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

impl TryFrom<&str> for BetaInferenceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaInferenceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaInferenceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaInferenceGeo {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaInferenceGeo {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaInferenceGeo {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<BetaInferenceGeo>> From<T> for Nullable<BetaInferenceGeo> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// No External Storage for this purpose.
///
/// On the wire: a JSON object with `"type": "internal"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "internal")]
#[non_exhaustive]
pub struct BetaInternalStorage {
    pub(crate) rest: Rest,
}

/// No External Storage for this purpose.
///
/// On the wire: a JSON object with `"type": "internal"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "internal")]
#[non_exhaustive]
pub struct BetaInternalStorageParam {
    pub(crate) rest: Rest,
}

impl BetaInternalStorageParam {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The `workspace_role` parameter of [`WorkspaceAddParams`], [`MemberAddParams`], and 2 other params structs.
///
/// [`WorkspaceAddParams`]: crate::types::beta::organization::service_accounts::workspaces::WorkspaceAddParams
/// [`MemberAddParams`]: crate::types::beta::organization::workspaces::members::MemberAddParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaNoBillingWorkspaceRole {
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

impl BetaNoBillingWorkspaceRole {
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

impl TryFrom<&str> for BetaNoBillingWorkspaceRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaNoBillingWorkspaceRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaNoBillingWorkspaceRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaNoBillingWorkspaceRole {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaNoBillingWorkspaceRole {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaNoBillingWorkspaceRole {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The organization's zero data retention applies. For `safeguards_storage` only.
///
/// On the wire: a JSON object with `"type": "none"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "none")]
#[non_exhaustive]
pub struct BetaNoStorage {
    pub(crate) rest: Rest,
}

/// The organization's zero data retention applies. For `safeguards_storage` only.
///
/// On the wire: a JSON object with `"type": "none"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "none")]
#[non_exhaustive]
pub struct BetaNoStorageParam {
    pub(crate) rest: Rest,
}

impl BetaNoStorageParam {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The type of the [`BetaInferenceDataPrivacy::safeguards_storage`] and [`BetaInferenceDataPrivacy::transcripts_storage`] fields.
///
/// [`BetaInferenceDataPrivacy::safeguards_storage`]: field@crate::types::beta::organization::workspaces::BetaInferenceDataPrivacy::safeguards_storage
/// [`BetaInferenceDataPrivacy::transcripts_storage`]: field@crate::types::beta::organization::workspaces::BetaInferenceDataPrivacy::transcripts_storage
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaStorageMember {
    /// No External Storage for this purpose.
    ///
    /// `"type": "internal"`
    #[wire("internal")]
    Internal(BetaInternalStorage),
    /// The organization's External Storage that `external_storage_id` names.
    ///
    /// `"type": "external"`
    #[wire("external")]
    External(BetaExternalStorageMember),
    /// The organization's zero data retention applies. For `safeguards_storage` only.
    ///
    /// `"type": "none"`
    #[wire("none")]
    None(BetaNoStorage),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaStorageMember {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Internal(_) => "internal",
            Self::External(_) => "external",
            Self::None(_) => "none",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaInternalStorage> for BetaStorageMember {
    #[inline]
    fn from(value: BetaInternalStorage) -> Self {
        Self::Internal(value)
    }
}

impl From<BetaExternalStorageMember> for BetaStorageMember {
    #[inline]
    fn from(value: BetaExternalStorageMember) -> Self {
        Self::External(value)
    }
}

impl From<BetaNoStorage> for BetaStorageMember {
    #[inline]
    fn from(value: BetaNoStorage) -> Self {
        Self::None(value)
    }
}

/// The type of the [`BetaInferenceDataPrivacyCreateParam::safeguards_storage`], [`BetaInferenceDataPrivacyUpdateParam::safeguards_storage`],
/// and 2 other fields.
///
/// [`BetaInferenceDataPrivacyCreateParam::safeguards_storage`]: field@crate::types::beta::organization::workspaces::BetaInferenceDataPrivacyCreateParam::safeguards_storage
/// [`BetaInferenceDataPrivacyUpdateParam::safeguards_storage`]: field@crate::types::beta::organization::workspaces::BetaInferenceDataPrivacyUpdateParam::safeguards_storage
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaStorageMemberParam {
    /// No External Storage for this purpose.
    ///
    /// `"type": "internal"`
    #[wire("internal")]
    Internal(BetaInternalStorageParam),
    /// The organization's External Storage that `external_storage_id` names.
    ///
    /// `"type": "external"`
    #[wire("external")]
    External(BetaExternalStorageMemberParam),
    /// The organization's zero data retention applies. For `safeguards_storage` only.
    ///
    /// `"type": "none"`
    #[wire("none")]
    None(BetaNoStorageParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaStorageMemberParam {
    /// Creates a value whose `type` field is `internal`.
    ///
    /// No External Storage for this purpose.
    #[must_use]
    #[inline]
    pub fn internal() -> Self {
        Self::Internal(BetaInternalStorageParam::new())
    }

    /// Creates a value whose `type` field is `external`.
    ///
    /// The organization's External Storage that `external_storage_id` names.
    #[must_use]
    pub fn external(external_storage_id: impl Into<String>) -> Self {
        Self::External(BetaExternalStorageMemberParam::new(external_storage_id))
    }

    /// Creates a value whose `type` field is `none`.
    ///
    /// The organization's zero data retention applies. For `safeguards_storage` only.
    #[must_use]
    #[inline]
    pub fn none() -> Self {
        Self::None(BetaNoStorageParam::new())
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
            Self::Internal(_) => "internal",
            Self::External(_) => "external",
            Self::None(_) => "none",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaInternalStorageParam> for BetaStorageMemberParam {
    #[inline]
    fn from(value: BetaInternalStorageParam) -> Self {
        Self::Internal(value)
    }
}

impl From<BetaExternalStorageMemberParam> for BetaStorageMemberParam {
    #[inline]
    fn from(value: BetaExternalStorageMemberParam) -> Self {
        Self::External(value)
    }
}

impl From<BetaNoStorageParam> for BetaStorageMemberParam {
    #[inline]
    fn from(value: BetaNoStorageParam) -> Self {
        Self::None(value)
    }
}

impl TryFrom<Value> for BetaStorageMemberParam {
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

crate::optional::values!(BetaStorageMemberParam);

/// Returned by [`Workspaces::create`], [`Workspaces::retrieve`], and 2 other methods.
///
/// Also the item type of pages returned by [`Workspaces::list`].
///
/// On the wire: a JSON object with `"type": "workspace"`.
///
/// [`Workspaces::create`]: crate::resources::beta::organization::workspaces::Workspaces::create
/// [`Workspaces::retrieve`]: crate::resources::beta::organization::workspaces::Workspaces::retrieve
/// [`Workspaces::list`]: crate::resources::beta::organization::workspaces::Workspaces::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "workspace")]
#[non_exhaustive]
pub struct BetaWorkspace {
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
    pub data_residency: BetaDataResidency,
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
    /// Where the Workspace's retained inference data and transcript copies go, and whether Anthropic's
    /// human review applies. The API returns this object only if you send `efs-2026-10-01` in the `anthropic-beta`
    /// header. The object includes `safeguards_storage` even if your organization doesn't have External
    /// Storage enabled. Each of the object's other fields appears only if the corresponding feature is enabled.
    #[wire(lazy)]
    pub inference_data_privacy: Option<BetaInferenceDataPrivacy>,
    pub(crate) rest: Rest,
}

impl BetaWorkspace {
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

/// The type of the [`BetaDataResidencyCreateConfig::workspace_geo`] and [`BetaDataResidency::workspace_geo`] fields.
///
/// [`BetaDataResidencyCreateConfig::workspace_geo`]: field@crate::types::beta::organization::workspaces::BetaDataResidencyCreateConfig::workspace_geo
/// [`BetaDataResidency::workspace_geo`]: field@crate::types::beta::organization::workspaces::BetaDataResidency::workspace_geo
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaWorkspaceGeo {
    /// Wire value: `us`.
    Us,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaWorkspaceGeo {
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

impl TryFrom<&str> for BetaWorkspaceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaWorkspaceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaWorkspaceGeo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaWorkspaceGeo {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaWorkspaceGeo {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaWorkspaceGeo {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<BetaWorkspaceGeo>> From<T> for Nullable<BetaWorkspaceGeo> {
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
/// [`Members::retrieve`]: crate::resources::beta::organization::workspaces::members::Members::retrieve
/// [`Members::update`]: crate::resources::beta::organization::workspaces::members::Members::update
/// [`Members::add`]: crate::resources::beta::organization::workspaces::members::Members::add
/// [`Members::list`]: crate::resources::beta::organization::workspaces::members::Members::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "workspace_member")]
#[non_exhaustive]
pub struct BetaWorkspaceMember {
    /// ID of the User.
    pub user_id: String,
    /// ID of the Workspace.
    pub workspace_id: String,
    /// Role of the Workspace Member.
    pub workspace_role: BetaWorkspaceRole,
    pub(crate) rest: Rest,
}

impl BetaWorkspaceMember {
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
/// Also the type of the [`BetaWorkspaceMember::workspace_role`] and [`BetaServiceAccountWorkspaceMember::workspace_role`] fields.
///
/// [`MemberUpdateParams`]: crate::types::beta::organization::workspaces::members::MemberUpdateParams
/// [`BetaServiceAccountWorkspaceMember::workspace_role`]: field@crate::types::beta::organization::service_accounts::BetaServiceAccountWorkspaceMember::workspace_role
/// [`BetaWorkspaceMember::workspace_role`]: field@crate::types::beta::organization::workspaces::BetaWorkspaceMember::workspace_role
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaWorkspaceRole {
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

impl BetaWorkspaceRole {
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

impl TryFrom<&str> for BetaWorkspaceRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaWorkspaceRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaWorkspaceRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaWorkspaceRole {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaWorkspaceRole {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaWorkspaceRole {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`Workspaces::create`](crate::resources::beta::organization::workspaces::Workspaces::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct WorkspaceCreateParams {
    /// Name of the Workspace.
    pub name: String,
    /// Data residency configuration for the workspace. If omitted, defaults to `workspace_geo: "us"`,
    /// `allowed_inference_geos: "unrestricted"`, and `default_inference_geo: "global"`.
    pub data_residency: Nullable<BetaDataResidencyCreateConfig>,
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
    /// Where the Workspace's retained inference data and transcript copies go, and whether Anthropic's
    /// human review applies. Requires `efs-2026-10-01` in the `anthropic-beta` header. The field can't
    /// be null. If you omit it, `human_review` defaults to `enabled`, and both `safeguards_storage`
    /// and `transcripts_storage` default to `internal`. With zero data retention, `safeguards_storage`
    /// defaults to `none` instead. To set this field, use an OAuth token or an API key that belongs
    /// to a user or a service account. An Admin API key can only set `safeguards_storage` to `none`,
    /// and only if the organization is on zero data retention and the change doesn't detach storage.
    pub inference_data_privacy: Nullable<BetaInferenceDataPrivacyCreateParam>,
    /// User-defined tags as string key-value pairs. Keys may not begin with `anthropic`.
    pub tags: Nullable<BTreeMap<String, String>>,
    /// ID of a user profile to attach to the Workspace. Every inference request through the Workspace
    /// must then name this user profile; the API rejects a request that names none or a different one.
    /// The user profile can't be replaced or removed later, and it can't be deleted until every Workspace
    /// that has it is archived.
    pub user_profile_id: Nullable<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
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
            inference_data_privacy: Nullable::Unset,
            tags: Nullable::Unset,
            user_profile_id: Nullable::Unset,
            betas: None,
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
        value: impl crate::IntoNullable<BetaDataResidencyCreateConfig>,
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

    /// Where the Workspace's retained inference data and transcript copies go, and whether Anthropic's
    /// human review applies. Requires `efs-2026-10-01` in the `anthropic-beta` header. The field can't
    /// be null. If you omit it, `human_review` defaults to `enabled`, and both `safeguards_storage`
    /// and `transcripts_storage` default to `internal`. With zero data retention, `safeguards_storage`
    /// defaults to `none` instead. To set this field, use an OAuth token or an API key that belongs
    /// to a user or a service account. An Admin API key can only set `safeguards_storage` to `none`,
    /// and only if the organization is on zero data retention and the change doesn't detach storage.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn inference_data_privacy(
        mut self,
        value: impl crate::IntoNullable<BetaInferenceDataPrivacyCreateParam>,
    ) -> Self {
        self.inference_data_privacy = value.into();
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

    /// Optional header to specify the beta version(s) you want to use.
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

/// Parameters for [`Workspaces::retrieve`](crate::resources::beta::organization::workspaces::Workspaces::retrieve).
///
/// `workspace_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WorkspaceRetrieveParams {
    /// ID of the Workspace.
    pub workspace_id: String,
    /// Optional. Send `efs-2026-10-01` in this header to use this endpoint's beta features: additional
    /// parameters, accepted values and response fields.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl WorkspaceRetrieveParams {
    /// Creates the params from the required `workspace_id`.
    #[must_use]
    pub fn new(workspace_id: impl Into<String>) -> Self {
        Self {
            workspace_id: workspace_id.into(),
            betas: None,
        }
    }

    /// Optional. Send `efs-2026-10-01` in this header to use this endpoint's beta features: additional
    /// parameters, accepted values and response fields.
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

/// Parameters for [`Workspaces::update`](crate::resources::beta::organization::workspaces::Workspaces::update).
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
    pub data_residency: Nullable<BetaDataResidencyUpdateConfig>,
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
    /// Changes to where the Workspace's retained inference data and transcript copies go, and to whether
    /// Anthropic's human review applies. Requires the `efs-2026-10-01` `anthropic-beta` value. An omitted
    /// member is unchanged. Cannot be null. To set this field, use an OAuth token or an API key that
    /// belongs to a user or a service account. An Admin API key can only set `safeguards_storage` to
    /// `none`, and only if the organization is on zero data retention and the change doesn't detach storage.
    pub inference_data_privacy: Nullable<BetaInferenceDataPrivacyUpdateParam>,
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
    /// Optional. Send `efs-2026-10-01` in this header to use this endpoint's beta features: additional
    /// parameters, accepted values and response fields.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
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
            inference_data_privacy: Nullable::Unset,
            name: None,
            tags: Nullable::Unset,
            user_profile_id: None,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// Data residency configuration for the workspace.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn data_residency(
        mut self,
        value: impl crate::IntoNullable<BetaDataResidencyUpdateConfig>,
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

    /// Changes to where the Workspace's retained inference data and transcript copies go, and to whether
    /// Anthropic's human review applies. Requires the `efs-2026-10-01` `anthropic-beta` value. An omitted
    /// member is unchanged. Cannot be null. To set this field, use an OAuth token or an API key that
    /// belongs to a user or a service account. An Admin API key can only set `safeguards_storage` to
    /// `none`, and only if the organization is on zero data retention and the change doesn't detach storage.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn inference_data_privacy(
        mut self,
        value: impl crate::IntoNullable<BetaInferenceDataPrivacyUpdateParam>,
    ) -> Self {
        self.inference_data_privacy = value.into();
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

    /// Optional. Send `efs-2026-10-01` in this header to use this endpoint's beta features: additional
    /// parameters, accepted values and response fields.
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

/// Parameters for [`Workspaces::list`](crate::resources::beta::organization::workspaces::Workspaces::list).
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
    /// Optional. Send `efs-2026-10-01` in this header to use this endpoint's beta features: additional
    /// parameters, accepted values and response fields.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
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

    /// Optional. Send `efs-2026-10-01` in this header to use this endpoint's beta features: additional
    /// parameters, accepted values and response fields.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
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

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`Workspaces::archive`](crate::resources::beta::organization::workspaces::Workspaces::archive).
///
/// `workspace_id` is the only required value, so the method also accepts it alone: `archive("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WorkspaceArchiveParams {
    /// The `workspace_id` field.
    pub workspace_id: String,
    /// Optional. Send `efs-2026-10-01` in this header to use this endpoint's beta features: additional
    /// parameters, accepted values and response fields.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl WorkspaceArchiveParams {
    /// Creates the params from the required `workspace_id`.
    #[must_use]
    pub fn new(workspace_id: impl Into<String>) -> Self {
        Self {
            workspace_id: workspace_id.into(),
            betas: None,
        }
    }

    /// Optional. Send `efs-2026-10-01` in this header to use this endpoint's beta features: additional
    /// parameters, accepted values and response fields.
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
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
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
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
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
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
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
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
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
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
    }
}
