// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use wire_derive::{Object, StringEnum, Union};

use crate::{
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant, beta::AnthropicBeta},
    wire::Rest,
};

/// Whether Access Transparency is on. Read-only.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAccessTransparency {
    /// The `type` field.
    #[wire(rename = "type")]
    pub transparency_type: BetaAccessTransparencyType,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaAccessTransparency::transparency_type`] field.
///
/// [`BetaAccessTransparency::transparency_type`]: field@crate::types::beta::organization::compliance_settings::BetaAccessTransparency::transparency_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAccessTransparencyType {
    /// Wire value: `disabled`.
    Disabled,
    /// Wire value: `enabled`.
    Enabled,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAccessTransparencyType {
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

impl TryFrom<&str> for BetaAccessTransparencyType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAccessTransparencyType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAccessTransparencyType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAccessTransparencyType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAccessTransparencyType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAccessTransparencyType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Returned by [`ComplianceSettings::retrieve`] and [`ComplianceSettings::update`].
///
/// On the wire: a JSON object with `"type": "compliance_settings"`.
///
/// [`ComplianceSettings::retrieve`]: crate::resources::beta::organization::compliance_settings::ComplianceSettings::retrieve
/// [`ComplianceSettings::update`]: crate::resources::beta::organization::compliance_settings::ComplianceSettings::update
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "compliance_settings")]
#[non_exhaustive]
pub struct BetaComplianceSettings {
    /// Whether the Compliance API is enabled for this organization.
    #[wire(lazy)]
    pub state: BetaComplianceSettingsState,
    /// Read-only. Whether Access Transparency is on for the organization. Returned only when the request
    /// sends the `anthropic-beta: efs-2026-10-01` header and Access Transparency is available to the
    /// organization; otherwise omitted. If the status can't be read, getting Compliance Settings returns
    /// an error; an update still saves, but then reports `disabled` whatever the real status, so get
    /// the settings again to check it.
    #[wire(lazy)]
    pub access_transparency: Option<BetaAccessTransparency>,
    pub(crate) rest: Rest,
}

impl BetaComplianceSettings {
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

/// The type of the [`BetaComplianceSettings::state`] field.
///
/// [`BetaComplianceSettings::state`]: field@crate::types::beta::organization::compliance_settings::BetaComplianceSettings::state
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaComplianceSettingsState {
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaComplianceSettingsStateEnabled),
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaComplianceSettingsStateDisabled),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaComplianceSettingsState {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaComplianceSettingsStateEnabled> for BetaComplianceSettingsState {
    #[inline]
    fn from(value: BetaComplianceSettingsStateEnabled) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaComplianceSettingsStateDisabled> for BetaComplianceSettingsState {
    #[inline]
    fn from(value: BetaComplianceSettingsStateDisabled) -> Self {
        Self::Disabled(value)
    }
}

/// Carried by the [`BetaComplianceSettingsState::Disabled`] variant.
///
/// On the wire: a JSON object with `"type": "disabled"`.
///
/// [`BetaComplianceSettingsState::Disabled`]: variant@crate::types::beta::organization::compliance_settings::BetaComplianceSettingsState::Disabled
#[derive(Clone, Object)]
#[wire(reply, tag = "disabled")]
#[non_exhaustive]
pub struct BetaComplianceSettingsStateDisabled {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComplianceSettingsStateParam::Disabled`] variant.
///
/// On the wire: a JSON object with `"type": "disabled"`.
///
/// [`BetaComplianceSettingsStateParam::Disabled`]: variant@crate::types::beta::organization::compliance_settings::BetaComplianceSettingsStateParam::Disabled
#[derive(Clone, Default, Object)]
#[wire(request, tag = "disabled")]
#[non_exhaustive]
pub struct BetaComplianceSettingsStateDisabledParam {
    pub(crate) rest: Rest,
}

