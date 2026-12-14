// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    types::beta::organization::claude_code::managed_settings::rbac_group_default::{
        BetaClaudeCodeRbacGroupDefaultManagedSettings, RbacGroupDefaultRetrieveParams,
        RbacGroupDefaultUpdateParams,
    },
};

/// The `beta.organization.claude_code.managed_settings.rbac_group_default` resource.
///
/// This handle is returned by `client.beta().organization().claude_code().managed_settings().rbac_group_default()`.
#[derive(Clone, Debug)]
pub struct RbacGroupDefault {
    pub(crate) client: Client,
}

impl RbacGroupDefault {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Retrieves the default Claude Code managed settings, which members who belong to no RBAC Group
    /// in `rbac_group_order` receive in `rbac_groups` mode.
    ///
    /// **Accepted credentials:** an organization-level Admin API key with the `read:claude_code_managed_settings` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-claude-code-managed-settings-2026-10-06`.
    /// A request without it, or from an organization not enabled for this beta, returns `404`. The Claude
    /// Code Managed Settings API is in beta and is available to Claude Enterprise organizations only.
    ///
    /// `GET /v1/organizations/claude_code/managed_settings/rbac_group_default`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_code::managed_settings::rbac_group_default::RbacGroupDefaultRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let claude_code_rbac_group_default_managed_settings = client
    ///     .beta()
    ///     .organization()
    ///     .claude_code()
    ///     .managed_settings()
    ///     .rbac_group_default()
    ///     .retrieve(RbacGroupDefaultRetrieveParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<RbacGroupDefaultRetrieveParams>,
    ) -> Call<BetaClaudeCodeRbacGroupDefaultManagedSettings> {
        Call::new_json(
            &self.client,
            Borrow::<RbacGroupDefaultRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Sets or replaces the default Claude Code managed settings, or clears them with `null`.
    ///
    /// **Accepted credentials:** an organization-level Admin API key with the `write:claude_code_managed_settings` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-claude-code-managed-settings-2026-10-06`.
    /// A request without it, or from an organization not enabled for this beta, returns `404`. The Claude
    /// Code Managed Settings API is in beta and is available to Claude Enterprise organizations only.
    ///
    /// A write that returns `503` may have applied. Retrying it is safe.
    ///
    /// `POST /v1/organizations/claude_code/managed_settings/rbac_group_default`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_code::managed_settings::rbac_group_default::RbacGroupDefaultUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = RbacGroupDefaultUpdateParams::builder()
    ///     .settings(serde_json::json!({ "foo": "bar" }))
    ///     .build();
    /// let claude_code_rbac_group_default_managed_settings = client
    ///     .beta()
    ///     .organization()
    ///     .claude_code()
    ///     .managed_settings()
    ///     .rbac_group_default()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<RbacGroupDefaultUpdateParams>,
    ) -> Call<BetaClaudeCodeRbacGroupDefaultManagedSettings> {
        Call::new_json(
            &self.client,
            Borrow::<RbacGroupDefaultUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
