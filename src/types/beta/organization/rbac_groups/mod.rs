// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::{Object, StringEnum};

use crate::{
    IntoParams, Nullable, Timestamp, dispatch::RequestParts, types::UnknownValue, wire::Rest,
};

/// Params and responses of `client.beta().organization().rbac_groups().members()`.
///
/// - [`list`](crate::resources::beta::organization::rbac_groups::members::Members::list) takes [`MemberListParams`](crate::types::beta::organization::rbac_groups::members::MemberListParams) and returns pages of [`BetaRbacGroupMember`](crate::types::beta::organization::rbac_groups::members::BetaRbacGroupMember).
/// - [`add`](crate::resources::beta::organization::rbac_groups::members::Members::add) takes [`MemberAddParams`](crate::types::beta::organization::rbac_groups::members::MemberAddParams) and returns [`BetaRbacGroupMember`](crate::types::beta::organization::rbac_groups::members::BetaRbacGroupMember).
/// - [`remove`](crate::resources::beta::organization::rbac_groups::members::Members::remove) takes [`MemberRemoveParams`](crate::types::beta::organization::rbac_groups::members::MemberRemoveParams) and returns [`BetaDeletedRbacGroupMember`](crate::types::beta::organization::rbac_groups::members::BetaDeletedRbacGroupMember).
pub mod members;

/// Returned by [`RbacGroups::delete`].
///
/// On the wire: a JSON object with `"type": "rbac_group_deleted"`.
///
/// [`RbacGroups::delete`]: crate::resources::beta::organization::rbac_groups::RbacGroups::delete
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "rbac_group_deleted")]
#[non_exhaustive]
pub struct BetaDeletedRbacGroup {
    /// ID of the RBAC Group.
    #[deprecated(note = "Use `rbac_group_id` instead; `id` always has the same value.")]
    pub id: String,
    /// ID of the RBAC Group.
    pub rbac_group_id: String,
    pub(crate) rest: Rest,
}

impl BetaDeletedRbacGroup {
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

/// Returned by [`RbacGroups::create`], [`RbacGroups::retrieve`], and [`RbacGroups::update`].
///
/// Also the item type of pages returned by [`RbacGroups::list`].
///
/// On the wire: a JSON object with `"type": "rbac_group"`.
///
/// [`RbacGroups::create`]: crate::resources::beta::organization::rbac_groups::RbacGroups::create
/// [`RbacGroups::retrieve`]: crate::resources::beta::organization::rbac_groups::RbacGroups::retrieve
/// [`RbacGroups::update`]: crate::resources::beta::organization::rbac_groups::RbacGroups::update
/// [`RbacGroups::list`]: crate::resources::beta::organization::rbac_groups::RbacGroups::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "rbac_group")]
#[non_exhaustive]
pub struct BetaRbacGroup {
    /// ID of the RBAC Group.
    pub id: String,
    /// RFC 3339 timestamp of when the RBAC Group was created.
    pub created_at: Timestamp,
    /// Name of the RBAC Group. Not uniqueness-enforced.
    pub name: String,
    /// RBAC Role IDs attached to this RBAC Group. Role attachment is managed in the admin settings and
    /// is read-only on this API. `null` means role data was temporarily unavailable — retry to distinguish
    /// from an empty list.
    #[wire(required)]
    pub role_ids: Option<Vec<String>>,
    /// How the RBAC Group was created: `"direct"` for groups created directly (for example, in the organization's
    /// admin settings), `"scim"` for groups provisioned by the identity provider.
    pub source_type: BetaRbacGroupSourceType,
    /// RFC 3339 timestamp of when the RBAC Group was last updated.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaRbacGroup {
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

/// How the RBAC Group was created: `"direct"` for groups created directly (for example, in the organization's
/// admin settings), `"scim"` for groups provisioned by the identity provider.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaRbacGroupSourceType {
    /// Wire value: `direct`.
    Direct,
    /// Wire value: `scim`.
    Scim,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaRbacGroupSourceType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Direct => "direct",
            Self::Scim => "scim",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["direct", "scim"]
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
            "direct" => Some(Self::Direct),
            "scim" => Some(Self::Scim),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaRbacGroupSourceType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaRbacGroupSourceType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaRbacGroupSourceType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaRbacGroupSourceType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaRbacGroupSourceType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaRbacGroupSourceType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`RbacGroups::create`](crate::resources::beta::organization::rbac_groups::RbacGroups::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Unknown keys in deserialized
/// JSON are kept and sent with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct RbacGroupCreateParams {
    /// Name of the RBAC Group. Not uniqueness-enforced.
    pub name: String,
    pub(crate) rest: Rest,
}

impl RbacGroupCreateParams {
    /// Creates the params from the required `name`.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            rest: Rest::NONE,
        }
    }

    /// Name of the RBAC Group. Not uniqueness-enforced.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self.rest.reset(Self::SHAPE, "name");
        self
    }
}

