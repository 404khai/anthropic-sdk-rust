// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::workspaces::{
        BetaWorkspaceMember,
        members::{
            MemberAddParams, MemberListParams, MemberRemoveParams, MemberRemoveResponse,
            MemberRetrieveParams, MemberUpdateParams,
        },
    },
};

/// The `beta.organization.workspaces.members` resource.
///
/// This handle is returned by `client.beta().organization().workspaces().members()`.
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
    /// use anthropic::types::beta::organization::workspaces::members::MemberRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemberRetrieveParams::builder()
    ///     .workspace_id("workspace_id")
    ///     .user_id("user_id")
    ///     .build();
    /// let workspace_member = client
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .members()
    ///     .retrieve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<MemberRetrieveParams>,
    ) -> Call<BetaWorkspaceMember> {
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
    /// use anthropic::types::beta::organization::workspaces::{
    ///     BetaWorkspaceRole, members::MemberUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemberUpdateParams::builder()
    ///     .workspace_id("workspace_id")
    ///     .user_id("user_id")
    ///     .workspace_role(BetaWorkspaceRole::WorkspaceAdmin)
    ///     .build();
    /// let workspace_member = client
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .members()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(&self, params: impl IntoParams<MemberUpdateParams>) -> Call<BetaWorkspaceMember> {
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
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .members()
    ///     .list("workspace_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<MemberListParams>,
    ) -> Call<Page<BetaWorkspaceMember>> {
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
    /// use anthropic::types::beta::organization::workspaces::{
    ///     BetaNoBillingWorkspaceRole, members::MemberAddParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemberAddParams::builder()
    ///     .workspace_id("workspace_id")
    ///     .user_id("user_01WxYzAbCdEfGhJkMnPqRsTu")
    ///     .workspace_role(BetaNoBillingWorkspaceRole::WorkspaceAdmin)
    ///     .build();
    /// let workspace_member = client
    ///     .beta()
    ///     .organization()
    ///     .workspaces()
    ///     .members()
    ///     .add(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn add(&self, params: impl IntoParams<MemberAddParams>) -> Call<BetaWorkspaceMember> {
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
    /// use anthropic::types::beta::organization::workspaces::members::MemberRemoveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemberRemoveParams::builder()
    ///     .workspace_id("workspace_id")
    ///     .user_id("user_id")
    ///     .build();
    /// let member = client
    ///     .beta()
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
