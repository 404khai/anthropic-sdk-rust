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

/// Returned by [`ServiceAccounts::remove`].
///
/// On the wire: a JSON object with `"type": "service_account_workspace_member_deleted"`.
///
/// [`ServiceAccounts::remove`]: crate::resources::beta::organization::workspaces::service_accounts::ServiceAccounts::remove
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "service_account_workspace_member_deleted")]
#[non_exhaustive]
pub struct ServiceAccountRemoveResponse {
    /// Tagged service account ID (`svac_...`) named in the delete request. Removal is idempotent; see
    /// the endpoint description for the implicit-membership no-op.
    pub service_account_id: String,
    /// Tagged workspace ID (`wrkspc_...`) named in the delete request.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

impl ServiceAccountRemoveResponse {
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

/// Parameters for [`ServiceAccounts::retrieve`](crate::resources::beta::organization::workspaces::service_accounts::ServiceAccounts::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ServiceAccountRetrieveParams {
    /// ID of the workspace.
    pub workspace_id: String,
    /// ID of the service account.
    pub service_account_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ServiceAccountRetrieveParams {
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

/// A builder for [`ServiceAccountRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `workspace_id`
/// - `service_account_id`
#[must_use]
pub struct ServiceAccountRetrieveParamsBuilder<_S>(
    ServiceAccountRetrieveParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum workspace_id {}

    #[derive(Debug)]
    pub enum service_account_id {}

    impl ServiceAccountRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](ServiceAccountRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> ServiceAccountRetrieveParamsBuilder<(Unset<workspace_id>, Unset<service_account_id>)>
        {
            let blank = Self {
                workspace_id: Wire::empty(),
                service_account_id: Wire::empty(),
                betas: Wire::empty(),
            };
            ServiceAccountRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> ServiceAccountRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`workspace_id`](field@ServiceAccountRetrieveParams::workspace_id).
    #[inline]
    pub fn workspace_id(
        mut self,
        value: impl Into<String>,
    ) -> ServiceAccountRetrieveParamsBuilder<(Set, _S2)> {
        self.0.workspace_id = value.into();
        ServiceAccountRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`service_account_id`](field@ServiceAccountRetrieveParams::service_account_id).
    #[inline]
    pub fn service_account_id(
        mut self,
        value: impl Into<String>,
    ) -> ServiceAccountRetrieveParamsBuilder<(_S1, Set)> {
        self.0.service_account_id = value.into();
        ServiceAccountRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> ServiceAccountRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> ServiceAccountRetrieveParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@ServiceAccountRetrieveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for ServiceAccountRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ServiceAccountRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ServiceAccountRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`ServiceAccounts::update`](crate::resources::beta::organization::workspaces::service_accounts::ServiceAccounts::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct ServiceAccountUpdateParams {
    /// ID of the workspace.
    #[wire(beside)]
    pub workspace_id: String,
    /// ID of the service account.
    #[wire(beside)]
    pub service_account_id: String,
    /// New role for the service account in this workspace.
    pub workspace_role: BetaNoBillingWorkspaceRole,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl ServiceAccountUpdateParams {
    /// New role for the service account in this workspace.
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

/// A builder for [`ServiceAccountUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `workspace_id`
/// - `service_account_id`
/// - `workspace_role`
#[must_use]
pub struct ServiceAccountUpdateParamsBuilder<_S>(
    ServiceAccountUpdateParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum workspace_id {}

    #[derive(Debug)]
    pub enum service_account_id {}

    #[derive(Debug)]
    pub enum workspace_role {}

    impl ServiceAccountUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](ServiceAccountUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> ServiceAccountUpdateParamsBuilder<(
            Unset<workspace_id>,
            Unset<service_account_id>,
            Unset<workspace_role>,
        )> {
            let blank = Self {
                workspace_id: Wire::empty(),
                service_account_id: Wire::empty(),
                workspace_role: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            ServiceAccountUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> ServiceAccountUpdateParamsBuilder<(_S1, _S2, _S3)> {
    /// Sets [`workspace_id`](field@ServiceAccountUpdateParams::workspace_id).
    #[inline]
    pub fn workspace_id(
        mut self,
        value: impl Into<String>,
    ) -> ServiceAccountUpdateParamsBuilder<(Set, _S2, _S3)> {
        self.0.workspace_id = value.into();
        ServiceAccountUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`service_account_id`](field@ServiceAccountUpdateParams::service_account_id).
    #[inline]
    pub fn service_account_id(
        mut self,
        value: impl Into<String>,
    ) -> ServiceAccountUpdateParamsBuilder<(_S1, Set, _S3)> {
        self.0.service_account_id = value.into();
        ServiceAccountUpdateParamsBuilder(self.0, PhantomData)
    }

    /// New role for the service account in this workspace.
    #[inline]
    pub fn workspace_role(
        mut self,
        value: impl Into<BetaNoBillingWorkspaceRole>,
    ) -> ServiceAccountUpdateParamsBuilder<(_S1, _S2, Set)> {
        self.0 = self.0.workspace_role(value);
        ServiceAccountUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> ServiceAccountUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> ServiceAccountUpdateParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@ServiceAccountUpdateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`ServiceAccountUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for ServiceAccountUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ServiceAccountUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ServiceAccountUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`ServiceAccounts::list`](crate::resources::beta::organization::workspaces::service_accounts::ServiceAccounts::list).
///
/// `workspace_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ServiceAccountListParams {
    /// ID of the workspace.
    pub workspace_id: String,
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

impl ServiceAccountListParams {
    /// Creates the params from the required `workspace_id`.
    #[must_use]
    pub fn new(workspace_id: impl Into<String>) -> Self {
        Self {
            workspace_id: workspace_id.into(),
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

impl IntoParams<ServiceAccountListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ServiceAccountListParams> {
        ServiceAccountListParams::new(self)
    }
}

impl IntoParams<ServiceAccountListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ServiceAccountListParams> {
        ServiceAccountListParams::new(self)
    }
}

impl IntoParams<ServiceAccountListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ServiceAccountListParams> {
        ServiceAccountListParams::new(self)
    }
}

/// Parameters for [`ServiceAccounts::add`](crate::resources::beta::organization::workspaces::service_accounts::ServiceAccounts::add).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct ServiceAccountAddParams {
    /// ID of the workspace.
    #[wire(beside)]
    pub workspace_id: String,
    /// Tagged service account ID to add.
    pub service_account_id: String,
    /// Role to assign to the service account in this workspace.
    pub workspace_role: BetaNoBillingWorkspaceRole,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl ServiceAccountAddParams {
    /// Tagged service account ID to add.
    #[must_use]
    pub fn service_account_id(mut self, value: impl Into<String>) -> Self {
        self.service_account_id = value.into();
        self.rest.reset(Self::SHAPE, "service_account_id");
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

/// A builder for [`ServiceAccountAddParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `workspace_id`
/// - `service_account_id`
/// - `workspace_role`
#[must_use]
pub struct ServiceAccountAddParamsBuilder<_S>(ServiceAccountAddParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum workspace_id {}

    #[derive(Debug)]
    pub enum service_account_id {}

    #[derive(Debug)]
    pub enum workspace_role {}

    impl ServiceAccountAddParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](ServiceAccountAddParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> ServiceAccountAddParamsBuilder<(
            Unset<workspace_id>,
            Unset<service_account_id>,
            Unset<workspace_role>,
        )> {
            let blank = Self {
                workspace_id: Wire::empty(),
                service_account_id: Wire::empty(),
                workspace_role: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            ServiceAccountAddParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> ServiceAccountAddParamsBuilder<(_S1, _S2, _S3)> {
    /// Sets [`workspace_id`](field@ServiceAccountAddParams::workspace_id).
    #[inline]
    pub fn workspace_id(
        mut self,
        value: impl Into<String>,
    ) -> ServiceAccountAddParamsBuilder<(Set, _S2, _S3)> {
        self.0.workspace_id = value.into();
        ServiceAccountAddParamsBuilder(self.0, PhantomData)
    }

    /// Tagged service account ID to add.
    #[inline]
    pub fn service_account_id(
        mut self,
        value: impl Into<String>,
    ) -> ServiceAccountAddParamsBuilder<(_S1, Set, _S3)> {
        self.0 = self.0.service_account_id(value);
        ServiceAccountAddParamsBuilder(self.0, PhantomData)
    }

    /// Role to assign to the service account in this workspace.
    #[inline]
    pub fn workspace_role(
        mut self,
        value: impl Into<BetaNoBillingWorkspaceRole>,
    ) -> ServiceAccountAddParamsBuilder<(_S1, _S2, Set)> {
        self.0 = self.0.workspace_role(value);
        ServiceAccountAddParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> ServiceAccountAddParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> ServiceAccountAddParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@ServiceAccountAddParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`ServiceAccountAddParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for ServiceAccountAddParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ServiceAccountAddParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ServiceAccountAddParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`ServiceAccounts::remove`](crate::resources::beta::organization::workspaces::service_accounts::ServiceAccounts::remove).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ServiceAccountRemoveParams {
    /// ID of the workspace.
    pub workspace_id: String,
    /// ID of the service account.
    pub service_account_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl ServiceAccountRemoveParams {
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

/// A builder for [`ServiceAccountRemoveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `workspace_id`
/// - `service_account_id`
#[must_use]
pub struct ServiceAccountRemoveParamsBuilder<_S>(
    ServiceAccountRemoveParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum workspace_id {}

    #[derive(Debug)]
    pub enum service_account_id {}

    impl ServiceAccountRemoveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](ServiceAccountRemoveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> ServiceAccountRemoveParamsBuilder<(Unset<workspace_id>, Unset<service_account_id>)>
        {
            let blank = Self {
                workspace_id: Wire::empty(),
                service_account_id: Wire::empty(),
                betas: Wire::empty(),
            };
            ServiceAccountRemoveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> ServiceAccountRemoveParamsBuilder<(_S1, _S2)> {
    /// Sets [`workspace_id`](field@ServiceAccountRemoveParams::workspace_id).
    #[inline]
    pub fn workspace_id(
        mut self,
        value: impl Into<String>,
    ) -> ServiceAccountRemoveParamsBuilder<(Set, _S2)> {
        self.0.workspace_id = value.into();
        ServiceAccountRemoveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`service_account_id`](field@ServiceAccountRemoveParams::service_account_id).
    #[inline]
    pub fn service_account_id(
        mut self,
        value: impl Into<String>,
    ) -> ServiceAccountRemoveParamsBuilder<(_S1, Set)> {
        self.0.service_account_id = value.into();
        ServiceAccountRemoveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> ServiceAccountRemoveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> ServiceAccountRemoveParamsBuilder<_S> {
    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@ServiceAccountRemoveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for ServiceAccountRemoveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ServiceAccountRemoveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ServiceAccountRemoveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl ServiceAccountRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/workspaces/{}/service_accounts/{}",
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?,
            crate::dispatch::path_segment("service_account_id", &self.service_account_id)?
        );
        Ok(RequestParts::for_operation(&const { crate::telemetry::Operation::new("anthropic.organization.workspaces.service_accounts.retrieve", "/v1/organizations/workspaces/{workspace_id}/service_accounts/{service_account_id}").path_ids(&["anthropic.organization.workspace.id", "anthropic.organization.workspace.service_account.id"]) }, http::Method::GET, path)
            .header("anthropic-beta", &self.betas)
            .qualifiers(&[("beta", "true")]))
    }
}

impl ServiceAccountUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/workspaces/{}/service_accounts/{}",
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?,
            crate::dispatch::path_segment("service_account_id", &self.service_account_id)?
        );
        Ok(RequestParts::for_operation(&const { crate::telemetry::Operation::new("anthropic.organization.workspaces.service_accounts.update", "/v1/organizations/workspaces/{workspace_id}/service_accounts/{service_account_id}").path_ids(&["anthropic.organization.workspace.id", "anthropic.organization.workspace.service_account.id"]) }, http::Method::POST, path)
            .header("anthropic-beta", &self.betas)
            .qualifiers(&[("beta", "true")])
            .json(self))
    }
}

impl ServiceAccountListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/workspaces/{}/service_accounts",
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.workspaces.service_accounts.list",
                    "/v1/organizations/workspaces/{workspace_id}/service_accounts",
                )
                .query(&["limit", "page"])
                .path_ids(&["anthropic.organization.workspace.id"])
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

impl ServiceAccountAddParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/workspaces/{}/service_accounts",
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.workspaces.service_accounts.add",
                    "/v1/organizations/workspaces/{workspace_id}/service_accounts",
                )
                .path_ids(&["anthropic.organization.workspace.id"])
                .created_id(
                    "anthropic.organization.workspace.service_account.id",
                    "service_account_id",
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

impl ServiceAccountRemoveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/workspaces/{}/service_accounts/{}",
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?,
            crate::dispatch::path_segment("service_account_id", &self.service_account_id)?
        );
        Ok(RequestParts::for_operation(&const { crate::telemetry::Operation::new("anthropic.organization.workspaces.service_accounts.remove", "/v1/organizations/workspaces/{workspace_id}/service_accounts/{service_account_id}").path_ids(&["anthropic.organization.workspace.id", "anthropic.organization.workspace.service_account.id"]) }, http::Method::DELETE, path)
            .header("anthropic-beta", &self.betas)
            .qualifiers(&[("beta", "true")]))
    }
}
