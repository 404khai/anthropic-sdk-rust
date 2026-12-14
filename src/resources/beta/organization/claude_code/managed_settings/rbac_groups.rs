// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::claude_code::managed_settings::rbac_groups::{
        BetaClaudeCodeRbacGroupManagedSettings, BetaClaudeCodeRbacGroupManagedSettingsSummary,
        BetaDeletedClaudeCodeRbacGroupManagedSettings, RbacGroupDeleteParams, RbacGroupListParams,
        RbacGroupRetrieveParams, RbacGroupSetParams,
    },
};

/// The `beta.organization.claude_code.managed_settings.rbac_groups` resource.
///
/// This handle is returned by `client.beta().organization().claude_code().managed_settings().rbac_groups()`.
#[derive(Clone, Debug)]
pub struct RbacGroups {
    pub(crate) client: Client,
}

impl RbacGroups {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Retrieves an RBAC Group's Claude Code managed settings.
    ///
    /// **Accepted credentials:** an organization-level Admin API key with the `read:claude_code_managed_settings` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-claude-code-managed-settings-2026-10-06`.
    /// A request without it, or from an organization not enabled for this beta, returns `404`. The Claude
    /// Code Managed Settings API is in beta and is available to Claude Enterprise organizations only.
    ///
    /// `GET /v1/organizations/claude_code/managed_settings/rbac_groups/{rbac_group_id}`
    ///
    /// Accepts [`RbacGroupRetrieveParams`], or `rbac_group_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let claude_code_rbac_group_managed_settings = client
    ///     .beta()
    ///     .organization()
    ///     .claude_code()
    ///     .managed_settings()
    ///     .rbac_groups()
    ///     .retrieve("rbac_group_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<RbacGroupRetrieveParams>,
    ) -> Call<BetaClaudeCodeRbacGroupManagedSettings> {
        Call::new_json(
            &self.client,
            Borrow::<RbacGroupRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the RBAC Groups that have Claude Code managed settings, highest precedence first.
    ///
    /// Each entry gives the group's status and timestamps, not its settings. The list includes deleted
    /// groups that still have settings, and leaves out the default settings. If the order changes between
    /// pages, the request returns `409`: list again from the first page.
    ///
    /// **Accepted credentials:** an organization-level Admin API key with the `read:claude_code_managed_settings` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-claude-code-managed-settings-2026-10-06`.
    /// A request without it, or from an organization not enabled for this beta, returns `404`. The Claude
    /// Code Managed Settings API is in beta and is available to Claude Enterprise organizations only.
    ///
    /// `GET /v1/organizations/claude_code/managed_settings/rbac_groups`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroupListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .claude_code()
    ///     .managed_settings()
    ///     .rbac_groups()
    ///     .list(RbacGroupListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<RbacGroupListParams>,
    ) -> Call<Page<BetaClaudeCodeRbacGroupManagedSettingsSummary>> {
        Call::new_page(
            &self.client,
            Borrow::<RbacGroupListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes an RBAC Group's Claude Code managed settings and removes the group from `rbac_group_order`.
    ///
    /// A group with no settings returns `404` with the error code `rbac_group_managed_settings_not_found`.
    /// That code on a retry of a delete that returned `503` means the settings are gone.
    ///
    /// **Accepted credentials:** an organization-level Admin API key with the `write:claude_code_managed_settings` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-claude-code-managed-settings-2026-10-06`.
    /// A request without it, or from an organization not enabled for this beta, returns `404`. The Claude
    /// Code Managed Settings API is in beta and is available to Claude Enterprise organizations only.
    ///
    /// A write that returns `503` may have applied. Retrying it is safe.
    ///
    /// `DELETE /v1/organizations/claude_code/managed_settings/rbac_groups/{rbac_group_id}`
    ///
    /// Accepts [`RbacGroupDeleteParams`], or `rbac_group_id` alone instead of the struct, as in `delete("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_claude_code_rbac_group_managed_settings = client
    ///     .beta()
    ///     .organization()
    ///     .claude_code()
    ///     .managed_settings()
    ///     .rbac_groups()
    ///     .delete("rbac_group_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<RbacGroupDeleteParams>,
    ) -> Call<BetaDeletedClaudeCodeRbacGroupManagedSettings> {
        Call::new_json(
            &self.client,
            Borrow::<RbacGroupDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Creates or replaces an RBAC Group's Claude Code managed settings.
    ///
    /// New settings join the end of `rbac_group_order`, and existing settings keep their place. Until
    /// the group is moved up, its members who also belong to an earlier group keep that group's settings.
    /// In `organization` mode a write changes no member's settings until the organization switches to
    /// `rbac_groups` mode. Once a group has settings, that switch no longer copies the organization
    /// settings into default settings, so members in no RBAC Group in `rbac_group_order` receive no
    /// settings unless you set the default settings before the switch.
    ///
    /// Get the group's ID from the RBAC Groups API. One key can hold `read:rbac_groups` and `write:claude_code_managed_settings`.
    ///
    /// **Accepted credentials:** an organization-level Admin API key with the `write:claude_code_managed_settings` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-claude-code-managed-settings-2026-10-06`.
    /// A request without it, or from an organization not enabled for this beta, returns `404`. The Claude
    /// Code Managed Settings API is in beta and is available to Claude Enterprise organizations only.
    ///
    /// A write that returns `503` may have applied. Retrying it is safe.
    ///
    /// `POST /v1/organizations/claude_code/managed_settings/rbac_groups/{rbac_group_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_code::managed_settings::rbac_groups::RbacGroupSetParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = RbacGroupSetParams::builder()
    ///     .rbac_group_id("rbac_group_id")
    ///     .settings(serde_json::json!({ "foo": "bar" }))
    ///     .build();
    /// let claude_code_rbac_group_managed_settings = client
    ///     .beta()
    ///     .organization()
    ///     .claude_code()
    ///     .managed_settings()
    ///     .rbac_groups()
    ///     .set(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn set(
        &self,
        params: impl IntoParams<RbacGroupSetParams>,
    ) -> Call<BetaClaudeCodeRbacGroupManagedSettings> {
        Call::new_json(
            &self.client,
            Borrow::<RbacGroupSetParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
