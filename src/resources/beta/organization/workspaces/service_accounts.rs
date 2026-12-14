// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::{
        service_accounts::BetaServiceAccountWorkspaceMember,
        workspaces::service_accounts::{
            ServiceAccountAddParams, ServiceAccountListParams, ServiceAccountRemoveParams,
            ServiceAccountRemoveResponse, ServiceAccountRetrieveParams, ServiceAccountUpdateParams,
        },
    },
};

/// The `beta.organization.workspaces.service_accounts` resource.
///
/// This handle is returned by `client.beta().organization().workspaces().service_accounts()`.
#[derive(Clone, Debug)]
pub struct ServiceAccounts {
    pub(crate) client: Client,
}

impl ServiceAccounts {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets a service account workspace member.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Retrieve a service account's membership in a workspace.
    ///
    /// Returns the membership record, including the service account's `workspace_role` in this workspace.
    /// Archived workspaces return 400\. For the default workspace, returns the implicit (`implicit: true`)
    /// membership when no explicit membership exists; an explicitly added membership is returned with
    /// its assigned role. An archived service account returns 404\.
    ///
    /// `GET /v1/organizations/workspaces/{workspace_id}/service_accounts/{service_account_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::workspaces::service_accounts::ServiceAccountRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ServiceAccountRetrieveParams::builder()
    ///     .workspace_id("workspace_id")
    ///     .service_account_id("service_account_id")
    ///     .build();
    /// let service_account_workspace_member = client
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .service_accounts()
    ///     .retrieve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<ServiceAccountRetrieveParams>,
    ) -> Call<BetaServiceAccountWorkspaceMember> {
        Call::new_json(
            &self.client,
            Borrow::<ServiceAccountRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a service account workspace member.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Change a service account's role in a workspace.
    ///
    /// The new `workspace_role` replaces the current one. Only explicit memberships can be updated; to
    /// set a role on the implicit default-workspace membership, add the service account explicitly with
    /// `POST /workspaces/{workspace_id}/service_accounts`. Archived workspaces return 400\. Archived
    /// service accounts cannot be updated and are rejected.
    ///
    /// `POST /v1/organizations/workspaces/{workspace_id}/service_accounts/{service_account_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::workspaces::{
    ///     BetaNoBillingWorkspaceRole, service_accounts::ServiceAccountUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ServiceAccountUpdateParams::builder()
    ///     .workspace_id("workspace_id")
    ///     .service_account_id("service_account_id")
    ///     .workspace_role(BetaNoBillingWorkspaceRole::WorkspaceAdmin)
    ///     .build();
    /// let service_account_workspace_member = client
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .service_accounts()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<ServiceAccountUpdateParams>,
    ) -> Call<BetaServiceAccountWorkspaceMember> {
        Call::new_json(
            &self.client,
            Borrow::<ServiceAccountUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists service account workspace members.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// List the service accounts that are members of a workspace.
    ///
    /// Each entry includes the service account's `workspace_role`. Use `limit` and the `next_page` cursor
    /// to paginate. Archived workspaces return 400; use `GET /service_accounts/{id}/workspaces` to audit
    /// memberships of an archived workspace. The implicit default-workspace membership is not included
    /// in this list. Memberships of archived service accounts are omitted from the results.
    ///
    /// `GET /v1/organizations/workspaces/{workspace_id}/service_accounts`
    ///
    /// Accepts [`ServiceAccountListParams`], or `workspace_id` alone instead of the struct, as in `list("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .service_accounts()
    ///     .list("workspace_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<ServiceAccountListParams>,
    ) -> Call<Page<BetaServiceAccountWorkspaceMember>> {
        Call::new_page(
            &self.client,
            Borrow::<ServiceAccountListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Creates a service account workspace member.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Add a service account to a workspace with the given `workspace_role`.
    ///
    /// The role determines what the service account can do in the workspace and which workspace-scoped
    /// permissions it can be granted when authenticating through federation. Every service account is
    /// already an implicit `workspace_user` member of the default workspace; adding it explicitly assigns
    /// a chosen role. If the service account is already an explicit member of the workspace, its `workspace_role`
    /// is replaced with the value supplied here. Archived workspaces return 400\. Archived service accounts
    /// cannot be added and are rejected.
    ///
    /// `POST /v1/organizations/workspaces/{workspace_id}/service_accounts`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::workspaces::{
    ///     BetaNoBillingWorkspaceRole, service_accounts::ServiceAccountAddParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ServiceAccountAddParams::builder()
    ///     .workspace_id("workspace_id")
    ///     .service_account_id("svac_01SDCCSbTxrXDpWc1phhtcfK")
    ///     .workspace_role(BetaNoBillingWorkspaceRole::WorkspaceAdmin)
    ///     .build();
    /// let service_account_workspace_member = client
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .service_accounts()
    ///     .add(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn add(
        &self,
        params: impl IntoParams<ServiceAccountAddParams>,
    ) -> Call<BetaServiceAccountWorkspaceMember> {
        Call::new_json(
            &self.client,
            Borrow::<ServiceAccountAddParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Deletes a service account workspace member.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Remove a service account from a workspace.
    ///
    /// Removal is idempotent (returns 200 even if the membership was already removed). A DELETE against
    /// the implicit default-workspace membership returns 200 but is a no-op and the membership persists;
    /// deleting an explicit default-workspace row reverts to the implicit `workspace_user` membership.
    /// Archived workspaces return 400\.
    ///
    /// `DELETE /v1/organizations/workspaces/{workspace_id}/service_accounts/{service_account_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::workspaces::service_accounts::ServiceAccountRemoveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ServiceAccountRemoveParams::builder()
    ///     .workspace_id("workspace_id")
    ///     .service_account_id("service_account_id")
    ///     .build();
    /// let service_account = client
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .service_accounts()
    ///     .remove(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn remove(
        &self,
        params: impl IntoParams<ServiceAccountRemoveParams>,
    ) -> Call<ServiceAccountRemoveResponse> {
        Call::new_json(
            &self.client,
            Borrow::<ServiceAccountRemoveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
