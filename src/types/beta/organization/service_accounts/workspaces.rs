// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::Object;

use crate::{
    IntoParams,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::beta::{AnthropicBeta, organization::workspaces::BetaNoBillingWorkspaceRole},
    wire::{Rest, Wire},
};

/// Returned by [`Workspaces::remove`].
///
/// On the wire: a JSON object with `"type": "service_account_workspace_member_deleted"`.
///
/// [`Workspaces::remove`]: crate::resources::beta::organization::service_accounts::workspaces::Workspaces::remove
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "service_account_workspace_member_deleted")]
#[non_exhaustive]
pub struct WorkspaceRemoveResponse {
    /// Tagged service account ID (`svac_...`) named in the delete request. Removal is idempotent; see
    /// the endpoint description for the implicit-membership no-op.
    pub service_account_id: String,
    /// Tagged workspace ID (`wrkspc_...`) named in the delete request.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

impl WorkspaceRemoveResponse {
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

/// Parameters for [`Workspaces::list`](crate::resources::beta::organization::service_accounts::workspaces::Workspaces::list).
///
/// `service_account_id` is the only required value, so the method also accepts it alone: `list("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WorkspaceListParams {
    /// ID of the service account.
    pub service_account_id: String,
    /// Number of results per page.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Opaque cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl WorkspaceListParams {
    /// Creates the params from the required `service_account_id`.
    #[must_use]
    pub fn new(service_account_id: impl Into<String>) -> Self {
        Self {
            service_account_id: service_account_id.into(),
            limit: None,
            page: None,
            betas: None,
        }
    }

    /// Number of results per page.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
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

impl IntoParams<WorkspaceListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkspaceListParams> {
        WorkspaceListParams::new(self)
    }
}

impl IntoParams<WorkspaceListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkspaceListParams> {
        WorkspaceListParams::new(self)
    }
}

impl IntoParams<WorkspaceListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<WorkspaceListParams> {
        WorkspaceListParams::new(self)
    }
}

