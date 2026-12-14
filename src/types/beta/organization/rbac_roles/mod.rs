// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::{Object, Union};

use crate::{IntoParams, Timestamp, dispatch::RequestParts, types::UnknownVariant, wire::Rest};

/// Params and responses of `client.beta().organization().rbac_roles().permissions()`.
///
/// - [`list`](crate::resources::beta::organization::rbac_roles::permissions::Permissions::list) takes [`PermissionListParams`](crate::types::beta::organization::rbac_roles::permissions::PermissionListParams) and returns pages of [`BetaRbacRolePermission`](crate::types::beta::organization::rbac_roles::permissions::BetaRbacRolePermission).
pub mod permissions;

/// Returned by [`RbacRoles::retrieve`].
///
/// Also the item type of pages returned by [`RbacRoles::list`].
///
/// On the wire: a JSON object with `"type": "rbac_role"`.
///
/// [`RbacRoles::retrieve`]: crate::resources::beta::organization::rbac_roles::RbacRoles::retrieve
/// [`RbacRoles::list`]: crate::resources::beta::organization::rbac_roles::RbacRoles::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "rbac_role")]
#[non_exhaustive]
pub struct BetaRbacRole {
    /// ID of the RBAC Role.
    pub id: String,
    /// RFC 3339 datetime string indicating when the RBAC Role was created.
    pub created_at: Timestamp,
    /// Name of the RBAC Role. For a built-in role, this is Anthropic's name for the access that the
    /// role grants. Anthropic may change this name, so to keep a lasting reference to a role, store its `id`.
    pub display_name: String,
    /// Whether the RBAC Role is built-in or custom. More values of `type` may be added, so do not treat
    /// every role that is not `built_in` as `custom`.
    #[wire(lazy)]
    pub source: BetaRbacRoleSource,
    /// RFC 3339 datetime string indicating when the RBAC Role was last updated.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaRbacRole {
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

/// The type of the [`BetaRbacRole::source`] field.
///
/// [`BetaRbacRole::source`]: field@crate::types::beta::organization::rbac_roles::BetaRbacRole::source
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaRbacRoleSource {
    /// `"type": "built_in"`
    #[wire("built_in")]
    BuiltIn(BetaRbacRoleSourceBuiltIn),
    /// `"type": "custom"`
    #[wire("custom")]
    Custom(BetaRbacRoleSourceCustom),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaRbacRoleSource {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::BuiltIn(_) => "built_in",
            Self::Custom(_) => "custom",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaRbacRoleSourceBuiltIn> for BetaRbacRoleSource {
    #[inline]
    fn from(value: BetaRbacRoleSourceBuiltIn) -> Self {
        Self::BuiltIn(value)
    }
}

impl From<BetaRbacRoleSourceCustom> for BetaRbacRoleSource {
    #[inline]
    fn from(value: BetaRbacRoleSourceCustom) -> Self {
        Self::Custom(value)
    }
}

/// Carried by the [`BetaRbacRoleSource::BuiltIn`] variant.
///
/// On the wire: a JSON object with `"type": "built_in"`.
///
/// [`BetaRbacRoleSource::BuiltIn`]: variant@crate::types::beta::organization::rbac_roles::BetaRbacRoleSource::BuiltIn
#[derive(Clone, Object)]
#[wire(reply, tag = "built_in")]
#[non_exhaustive]
pub struct BetaRbacRoleSourceBuiltIn {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaRbacRoleSource::Custom`] variant.
///
/// On the wire: a JSON object with `"type": "custom"`.
///
/// [`BetaRbacRoleSource::Custom`]: variant@crate::types::beta::organization::rbac_roles::BetaRbacRoleSource::Custom
#[derive(Clone, Object)]
#[wire(reply, tag = "custom")]
#[non_exhaustive]
pub struct BetaRbacRoleSourceCustom {
    pub(crate) rest: Rest,
}

/// Parameters for [`RbacRoles::retrieve`](crate::resources::beta::organization::rbac_roles::RbacRoles::retrieve).
///
/// `rbac_role_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// This struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RbacRoleRetrieveParams {
    /// ID of the RBAC Role.
    pub rbac_role_id: String,
}

impl RbacRoleRetrieveParams {
    /// Creates the params from the required `rbac_role_id`.
    #[must_use]
    pub fn new(rbac_role_id: impl Into<String>) -> Self {
        Self {
            rbac_role_id: rbac_role_id.into(),
        }
    }
}

impl IntoParams<RbacRoleRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<RbacRoleRetrieveParams> {
        RbacRoleRetrieveParams::new(self)
    }
}

impl IntoParams<RbacRoleRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<RbacRoleRetrieveParams> {
        RbacRoleRetrieveParams::new(self)
    }
}

impl IntoParams<RbacRoleRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<RbacRoleRetrieveParams> {
        RbacRoleRetrieveParams::new(self)
    }
}

/// Parameters for [`RbacRoles::list`](crate::resources::beta::organization::rbac_roles::RbacRoles::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct RbacRoleListParams {
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `1000`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Optionally set to the `next_page` token from the previous response.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
}

impl RbacRoleListParams {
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
}

impl RbacRoleRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/rbac_roles/{}",
            crate::dispatch::path_segment("rbac_role_id", &self.rbac_role_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.rbac_roles.retrieve",
                    "/v1/organizations/rbac_roles/{rbac_role_id}",
                )
                .path_ids(&["anthropic.organization.rbac_role.id"])
            },
            http::Method::GET,
            path,
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl RbacRoleListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.rbac_roles.list",
                    "/v1/organizations/rbac_roles",
                )
                .query(&["limit", "page"])
            },
            http::Method::GET,
            "/v1/organizations/rbac_roles",
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .qualifiers(&[("beta", "true")])
    }
}
