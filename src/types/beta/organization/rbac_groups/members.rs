// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::Object;

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    wire::{Rest, Wire},
};

/// Returned by [`Members::remove`].
///
/// On the wire: a JSON object with `"type": "rbac_group_member_deleted"`.
///
/// [`Members::remove`]: crate::resources::beta::organization::rbac_groups::members::Members::remove
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "rbac_group_member_deleted")]
#[non_exhaustive]
pub struct BetaDeletedRbacGroupMember {
    /// ID of the RBAC Group.
    pub rbac_group_id: String,
    /// ID of the User.
    pub user_id: String,
    pub(crate) rest: Rest,
}

impl BetaDeletedRbacGroupMember {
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

/// Returned by [`Members::add`].
///
/// Also the item type of pages returned by [`Members::list`].
///
/// On the wire: a JSON object with `"type": "rbac_group_member"`.
///
/// [`Members::add`]: crate::resources::beta::organization::rbac_groups::members::Members::add
/// [`Members::list`]: crate::resources::beta::organization::rbac_groups::members::Members::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "rbac_group_member")]
#[non_exhaustive]
pub struct BetaRbacGroupMember {
    /// RFC 3339 timestamp of when the User was added to the RBAC Group.
    pub created_at: Timestamp,
    /// Email of the User.
    pub email: String,
    /// ID of the RBAC Group.
    pub rbac_group_id: String,
    /// ID of the User.
    pub user_id: String,
    pub(crate) rest: Rest,
}

impl BetaRbacGroupMember {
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

/// Parameters for [`Members::list`](crate::resources::beta::organization::rbac_groups::members::Members::list).
///
/// `rbac_group_id` is the only required value, so the method also accepts it alone: `list("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MemberListParams {
    /// ID of the RBAC Group.
    pub rbac_group_id: String,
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

impl MemberListParams {
    /// Creates the params from the required `rbac_group_id`.
    #[must_use]
    pub fn new(rbac_group_id: impl Into<String>) -> Self {
        Self {
            rbac_group_id: rbac_group_id.into(),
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

impl IntoParams<MemberListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<MemberListParams> {
        MemberListParams::new(self)
    }
}

impl IntoParams<MemberListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<MemberListParams> {
        MemberListParams::new(self)
    }
}

impl IntoParams<MemberListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<MemberListParams> {
        MemberListParams::new(self)
    }
}

/// Parameters for [`Members::add`](crate::resources::beta::organization::rbac_groups::members::Members::add).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct MemberAddParams {
    /// ID of the RBAC Group.
    #[wire(beside)]
    pub rbac_group_id: String,
    /// ID of the User.
    pub user_id: String,
    pub(crate) rest: Rest,
}

impl MemberAddParams {
    /// ID of the User.
    #[must_use]
    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = value.into();
        self.rest.reset(Self::SHAPE, "user_id");
        self
    }
}

/// A builder for [`MemberAddParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `rbac_group_id`
/// - `user_id`
#[must_use]
pub struct MemberAddParamsBuilder<_S>(MemberAddParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum rbac_group_id {}

    #[derive(Debug)]
    pub enum user_id {}

    impl MemberAddParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](MemberAddParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> MemberAddParamsBuilder<(Unset<rbac_group_id>, Unset<user_id>)> {
            let blank = Self {
                rbac_group_id: Wire::empty(),
                user_id: Wire::empty(),
                rest: Rest::NONE,
            };
            MemberAddParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> MemberAddParamsBuilder<(_S1, _S2)> {
    /// Sets [`rbac_group_id`](field@MemberAddParams::rbac_group_id).
    #[inline]
    pub fn rbac_group_id(mut self, value: impl Into<String>) -> MemberAddParamsBuilder<(Set, _S2)> {
        self.0.rbac_group_id = value.into();
        MemberAddParamsBuilder(self.0, PhantomData)
    }

    /// ID of the User.
    #[inline]
    pub fn user_id(mut self, value: impl Into<String>) -> MemberAddParamsBuilder<(_S1, Set)> {
        self.0 = self.0.user_id(value);
        MemberAddParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> MemberAddParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> MemberAddParamsBuilder<_S> {
    /// Sets a field by its JSON name, as [`MemberAddParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for MemberAddParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for MemberAddParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MemberAddParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Members::remove`](crate::resources::beta::organization::rbac_groups::members::Members::remove).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MemberRemoveParams {
    /// ID of the RBAC Group.
    pub rbac_group_id: String,
    /// ID of the User.
    pub user_id: String,
}

/// A builder for [`MemberRemoveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `rbac_group_id`
/// - `user_id`
#[must_use]
pub struct MemberRemoveParamsBuilder<_S>(MemberRemoveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum rbac_group_id {}

    #[derive(Debug)]
    pub enum user_id {}

    impl MemberRemoveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](MemberRemoveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> MemberRemoveParamsBuilder<(Unset<rbac_group_id>, Unset<user_id>)> {
            let blank = Self {
                rbac_group_id: Wire::empty(),
                user_id: Wire::empty(),
            };
            MemberRemoveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> MemberRemoveParamsBuilder<(_S1, _S2)> {
    /// Sets [`rbac_group_id`](field@MemberRemoveParams::rbac_group_id).
    #[inline]
    pub fn rbac_group_id(
        mut self,
        value: impl Into<String>,
    ) -> MemberRemoveParamsBuilder<(Set, _S2)> {
        self.0.rbac_group_id = value.into();
        MemberRemoveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`user_id`](field@MemberRemoveParams::user_id).
    #[inline]
    pub fn user_id(mut self, value: impl Into<String>) -> MemberRemoveParamsBuilder<(_S1, Set)> {
        self.0.user_id = value.into();
        MemberRemoveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> MemberRemoveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> std::clone::Clone for MemberRemoveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for MemberRemoveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MemberRemoveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl MemberListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/rbac_groups/{}/members",
            crate::dispatch::path_segment("rbac_group_id", &self.rbac_group_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.rbac_groups.members.list",
                    "/v1/organizations/rbac_groups/{rbac_group_id}/members",
                )
                .query(&["limit", "page"])
                .path_ids(&["anthropic.organization.rbac_group.id"])
            },
            http::Method::GET,
            path,
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .qualifiers(&[("beta", "true")]))
    }
}

impl MemberAddParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/rbac_groups/{}/members",
            crate::dispatch::path_segment("rbac_group_id", &self.rbac_group_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.rbac_groups.members.add",
                    "/v1/organizations/rbac_groups/{rbac_group_id}/members",
                )
                .path_ids(&["anthropic.organization.rbac_group.id"])
                .created_id("anthropic.organization.rbac_group.member.id", "user_id")
            },
            http::Method::POST,
            path,
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl MemberRemoveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/rbac_groups/{}/members/{}",
            crate::dispatch::path_segment("rbac_group_id", &self.rbac_group_id)?,
            crate::dispatch::path_segment("user_id", &self.user_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.rbac_groups.members.remove",
                    "/v1/organizations/rbac_groups/{rbac_group_id}/members/{user_id}",
                )
                .path_ids(&[
                    "anthropic.organization.rbac_group.id",
                    "anthropic.organization.rbac_group.member.id",
                ])
            },
            http::Method::DELETE,
            path,
        )
        .qualifiers(&[("beta", "true")]))
    }
}
