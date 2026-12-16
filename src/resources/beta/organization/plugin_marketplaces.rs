// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::plugin_marketplaces::{
        BetaPluginMarketplace, BetaPluginMarketplaceValidationReport, PluginMarketplaceListParams,
        PluginMarketplaceRetrieveParams, PluginMarketplaceUpdateParams,
        PluginMarketplaceValidateArchiveParams, PluginMarketplaceValidateRepositoryParams,
    },
};

/// The `beta.organization.plugin_marketplaces` resource.
///
/// This handle is returned by `client.beta().organization().plugin_marketplaces()`.
#[derive(Clone, Debug)]
pub struct PluginMarketplaces {
    pub(crate) client: Client,
}

impl PluginMarketplaces {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Retrieves a plugin marketplace by ID.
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
    /// `GET /v1/organizations/plugin_marketplaces/{marketplace_id}`
    ///
    /// Accepts [`PluginMarketplaceRetrieveParams`], or `marketplace_id` alone instead of the struct,
    /// as in `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let plugin_marketplace = client
    ///     .beta()
    ///     .organization()
    ///     .plugin_marketplaces()
    ///     .retrieve("marketplace_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<PluginMarketplaceRetrieveParams>,
    ) -> Call<BetaPluginMarketplace> {
        Call::new_json(
            &self.client,
            Borrow::<PluginMarketplaceRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Sets the default installation setting of one of the organization's own plugin marketplaces. Every
    /// Plugin in it without a setting of its own gets this default as its organization-wide setting,
    /// including Plugins added later.
    ///
    /// Pass it as `default_installation_preference`. A member's personal marketplace cannot be updated
    /// here (403).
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
    /// `POST /v1/organizations/plugin_marketplaces/{marketplace_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::{
    ///     plugin_marketplaces::PluginMarketplaceUpdateParams,
    ///     plugins::BetaPluginInstallationPreference,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = PluginMarketplaceUpdateParams::builder()
    ///     .marketplace_id("marketplace_id")
    ///     .default_installation_preference(BetaPluginInstallationPreference::Available)
    ///     .build();
    /// let plugin_marketplace = client
    ///     .beta()
    ///     .organization()
    ///     .plugin_marketplaces()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<PluginMarketplaceUpdateParams>,
    ) -> Call<BetaPluginMarketplace> {
        Call::new_json(
            &self.client,
            Borrow::<PluginMarketplaceUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the plugin marketplaces Plugins live in, newest first: the organization's own and its members'
    /// personal ones.
    ///
    /// Plugin marketplaces are created, connected to a repository and deleted in claude.ai, not through
    /// this API. The organization's library marketplace, the organization-owned `manual` marketplace
    /// that uploads go to when no marketplace is named, is created the first time something is put in
    /// it and is listed from then on.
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
    /// `GET /v1/organizations/plugin_marketplaces`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::plugin_marketplaces::PluginMarketplaceListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .plugin_marketplaces()
    ///     .list(PluginMarketplaceListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<PluginMarketplaceListParams>,
    ) -> Call<Page<BetaPluginMarketplace>> {
        Call::new_page(
            &self.client,
            Borrow::<PluginMarketplaceListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Validates a plugin marketplace archive.
    ///
    /// Check whether a plugin marketplace, uploaded as a `.zip` of the marketplace directory, would
    /// synchronize into claude.ai, without connecting or storing it.
    ///
    /// To check a public GitHub repository instead, use Validate Plugin Marketplace Repository.
    ///
    /// The report says whether `marketplace.json` is well-formed, which plugins a synchronization would
    /// skip and why, and which plugins have warnings. An archive that cannot be read as a marketplace
    /// is reported, not refused: the response is a report with `valid: false`. Plugin sources outside
    /// the marketplace are fetched anonymously from GitHub, so a private one is reported as not found
    /// or as needing a GitHub sign-in; a source on any other host is not fetched here, and the report
    /// notes that it will be checked when the marketplace actually synchronizes.
    ///
    /// Nothing is recorded on the Compliance API activity feed.
    ///
    /// For a worked example, see [Validate marketplace content](https://platform.claude.com/docs/en/manage-claude/plugins-api#validate-marketplace-content)
    /// in the Plugins API guide.
    ///
    /// **Accepted credentials:** an Admin API key with the `read:plugins` or `write:plugins` scope;
    /// `read:org_audit` and `read:compliance_org_data` do not grant it.
    ///
    /// **Rate limit:** 10 requests per minute per organization, shared by both validation endpoints.
    /// Each request also counts toward the 300 per minute that Plugins API `GET` requests share.
    ///
    /// The `anthropic-beta: ce-plugins-2026-09-01` header is accepted but not required. A request without
    /// it must send `anthropic-version`. The Plugins API is available to Claude Enterprise organizations
    /// only. It is not available to Claude Platform (Claude Console) organizations, or to organizations
    /// with HIPAA readiness enabled.
    ///
    /// `POST /v1/organizations/plugin_marketplaces/validate_archive`
    ///
    /// Accepts [`PluginMarketplaceValidateArchiveParams`], or `archive` alone instead of the struct,
    /// as in `validate_archive(archive)`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::Upload;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let plugin_marketplace_validation_report = client
    ///     .beta()
    ///     .organization()
    ///     .plugin_marketplaces()
    ///     .validate_archive(Upload::from_bytes("Example data", "file.txt"))
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn validate_archive(
        &self,
        params: impl Into<PluginMarketplaceValidateArchiveParams>,
    ) -> Call<BetaPluginMarketplaceValidationReport> {
        Call::new_json(&self.client, params.into().into_request())
    }

    /// Validates a plugin marketplace repository.
    ///
    /// Check whether a plugin marketplace held in a public GitHub repository would synchronize into
    /// claude.ai, without connecting or storing it.
    ///
    /// To check a `.zip` of the marketplace directory instead, use Validate Plugin Marketplace Archive.
    ///
    /// The report says whether `marketplace.json` is well-formed, which plugins a synchronization would
    /// skip and why, and which plugins have warnings. A repository that is missing, private, or has
    /// no such branch or commit is reported, not refused: the response is a report with `valid: false`.
    /// Plugin sources outside the marketplace are fetched anonymously from GitHub, so a private one
    /// is reported as not found or as needing a GitHub sign-in; a source on any other host is not fetched
    /// here, and the report notes that it will be checked when the marketplace actually synchronizes.
    ///
    /// Nothing is recorded on the Compliance API activity feed.
    ///
    /// For a worked example, see [Validate marketplace content](https://platform.claude.com/docs/en/manage-claude/plugins-api#validate-marketplace-content)
    /// in the Plugins API guide.
    ///
    /// **Accepted credentials:** an Admin API key with the `read:plugins` or `write:plugins` scope;
    /// `read:org_audit` and `read:compliance_org_data` do not grant it.
    ///
    /// **Rate limit:** 10 requests per minute per organization, shared by both validation endpoints.
    /// Each request also counts toward the 300 per minute that Plugins API `GET` requests share.
    ///
    /// The `anthropic-beta: ce-plugins-2026-09-01` header is accepted but not required. A request without
    /// it must send `anthropic-version`. The Plugins API is available to Claude Enterprise organizations
    /// only. It is not available to Claude Platform (Claude Console) organizations, or to organizations
    /// with HIPAA readiness enabled.
    ///
    /// `POST /v1/organizations/plugin_marketplaces/validate_repository`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::plugin_marketplaces::PluginMarketplaceValidateRepositoryParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = PluginMarketplaceValidateRepositoryParams::new(
    ///     "https://github.com/example-org/example-marketplace",
    /// );
    /// let plugin_marketplace_validation_report = client
    ///     .beta()
    ///     .organization()
    ///     .plugin_marketplaces()
    ///     .validate_repository(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn validate_repository(
        &self,
        params: impl IntoParams<PluginMarketplaceValidateRepositoryParams>,
    ) -> Call<BetaPluginMarketplaceValidationReport> {
        Call::new_json(
            &self.client,
            Borrow::<PluginMarketplaceValidateRepositoryParams>::borrow(&params.into_params())
                .to_request(),
        )
    }
}
