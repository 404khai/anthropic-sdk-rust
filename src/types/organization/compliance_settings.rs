// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use wire_derive::{Object, Union};

use crate::{dispatch::RequestParts, types::UnknownVariant, wire::Rest};

/// The type of the [`OrganizationComplianceSettings::state`] field.
///
/// [`OrganizationComplianceSettings::state`]: field@crate::types::organization::compliance_settings::OrganizationComplianceSettings::state
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum ComplianceSettingsState {
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(ComplianceSettingsStateEnabled),
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(ComplianceSettingsStateDisabled),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ComplianceSettingsState {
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

impl From<ComplianceSettingsStateEnabled> for ComplianceSettingsState {
    #[inline]
    fn from(value: ComplianceSettingsStateEnabled) -> Self {
        Self::Enabled(value)
    }
}

impl From<ComplianceSettingsStateDisabled> for ComplianceSettingsState {
    #[inline]
    fn from(value: ComplianceSettingsStateDisabled) -> Self {
        Self::Disabled(value)
    }
}

/// Carried by the [`ComplianceSettingsState::Disabled`] variant.
///
/// On the wire: a JSON object with `"type": "disabled"`.
///
/// [`ComplianceSettingsState::Disabled`]: variant@crate::types::organization::compliance_settings::ComplianceSettingsState::Disabled
#[derive(Clone, Object)]
#[wire(reply, tag = "disabled")]
#[non_exhaustive]
pub struct ComplianceSettingsStateDisabled {
    pub(crate) rest: Rest,
}

/// Carried by the [`ComplianceSettingsStateParam::Disabled`] variant.
///
/// On the wire: a JSON object with `"type": "disabled"`.
///
/// [`ComplianceSettingsStateParam::Disabled`]: variant@crate::types::organization::compliance_settings::ComplianceSettingsStateParam::Disabled
#[derive(Clone, Default, Object)]
#[wire(request, tag = "disabled")]
#[non_exhaustive]
pub struct ComplianceSettingsStateDisabledParam {
    pub(crate) rest: Rest,
}

impl ComplianceSettingsStateDisabledParam {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Carried by the [`ComplianceSettingsState::Enabled`] variant.
///
/// On the wire: a JSON object with `"type": "enabled"`.
///
/// [`ComplianceSettingsState::Enabled`]: variant@crate::types::organization::compliance_settings::ComplianceSettingsState::Enabled
#[derive(Clone, Object)]
#[wire(reply, tag = "enabled")]
#[non_exhaustive]
pub struct ComplianceSettingsStateEnabled {
    pub(crate) rest: Rest,
}

/// Carried by the [`ComplianceSettingsStateParam::Enabled`] variant.
///
/// On the wire: a JSON object with `"type": "enabled"`.
///
/// [`ComplianceSettingsStateParam::Enabled`]: variant@crate::types::organization::compliance_settings::ComplianceSettingsStateParam::Enabled
#[derive(Clone, Default, Object)]
#[wire(request, tag = "enabled")]
#[non_exhaustive]
pub struct ComplianceSettingsStateEnabledParam {
    pub(crate) rest: Rest,
}

impl ComplianceSettingsStateEnabledParam {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The `state` parameter of [`ComplianceSettingUpdateParams`].
///
/// [`ComplianceSettingUpdateParams`]: crate::types::organization::compliance_settings::ComplianceSettingUpdateParams
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum ComplianceSettingsStateParam {
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(ComplianceSettingsStateEnabledParam),
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(ComplianceSettingsStateDisabledParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ComplianceSettingsStateParam {
    /// Creates a value whose `type` field is `enabled`.
    #[must_use]
    #[inline]
    pub fn enabled() -> Self {
        Self::Enabled(ComplianceSettingsStateEnabledParam::new())
    }

    /// Creates a value whose `type` field is `disabled`.
    #[must_use]
    #[inline]
    pub fn disabled() -> Self {
        Self::Disabled(ComplianceSettingsStateDisabledParam::new())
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

impl From<ComplianceSettingsStateEnabledParam> for ComplianceSettingsStateParam {
    #[inline]
    fn from(value: ComplianceSettingsStateEnabledParam) -> Self {
        Self::Enabled(value)
    }
}

impl From<ComplianceSettingsStateDisabledParam> for ComplianceSettingsStateParam {
    #[inline]
    fn from(value: ComplianceSettingsStateDisabledParam) -> Self {
        Self::Disabled(value)
    }
}

impl TryFrom<serde_json::Value> for ComplianceSettingsStateParam {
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

/// Returned by [`ComplianceSettings::retrieve`] and [`ComplianceSettings::update`].
///
/// On the wire: a JSON object with `"type": "compliance_settings"`.
///
/// [`ComplianceSettings::retrieve`]: crate::resources::organization::compliance_settings::ComplianceSettings::retrieve
/// [`ComplianceSettings::update`]: crate::resources::organization::compliance_settings::ComplianceSettings::update
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "compliance_settings")]
#[non_exhaustive]
pub struct OrganizationComplianceSettings {
    /// Whether the Compliance API is enabled for this organization.
    #[wire(lazy)]
    pub state: ComplianceSettingsState,
    pub(crate) rest: Rest,
}

impl OrganizationComplianceSettings {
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

/// Parameters for [`ComplianceSettings::retrieve`](crate::resources::organization::compliance_settings::ComplianceSettings::retrieve).
///
/// The method has no parameters yet, so pass the value of [`new`](Self::new). This struct exists so
/// that the API can add optional parameters later.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ComplianceSettingRetrieveParams {}

impl ComplianceSettingRetrieveParams {
    /// Creates empty params.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Parameters for [`ComplianceSettings::update`](crate::resources::organization::compliance_settings::ComplianceSettings::update).
///
/// These params serialize to the request's JSON body and deserialize from it. Unknown keys in deserialized
/// JSON are kept and sent with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ComplianceSettingUpdateParams {
    /// Desired state. Accepts the string shorthand "enabled" or "disabled" in place of the object form;
    /// the response always returns the canonical object form.
    pub state: ComplianceSettingsStateParam,
    pub(crate) rest: Rest,
}

impl ComplianceSettingUpdateParams {
    /// Creates the params from the required `state`.
    #[must_use]
    pub fn new(state: impl Into<ComplianceSettingsStateParam>) -> Self {
        Self {
            state: state.into(),
            rest: Rest::NONE,
        }
    }

    /// Desired state. Accepts the string shorthand "enabled" or "disabled" in place of the object form;
    /// the response always returns the canonical object form.
    #[must_use]
    pub fn state(mut self, value: impl Into<ComplianceSettingsStateParam>) -> Self {
        self.state = value.into();
        self.rest.reset(Self::SHAPE, "state");
        self
    }
}

impl ComplianceSettingRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        let Self { .. } = self;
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
        .json(self)
    }
}

#[doc(no_inline)]
pub use crate::types::shared::ComplianceApiInUseErrorDetails;
