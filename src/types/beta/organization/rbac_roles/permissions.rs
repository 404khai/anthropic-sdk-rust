// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::{Object, Union};

use crate::{IntoParams, dispatch::RequestParts, types::UnknownVariant, wire::Rest};

/// Carried by the [`BetaRbacRolePermissionResource::AllConnectors`] variant.
///
/// On the wire: a JSON object with `"type": "all_connectors"`.
///
/// [`BetaRbacRolePermissionResource::AllConnectors`]: variant@crate::types::beta::organization::rbac_roles::permissions::BetaRbacRolePermissionResource::AllConnectors
#[derive(Clone, Object)]
#[wire(reply, tag = "all_connectors")]
#[non_exhaustive]
pub struct BetaRbacAllConnectorsPermissionResource {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaRbacRolePermissionResource::Connector`] variant.
///
/// On the wire: a JSON object with `"type": "connector"`.
///
/// [`BetaRbacRolePermissionResource::Connector`]: variant@crate::types::beta::organization::rbac_roles::permissions::BetaRbacRolePermissionResource::Connector
#[derive(Clone, Object)]
#[wire(reply, tag = "connector")]
#[non_exhaustive]
pub struct BetaRbacConnectorPermissionResource {
    /// ID of the connector the permission applies to.
    pub connector_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaRbacRolePermissionResource::ConnectorScope`] variant.
///
/// On the wire: a JSON object with `"type": "connector_scope"`.
///
/// [`BetaRbacRolePermissionResource::ConnectorScope`]: variant@crate::types::beta::organization::rbac_roles::permissions::BetaRbacRolePermissionResource::ConnectorScope
#[derive(Clone, Object)]
#[wire(reply, tag = "connector_scope")]
#[non_exhaustive]
pub struct BetaRbacConnectorScopePermissionResource {
    /// ID of the connector the permission applies to.
    pub connector_id: String,
    /// OAuth scope the permission names — the role may receive this scope when tokens are minted for
    /// the connector.
    ///
    /// Subject to the same encoding rule as `tool_name`: a scope containing characters outside `[a-zA-Z0-9_-]`
    /// (or colliding with a reserved form) appears server-encoded in a stable `{prefix}_{32-hex}` form.
    /// OAuth scopes routinely contain `:` and `/`, so most appear encoded.
    pub scope: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaRbacRolePermissionResource::ConnectorTool`] variant.
///
/// On the wire: a JSON object with `"type": "connector_tool"`.
///
/// [`BetaRbacRolePermissionResource::ConnectorTool`]: variant@crate::types::beta::organization::rbac_roles::permissions::BetaRbacRolePermissionResource::ConnectorTool
#[derive(Clone, Object)]
#[wire(reply, tag = "connector_tool")]
#[non_exhaustive]
pub struct BetaRbacConnectorToolPermissionResource {
    /// ID of the connector the permission applies to.
    pub connector_id: String,
    /// Published name of the connector tool the permission applies to.
    ///
    /// When the published name contains characters outside `[a-zA-Z0-9_-]` (or collides with a reserved
    /// form), it is server-encoded into a stable `{prefix}_{32-hex}` form — a shortened readable prefix
    /// of the name plus a hash — from which the published name is not recoverable.
    pub tool_name: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaRbacRolePermissionResource::Organization`] variant.
///
/// On the wire: a JSON object with `"type": "organization"`.
///
/// [`BetaRbacRolePermissionResource::Organization`]: variant@crate::types::beta::organization::rbac_roles::permissions::BetaRbacRolePermissionResource::Organization
#[derive(Clone, Object)]
#[wire(reply, tag = "organization")]
#[non_exhaustive]
pub struct BetaRbacOrganizationPermissionResource {
    /// UUID of the organization the permission applies to.
    pub organization_id: String,
    pub(crate) rest: Rest,
}

/// The item type of pages returned by [`Permissions::list`].
///
/// On the wire: a JSON object with `"type": "rbac_role_permission"`.
///
/// [`Permissions::list`]: crate::resources::beta::organization::rbac_roles::permissions::Permissions::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "rbac_role_permission")]
#[non_exhaustive]
pub struct BetaRbacRolePermission {
    /// Action the permission grants on the resource.
    ///
    /// The vocabulary follows the resource: an `organization` grant carries a product-feature entitlement
    /// (for example `chat`), an admin-panel permission entitlement (`permission_*`), or a blanket capability-access
    /// mode — `capability_access_all` grants every product-feature entitlement except `inference_hooks_inspection`,
    /// which a role holds only through its own row, and `capability_access_all_ga` grants the subset
    /// of those for stable features as it stands at permission-check time; neither mode grants model-access
    /// entitlements. A consumer enumerating a role's per-feature grants should treat a blanket row as
    /// granting every product-feature entitlement it covers, or it will under-report the role's effective
    /// access. A `connector_tool` grant carries a tool-access action (`use` or `always_allow`); a `connector_scope`
    /// grant carries the scope action `grant` (the role may receive the named OAuth scope when tokens
    /// are minted for the connector); `connector` and `all_connectors` grants carry a tool-access action,
    /// the scope action, or an authentication-method action (`interactive` or `managed`).
    pub action: String,
    /// What the permission applies to.
    ///
    /// A tagged union: `type` names the kind of resource and determines which identifier fields are present.
    #[wire(lazy)]
    pub resource: BetaRbacRolePermissionResource,
    pub(crate) rest: Rest,
}

