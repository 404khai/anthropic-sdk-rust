// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    types::beta::organization::claude_code::managed_settings::configuration::{
        BetaClaudeCodeManagedSettingsConfiguration, ConfigurationRetrieveParams,
        ConfigurationUpdateParams,
    },
};

/// The `beta.organization.claude_code.managed_settings.configuration` resource.
///
/// This handle is returned by `client.beta().organization().claude_code().managed_settings().configuration()`.
#[derive(Clone, Debug)]
pub struct Configuration {
    pub(crate) client: Client,
}

impl Configuration {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Retrieves the organization's Claude Code managed settings mode and RBAC Group order.
    ///
    /// **Accepted credentials:** an organization-level Admin API key with the `read:claude_code_managed_settings` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-claude-code-managed-settings-2026-10-06`.
    /// A request without it, or from an organization not enabled for this beta, returns `404`. The Claude
    /// Code Managed Settings API is in beta and is available to Claude Enterprise organizations only.
    ///
    /// `GET /v1/organizations/claude_code/managed_settings/configuration`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_code::managed_settings::configuration::ConfigurationRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let claude_code_managed_settings_configuration = client
    ///     .beta()
    ///     .organization()
    ///     .claude_code()
    ///     .managed_settings()
    ///     .configuration()
    ///     .retrieve(ConfigurationRetrieveParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<ConfigurationRetrieveParams>,
    ) -> Call<BetaClaudeCodeManagedSettingsConfiguration> {
        Call::new_json(
            &self.client,
            Borrow::<ConfigurationRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates Claude code managed settings configuration.
    ///
    /// Change the organization's Claude Code managed settings mode, the RBAC Group order, or both, in
    /// one atomic write.
    ///
    /// To change the order, send `rbac_group_order` with the `rbac_group_order_version` from the read
    /// the change is based on. If the order has changed since that read, the request returns `409`: read
    /// it again and retry. To switch modes only if the order has not changed, send the current `rbac_group_order`
    /// and `rbac_group_order_version` with the new `mode`.
    ///
    /// A switch to `rbac_groups` mode with no RBAC Group settings and no default settings copies the
    /// organization settings into a new default, in the same write, so members keep the settings they
    /// had. The copy does not follow later changes to the organization settings. If the organization
    /// settings cannot be copied, the request returns `400` and changes nothing. If they cannot be read,
    /// are over 1 MiB or are not valid, setting the default settings first avoids the copy.
    ///
    /// After a switch to `rbac_groups` mode, a member in no listed RBAC Group receives the default settings,
    /// or no settings if no default is set, not the organization settings.
    ///
    /// **Accepted credentials:** an organization-level Admin API key with the `write:claude_code_managed_settings` scope.
    ///
    /// Every request must include the beta header `anthropic-beta: ce-claude-code-managed-settings-2026-10-06`.
    /// A request without it, or from an organization not enabled for this beta, returns `404`. The Claude
    /// Code Managed Settings API is in beta and is available to Claude Enterprise organizations only.
    ///
    /// A write that returns `503` may have applied. Retrying it is safe.
    ///
    /// `POST /v1/organizations/claude_code/managed_settings/configuration`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_code::managed_settings::configuration::{
    ///     BetaClaudeCodeManagedSettingsModeParam, ConfigurationUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ConfigurationUpdateParams::new()
    ///     .mode(BetaClaudeCodeManagedSettingsModeParam::organization());
    /// let claude_code_managed_settings_configuration = client
    ///     .beta()
    ///     .organization()
    ///     .claude_code()
    ///     .managed_settings()
    ///     .configuration()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<ConfigurationUpdateParams>,
    ) -> Call<BetaClaudeCodeManagedSettingsConfiguration> {
        Call::new_json(
            &self.client,
            Borrow::<ConfigurationUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
