// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use wire_derive::{Object, Union};

use crate::{
    Timestamp,
    dispatch::RequestParts,
    types::{UnknownVariant, beta::AnthropicBeta},
    wire::Rest,
};

/// Returned by [`Configuration::retrieve`] and [`Configuration::update`].
///
/// On the wire: a JSON object with `"type": "claude_code_managed_settings_configuration"`.
///
/// [`Configuration::retrieve`]: crate::resources::beta::organization::claude_code::managed_settings::configuration::Configuration::retrieve
/// [`Configuration::update`]: crate::resources::beta::organization::claude_code::managed_settings::configuration::Configuration::update
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "claude_code_managed_settings_configuration")]
#[non_exhaustive]
pub struct BetaClaudeCodeManagedSettingsConfiguration {
    /// How the organization serves managed settings. In `organization` mode every member receives the
    /// organization settings, which are set in claude.ai. In `rbac_groups` mode each member receives
    /// the settings of the first RBAC Group in `rbac_group_order` that they belong to. A member in none
    /// of them receives the default settings, or no settings if no default is set.
    #[wire(lazy)]
    pub mode: BetaClaudeCodeManagedSettingsMode,
    /// When the mode last changed, in RFC 3339 format, or `null` if it never has.
    #[wire(required)]
    pub mode_updated_at: Option<Timestamp>,
    /// The ID of every RBAC Group with settings, deleted groups included, highest precedence first.
    pub rbac_group_order: Vec<String>,
    /// An opaque version of `rbac_group_order`, which changes whenever the order does. Send it back
    /// with a new order.
    pub rbac_group_order_version: String,
    pub(crate) rest: Rest,
}

