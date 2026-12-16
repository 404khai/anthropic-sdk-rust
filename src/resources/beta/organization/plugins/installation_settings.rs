// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::plugins::installation_settings::{
        BetaDeletedPluginInstallationSetting, BetaPluginInstallationSetting,
        InstallationSettingListParams, InstallationSettingRemoveParams,
        InstallationSettingUpdateParams,
    },
};

/// The `beta.organization.plugins.installation_settings` resource.
///
/// This handle is returned by `client.beta().organization().plugins().installation_settings()`.
#[derive(Clone, Debug)]
pub struct InstallationSettings {
    pub(crate) client: Client,
}

impl InstallationSettings {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Sets or changes an organization-owned Plugin's installation setting for the whole organization
    /// or for one RBAC Group.
    ///
    /// Writing the value a target already holds of its own changes nothing.
    ///
    /// A member-owned Plugin has shares instead of installation settings, so this path returns 404 for one.
    ///
    /// Send a Plugin's installation-setting writes one at a time. If several writes for the same Plugin
    /// arrive at the same time, the server handles them one after another and can answer some of them
    /// with `503` instead of applying them. That `503` carries `x-should-retry: true`, and the write
    /// is safe to repeat: wait a second or two, then send it again.
    ///
    /// **Accepted credentials:** an Admin API key with the `write:plugins` scope.
    ///
    /// **Rate limit:** 60 requests per minute per organization, shared by all Plugins API requests that
    /// create, change, or delete something.
    ///
    /// The `anthropic-beta: ce-plugins-2026-09-01` header is accepted but not required. A request without
    /// it must send `anthropic-version`. The Plugins API is available to Claude Enterprise organizations
    /// only. It is not available to Claude Platform (Claude Console) organizations, or to organizations
    /// with HIPAA readiness enabled.
    ///
    /// `POST /v1/organizations/plugins/{plugin_id}/installation_settings/{target}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::plugins::{
    ///     BetaPluginInstallationPreference,
    ///     installation_settings::InstallationSettingUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = InstallationSettingUpdateParams::builder()
    ///     .plugin_id("plugin_id")
    ///     .target("target")
    ///     .installation_preference(BetaPluginInstallationPreference::Required)
    ///     .build();
    /// let plugin_installation_setting = client
    ///     .beta()
    ///     .organization()
    ///     .plugins()
    ///     .installation_settings()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<InstallationSettingUpdateParams>,
    ) -> Call<BetaPluginInstallationSetting> {
        Call::new_json(
            &self.client,
            Borrow::<InstallationSettingUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists an organization-owned Plugin's installation settings, which say which members it is for,
    /// most recently created first.
    ///
    /// The list holds the Plugin's own organization-wide setting (absent while the Plugin inherits its
    /// marketplace's default) and each RBAC Group's own setting. A member-owned Plugin has shares instead,
    /// so this path returns 404 for one.
    ///
    /// **Accepted credentials:** an Admin API key with the `read:plugins` or `read:org_audit` scope,
    /// or a Compliance Access Key with the `read:compliance_org_data` scope. That scope is accepted only
    /// while the Compliance API is enabled.
    ///
    /// **Rate limit:** 300 requests per minute for the organization the key was created in (the parent
    /// organization, if the key has no organization of its own), shared by all Plugins API `GET` and
    /// validation requests.
    ///
    /// The `anthropic-beta: ce-plugins-2026-09-01` header is accepted but not required. A request without
    /// it must send `anthropic-version`. The Plugins API is available to Claude Enterprise organizations
    /// only. It is not available to Claude Platform (Claude Console) organizations, or to organizations
    /// with HIPAA readiness enabled.
    ///
    /// `GET /v1/organizations/plugins/{plugin_id}/installation_settings`
    ///
    /// Accepts [`InstallationSettingListParams`], or `plugin_id` alone instead of the struct, as in `list("…")`.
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
    ///     .plugins()
    ///     .installation_settings()
    ///     .list("plugin_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<InstallationSettingListParams>,
    ) -> Call<Page<BetaPluginInstallationSetting>> {
        Call::new_page(
            &self.client,
            Borrow::<InstallationSettingListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Removes an organization-owned Plugin's own installation setting for the whole organization or
    /// for one RBAC Group.
    ///
    /// Removing the `organization` target returns the Plugin to its marketplace's default installation
    /// setting and leaves the groups' settings in place. Removing a group's setting makes the group's
    /// members fall back to the Plugin's organization-wide setting or to the settings of their other groups.
    ///
    /// A target that holds no setting of its own returns 404 (a Plugin that already inherits its marketplace's
    /// default holds no `organization` setting), and so does a member-owned Plugin.
    ///
    /// A removal counts as one of the Plugin's installation-setting writes: send all of those writes
    /// one at a time. If several arrive for the same Plugin at the same time, the server handles them
    /// one after another and can answer some of them with `503` and `x-should-retry: true` instead of
    /// applying them; wait a second or two and send the removal again. A `404` on the repeat means the
    /// setting is already gone.
    ///
    /// **Accepted credentials:** an Admin API key with the `write:plugins` scope.
    ///
    /// **Rate limit:** 60 requests per minute per organization, shared by all Plugins API requests that
    /// create, change, or delete something.
    ///
    /// The `anthropic-beta: ce-plugins-2026-09-01` header is accepted but not required. A request without
    /// it must send `anthropic-version`. The Plugins API is available to Claude Enterprise organizations
    /// only. It is not available to Claude Platform (Claude Console) organizations, or to organizations
    /// with HIPAA readiness enabled.
    ///
    /// `DELETE /v1/organizations/plugins/{plugin_id}/installation_settings/{target}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::plugins::installation_settings::InstallationSettingRemoveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = InstallationSettingRemoveParams::builder()
    ///     .plugin_id("plugin_id")
    ///     .target("target")
    ///     .build();
    /// let deleted_plugin_installation_setting = client
    ///     .beta()
    ///     .organization()
    ///     .plugins()
    ///     .installation_settings()
    ///     .remove(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn remove(
        &self,
        params: impl IntoParams<InstallationSettingRemoveParams>,
    ) -> Call<BetaDeletedPluginInstallationSetting> {
        Call::new_json(
            &self.client,
            Borrow::<InstallationSettingRemoveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
