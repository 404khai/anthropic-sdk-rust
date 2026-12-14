// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::service_accounts::{
        BetaServiceAccountWorkspaceMember,
        workspaces::{
            WorkspaceAddParams, WorkspaceListParams, WorkspaceRemoveParams, WorkspaceRemoveResponse,
        },
    },
};

/// The `beta.organization.service_accounts.workspaces` resource.
///
/// This handle is returned by `client.beta().organization().service_accounts().workspaces()`.
#[derive(Clone, Debug)]
pub struct Workspaces {
    pub(crate) client: Client,
}

impl Workspaces {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists workspaces for a service account.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// List the workspaces a service account is a member of.
    ///
    /// Each entry includes the service account's `workspace_role` in that workspace. Use `limit` and
    /// the `next_page` cursor to paginate. When the service account has no explicit default-workspace
    /// membership, the implicit (`implicit: true`) membership is returned as the first entry on the first
    /// page; with `limit=1` the first page may return up to 2 entries (the implicit entry plus one explicit
    /// membership) so a pagination cursor can be derived. Memberships are returned only while the service
    /// account is active. Without a `page` cursor, an archived service account returns an empty list.
    /// A `page` cursor that does not match an active membership returns a 400 invalid-request error.
    /// A cursor stops matching when the membership is removed, the workspace is deleted, or the service
    /// account is archived. Restart pagination from the first page to recover.
    ///
    /// `GET /v1/organizations/service_accounts/{service_account_id}/workspaces`
    ///
    /// Accepts [`WorkspaceListParams`], or `service_account_id` alone instead of the struct, as in `list("…")`.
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
    ///     .service_accounts()
    ///     .workspaces()
    ///     .list("service_account_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<WorkspaceListParams>,
    ) -> Call<Page<BetaServiceAccountWorkspaceMember>> {
        Call::new_page(
            &self.client,
            Borrow::<WorkspaceListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Adds a workspace to a service account.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Add a service account to a workspace with the given `workspace_role`.
    ///
    /// Mirror of `POST /workspaces/{workspace_id}/service_accounts`, addressed from the service-account
    /// side; both create the same membership. If the service account is already an explicit member of
    /// the workspace, its `workspace_role` is replaced with the value supplied here. Archived workspaces
    /// return 400\. Archived service accounts cannot be added and are rejected.
    ///
    /// `POST /v1/organizations/service_accounts/{service_account_id}/workspaces`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::{
    ///     service_accounts::workspaces::WorkspaceAddParams,
    ///     workspaces::BetaNoBillingWorkspaceRole,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = WorkspaceAddParams::builder()
    ///     .service_account_id("service_account_id")
    ///     .workspace_id("workspace_id")
    ///     .workspace_role(BetaNoBillingWorkspaceRole::WorkspaceAdmin)
    ///     .build();
    /// let service_account_workspace_member = client
    ///     .beta()
    ///     .organization()
    ///     .service_accounts()
    ///     .workspaces()
    ///     .add(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn add(
        &self,
        params: impl IntoParams<WorkspaceAddParams>,
    ) -> Call<BetaServiceAccountWorkspaceMember> {
        Call::new_json(
            &self.client,
            Borrow::<WorkspaceAddParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Removes a workspace from a service account.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Remove a service account from a workspace.
    ///
    /// Mirror of `DELETE /workspaces/{workspace_id}/service_accounts/{service_account_id}`, addressed
    /// from the service-account side. Removal is idempotent (returns 200 even if the membership was
    /// already removed). A DELETE against the implicit default-workspace membership returns 200 but
    /// is a no-op and the membership persists; deleting an explicit default-workspace row reverts to
    /// the implicit `workspace_user` membership. Archived workspaces return 400\.
    ///
    /// `DELETE /v1/organizations/service_accounts/{service_account_id}/workspaces/{workspace_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::service_accounts::workspaces::WorkspaceRemoveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = WorkspaceRemoveParams::builder()
    ///     .service_account_id("service_account_id")
    ///     .workspace_id("workspace_id")
    ///     .build();
    /// let workspace = client
    ///     .beta()
    ///     .organization()
    ///     .service_accounts()
    ///     .workspaces()
    ///     .remove(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn remove(
        &self,
        params: impl IntoParams<WorkspaceRemoveParams>,
    ) -> Call<WorkspaceRemoveResponse> {
        Call::new_json(
            &self.client,
            Borrow::<WorkspaceRemoveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