impl BetaClaudeCodeManagedSettingsConfiguration {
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

/// The type of the [`BetaClaudeCodeManagedSettingsConfiguration::mode`] field.
///
/// [`BetaClaudeCodeManagedSettingsConfiguration::mode`]: field@crate::types::beta::organization::claude_code::managed_settings::configuration::BetaClaudeCodeManagedSettingsConfiguration::mode
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaClaudeCodeManagedSettingsMode {
    /// `"type": "organization"`
    #[wire("organization")]
    Organization(BetaClaudeCodeManagedSettingsOrganizationMode),
    /// `"type": "rbac_groups"`
    #[wire("rbac_groups")]
    RbacGroups(BetaClaudeCodeManagedSettingsRbacGroupsMode),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClaudeCodeManagedSettingsMode {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Organization(_) => "organization",
            Self::RbacGroups(_) => "rbac_groups",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaClaudeCodeManagedSettingsOrganizationMode> for BetaClaudeCodeManagedSettingsMode {
    #[inline]
    fn from(value: BetaClaudeCodeManagedSettingsOrganizationMode) -> Self {
        Self::Organization(value)
    }
}

impl From<BetaClaudeCodeManagedSettingsRbacGroupsMode> for BetaClaudeCodeManagedSettingsMode {
    #[inline]
    fn from(value: BetaClaudeCodeManagedSettingsRbacGroupsMode) -> Self {
        Self::RbacGroups(value)
    }
}

/// The `mode` parameter of [`ConfigurationUpdateParams`].
///
/// [`ConfigurationUpdateParams`]: crate::types::beta::organization::claude_code::managed_settings::configuration::ConfigurationUpdateParams
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaClaudeCodeManagedSettingsModeParam {
    /// `"type": "organization"`
    #[wire("organization")]
    Organization(BetaClaudeCodeManagedSettingsOrganizationModeParam),
    /// `"type": "rbac_groups"`
    #[wire("rbac_groups")]
    RbacGroups(BetaClaudeCodeManagedSettingsRbacGroupsModeParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClaudeCodeManagedSettingsModeParam {
    /// Creates a value whose `type` field is `organization`.
    #[must_use]
    #[inline]
    pub fn organization() -> Self {
        Self::Organization(BetaClaudeCodeManagedSettingsOrganizationModeParam::new())
    }

    /// Creates a value whose `type` field is `rbac_groups`.
    #[must_use]
    #[inline]
    pub fn rbac_groups() -> Self {
        Self::RbacGroups(BetaClaudeCodeManagedSettingsRbacGroupsModeParam::new())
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
            Self::Organization(_) => "organization",
            Self::RbacGroups(_) => "rbac_groups",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaClaudeCodeManagedSettingsOrganizationModeParam>
    for BetaClaudeCodeManagedSettingsModeParam
{
    #[inline]
    fn from(value: BetaClaudeCodeManagedSettingsOrganizationModeParam) -> Self {
        Self::Organization(value)
    }
}

impl From<BetaClaudeCodeManagedSettingsRbacGroupsModeParam>
    for BetaClaudeCodeManagedSettingsModeParam
{
    #[inline]
    fn from(value: BetaClaudeCodeManagedSettingsRbacGroupsModeParam) -> Self {
        Self::RbacGroups(value)
    }
}

impl TryFrom<serde_json::Value> for BetaClaudeCodeManagedSettingsModeParam {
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

crate::optional::values!(BetaClaudeCodeManagedSettingsModeParam);

/// Carried by the [`BetaClaudeCodeManagedSettingsMode::Organization`] variant.
///
/// On the wire: a JSON object with `"type": "organization"`.
///
/// [`BetaClaudeCodeManagedSettingsMode::Organization`]: variant@crate::types::beta::organization::claude_code::managed_settings::configuration::BetaClaudeCodeManagedSettingsMode::Organization
#[derive(Clone, Object)]
#[wire(reply, tag = "organization")]
#[non_exhaustive]
pub struct BetaClaudeCodeManagedSettingsOrganizationMode {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaClaudeCodeManagedSettingsModeParam::Organization`] variant.
///
/// On the wire: a JSON object with `"type": "organization"`.
///
/// [`BetaClaudeCodeManagedSettingsModeParam::Organization`]: variant@crate::types::beta::organization::claude_code::managed_settings::configuration::BetaClaudeCodeManagedSettingsModeParam::Organization
#[derive(Clone, Default, Object)]
#[wire(request, tag = "organization")]
#[non_exhaustive]
pub struct BetaClaudeCodeManagedSettingsOrganizationModeParam {
    pub(crate) rest: Rest,
}

impl BetaClaudeCodeManagedSettingsOrganizationModeParam {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Carried by the [`BetaClaudeCodeManagedSettingsMode::RbacGroups`] variant.
///
/// On the wire: a JSON object with `"type": "rbac_groups"`.
///
/// [`BetaClaudeCodeManagedSettingsMode::RbacGroups`]: variant@crate::types::beta::organization::claude_code::managed_settings::configuration::BetaClaudeCodeManagedSettingsMode::RbacGroups
#[derive(Clone, Object)]
#[wire(reply, tag = "rbac_groups")]
#[non_exhaustive]
pub struct BetaClaudeCodeManagedSettingsRbacGroupsMode {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaClaudeCodeManagedSettingsModeParam::RbacGroups`] variant.
///
/// On the wire: a JSON object with `"type": "rbac_groups"`.
///
/// [`BetaClaudeCodeManagedSettingsModeParam::RbacGroups`]: variant@crate::types::beta::organization::claude_code::managed_settings::configuration::BetaClaudeCodeManagedSettingsModeParam::RbacGroups
#[derive(Clone, Default, Object)]
#[wire(request, tag = "rbac_groups")]
#[non_exhaustive]
pub struct BetaClaudeCodeManagedSettingsRbacGroupsModeParam {
    pub(crate) rest: Rest,
}

impl BetaClaudeCodeManagedSettingsRbacGroupsModeParam {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Parameters for [`Configuration::retrieve`](crate::resources::beta::organization::claude_code::managed_settings::configuration::Configuration::retrieve).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ConfigurationRetrieveParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-claude-code-managed-settings-2026-10-06`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ConfigurationRetrieveParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-claude-code-managed-settings-2026-10-06`.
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

/// Parameters for [`Configuration::update`](crate::resources::beta::organization::claude_code::managed_settings::configuration::Configuration::update).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ConfigurationUpdateParams {
    /// The new mode, as an object such as `{"type": "rbac_groups"}`.
    pub mode: Option<BetaClaudeCodeManagedSettingsModeParam>,
    /// Every RBAC Group that has settings, each listed once, in the new order, highest precedence first.
    /// Requires `rbac_group_order_version`.
    pub rbac_group_order: Option<Vec<String>>,
    /// The `rbac_group_order_version` from the read this change is based on. Requires `rbac_group_order`.
    pub rbac_group_order_version: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-claude-code-managed-settings-2026-10-06`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl ConfigurationUpdateParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The new mode, as an object such as `{"type": "rbac_groups"}`.
    #[must_use]
    pub fn mode(
        mut self,
        value: impl crate::IntoOption<BetaClaudeCodeManagedSettingsModeParam>,
    ) -> Self {
        self.mode = value.into_option();
        self
    }

    /// Every RBAC Group that has settings, each listed once, in the new order, highest precedence first.
    /// Requires `rbac_group_order_version`.
    #[must_use]
    pub fn rbac_group_order(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.rbac_group_order = value.into_option();
        self
    }

    /// The `rbac_group_order_version` from the read this change is based on. Requires `rbac_group_order`.
    #[must_use]
    pub fn rbac_group_order_version(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.rbac_group_order_version = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-claude-code-managed-settings-2026-10-06`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`rbac_group_order`](field@Self::rbac_group_order).
    #[must_use]
    pub fn add_rbac_group_order(mut self, value: impl Into<String>) -> Self {
        self.rbac_group_order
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

impl ConfigurationRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_code.managed_settings.configuration.retrieve",
                    "/v1/organizations/claude_code/managed_settings/configuration",
                )
            },
            http::Method::GET,
            "/v1/organizations/claude_code/managed_settings/configuration",
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "ce-claude-code-managed-settings-2026-10-06",
        )
        .qualifiers(&[("beta", "true")])
    }
}

impl ConfigurationUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_code.managed_settings.configuration.update",
                    "/v1/organizations/claude_code/managed_settings/configuration",
                )
            },
            http::Method::POST,
            "/v1/organizations/claude_code/managed_settings/configuration",
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "ce-claude-code-managed-settings-2026-10-06",
        )
        .qualifiers(&[("beta", "true")])
        .json(self)
    }
}
