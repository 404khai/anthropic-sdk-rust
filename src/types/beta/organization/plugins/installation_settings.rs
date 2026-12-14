// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum};

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownValue,
        beta::{
            AnthropicBeta,
            organization::plugins::{
                BetaPluginInstallationPreference, BetaPluginInstallationTarget,
            },
        },
    },
    wire::{Rest, Wire},
};

/// Confirmation that one target's installation setting was removed, naming the Plugin and the target
/// in place of an ID.
///
/// On the wire: a JSON object with `"type": "plugin_installation_setting_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "plugin_installation_setting_deleted")]
#[non_exhaustive]
pub struct BetaDeletedPluginInstallationSetting {
    /// The Plugin's ID.
    pub plugin_id: String,
    /// Whose setting was removed.
    #[wire(lazy)]
    pub target: BetaPluginInstallationTarget,
    pub(crate) rest: Rest,
}

impl BetaDeletedPluginInstallationSetting {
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

/// The installation setting an organization-owned Plugin holds for one target. It has no ID of its own:
/// it is addressed by the Plugin's ID and the target.
///
/// On the wire: a JSON object with `"type": "plugin_installation_setting"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "plugin_installation_setting")]
#[non_exhaustive]
pub struct BetaPluginInstallationSetting {
    /// When the target was first given a setting for this Plugin.
    pub created_at: Timestamp,
    /// The setting the target holds for this Plugin. One of `required`, `auto_install`, `available`,
    /// `not_available`; a value this API does not yet name is returned as stored.
    pub installation_preference: BetaPluginInstallationPreference,
    /// The Plugin's ID.
    pub plugin_id: String,
    /// Whose setting this is: `organization` (the Plugin's own organization-wide setting) or `rbac_group`
    /// (one RBAC Group's own setting).
    #[wire(lazy)]
    pub target: BetaPluginInstallationTarget,
    /// When its setting last changed.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaPluginInstallationSetting {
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

/// Parameters for [`InstallationSettings::update`](crate::resources::beta::organization::plugins::installation_settings::InstallationSettings::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct InstallationSettingUpdateParams {
    /// ID of the Plugin (prefixed `plugin_`).
    #[wire(beside)]
    pub plugin_id: String,
    /// The target whose setting is written: the literal `organization` for the Plugin's organization-wide
    /// setting, or an RBAC Group's ID (prefixed `rbac_group_`) for that group's own setting. Writing
    /// the `organization` target stops the Plugin from inheriting its marketplace's default, even when
    /// the value written equals that default.
    #[wire(beside)]
    pub target: String,
    /// The installation setting the target is to hold for this Plugin: one of `required`, `auto_install`,
    /// `available`, `not_available`.
    pub installation_preference: BetaPluginInstallationPreference,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl InstallationSettingUpdateParams {
    /// The installation setting the target is to hold for this Plugin: one of `required`, `auto_install`,
    /// `available`, `not_available`.
    #[must_use]
    pub fn installation_preference(
        mut self,
        value: impl Into<BetaPluginInstallationPreference>,
    ) -> Self {
        self.installation_preference = value.into();
        self.rest.reset(Self::SHAPE, "installation_preference");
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

/// A builder for [`InstallationSettingUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `plugin_id`
/// - `target`
/// - `installation_preference`
#[must_use]
pub struct InstallationSettingUpdateParamsBuilder<_S>(
    InstallationSettingUpdateParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum plugin_id {}

    #[derive(Debug)]
    pub enum target {}

    #[derive(Debug)]
    pub enum installation_preference {}

    impl InstallationSettingUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](InstallationSettingUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> InstallationSettingUpdateParamsBuilder<(
            Unset<plugin_id>,
            Unset<target>,
            Unset<installation_preference>,
        )> {
            let blank = Self {
                plugin_id: Wire::empty(),
                target: Wire::empty(),
                installation_preference: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            InstallationSettingUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> InstallationSettingUpdateParamsBuilder<(_S1, _S2, _S3)> {
    /// Sets [`plugin_id`](field@InstallationSettingUpdateParams::plugin_id).
    #[inline]
    pub fn plugin_id(
        mut self,
        value: impl Into<String>,
    ) -> InstallationSettingUpdateParamsBuilder<(Set, _S2, _S3)> {
        self.0.plugin_id = value.into();
        InstallationSettingUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`target`](field@InstallationSettingUpdateParams::target).
    #[inline]
    pub fn target(
        mut self,
        value: impl Into<String>,
    ) -> InstallationSettingUpdateParamsBuilder<(_S1, Set, _S3)> {
        self.0.target = value.into();
        InstallationSettingUpdateParamsBuilder(self.0, PhantomData)
    }

    /// The installation setting the target is to hold for this Plugin: one of `required`, `auto_install`,
    /// `available`, `not_available`.
    #[inline]
    pub fn installation_preference(
        mut self,
        value: impl Into<BetaPluginInstallationPreference>,
    ) -> InstallationSettingUpdateParamsBuilder<(_S1, _S2, Set)> {
        self.0 = self.0.installation_preference(value);
        InstallationSettingUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> InstallationSettingUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> InstallationSettingUpdateParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@InstallationSettingUpdateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`InstallationSettingUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for InstallationSettingUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for InstallationSettingUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("InstallationSettingUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Only settings for this kind of target: `organization` (the organization-wide setting) or `rbac_group`
/// (an RBAC Group's).
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum InstallationSettingListTargetType {
    /// Wire value: `organization`.
    Organization,
    /// Wire value: `rbac_group`.
    RbacGroup,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl InstallationSettingListTargetType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Organization => "organization",
            Self::RbacGroup => "rbac_group",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["organization", "rbac_group"]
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
            "rbac_group" => Some(Self::RbacGroup),
            _ => None,
        }
    }
}

impl TryFrom<&str> for InstallationSettingListTargetType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for InstallationSettingListTargetType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for InstallationSettingListTargetType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for InstallationSettingListTargetType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for InstallationSettingListTargetType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for InstallationSettingListTargetType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(InstallationSettingListTargetType);

/// Parameters for [`InstallationSettings::list`](crate::resources::beta::organization::plugins::installation_settings::InstallationSettings::list).
///
/// `plugin_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InstallationSettingListParams {
    /// ID of the Plugin (prefixed `plugin_`).
    pub plugin_id: String,
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `100`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    ///
    /// Sent as the `organization_id` query parameter.
    pub organization_id: Option<String>,
    /// Optionally set to the `next_page` token from the previous response.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Only settings for this kind of target: `organization` (the organization-wide setting) or `rbac_group`
    /// (an RBAC Group's).
    ///
    /// Sent as the `target_type` query parameter.
    pub target_type: Option<InstallationSettingListTargetType>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl InstallationSettingListParams {
    /// Creates the params from the required `plugin_id`.
    #[must_use]
    pub fn new(plugin_id: impl Into<String>) -> Self {
        Self {
            plugin_id: plugin_id.into(),
            limit: None,
            organization_id: None,
            page: None,
            target_type: None,
            betas: None,
        }
    }

    /// Number of items to return per page.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    #[must_use]
    pub fn organization_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.organization_id = value.into_option();
        self
    }

    /// Optionally set to the `next_page` token from the previous response.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Only settings for this kind of target: `organization` (the organization-wide setting) or `rbac_group`
    /// (an RBAC Group's).
    #[must_use]
    pub fn target_type(
        mut self,
        value: impl crate::IntoOption<InstallationSettingListTargetType>,
    ) -> Self {
        self.target_type = value.into_option();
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

impl IntoParams<InstallationSettingListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<InstallationSettingListParams> {
        InstallationSettingListParams::new(self)
    }
}

impl IntoParams<InstallationSettingListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<InstallationSettingListParams> {
        InstallationSettingListParams::new(self)
    }
}

impl IntoParams<InstallationSettingListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<InstallationSettingListParams> {
        InstallationSettingListParams::new(self)
    }
}

/// Parameters for [`InstallationSettings::remove`](crate::resources::beta::organization::plugins::installation_settings::InstallationSettings::remove).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InstallationSettingRemoveParams {
    /// ID of the Plugin (prefixed `plugin_`).
    pub plugin_id: String,
    /// The target whose own setting is removed: the literal `organization` for the Plugin's organization-wide
    /// setting, or an RBAC Group's ID (prefixed `rbac_group_`) for that group's own setting. Removing
    /// the `organization` setting returns the Plugin to its marketplace's default.
    pub target: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl InstallationSettingRemoveParams {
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

/// A builder for [`InstallationSettingRemoveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `plugin_id`
/// - `target`
#[must_use]
pub struct InstallationSettingRemoveParamsBuilder<_S>(
    InstallationSettingRemoveParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum plugin_id {}

    #[derive(Debug)]
    pub enum target {}

    impl InstallationSettingRemoveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](InstallationSettingRemoveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> InstallationSettingRemoveParamsBuilder<(Unset<plugin_id>, Unset<target>)>
        {
            let blank = Self {
                plugin_id: Wire::empty(),
                target: Wire::empty(),
                betas: Wire::empty(),
            };
            InstallationSettingRemoveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> InstallationSettingRemoveParamsBuilder<(_S1, _S2)> {
    /// Sets [`plugin_id`](field@InstallationSettingRemoveParams::plugin_id).
    #[inline]
    pub fn plugin_id(
        mut self,
        value: impl Into<String>,
    ) -> InstallationSettingRemoveParamsBuilder<(Set, _S2)> {
        self.0.plugin_id = value.into();
        InstallationSettingRemoveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`target`](field@InstallationSettingRemoveParams::target).
    #[inline]
    pub fn target(
        mut self,
        value: impl Into<String>,
    ) -> InstallationSettingRemoveParamsBuilder<(_S1, Set)> {
        self.0.target = value.into();
        InstallationSettingRemoveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> InstallationSettingRemoveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> InstallationSettingRemoveParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@InstallationSettingRemoveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for InstallationSettingRemoveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for InstallationSettingRemoveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("InstallationSettingRemoveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl InstallationSettingUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/plugins/{}/installation_settings/{}",
            crate::dispatch::path_segment("plugin_id", &self.plugin_id)?,
            crate::dispatch::path_segment("target", &self.target)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugins.installation_settings.update",
                    "/v1/organizations/plugins/{plugin_id}/installation_settings/{target}",
                )
                .path_ids(&[
                    "anthropic.organization.plugin.id",
                    "anthropic.organization.plugin.installation_setting.id",
                ])
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl InstallationSettingListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/plugins/{}/installation_settings",
            crate::dispatch::path_segment("plugin_id", &self.plugin_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugins.installation_settings.list",
                    "/v1/organizations/plugins/{plugin_id}/installation_settings",
                )
                .query(&["limit", "organization_id", "page", "target_type"])
                .path_ids(&["anthropic.organization.plugin.id"])
            },
            http::Method::GET,
            path,
        )
        .query("limit", &self.limit)
        .query("organization_id", &self.organization_id)
        .query("page", &self.page)
        .query("target_type", &self.target_type)
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
    }
}

impl InstallationSettingRemoveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/plugins/{}/installation_settings/{}",
            crate::dispatch::path_segment("plugin_id", &self.plugin_id)?,
            crate::dispatch::path_segment("target", &self.target)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugins.installation_settings.remove",
                    "/v1/organizations/plugins/{plugin_id}/installation_settings/{target}",
                )
                .path_ids(&[
                    "anthropic.organization.plugin.id",
                    "anthropic.organization.plugin.installation_setting.id",
                ])
            },
            http::Method::DELETE,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
    }
}
