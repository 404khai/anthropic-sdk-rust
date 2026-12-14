// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use wire_derive::Object;

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::beta::AnthropicBeta,
    wire::{Rest, Wire},
};

/// Confirmation that a workspace was removed from a destination's list.
///
/// On the wire: a JSON object with `"type": "telemetry_destination_workspace_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "telemetry_destination_workspace_deleted")]
#[non_exhaustive]
pub struct BetaDeletedTelemetryDestinationWorkspace {
    /// ID of the telemetry destination (`tdst_...`).
    pub telemetry_destination_id: String,
    /// ID of the workspace that was removed (`wrkspc_...`).
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

impl BetaDeletedTelemetryDestinationWorkspace {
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

/// A workspace on a telemetry destination's workspace list.
///
/// Under `include`, the destination covers the workspace. Under `exclude`, the destination covers every
/// workspace except this one. The entry doesn't have an `id`. Its `telemetry_destination_id` and `workspace_id`
/// together identify it.
///
/// On the wire: a JSON object with `"type": "telemetry_destination_workspace"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "telemetry_destination_workspace")]
#[non_exhaustive]
pub struct BetaTelemetryDestinationWorkspace {
    /// Time the workspace was added to the list.
    pub created_at: Timestamp,
    /// ID of the telemetry destination (`tdst_...`).
    pub telemetry_destination_id: String,
    /// ID of the workspace (`wrkspc_...`).
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

impl BetaTelemetryDestinationWorkspace {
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

/// Parameters for [`Workspaces::list`](crate::resources::beta::organization::telemetry_destinations::workspaces::Workspaces::list).
///
/// `destination_id` is the only required value, so the method also accepts it alone: `list("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WorkspaceListParams {
    /// ID of the destination (`tdst_...`).
    pub destination_id: String,
    /// Number of entries to return per page, between 1 and 1,000. Defaults to 20\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque cursor from a previous response's `next_page`. Leave it out to get the first page.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `telemetry-destinations-2026-08-11`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl WorkspaceListParams {
    /// Creates the params from the required `destination_id`.
    #[must_use]
    pub fn new(destination_id: impl Into<String>) -> Self {
        Self {
            destination_id: destination_id.into(),
            limit: None,
            page: None,
            betas: None,
        }
    }

