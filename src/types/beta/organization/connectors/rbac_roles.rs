// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::{Object, StringEnum};

use crate::{
    IntoParams,
    dispatch::RequestParts,
    types::{UnknownValue, beta::AnthropicBeta},
    wire::Rest,
};

/// One of the organization's RBAC Roles paired with what it grants for the connector. RBAC Roles limit
/// only members whose organization role is `managed`, who can use the connector when any RBAC Role they
/// hold grants it, and the connector's `enabled` switch and `tool_policies` still apply.
///
/// On the wire: a JSON object with `"type": "connector_rbac_role"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "connector_rbac_role")]
#[non_exhaustive]
pub struct BetaConnectorRbacRole {
    /// Tagged ID of the connector (`mcpsrv_` prefix).
    pub connector_id: String,
    /// null when `permission` is `blocked` or `unknown`; otherwise `connector` when a tool-access grant
    /// of the role is on this connector or one of its tools, and `all_connectors` when only the role's
    /// grant on all connectors grants it. It says where a grant exists, not which grant set the level.
    #[wire(required)]
    pub granted_via: Option<BetaConnectorRbacRoleGrantedVia>,
    /// `allow` (members need not approve each tool call), `ask` (members approve tool calls), `blocked`
    /// (the role does not grant the connector), `custom` (the role grants some of the connector's tools
    /// individually) or `unknown` (this endpoint did not read the role's grants, because the role holds
    /// more permissions than this endpoint reads or was no longer found when its grants were read; list
    /// them with the List RBAC Role Permissions endpoint).
    pub permission: BetaConnectorRbacRolePermission,
    /// Tagged ID of the RBAC Role (`rbac_role_` prefix), as the RBAC Roles endpoints list it.
    pub rbac_role_id: String,
    pub(crate) rest: Rest,
}

/// null when `permission` is `blocked` or `unknown`; otherwise `connector` when a tool-access grant of
/// the role is on this connector or one of its tools, and `all_connectors` when only the role's grant
/// on all connectors grants it. It says where a grant exists, not which grant set the level.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaConnectorRbacRoleGrantedVia {
    /// Wire value: `all_connectors`.
    AllConnectors,
    /// Wire value: `connector`.
    Connector,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaConnectorRbacRoleGrantedVia {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::AllConnectors => "all_connectors",
            Self::Connector => "connector",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["all_connectors", "connector"]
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
            "all_connectors" => Some(Self::AllConnectors),
            "connector" => Some(Self::Connector),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaConnectorRbacRoleGrantedVia {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaConnectorRbacRoleGrantedVia {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaConnectorRbacRoleGrantedVia {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaConnectorRbacRoleGrantedVia {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaConnectorRbacRoleGrantedVia {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaConnectorRbacRoleGrantedVia {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// `allow` (members need not approve each tool call), `ask` (members approve tool calls), `blocked`
/// (the role does not grant the connector), `custom` (the role grants some of the connector's tools
/// individually) or `unknown` (this endpoint did not read the role's grants, because the role holds more
/// permissions than this endpoint reads or was no longer found when its grants were read; list them with
/// the List RBAC Role Permissions endpoint).
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaConnectorRbacRolePermission {
    /// Wire value: `allow`.
    Allow,
    /// Wire value: `ask`.
    Ask,
    /// Wire value: `blocked`.
    Blocked,
    /// Wire value: `custom`.
    Custom,
    /// Wire value: `unknown`.
    UnknownValue,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaConnectorRbacRolePermission {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Allow => "allow",
            Self::Ask => "ask",
            Self::Blocked => "blocked",
            Self::Custom => "custom",
            Self::UnknownValue => "unknown",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["allow", "ask", "blocked", "custom", "unknown"]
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
            "allow" => Some(Self::Allow),
            "ask" => Some(Self::Ask),
            "blocked" => Some(Self::Blocked),
            "custom" => Some(Self::Custom),
            "unknown" => Some(Self::UnknownValue),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaConnectorRbacRolePermission {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaConnectorRbacRolePermission {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaConnectorRbacRolePermission {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaConnectorRbacRolePermission {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaConnectorRbacRolePermission {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaConnectorRbacRolePermission {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`RbacRoles::list`](crate::resources::beta::organization::connectors::rbac_roles::RbacRoles::list).
///
/// `connector_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RbacRoleListParams {
    /// ID of the Connector (prefixed `mcpsrv_`).
    pub connector_id: String,
    /// Page size; default 20, max 100\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// For a `read:compliance_org_data` or `read:org_audit` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Connectors API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    ///
    /// Sent as the `organization_id` query parameter.
    pub organization_id: Option<String>,
    /// Opaque cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl RbacRoleListParams {
    /// Creates the params from the required `connector_id`.
    #[must_use]
    pub fn new(connector_id: impl Into<String>) -> Self {
        Self {
            connector_id: connector_id.into(),
            limit: None,
            organization_id: None,
            page: None,
            betas: None,
        }
    }

    /// Page size; default 20, max 100\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// For a `read:compliance_org_data` or `read:org_audit` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Connectors API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    #[must_use]
    pub fn organization_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.organization_id = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `ce-connectors-2026-09-16`.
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

impl IntoParams<RbacRoleListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<RbacRoleListParams> {
        RbacRoleListParams::new(self)
    }
}

impl IntoParams<RbacRoleListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<RbacRoleListParams> {
        RbacRoleListParams::new(self)
    }
}

impl IntoParams<RbacRoleListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<RbacRoleListParams> {
        RbacRoleListParams::new(self)
    }
}

impl RbacRoleListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/connectors/{}/rbac_roles",
            crate::dispatch::path_segment("connector_id", &self.connector_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.connectors.rbac_roles.list",
                    "/v1/organizations/connectors/{connector_id}/rbac_roles",
                )
                .query(&["limit", "organization_id", "page"])
                .path_ids(&["anthropic.organization.connector.id"])
            },
            http::Method::GET,
            path,
        )
        .query("limit", &self.limit)
        .query("organization_id", &self.organization_id)
        .query("page", &self.page)
        .list_header("anthropic-beta", &self.betas, "ce-connectors-2026-09-16")
        .qualifiers(&[("beta", "true")]))
    }
}
