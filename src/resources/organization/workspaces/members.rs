// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::organization::workspaces::{
        WorkspaceMember,
        members::{
            MemberAddParams, MemberListParams, MemberRemoveParams, MemberRemoveResponse,
            MemberRetrieveParams, MemberUpdateParams,
        },
    },
};

/// The `organization.workspaces.members` resource.
///
/// This handle is returned by `client.organization().workspaces().members()`.
#[derive(Clone, Debug)]
pub struct Members {
    pub(crate) client: Client,
}

impl Members {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets a workspace member.
    ///
    /// `GET /v1/organizations/workspaces/{workspace_id}/members/{user_id}`
    ///
    /// ```no_run
    /// use anthropic::types::organization::workspaces::members::MemberRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemberRetrieveParams::builder()
    ///     .workspace_id("workspace_id")
    ///     .user_id("user_id")
    ///     .build();
    /// let workspace_member = client
    ///     .organization()
    ///     .workspaces()
    ///     .members()
    ///     .retrieve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(&self, params: impl IntoParams<MemberRetrieveParams>) -> Call<WorkspaceMember> {
        Call::new_json(
            &self.client,
            Borrow::<MemberRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a workspace member.
    ///
    /// `POST /v1/organizations/workspaces/{workspace_id}/members/{user_id}`
    ///
    /// ```no_run
    /// use anthropic::types::organization::workspaces::{
    ///     WorkspaceRole, members::MemberUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemberUpdateParams::builder()
    ///     .workspace_id("workspace_id")
    ///     .user_id("user_id")
    ///     .workspace_role(WorkspaceRole::WorkspaceAdmin)
    ///     .build();
    /// let workspace_member = client
    ///     .organization()
    ///     .workspaces()
    ///     .members()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(&self, params: impl IntoParams<MemberUpdateParams>) -> Call<WorkspaceMember> {
        Call::new_json(
            &self.client,
            Borrow::<MemberUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists workspace members.
    ///
    /// `GET /v1/organizations/workspaces/{workspace_id}/members`
    ///
    /// Accepts [`MemberListParams`], or `workspace_id` alone instead of the struct, as in `list("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .organization()
    ///     .workspaces()
    ///     .members()
    ///     .list("workspace_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<MemberListParams>) -> Call<Page<WorkspaceMember>> {
        Call::new_page(
            &self.client,
            Borrow::<MemberListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE,
        )
    }

    /// Creates a workspace member.
    ///
    /// `POST /v1/organizations/workspaces/{workspace_id}/members`
    ///
    /// ```no_run
    /// use anthropic::types::organization::workspaces::{
    ///     NoBillingWorkspaceRole, members::MemberAddParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemberAddParams::builder()
    ///     .workspace_id("workspace_id")
    ///     .user_id("user_01WxYzAbCdEfGhJkMnPqRsTu")
    ///     .workspace_role(NoBillingWorkspaceRole::WorkspaceAdmin)
    ///     .build();
    /// let workspace_member = client
    ///     .organization()
    ///     .workspaces()
    ///     .members()
    ///     .add(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn add(&self, params: impl IntoParams<MemberAddParams>) -> Call<WorkspaceMember> {
        Call::new_json(
            &self.client,
            Borrow::<MemberAddParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Deletes a workspace member.
    ///
    /// `DELETE /v1/organizations/workspaces/{workspace_id}/members/{user_id}`
    ///
    /// ```no_run
    /// use anthropic::types::organization::workspaces::members::MemberRemoveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemberRemoveParams::builder()
    ///     .workspace_id("workspace_id")
    ///     .user_id("user_id")
    ///     .build();
    /// let member = client
    ///     .organization()
    ///     .workspaces()
    ///     .members()
    ///     .remove(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn remove(
        &self,
        params: impl IntoParams<MemberRemoveParams>,
    ) -> Call<MemberRemoveResponse> {
        Call::new_json(
            &self.client,
            Borrow::<MemberRemoveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