/// What the permission applies to.
///
/// A tagged union: `type` names the kind of resource and determines which identifier fields are present.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaRbacRolePermissionResource {
    /// `"type": "organization"`
    #[wire("organization")]
    Organization(BetaRbacOrganizationPermissionResource),
    /// `"type": "connector_tool"`
    #[wire("connector_tool")]
    ConnectorTool(BetaRbacConnectorToolPermissionResource),
    /// `"type": "connector_scope"`
    #[wire("connector_scope")]
    ConnectorScope(BetaRbacConnectorScopePermissionResource),
    /// `"type": "connector"`
    #[wire("connector")]
    Connector(BetaRbacConnectorPermissionResource),
    /// `"type": "all_connectors"`
    #[wire("all_connectors")]
    AllConnectors(BetaRbacAllConnectorsPermissionResource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaRbacRolePermissionResource {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Organization(_) => "organization",
            Self::ConnectorTool(_) => "connector_tool",
            Self::ConnectorScope(_) => "connector_scope",
            Self::Connector(_) => "connector",
            Self::AllConnectors(_) => "all_connectors",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `connector_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn connector_id(&self) -> Option<&str> {
        match self {
            Self::ConnectorTool(value) => Some(value.connector_id.as_str()),
            Self::ConnectorScope(value) => Some(value.connector_id.as_str()),
            Self::Connector(value) => Some(value.connector_id.as_str()),
            Self::Unknown(value) => value.as_json()["connector_id"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaRbacOrganizationPermissionResource> for BetaRbacRolePermissionResource {
    #[inline]
    fn from(value: BetaRbacOrganizationPermissionResource) -> Self {
        Self::Organization(value)
    }
}

impl From<BetaRbacConnectorToolPermissionResource> for BetaRbacRolePermissionResource {
    #[inline]
    fn from(value: BetaRbacConnectorToolPermissionResource) -> Self {
        Self::ConnectorTool(value)
    }
}

impl From<BetaRbacConnectorScopePermissionResource> for BetaRbacRolePermissionResource {
    #[inline]
    fn from(value: BetaRbacConnectorScopePermissionResource) -> Self {
        Self::ConnectorScope(value)
    }
}

impl From<BetaRbacConnectorPermissionResource> for BetaRbacRolePermissionResource {
    #[inline]
    fn from(value: BetaRbacConnectorPermissionResource) -> Self {
        Self::Connector(value)
    }
}

impl From<BetaRbacAllConnectorsPermissionResource> for BetaRbacRolePermissionResource {
    #[inline]
    fn from(value: BetaRbacAllConnectorsPermissionResource) -> Self {
        Self::AllConnectors(value)
    }
}

/// Parameters for [`Permissions::list`](crate::resources::beta::organization::rbac_roles::permissions::Permissions::list).
///
/// `rbac_role_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PermissionListParams {
    /// ID of the RBAC Role.
    pub rbac_role_id: String,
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

impl PermissionListParams {
    /// Creates the params from the required `rbac_role_id`.
    #[must_use]
    pub fn new(rbac_role_id: impl Into<String>) -> Self {
        Self {
            rbac_role_id: rbac_role_id.into(),
            limit: None,
            page: None,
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

    /// Optionally set to the `next_page` token from the previous response.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }
}

impl IntoParams<PermissionListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<PermissionListParams> {
        PermissionListParams::new(self)
    }
}

impl IntoParams<PermissionListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<PermissionListParams> {
        PermissionListParams::new(self)
    }
}

impl IntoParams<PermissionListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<PermissionListParams> {
        PermissionListParams::new(self)
    }
}

impl PermissionListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/rbac_roles/{}/permissions",
            crate::dispatch::path_segment("rbac_role_id", &self.rbac_role_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.rbac_roles.permissions.list",
                    "/v1/organizations/rbac_roles/{rbac_role_id}/permissions",
                )
                .query(&["limit", "page"])
                .path_ids(&["anthropic.organization.rbac_role.id"])
            },
            http::Method::GET,
            path,
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .qualifiers(&[("beta", "true")]))
    }
}
