// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::{Object, StringEnum};

use crate::{
    IntoParams, Timestamp,
    dispatch::RequestParts,
    types::{
        UnknownValue,
        beta::{AnthropicBeta, organization::plugins::BetaPluginShareTarget},
    },
    wire::Rest,
};

/// One share the owner of a member-owned Plugin has given. Shares are read-only in this API and have
/// no ID of their own. The Plugin's `owner` is the member who gave the share.
///
/// On the wire: a JSON object with `"type": "plugin_share"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "plugin_share")]
#[non_exhaustive]
pub struct BetaPluginShare {
    /// When the share was given; a share whose role is later changed in claude.ai is re-granted and carries
    /// the time of that change.
    pub granted_at: Timestamp,
    /// The Plugin's ID.
    pub plugin_id: String,
    /// Who the Plugin is shared with: `organization` (every member), `rbac_group` (one RBAC Group), or
    /// `organization_member` (one member).
    #[wire(lazy)]
    pub target: BetaPluginShareTarget,
    pub(crate) rest: Rest,
}

/// Only shares with this kind of target: `organization` (every member), `rbac_group` (one RBAC Group),
/// or `organization_member` (one member).
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ShareListTargetType {
    /// Wire value: `organization`.
    Organization,
    /// Wire value: `organization_member`.
    OrganizationMember,
    /// Wire value: `rbac_group`.
    RbacGroup,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl ShareListTargetType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Organization => "organization",
            Self::OrganizationMember => "organization_member",
            Self::RbacGroup => "rbac_group",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["organization", "organization_member", "rbac_group"]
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
            "organization_member" => Some(Self::OrganizationMember),
            "rbac_group" => Some(Self::RbacGroup),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ShareListTargetType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ShareListTargetType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ShareListTargetType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ShareListTargetType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ShareListTargetType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ShareListTargetType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(ShareListTargetType);

/// Parameters for [`Shares::list`](crate::resources::beta::organization::plugins::shares::Shares::list).
///
/// `plugin_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ShareListParams {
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
    /// Only shares with this kind of target: `organization` (every member), `rbac_group` (one RBAC Group),
    /// or `organization_member` (one member).
    ///
    /// Sent as the `target_type` query parameter.
    pub target_type: Option<ShareListTargetType>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ShareListParams {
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

    /// Only shares with this kind of target: `organization` (every member), `rbac_group` (one RBAC Group),
    /// or `organization_member` (one member).
    #[must_use]
    pub fn target_type(mut self, value: impl crate::IntoOption<ShareListTargetType>) -> Self {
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

impl IntoParams<ShareListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ShareListParams> {
        ShareListParams::new(self)
    }
}

impl IntoParams<ShareListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ShareListParams> {
        ShareListParams::new(self)
    }
}

impl IntoParams<ShareListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ShareListParams> {
        ShareListParams::new(self)
    }
}

impl ShareListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/plugins/{}/shares",
            crate::dispatch::path_segment("plugin_id", &self.plugin_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugins.shares.list",
                    "/v1/organizations/plugins/{plugin_id}/shares",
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