/// Parameters for [`Workspaces::add`](crate::resources::beta::organization::service_accounts::workspaces::Workspaces::add).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct WorkspaceAddParams {
    /// ID of the service account.
    #[wire(beside)]
    pub service_account_id: String,
    /// Tagged workspace ID to add the service account to.
    pub workspace_id: String,
    /// Role to assign to the service account in this workspace.
    pub workspace_role: BetaNoBillingWorkspaceRole,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl WorkspaceAddParams {
    /// Tagged workspace ID to add the service account to.
    #[must_use]
    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = value.into();
        self.rest.reset(Self::SHAPE, "workspace_id");
        self
    }

    /// Role to assign to the service account in this workspace.
    #[must_use]
    pub fn workspace_role(mut self, value: impl Into<BetaNoBillingWorkspaceRole>) -> Self {
        self.workspace_role = value.into();
        self.rest.reset(Self::SHAPE, "workspace_role");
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

/// A builder for [`WorkspaceAddParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `service_account_id`
/// - `workspace_id`
/// - `workspace_role`
#[must_use]
pub struct WorkspaceAddParamsBuilder<_S>(WorkspaceAddParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum service_account_id {}

    #[derive(Debug)]
    pub enum workspace_id {}

    #[derive(Debug)]
    pub enum workspace_role {}

    impl WorkspaceAddParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](WorkspaceAddParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> WorkspaceAddParamsBuilder<(
            Unset<service_account_id>,
            Unset<workspace_id>,
            Unset<workspace_role>,
        )> {
            let blank = Self {
                service_account_id: Wire::empty(),
                workspace_id: Wire::empty(),
                workspace_role: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            WorkspaceAddParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> WorkspaceAddParamsBuilder<(_S1, _S2, _S3)> {
    /// Sets [`service_account_id`](field@WorkspaceAddParams::service_account_id).
    #[inline]
    pub fn service_account_id(
        mut self,
        value: impl Into<String>,
    ) -> WorkspaceAddParamsBuilder<(Set, _S2, _S3)> {
        self.0.service_account_id = value.into();
        WorkspaceAddParamsBuilder(self.0, PhantomData)
    }

    /// Tagged workspace ID to add the service account to.
    #[inline]
    pub fn workspace_id(
        mut self,
        value: impl Into<String>,
    ) -> WorkspaceAddParamsBuilder<(_S1, Set, _S3)> {
        self.0 = self.0.workspace_id(value);
        WorkspaceAddParamsBuilder(self.0, PhantomData)
    }

    /// Role to assign to the service account in this workspace.
    #[inline]
    pub fn workspace_role(
        mut self,
        value: impl Into<BetaNoBillingWorkspaceRole>,
    ) -> WorkspaceAddParamsBuilder<(_S1, _S2, Set)> {
        self.0 = self.0.workspace_role(value);
        WorkspaceAddParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> WorkspaceAddParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> WorkspaceAddParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@WorkspaceAddParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`WorkspaceAddParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for WorkspaceAddParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for WorkspaceAddParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("WorkspaceAddParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Workspaces::remove`](crate::resources::beta::organization::service_accounts::workspaces::Workspaces::remove).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WorkspaceRemoveParams {
    /// ID of the service account.
    pub service_account_id: String,
    /// ID of the workspace.
    pub workspace_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl WorkspaceRemoveParams {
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

/// A builder for [`WorkspaceRemoveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `service_account_id`
/// - `workspace_id`
#[must_use]
pub struct WorkspaceRemoveParamsBuilder<_S>(WorkspaceRemoveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum service_account_id {}

    #[derive(Debug)]
    pub enum workspace_id {}

    impl WorkspaceRemoveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](WorkspaceRemoveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> WorkspaceRemoveParamsBuilder<(Unset<service_account_id>, Unset<workspace_id>)> {
            let blank = Self {
                service_account_id: Wire::empty(),
                workspace_id: Wire::empty(),
                betas: Wire::empty(),
            };
            WorkspaceRemoveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> WorkspaceRemoveParamsBuilder<(_S1, _S2)> {
    /// Sets [`service_account_id`](field@WorkspaceRemoveParams::service_account_id).
    #[inline]
    pub fn service_account_id(
        mut self,
        value: impl Into<String>,
    ) -> WorkspaceRemoveParamsBuilder<(Set, _S2)> {
        self.0.service_account_id = value.into();
        WorkspaceRemoveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`workspace_id`](field@WorkspaceRemoveParams::workspace_id).
    #[inline]
    pub fn workspace_id(
        mut self,
        value: impl Into<String>,
    ) -> WorkspaceRemoveParamsBuilder<(_S1, Set)> {
        self.0.workspace_id = value.into();
        WorkspaceRemoveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> WorkspaceRemoveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> WorkspaceRemoveParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@WorkspaceRemoveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for WorkspaceRemoveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for WorkspaceRemoveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("WorkspaceRemoveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl WorkspaceListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/service_accounts/{}/workspaces",
            crate::dispatch::path_segment("service_account_id", &self.service_account_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.service_accounts.workspaces.list",
                    "/v1/organizations/service_accounts/{service_account_id}/workspaces",
                )
                .query(&["limit", "page"])
                .path_ids(&["anthropic.organization.service_account.id"])
            },
            http::Method::GET,
            path,
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
    }
}

impl WorkspaceAddParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/service_accounts/{}/workspaces",
            crate::dispatch::path_segment("service_account_id", &self.service_account_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.service_accounts.workspaces.add",
                    "/v1/organizations/service_accounts/{service_account_id}/workspaces",
                )
                .path_ids(&["anthropic.organization.service_account.id"])
                .created_id(
                    "anthropic.organization.service_account.workspace.id",
                    "workspace_id",
                )
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl WorkspaceRemoveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/service_accounts/{}/workspaces/{}",
            crate::dispatch::path_segment("service_account_id", &self.service_account_id)?,
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?
        );
        Ok(RequestParts::for_operation(&const { crate::telemetry::Operation::new("anthropic.organization.service_accounts.workspaces.remove", "/v1/organizations/service_accounts/{service_account_id}/workspaces/{workspace_id}").path_ids(&["anthropic.organization.service_account.id", "anthropic.organization.service_account.workspace.id"]) }, http::Method::DELETE, path)
            .header("anthropic-beta", &self.betas)
            .qualifiers(&[("beta", "true")]))
    }
}