    /// Number of entries to return per page, between 1 and 1,000. Defaults to 20\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page`. Leave it out to get the first page.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `telemetry-destinations-2026-08-11`.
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

/// Parameters for [`Workspaces::add`](crate::resources::beta::organization::telemetry_destinations::workspaces::Workspaces::add).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WorkspaceAddParams {
    /// ID of the destination (`tdst_...`).
    pub destination_id: String,
    /// ID of the workspace to add (`wrkspc_...`).
    pub workspace_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `telemetry-destinations-2026-08-11`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl WorkspaceAddParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `telemetry-destinations-2026-08-11`.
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
/// - `destination_id`
/// - `workspace_id`
#[must_use]
pub struct WorkspaceAddParamsBuilder<_S>(WorkspaceAddParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum destination_id {}

    #[derive(Debug)]
    pub enum workspace_id {}

    impl WorkspaceAddParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](WorkspaceAddParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> WorkspaceAddParamsBuilder<(Unset<destination_id>, Unset<workspace_id>)>
        {
            let blank = Self {
                destination_id: Wire::empty(),
                workspace_id: Wire::empty(),
                betas: Wire::empty(),
            };
            WorkspaceAddParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> WorkspaceAddParamsBuilder<(_S1, _S2)> {
    /// Sets [`destination_id`](field@WorkspaceAddParams::destination_id).
    #[inline]
    pub fn destination_id(
        mut self,
        value: impl Into<String>,
    ) -> WorkspaceAddParamsBuilder<(Set, _S2)> {
        self.0.destination_id = value.into();
        WorkspaceAddParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`workspace_id`](field@WorkspaceAddParams::workspace_id).
    #[inline]
    pub fn workspace_id(
        mut self,
        value: impl Into<String>,
    ) -> WorkspaceAddParamsBuilder<(_S1, Set)> {
        self.0.workspace_id = value.into();
        WorkspaceAddParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> WorkspaceAddParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> WorkspaceAddParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `telemetry-destinations-2026-08-11`.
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

/// Parameters for [`Workspaces::remove`](crate::resources::beta::organization::telemetry_destinations::workspaces::Workspaces::remove).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WorkspaceRemoveParams {
    /// ID of the destination (`tdst_...`).
    pub destination_id: String,
    /// ID of the workspace to remove (`wrkspc_...`).
    pub workspace_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `telemetry-destinations-2026-08-11`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl WorkspaceRemoveParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `telemetry-destinations-2026-08-11`.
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
/// - `destination_id`
/// - `workspace_id`
#[must_use]
pub struct WorkspaceRemoveParamsBuilder<_S>(WorkspaceRemoveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum destination_id {}

    #[derive(Debug)]
    pub enum workspace_id {}

    impl WorkspaceRemoveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](WorkspaceRemoveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> WorkspaceRemoveParamsBuilder<(Unset<destination_id>, Unset<workspace_id>)> {
            let blank = Self {
                destination_id: Wire::empty(),
                workspace_id: Wire::empty(),
                betas: Wire::empty(),
            };
            WorkspaceRemoveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> WorkspaceRemoveParamsBuilder<(_S1, _S2)> {
    /// Sets [`destination_id`](field@WorkspaceRemoveParams::destination_id).
    #[inline]
    pub fn destination_id(
        mut self,
        value: impl Into<String>,
    ) -> WorkspaceRemoveParamsBuilder<(Set, _S2)> {
        self.0.destination_id = value.into();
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
    /// Additional values for the `anthropic-beta` header. The SDK always adds `telemetry-destinations-2026-08-11`.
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
            "/v1/organizations/telemetry_destinations/{}/workspaces",
            crate::dispatch::path_segment("destination_id", &self.destination_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.telemetry_destinations.workspaces.list",
                    "/v1/organizations/telemetry_destinations/{destination_id}/workspaces",
                )
                .query(&["limit", "page"])
                .path_ids(&["anthropic.organization.telemetry_destination.id"])
            },
            http::Method::GET,
            path,
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header(
            "anthropic-beta",
            &self.betas,
            "telemetry-destinations-2026-08-11",
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl WorkspaceAddParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/telemetry_destinations/{}/workspaces/{}",
            crate::dispatch::path_segment("destination_id", &self.destination_id)?,
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?
        );
        Ok(RequestParts::for_operation(&const { crate::telemetry::Operation::new("anthropic.organization.telemetry_destinations.workspaces.add", "/v1/organizations/telemetry_destinations/{destination_id}/workspaces/{workspace_id}").path_ids(&["anthropic.organization.telemetry_destination.id", "anthropic.organization.telemetry_destination.workspace.id"]) }, http::Method::POST, path)
            .list_header("anthropic-beta", &self.betas, "telemetry-destinations-2026-08-11")
            .qualifiers(&[("beta", "true")]))
    }
}

impl WorkspaceRemoveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/telemetry_destinations/{}/workspaces/{}",
            crate::dispatch::path_segment("destination_id", &self.destination_id)?,
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?
        );
        Ok(RequestParts::for_operation(&const { crate::telemetry::Operation::new("anthropic.organization.telemetry_destinations.workspaces.remove", "/v1/organizations/telemetry_destinations/{destination_id}/workspaces/{workspace_id}").path_ids(&["anthropic.organization.telemetry_destination.id", "anthropic.organization.telemetry_destination.workspace.id"]) }, http::Method::DELETE, path)
            .list_header("anthropic-beta", &self.betas, "telemetry-destinations-2026-08-11")
            .qualifiers(&[("beta", "true")]))
    }
}