/// Parameters for [`RbacGroups::retrieve`](crate::resources::beta::organization::rbac_groups::RbacGroups::retrieve).
///
/// `rbac_group_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// This struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RbacGroupRetrieveParams {
    /// ID of the RBAC Group.
    pub rbac_group_id: String,
}

impl RbacGroupRetrieveParams {
    /// Creates the params from the required `rbac_group_id`.
    #[must_use]
    pub fn new(rbac_group_id: impl Into<String>) -> Self {
        Self {
            rbac_group_id: rbac_group_id.into(),
        }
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

/// Parameters for [`RbacGroups::update`](crate::resources::beta::organization::rbac_groups::RbacGroups::update).
///
/// `rbac_group_id` is the only required value, so the method also accepts it alone: `update("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct RbacGroupUpdateParams {
    /// ID of the RBAC Group.
    #[wire(beside)]
    pub rbac_group_id: String,
    /// Name of the RBAC Group. Not uniqueness-enforced.
    pub name: Nullable<String>,
    pub(crate) rest: Rest,
}

impl RbacGroupUpdateParams {
    /// Creates the params from the required `rbac_group_id`.
    #[must_use]
    pub fn new(rbac_group_id: impl Into<String>) -> Self {
        Self {
            rbac_group_id: rbac_group_id.into(),
            name: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Name of the RBAC Group. Not uniqueness-enforced.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.name = value.into();
        self
    }
}

impl IntoParams<RbacGroupUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<RbacGroupUpdateParams> {
        RbacGroupUpdateParams::new(self)
    }
}

impl IntoParams<RbacGroupUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<RbacGroupUpdateParams> {
        RbacGroupUpdateParams::new(self)
    }
}

impl IntoParams<RbacGroupUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<RbacGroupUpdateParams> {
        RbacGroupUpdateParams::new(self)
    }
}

/// Parameters for [`RbacGroups::list`](crate::resources::beta::organization::rbac_groups::RbacGroups::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct RbacGroupListParams {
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
}

/// Parameters for [`RbacGroups::delete`](crate::resources::beta::organization::rbac_groups::RbacGroups::delete).
///
/// `rbac_group_id` is the only required value, so the method also accepts it alone: `delete("…")`. This
/// struct exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RbacGroupDeleteParams {
    /// ID of the RBAC Group.
    pub rbac_group_id: String,
}

impl RbacGroupDeleteParams {
    /// Creates the params from the required `rbac_group_id`.
    #[must_use]
    pub fn new(rbac_group_id: impl Into<String>) -> Self {
        Self {
            rbac_group_id: rbac_group_id.into(),
        }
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

impl RbacGroupCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.rbac_groups.create",
                    "/v1/organizations/rbac_groups",
                )
                .created_id("anthropic.organization.rbac_group.id", "id")
            },
            http::Method::POST,
            "/v1/organizations/rbac_groups",
        )
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self)
    }
}

impl RbacGroupRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/rbac_groups/{}",
            crate::dispatch::path_segment("rbac_group_id", &self.rbac_group_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.rbac_groups.retrieve",
                    "/v1/organizations/rbac_groups/{rbac_group_id}",
                )
                .path_ids(&["anthropic.organization.rbac_group.id"])
            },
            http::Method::GET,
            path,
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl RbacGroupUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/rbac_groups/{}",
            crate::dispatch::path_segment("rbac_group_id", &self.rbac_group_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.rbac_groups.update",
                    "/v1/organizations/rbac_groups/{rbac_group_id}",
                )
                .path_ids(&["anthropic.organization.rbac_group.id"])
            },
            http::Method::POST,
            path,
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl RbacGroupListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.rbac_groups.list",
                    "/v1/organizations/rbac_groups",
                )
                .query(&["limit", "page"])
            },
            http::Method::GET,
            "/v1/organizations/rbac_groups",
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .qualifiers(&[("beta", "true")])
    }
}

impl RbacGroupDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/rbac_groups/{}",
            crate::dispatch::path_segment("rbac_group_id", &self.rbac_group_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.rbac_groups.delete",
                    "/v1/organizations/rbac_groups/{rbac_group_id}",
                )
                .path_ids(&["anthropic.organization.rbac_group.id"])
            },
            http::Method::DELETE,
            path,
        )
        .qualifiers(&[("beta", "true")]))
    }
}

#[doc(no_inline)]
pub use crate::types::beta::BetaRbacGroupNotFoundErrorDetails;