impl BetaComplianceSettingsStateDisabledParam {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Carried by the [`BetaComplianceSettingsState::Enabled`] variant.
///
/// On the wire: a JSON object with `"type": "enabled"`.
///
/// [`BetaComplianceSettingsState::Enabled`]: variant@crate::types::beta::organization::compliance_settings::BetaComplianceSettingsState::Enabled
#[derive(Clone, Object)]
#[wire(reply, tag = "enabled")]
#[non_exhaustive]
pub struct BetaComplianceSettingsStateEnabled {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaComplianceSettingsStateParam::Enabled`] variant.
///
/// On the wire: a JSON object with `"type": "enabled"`.
///
/// [`BetaComplianceSettingsStateParam::Enabled`]: variant@crate::types::beta::organization::compliance_settings::BetaComplianceSettingsStateParam::Enabled
#[derive(Clone, Default, Object)]
#[wire(request, tag = "enabled")]
#[non_exhaustive]
pub struct BetaComplianceSettingsStateEnabledParam {
    pub(crate) rest: Rest,
}

impl BetaComplianceSettingsStateEnabledParam {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The `state` parameter of [`ComplianceSettingUpdateParams`].
///
/// [`ComplianceSettingUpdateParams`]: crate::types::beta::organization::compliance_settings::ComplianceSettingUpdateParams
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaComplianceSettingsStateParam {
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaComplianceSettingsStateEnabledParam),
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaComplianceSettingsStateDisabledParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaComplianceSettingsStateParam {
    /// Creates a value whose `type` field is `enabled`.
    #[must_use]
    #[inline]
    pub fn enabled() -> Self {
        Self::Enabled(BetaComplianceSettingsStateEnabledParam::new())
    }

    /// Creates a value whose `type` field is `disabled`.
    #[must_use]
    #[inline]
    pub fn disabled() -> Self {
        Self::Disabled(BetaComplianceSettingsStateDisabledParam::new())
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
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaComplianceSettingsStateEnabledParam> for BetaComplianceSettingsStateParam {
    #[inline]
    fn from(value: BetaComplianceSettingsStateEnabledParam) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaComplianceSettingsStateDisabledParam> for BetaComplianceSettingsStateParam {
    #[inline]
    fn from(value: BetaComplianceSettingsStateDisabledParam) -> Self {
        Self::Disabled(value)
    }
}

impl TryFrom<serde_json::Value> for BetaComplianceSettingsStateParam {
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

/// Parameters for [`ComplianceSettings::retrieve`](crate::resources::beta::organization::compliance_settings::ComplianceSettings::retrieve).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ComplianceSettingRetrieveParams {
    /// Optional. Send `efs-2026-10-01` in this header to use this endpoint's beta features: additional
    /// parameters, accepted values and response fields.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ComplianceSettingRetrieveParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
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

/// Parameters for [`ComplianceSettings::update`](crate::resources::beta::organization::compliance_settings::ComplianceSettings::update).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComplianceSettingUpdateParams {
    /// Desired state. Accepts the string shorthand "enabled" or "disabled" in place of the object form;
    /// the response always returns the canonical object form.
    pub state: BetaComplianceSettingsStateParam,
    /// Optional. Send `efs-2026-10-01` in this header to use this endpoint's beta features: additional
    /// parameters, accepted values and response fields.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl ComplianceSettingUpdateParams {
    /// Creates the params from the required `state`.
    #[must_use]
    pub fn new(state: impl Into<BetaComplianceSettingsStateParam>) -> Self {
        Self {
            state: state.into(),
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// Desired state. Accepts the string shorthand "enabled" or "disabled" in place of the object form;
    /// the response always returns the canonical object form.
    #[must_use]
    pub fn state(mut self, value: impl Into<BetaComplianceSettingsStateParam>) -> Self {
        self.state = value.into();
        self.rest.reset(Self::SHAPE, "state");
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

impl ComplianceSettingRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.compliance_settings.retrieve",
                    "/v1/organizations/compliance_settings",
                )
            },
            http::Method::GET,
            "/v1/organizations/compliance_settings",
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
    }
}

impl ComplianceSettingUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.compliance_settings.update",
                    "/v1/organizations/compliance_settings",
                )
            },
            http::Method::POST,
            "/v1/organizations/compliance_settings",
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
        .json(self)
    }
}
