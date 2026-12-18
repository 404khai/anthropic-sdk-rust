// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::organization::workspaces::{
        members::Members, rate_limits::RateLimits, service_accounts::ServiceAccounts,
    },
    types::beta::organization::workspaces::{
        BetaWorkspace, WorkspaceArchiveParams, WorkspaceCreateParams, WorkspaceListParams,
        WorkspaceRetrieveParams, WorkspaceUpdateParams,
    },
};

/// The `beta.organization.workspaces.members` resource.
pub mod members;
/// The `beta.organization.workspaces.rate_limits` resource.
pub mod rate_limits;
/// The `beta.organization.workspaces.service_accounts` resource.
pub mod service_accounts;

/// The `beta.organization.workspaces` resource.
///
/// This handle is returned by `client.beta().organization().workspaces()`.
#[derive(Clone, Debug)]
pub struct Workspaces {
    pub(crate) client: Client,
}

impl Workspaces {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.workspaces.rate_limits` resource.
    #[must_use]
    #[inline]
    pub fn rate_limits(&self) -> RateLimits {
        RateLimits::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.workspaces.members` resource.
    #[must_use]
    #[inline]
    pub fn members(&self) -> Members {
        Members::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.workspaces.service_accounts` resource.
    #[must_use]
    #[inline]
    pub fn service_accounts(&self) -> ServiceAccounts {
        ServiceAccounts::new(self.client.clone())
    }

    /// Creates a workspace.
    ///
    /// `POST /v1/organizations/workspaces`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::workspaces::WorkspaceCreateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = WorkspaceCreateParams::new("Workspace Name");
    /// let workspace = client
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(&self, params: impl IntoParams<WorkspaceCreateParams>) -> Call<BetaWorkspace> {
        Call::new_json(
            &self.client,
            Borrow::<WorkspaceCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets a workspace.
    ///
    /// `GET /v1/organizations/workspaces/{workspace_id}`
    ///
    /// Accepts [`WorkspaceRetrieveParams`], or `workspace_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let workspace = client
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .retrieve("workspace_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<WorkspaceRetrieveParams>,
    ) -> Call<BetaWorkspace> {
        Call::new_json(
            &self.client,
            Borrow::<WorkspaceRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a workspace.
    ///
    /// `POST /v1/organizations/workspaces/{workspace_id}`
    ///
    /// Accepts [`WorkspaceUpdateParams`], or `workspace_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::workspaces::WorkspaceUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = WorkspaceUpdateParams::new("workspace_id").name("Workspace Name");
    /// let workspace = client
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(&self, params: impl IntoParams<WorkspaceUpdateParams>) -> Call<BetaWorkspace> {
        Call::new_json(
            &self.client,
            Borrow::<WorkspaceUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists workspaces.
    ///
    /// `GET /v1/organizations/workspaces`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::workspaces::WorkspaceListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .list(WorkspaceListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<WorkspaceListParams>) -> Call<Page<BetaWorkspace>> {
        Call::new_page(
            &self.client,
            Borrow::<WorkspaceListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE,
        )
    }

    /// Archives a workspace.
    ///
    /// `POST /v1/organizations/workspaces/{workspace_id}/archive`
    ///
    /// Accepts [`WorkspaceArchiveParams`], or `workspace_id` alone instead of the struct, as in `archive("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let workspace = client
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .archive("workspace_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(&self, params: impl IntoParams<WorkspaceArchiveParams>) -> Call<BetaWorkspace> {
        Call::new_json(
            &self.client,
            Borrow::<WorkspaceArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
