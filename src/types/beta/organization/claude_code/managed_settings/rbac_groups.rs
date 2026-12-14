// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, Union};

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownVariant, beta::AnthropicBeta},
    wire::{Rest, Wire},
};

/// Returned by [`RbacGroups::retrieve`] and [`RbacGroups::set`].
///
/// On the wire: a JSON object with `"type": "claude_code_rbac_group_managed_settings"`.
///
/// [`RbacGroups::retrieve`]: crate::resources::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroups::retrieve
/// [`RbacGroups::set`]: crate::resources::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroups::set
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "claude_code_rbac_group_managed_settings")]
#[non_exhaustive]
pub struct BetaClaudeCodeRbacGroupManagedSettings {
    /// When the settings document this group uses was first stored, in RFC 3339 format. This can be earlier
    /// than when the group got its settings, and it changes if the group gets a different document.
    pub created_at: Timestamp,
    /// The RBAC Group's ID, prefixed `rbac_group_`.
    pub rbac_group_id: String,
    /// Whether the group is still one of the organization's RBAC Groups. Its `type` is `active` if it
    /// is, `deleted` if it is not, and `unknown` if that cannot be checked right now. A deleted group's
    /// settings stay in `rbac_group_order` but match no member.
    #[wire(lazy)]
    pub rbac_group_status: BetaClaudeCodeRbacGroupStatus,
    /// The group's settings document, or `null` if it can no longer be read. Replacing it fixes this.
    #[wire(required)]
    pub settings: Option<Value>,
    /// When this group's settings or its position in the order last changed, in RFC 3339 format. Its
    /// position changes whenever the number of groups ahead of it changes.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaClaudeCodeRbacGroupManagedSettings {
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

/// The item type of pages returned by [`RbacGroups::list`].
///
/// On the wire: a JSON object with `"type": "claude_code_rbac_group_managed_settings_summary"`.
///
/// [`RbacGroups::list`]: crate::resources::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroups::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "claude_code_rbac_group_managed_settings_summary")]
#[non_exhaustive]
pub struct BetaClaudeCodeRbacGroupManagedSettingsSummary {
    /// When the settings document this group uses was first stored, in RFC 3339 format. This can be earlier
    /// than when the group got its settings, and it changes if the group gets a different document.
    pub created_at: Timestamp,
    /// The RBAC Group's ID, prefixed `rbac_group_`.
    pub rbac_group_id: String,
    /// Whether the group is still one of the organization's RBAC Groups. Its `type` is `active` if it
    /// is, `deleted` if it is not, and `unknown` if that cannot be checked right now. A deleted group's
    /// settings stay in `rbac_group_order` but match no member.
    #[wire(lazy)]
    pub rbac_group_status: BetaClaudeCodeRbacGroupStatus,
    /// When this group's settings or its position in the order last changed, in RFC 3339 format. Its
    /// position changes whenever the number of groups ahead of it changes.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaClaudeCodeRbacGroupManagedSettings::rbac_group_status`] and [`BetaClaudeCodeRbacGroupManagedSettingsSummary::rbac_group_status`] fields.
///
/// [`BetaClaudeCodeRbacGroupManagedSettings::rbac_group_status`]: field@crate::types::beta::organization::claude_code::managed_settings::rbac_groups::BetaClaudeCodeRbacGroupManagedSettings::rbac_group_status
/// [`BetaClaudeCodeRbacGroupManagedSettingsSummary::rbac_group_status`]: field@crate::types::beta::organization::claude_code::managed_settings::rbac_groups::BetaClaudeCodeRbacGroupManagedSettingsSummary::rbac_group_status
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaClaudeCodeRbacGroupStatus {
    /// `"type": "active"`
    #[wire("active")]
    Active(BetaClaudeCodeRbacGroupStatusActive),
    /// `"type": "deleted"`
    #[wire("deleted")]
    Deleted(BetaClaudeCodeRbacGroupStatusDeleted),
    /// `"type": "unknown"`
    #[doc(alias = "unknown")]
    #[wire("unknown")]
    UnknownValue(BetaClaudeCodeRbacGroupStatusUnknown),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClaudeCodeRbacGroupStatus {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Active(_) => "active",
            Self::Deleted(_) => "deleted",
            Self::UnknownValue(_) => "unknown",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaClaudeCodeRbacGroupStatusActive> for BetaClaudeCodeRbacGroupStatus {
    #[inline]
    fn from(value: BetaClaudeCodeRbacGroupStatusActive) -> Self {
        Self::Active(value)
    }
}

impl From<BetaClaudeCodeRbacGroupStatusDeleted> for BetaClaudeCodeRbacGroupStatus {
    #[inline]
    fn from(value: BetaClaudeCodeRbacGroupStatusDeleted) -> Self {
        Self::Deleted(value)
    }
}

impl From<BetaClaudeCodeRbacGroupStatusUnknown> for BetaClaudeCodeRbacGroupStatus {
    #[inline]
    fn from(value: BetaClaudeCodeRbacGroupStatusUnknown) -> Self {
        Self::UnknownValue(value)
    }
}

/// Carried by the [`BetaClaudeCodeRbacGroupStatus::Active`] variant.
///
/// On the wire: a JSON object with `"type": "active"`.
///
/// [`BetaClaudeCodeRbacGroupStatus::Active`]: variant@crate::types::beta::organization::claude_code::managed_settings::rbac_groups::BetaClaudeCodeRbacGroupStatus::Active
#[derive(Clone, Object)]
#[wire(reply, tag = "active")]
#[non_exhaustive]
pub struct BetaClaudeCodeRbacGroupStatusActive {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaClaudeCodeRbacGroupStatus::Deleted`] variant.
///
/// On the wire: a JSON object with `"type": "deleted"`.
///
/// [`BetaClaudeCodeRbacGroupStatus::Deleted`]: variant@crate::types::beta::organization::claude_code::managed_settings::rbac_groups::BetaClaudeCodeRbacGroupStatus::Deleted
#[derive(Clone, Object)]
#[wire(reply, tag = "deleted")]
#[non_exhaustive]
pub struct BetaClaudeCodeRbacGroupStatusDeleted {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaClaudeCodeRbacGroupStatus::UnknownValue`] variant.
///
/// On the wire: a JSON object with `"type": "unknown"`.
///
/// [`BetaClaudeCodeRbacGroupStatus::UnknownValue`]: variant@crate::types::beta::organization::claude_code::managed_settings::rbac_groups::BetaClaudeCodeRbacGroupStatus::UnknownValue
#[derive(Clone, Object)]
#[wire(reply, tag = "unknown")]
#[non_exhaustive]
pub struct BetaClaudeCodeRbacGroupStatusUnknown {
    pub(crate) rest: Rest,
}

/// Returned by [`RbacGroups::delete`].
///
/// On the wire: a JSON object with `"type": "claude_code_rbac_group_managed_settings_deleted"`.
///
/// [`RbacGroups::delete`]: crate::resources::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroups::delete
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "claude_code_rbac_group_managed_settings_deleted")]
#[non_exhaustive]
pub struct BetaDeletedClaudeCodeRbacGroupManagedSettings {
    /// The RBAC Group's ID, prefixed `rbac_group_`.
    pub rbac_group_id: String,
    pub(crate) rest: Rest,
}

impl BetaDeletedClaudeCodeRbacGroupManagedSettings {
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

/// Parameters for [`RbacGroups::retrieve`](crate::resources::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroups::retrieve).
///
/// `rbac_group_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RbacGroupRetrieveParams {
    /// The RBAC Group's ID, prefixed `rbac_group_`.
    pub rbac_group_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-claude-code-managed-settings-2026-10-06`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl RbacGroupRetrieveParams {
    /// Creates the params from the required `rbac_group_id`.
    #[must_use]
    pub fn new(rbac_group_id: impl Into<String>) -> Self {
        Self {
            rbac_group_id: rbac_group_id.into(),
            betas: None,
        }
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

impl IntoParams<RbacGroupRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<RbacGroupRetrieveParams> {
        RbacGroupRetrieveParams::new(self)
    }
}

impl IntoParams<RbacGroupRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<RbacGroupRetrieveParams> {
        RbacGroupRetrieveParams::new(self)
    }
}

impl IntoParams<RbacGroupRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<RbacGroupRetrieveParams> {
        RbacGroupRetrieveParams::new(self)
    }
}

/// Parameters for [`RbacGroups::list`](crate::resources::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroups::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct RbacGroupListParams {
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `100`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Optionally set to the `next_page` token from the previous response.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-claude-code-managed-settings-2026-10-06`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl RbacGroupListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of items to return per page.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Optionally set to the `next_page` token from the previous response.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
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

/// Parameters for [`RbacGroups::delete`](crate::resources::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroups::delete).
///
/// `rbac_group_id` is the only required value, so the method also accepts it alone: `delete("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RbacGroupDeleteParams {
    /// The RBAC Group's ID, prefixed `rbac_group_`.
    pub rbac_group_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-claude-code-managed-settings-2026-10-06`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl RbacGroupDeleteParams {
    /// Creates the params from the required `rbac_group_id`.
    #[must_use]
    pub fn new(rbac_group_id: impl Into<String>) -> Self {
        Self {
            rbac_group_id: rbac_group_id.into(),
            betas: None,
        }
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

impl IntoParams<RbacGroupDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<RbacGroupDeleteParams> {
        RbacGroupDeleteParams::new(self)
    }
}

impl IntoParams<RbacGroupDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<RbacGroupDeleteParams> {
        RbacGroupDeleteParams::new(self)
    }
}

impl IntoParams<RbacGroupDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<RbacGroupDeleteParams> {
        RbacGroupDeleteParams::new(self)
    }
}

/// Parameters for [`RbacGroups::set`](crate::resources::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroups::set).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct RbacGroupSetParams {
    /// The RBAC Group's ID, prefixed `rbac_group_`.
    #[wire(beside)]
    pub rbac_group_id: String,
    /// The whole settings document, a JSON object of Claude Code managed settings. It replaces any stored
    /// document. At most 1 MiB, measured as compact JSON with non-ASCII characters written as Unicode escapes.
    pub settings: Value,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-claude-code-managed-settings-2026-10-06`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl RbacGroupSetParams {
    /// The whole settings document, a JSON object of Claude Code managed settings. It replaces any stored
    /// document. At most 1 MiB, measured as compact JSON with non-ASCII characters written as Unicode escapes.
    #[must_use]
    pub fn settings(mut self, value: impl Into<Value>) -> Self {
        self.settings = value.into();
        self.rest.reset(Self::SHAPE, "settings");
        self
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

/// A builder for [`RbacGroupSetParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `rbac_group_id`
/// - `settings`
#[must_use]
pub struct RbacGroupSetParamsBuilder<_S>(RbacGroupSetParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum rbac_group_id {}

    #[derive(Debug)]
    pub enum settings {}

    impl RbacGroupSetParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](RbacGroupSetParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> RbacGroupSetParamsBuilder<(Unset<rbac_group_id>, Unset<settings>)> {
            let blank = Self {
                rbac_group_id: Wire::empty(),
                settings: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            RbacGroupSetParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> RbacGroupSetParamsBuilder<(_S1, _S2)> {
    /// Sets [`rbac_group_id`](field@RbacGroupSetParams::rbac_group_id).
    #[inline]
    pub fn rbac_group_id(
        mut self,
        value: impl Into<String>,
    ) -> RbacGroupSetParamsBuilder<(Set, _S2)> {
        self.0.rbac_group_id = value.into();
        RbacGroupSetParamsBuilder(self.0, PhantomData)
    }

    /// The whole settings document, a JSON object of Claude Code managed settings. It replaces any stored
    /// document. At most 1 MiB, measured as compact JSON with non-ASCII characters written as Unicode escapes.
    #[inline]
    pub fn settings(mut self, value: impl Into<Value>) -> RbacGroupSetParamsBuilder<(_S1, Set)> {
        self.0 = self.0.settings(value);
        RbacGroupSetParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> RbacGroupSetParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> RbacGroupSetParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-claude-code-managed-settings-2026-10-06`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@RbacGroupSetParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`RbacGroupSetParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for RbacGroupSetParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for RbacGroupSetParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("RbacGroupSetParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl RbacGroupRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_code/managed_settings/rbac_groups/{}",
            crate::dispatch::path_segment("rbac_group_id", &self.rbac_group_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_code.managed_settings.rbac_groups.retrieve",
                    "/v1/organizations/claude_code/managed_settings/rbac_groups/{rbac_group_id}",
                )
                .path_ids(&["anthropic.organization.claude_code.managed_setting.rbac_group.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "ce-claude-code-managed-settings-2026-10-06",
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl RbacGroupListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_code.managed_settings.rbac_groups.list",
                    "/v1/organizations/claude_code/managed_settings/rbac_groups",
                )
                .query(&["limit", "page"])
            },
            http::Method::GET,
            "/v1/organizations/claude_code/managed_settings/rbac_groups",
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header(
            "anthropic-beta",
            &self.betas,
            "ce-claude-code-managed-settings-2026-10-06",
        )
        .qualifiers(&[("beta", "true")])
    }
}

impl RbacGroupDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_code/managed_settings/rbac_groups/{}",
            crate::dispatch::path_segment("rbac_group_id", &self.rbac_group_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_code.managed_settings.rbac_groups.delete",
                    "/v1/organizations/claude_code/managed_settings/rbac_groups/{rbac_group_id}",
                )
                .path_ids(&["anthropic.organization.claude_code.managed_setting.rbac_group.id"])
            },
            http::Method::DELETE,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "ce-claude-code-managed-settings-2026-10-06",
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl RbacGroupSetParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_code/managed_settings/rbac_groups/{}",
            crate::dispatch::path_segment("rbac_group_id", &self.rbac_group_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_code.managed_settings.rbac_groups.set",
                    "/v1/organizations/claude_code/managed_settings/rbac_groups/{rbac_group_id}",
                )
                .path_ids(&["anthropic.organization.claude_code.managed_setting.rbac_group.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "ce-claude-code-managed-settings-2026-10-06",
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}
