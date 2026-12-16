// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::organization::plugins::{
        installation_settings::InstallationSettings, shares::Shares, versions::Versions,
    },
    types::beta::organization::plugins::{
        BetaDeletedPlugin, BetaPlugin, PluginCreateParams, PluginDeleteParams, PluginListParams,
        PluginRetrieveParams, PluginUpdateParams,
    },
};

/// The `beta.organization.plugins.installation_settings` resource.
pub mod installation_settings;
/// The `beta.organization.plugins.shares` resource.
pub mod shares;
/// The `beta.organization.plugins.versions` resource.
pub mod versions;

/// The `beta.organization.plugins` resource.
///
/// This handle is returned by `client.beta().organization().plugins()`.
#[derive(Clone, Debug)]
pub struct Plugins {
    pub(crate) client: Client,
}

impl Plugins {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.plugins.versions` resource.
    #[must_use]
    #[inline]
    pub fn versions(&self) -> Versions {
        Versions::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.plugins.installation_settings` resource.
    #[must_use]
    #[inline]
    pub fn installation_settings(&self) -> InstallationSettings {
        InstallationSettings::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.plugins.shares` resource.
    #[must_use]
    #[inline]
    pub fn shares(&self) -> Shares {
        Shares::new(self.client.clone())
    }

    /// Creates an organization-owned Plugin and its first version by uploading the version's files.
    ///
    /// The upload is `multipart/form-data`: the version's files (`files`, each part sent as `files[]`),
    /// with an optional `marketplace_id` and `release_notes`. The manifest's `name` becomes the Plugin's
    /// `name`, and `display_name`, `description` and `manifest_version` come from the manifest too.
    ///
    /// `name` may contain lowercase letters (from any alphabet), digits, and hyphens, up to 64 characters.
    /// Uppercase letters, spaces, underscores, and other punctuation are rejected.
    ///
    /// The `name` must be unique within the marketplace: a name already taken returns a 409 with `error_code`
    /// `plugin_name_taken` and, when a Plugin holds it, that Plugin's ID in `details.plugin_id`. A Plugin
    /// going into the organization's library marketplace is also refused with a 409 when one of its skills
    /// has the name of an organization skill that this API does not list: `error_code` `skill_name_taken`,
    /// with that name in `details.skill_name`; rename the skill, or remove the organization skill in
    /// claude.ai. A 503 with `error_code` `registration_pending` means the Plugin and its version were
    /// stored (their IDs are in `details`) but are not yet usable in claude.ai: do not retry the create
    /// (the retry would return `plugin_name_taken`); create a version on the stored Plugin instead, which
    /// completes it.
    ///
    /// For a worked example, see [Create a plugin](https://platform.claude.com/docs/en/manage-claude/plugins-api#create-a-plugin)
    /// in the Plugins API guide.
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
    /// `POST /v1/organizations/plugins`
    ///
    /// Accepts [`PluginCreateParams`], or `files` alone instead of the struct, as in `create(files)`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::Upload;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let plugin = client
    ///     .beta()
    ///     .organization()
    ///     .plugins()
    ///     .create(vec![Upload::from_bytes("Example data", "file.txt")])
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(&self, params: impl Into<PluginCreateParams>) -> Call<BetaPlugin> {
        Call::new_json(&self.client, params.into().into_request())
    }

    /// Retrieves a Plugin by ID.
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
    /// `GET /v1/organizations/plugins/{plugin_id}`
    ///
    /// Accepts [`PluginRetrieveParams`], or `plugin_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let plugin = client
    ///     .beta()
    ///     .organization()
    ///     .plugins()
    ///     .retrieve("plugin_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(&self, params: impl IntoParams<PluginRetrieveParams>) -> Call<BetaPlugin> {
        Call::new_json(
            &self.client,
            Borrow::<PluginRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a plugin.
    ///
    /// Change which stored version of an organization-owned Plugin is served to members, for example
    /// to roll back to an earlier one. This pins the served version: later uploads through this API are
    /// stored but no longer change what is served, and pinning cannot currently be undone, here or in claude.ai.
    ///
    /// A version from claude.ai might still change what is served: see [Versions and the served version](https://platform.claude.com/docs/en/manage-claude/plugins-api#versions-and-the-served-version)
    /// in the Plugins API guide.
    ///
    /// Pass the version as `served_version_id`: an earlier one to roll back, a later one to start serving
    /// a version that was stored without being served, or the one already served to pin it without changing
    /// what is served. No new version is created.
    ///
    /// When the organization has content scanning enabled, a version whose `content_scan.status` is
    /// `processing` is refused with a 409 (`error_code` `scan_pending`; retry once the scan finishes).
    /// A version whose `content_scan.status` is `errored`, or whose `content_scan.assessment` is `fail`
    /// or `unknown`, is refused with a 400 (`error_code` `scan_failed`); a `warn` is accepted. If the
    /// scan outcome cannot be read at that moment, the request fails with a retryable 503 instead. When
    /// the Plugin is in the organization's library marketplace, a version other than the one served is
    /// also refused with a 409 when it would add a skill with the name of an organization skill that
    /// this API does not list: `error_code` `skill_name_taken`, with that name in `details.skill_name`.
    /// A member-owned Plugin cannot be updated here (403).
    ///
    /// This endpoint does not write installation settings; they are written at `/v1/organizations/plugins/{plugin_id}/installation_settings/{target}`.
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
    /// `POST /v1/organizations/plugins/{plugin_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::plugins::PluginUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = PluginUpdateParams::builder()
    ///     .plugin_id("plugin_id")
    ///     .served_version_id("pluginver_01KaZmQpRsTuVwXyZ2b4c6d8")
    ///     .build();
    /// let plugin = client
    ///     .beta()
    ///     .organization()
    ///     .plugins()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(&self, params: impl IntoParams<PluginUpdateParams>) -> Call<BetaPlugin> {
        Call::new_json(
            &self.client,
            Borrow::<PluginUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the Plugins created under the organization, newest first: those in the organization's own
    /// plugin marketplaces and those in members' personal plugin marketplaces.
    ///
    /// Plugins in members' personal marketplaces are listed with the same detail as the organization's
    /// own, and their files can be downloaded through the version archive endpoint. Those downloads
    /// can be recorded on the Compliance API activity feed; the version archive endpoint says when.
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
    /// `GET /v1/organizations/plugins`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::plugins::PluginListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .plugins()
    ///     .list(PluginListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<PluginListParams>) -> Call<Page<BetaPlugin>> {
        Call::new_page(
            &self.client,
            Borrow::<PluginListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes a plugin.
    ///
    /// Permanently delete a Plugin and every version it holds, exactly as when an administrator deletes
    /// it in claude.ai. The Plugin may belong to the organization or to a member, including a member
    /// who has since left the organization. Do not delete a Plugin only because your pipeline did not
    /// create it: a member or an administrator might have added it in claude.ai.
    ///
    /// An organization-owned Plugin's installation settings go with it; a member-owned Plugin's shares
    /// are withdrawn and its owner no longer has it.
    ///
    /// To take an organization-owned Plugin out of use reversibly, set its organization-wide installation
    /// setting to `not_available` instead (and remove or change any group settings, which override it
    /// for their members). Only a Plugin in a `manual` marketplace can be deleted here; one synchronized
    /// from a repository is removed by removing it from the repository (400).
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
    /// `DELETE /v1/organizations/plugins/{plugin_id}`
    ///
    /// Accepts [`PluginDeleteParams`], or `plugin_id` alone instead of the struct, as in `delete("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_plugin = client
    ///     .beta()
    ///     .organization()
    ///     .plugins()
    ///     .delete("plugin_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(&self, params: impl IntoParams<PluginDeleteParams>) -> Call<BetaDeletedPlugin> {
        Call::new_json(
            &self.client,
            Borrow::<PluginDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
