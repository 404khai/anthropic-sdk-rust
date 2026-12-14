// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::Object;

use crate::{
    IntoParams,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::beta::organization::workspaces::{BetaNoBillingWorkspaceRole, BetaWorkspaceRole},
    wire::{Rest, Wire},
};

/// Returned by [`Members::remove`].
///
/// On the wire: a JSON object with `"type": "workspace_member_deleted"`.
///
/// [`Members::remove`]: crate::resources::beta::organization::workspaces::members::Members::remove
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "workspace_member_deleted")]
#[non_exhaustive]
pub struct MemberRemoveResponse {
    /// ID of the User.
    pub user_id: String,
    /// ID of the Workspace.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

impl MemberRemoveResponse {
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

/// Parameters for [`Members::retrieve`](crate::resources::beta::organization::workspaces::members::Members::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MemberRetrieveParams {
    /// ID of the Workspace.
    pub workspace_id: String,
    /// ID of the User.
    pub user_id: String,
}

/// A builder for [`MemberRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `workspace_id`
/// - `user_id`
#[must_use]
pub struct MemberRetrieveParamsBuilder<_S>(MemberRetrieveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum workspace_id {}

    #[derive(Debug)]
    pub enum user_id {}

    impl MemberRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](MemberRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> MemberRetrieveParamsBuilder<(Unset<workspace_id>, Unset<user_id>)> {
            let blank = Self {
                workspace_id: Wire::empty(),
                user_id: Wire::empty(),
            };
            MemberRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> MemberRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`workspace_id`](field@MemberRetrieveParams::workspace_id).
    #[inline]
    pub fn workspace_id(
        mut self,
        value: impl Into<String>,
    ) -> MemberRetrieveParamsBuilder<(Set, _S2)> {
        self.0.workspace_id = value.into();
        MemberRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`user_id`](field@MemberRetrieveParams::user_id).
    #[inline]
    pub fn user_id(mut self, value: impl Into<String>) -> MemberRetrieveParamsBuilder<(_S1, Set)> {
        self.0.user_id = value.into();
        MemberRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> MemberRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> std::clone::Clone for MemberRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for MemberRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MemberRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Members::update`](crate::resources::beta::organization::workspaces::members::Members::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct MemberUpdateParams {
    /// ID of the Workspace.
    #[wire(beside)]
    pub workspace_id: String,
    /// ID of the User.
    #[wire(beside)]
    pub user_id: String,
    /// New workspace role for the User.
    pub workspace_role: BetaWorkspaceRole,
    pub(crate) rest: Rest,
}

impl MemberUpdateParams {
    /// New workspace role for the User.
    #[must_use]
    pub fn workspace_role(mut self, value: impl Into<BetaWorkspaceRole>) -> Self {
        self.workspace_role = value.into();
        self.rest.reset(Self::SHAPE, "workspace_role");
        self
    }
}

/// A builder for [`MemberUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `workspace_id`
/// - `user_id`
/// - `workspace_role`
#[must_use]
pub struct MemberUpdateParamsBuilder<_S>(MemberUpdateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum workspace_id {}

    #[derive(Debug)]
    pub enum user_id {}

    #[derive(Debug)]
    pub enum workspace_role {}

    impl MemberUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](MemberUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> MemberUpdateParamsBuilder<(Unset<workspace_id>, Unset<user_id>, Unset<workspace_role>)>
        {
            let blank = Self {
                workspace_id: Wire::empty(),
                user_id: Wire::empty(),
                workspace_role: Wire::empty(),
                rest: Rest::NONE,
            };
            MemberUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> MemberUpdateParamsBuilder<(_S1, _S2, _S3)> {
    /// Sets [`workspace_id`](field@MemberUpdateParams::workspace_id).
    #[inline]
    pub fn workspace_id(
        mut self,
        value: impl Into<String>,
    ) -> MemberUpdateParamsBuilder<(Set, _S2, _S3)> {
        self.0.workspace_id = value.into();
        MemberUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`user_id`](field@MemberUpdateParams::user_id).
    #[inline]
    pub fn user_id(
        mut self,
        value: impl Into<String>,
    ) -> MemberUpdateParamsBuilder<(_S1, Set, _S3)> {
        self.0.user_id = value.into();
        MemberUpdateParamsBuilder(self.0, PhantomData)
    }

    /// New workspace role for the User.
    #[inline]
    pub fn workspace_role(
        mut self,
        value: impl Into<BetaWorkspaceRole>,
    ) -> MemberUpdateParamsBuilder<(_S1, _S2, Set)> {
        self.0 = self.0.workspace_role(value);
        MemberUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> MemberUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> MemberUpdateParamsBuilder<_S> {
    /// Sets a field by its JSON name, as [`MemberUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for MemberUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for MemberUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MemberUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Members::list`](crate::resources::beta::organization::workspaces::members::Members::list).
///
/// `workspace_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MemberListParams {
    /// ID of the Workspace.
    pub workspace_id: String,
    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately after this object.
    ///
    /// Sent as the `after_id` query parameter.
    pub after_id: Option<String>,
    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately before this object.
    ///
    /// Sent as the `before_id` query parameter.
    pub before_id: Option<String>,
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `1000`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
}

impl MemberListParams {
    /// Creates the params from the required `workspace_id`.
    #[must_use]
    pub fn new(workspace_id: impl Into<String>) -> Self {
        Self {
            workspace_id: workspace_id.into(),
            after_id: None,
            before_id: None,
            limit: None,
        }
    }

    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately after this object.
    #[must_use]
    pub fn after_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.after_id = value.into_option();
        self
    }

    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately before this object.
    #[must_use]
    pub fn before_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.before_id = value.into_option();
        self
    }

    /// Number of items to return per page.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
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

/// Parameters for [`Members::add`](crate::resources::beta::organization::workspaces::members::Members::add).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct MemberAddParams {
    /// ID of the Workspace.
    #[wire(beside)]
    pub workspace_id: String,
    /// ID of the User.
    pub user_id: String,
    /// Role of the new Workspace Member. Cannot be `workspace_billing`.
    pub workspace_role: BetaNoBillingWorkspaceRole,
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

    /// Role of the new Workspace Member. Cannot be `workspace_billing`.
    #[must_use]
    pub fn workspace_role(mut self, value: impl Into<BetaNoBillingWorkspaceRole>) -> Self {
        self.workspace_role = value.into();
        self.rest.reset(Self::SHAPE, "workspace_role");
        self
    }
}

/// A builder for [`MemberAddParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `workspace_id`
/// - `user_id`
/// - `workspace_role`
#[must_use]
pub struct MemberAddParamsBuilder<_S>(MemberAddParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum workspace_id {}

    #[derive(Debug)]
    pub enum user_id {}

    #[derive(Debug)]
    pub enum workspace_role {}

    impl MemberAddParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](MemberAddParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> MemberAddParamsBuilder<(Unset<workspace_id>, Unset<user_id>, Unset<workspace_role>)>
        {
            let blank = Self {
                workspace_id: Wire::empty(),
                user_id: Wire::empty(),
                workspace_role: Wire::empty(),
                rest: Rest::NONE,
            };
            MemberAddParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> MemberAddParamsBuilder<(_S1, _S2, _S3)> {
    /// Sets [`workspace_id`](field@MemberAddParams::workspace_id).
    #[inline]
    pub fn workspace_id(
        mut self,
        value: impl Into<String>,
    ) -> MemberAddParamsBuilder<(Set, _S2, _S3)> {
        self.0.workspace_id = value.into();
        MemberAddParamsBuilder(self.0, PhantomData)
    }

    /// ID of the User.
    #[inline]
    pub fn user_id(mut self, value: impl Into<String>) -> MemberAddParamsBuilder<(_S1, Set, _S3)> {
        self.0 = self.0.user_id(value);
        MemberAddParamsBuilder(self.0, PhantomData)
    }

    /// Role of the new Workspace Member. Cannot be `workspace_billing`.
    #[inline]
    pub fn workspace_role(
        mut self,
        value: impl Into<BetaNoBillingWorkspaceRole>,
    ) -> MemberAddParamsBuilder<(_S1, _S2, Set)> {
        self.0 = self.0.workspace_role(value);
        MemberAddParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> MemberAddParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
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

/// Parameters for [`Members::remove`](crate::resources::beta::organization::workspaces::members::Members::remove).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MemberRemoveParams {
    /// ID of the Workspace.
    pub workspace_id: String,
    /// ID of the User.
    pub user_id: String,
}

/// A builder for [`MemberRemoveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `workspace_id`
/// - `user_id`
#[must_use]
pub struct MemberRemoveParamsBuilder<_S>(MemberRemoveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum workspace_id {}

    #[derive(Debug)]
    pub enum user_id {}

    impl MemberRemoveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](MemberRemoveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> MemberRemoveParamsBuilder<(Unset<workspace_id>, Unset<user_id>)> {
            let blank = Self {
                workspace_id: Wire::empty(),
                user_id: Wire::empty(),
            };
            MemberRemoveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> MemberRemoveParamsBuilder<(_S1, _S2)> {
    /// Sets [`workspace_id`](field@MemberRemoveParams::workspace_id).
    #[inline]
    pub fn workspace_id(
        mut self,
        value: impl Into<String>,
    ) -> MemberRemoveParamsBuilder<(Set, _S2)> {
        self.0.workspace_id = value.into();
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

impl MemberRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/workspaces/{}/members/{}",
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?,
            crate::dispatch::path_segment("user_id", &self.user_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.workspaces.members.retrieve",
                    "/v1/organizations/workspaces/{workspace_id}/members/{user_id}",
                )
                .path_ids(&[
                    "anthropic.organization.workspace.id",
                    "anthropic.organization.workspace.member.id",
                ])
            },
            http::Method::GET,
            path,
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl MemberUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/workspaces/{}/members/{}",
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?,
            crate::dispatch::path_segment("user_id", &self.user_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.workspaces.members.update",
                    "/v1/organizations/workspaces/{workspace_id}/members/{user_id}",
                )
                .path_ids(&[
                    "anthropic.organization.workspace.id",
                    "anthropic.organization.workspace.member.id",
                ])
            },
            http::Method::POST,
            path,
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl MemberListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/workspaces/{}/members",
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.workspaces.members.list",
                    "/v1/organizations/workspaces/{workspace_id}/members",
                )
                .query(&["after_id", "before_id", "limit"])
                .path_ids(&["anthropic.organization.workspace.id"])
            },
            http::Method::GET,
            path,
        )
        .query("after_id", &self.after_id)
        .query("before_id", &self.before_id)
        .query("limit", &self.limit)
        .qualifiers(&[("beta", "true")]))
    }
}

impl MemberAddParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/workspaces/{}/members",
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.workspaces.members.add",
                    "/v1/organizations/workspaces/{workspace_id}/members",
                )
                .path_ids(&["anthropic.organization.workspace.id"])
                .created_id("anthropic.organization.workspace.member.id", "user_id")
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
            "/v1/organizations/workspaces/{}/members/{}",
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?,
            crate::dispatch::path_segment("user_id", &self.user_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.workspaces.members.remove",
                    "/v1/organizations/workspaces/{workspace_id}/members/{user_id}",
                )
                .path_ids(&[
                    "anthropic.organization.workspace.id",
                    "anthropic.organization.workspace.member.id",
                ])
            },
            http::Method::DELETE,
            path,
        )
        .qualifiers(&[("beta", "true")]))
    }
}
