// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::plugins::versions::{
        BetaPluginVersion, VersionCreateParams, VersionDownloadParams, VersionListParams,
        VersionRetrieveParams,
    },
};

/// The `beta.organization.plugins.versions` resource.
///
/// This handle is returned by `client.beta().organization().plugins().versions()`.
#[derive(Clone, Debug)]
pub struct Versions {
    pub(crate) client: Client,
}

impl Versions {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Adds a version to an organization-owned Plugin by uploading the new version's files; it becomes
    /// the version served to members unless the Plugin's served version has been pinned.
    ///
    /// The upload is the same `multipart/form-data` as creating a Plugin: the version's files (`files`,
    /// each part sent as `files[]`) and optional `release_notes`. The uploaded manifest's `name` must
    /// equal the Plugin's `name`. Returns the stored version; read the Plugin back to see which version
    /// it serves.
    ///
    /// Only a Plugin in a `manual` marketplace takes uploads; a Plugin synchronized from a repository
    /// gets its versions from the repository. When the Plugin is in the organization's library marketplace,
    /// a version that adds a skill with the name of an organization skill that this API does not list
    /// is refused with a 409: `error_code` `skill_name_taken`, with that name in `details.skill_name`.
    /// A 503 with `error_code` `registration_pending` means the version was stored but is not yet usable;
    /// a later version create on the Plugin completes it.
    ///
    /// For a worked example, see [Create a version](https://platform.claude.com/docs/en/manage-claude/plugins-api#create-a-version)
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
    /// `POST /v1/organizations/plugins/{plugin_id}/versions`
    ///
    /// ```no_run
    /// use anthropic::{
    ///     Upload, types::beta::organization::plugins::versions::VersionCreateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = VersionCreateParams::builder()
    ///     .plugin_id("plugin_id")
    ///     .files([Upload::from_bytes("Example data", "file.txt")])
    ///     .build();
    /// let plugin_version = client
    ///     .beta()
    ///     .organization()
    ///     .plugins()
    ///     .versions()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    #[inline]
    pub fn create(&self, params: VersionCreateParams) -> Call<BetaPluginVersion> {
        Call::new_json(&self.client, params.into_request())
    }

    /// Retrieves one version of a Plugin by its ID, or the Plugin's newest version.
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
    /// `GET /v1/organizations/plugins/{plugin_id}/versions/{version}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::plugins::versions::VersionRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = VersionRetrieveParams::builder()
    ///     .plugin_id("plugin_id")
    ///     .version("version")
    ///     .build();
    /// let plugin_version = client
    ///     .beta()
    ///     .organization()
    ///     .plugins()
    ///     .versions()
    ///     .retrieve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<VersionRetrieveParams>,
    ) -> Call<BetaPluginVersion> {
        Call::new_json(
            &self.client,
            Borrow::<VersionRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists a Plugin's versions, newest first.
    ///
    /// The first item of the first page is the version the Plugin's `latest_version_id` refers to.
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
    /// `GET /v1/organizations/plugins/{plugin_id}/versions`
    ///
    /// Accepts [`VersionListParams`], or `plugin_id` alone instead of the struct, as in `list("…")`.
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
    ///     .versions()
    ///     .list("plugin_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<VersionListParams>,
    ) -> Call<Page<BetaPluginVersion>> {
        Call::new_page(
            &self.client,
            Borrow::<VersionListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Downloads one version's `.zip` archive, exactly as stored. Downloads of Plugins from members'
    /// personal plugin marketplaces can be recorded on the Compliance API activity feed.
    ///
    /// The response body is the archive (`Content-Type: application/zip`), sent as an attachment whose
    /// filename is derived from the Plugin's name; name saved files from the IDs in the request path,
    /// since that filename is not unique.
    ///
    /// **Accepted credentials:** an Admin API key with the `read:plugins` or `read:org_audit` scope,
    /// or a Compliance Access Key with the `read:compliance_org_data` scope. That scope is accepted only
    /// while the Compliance API is enabled.
    ///
    /// Every read scope above (`read:plugins`, `read:org_audit`, and `read:compliance_org_data`) can
    /// download the files of plugins in members' personal marketplaces, including files that claude.ai's
    /// admin settings do not show, and a `read:org_audit` or `read:compliance_org_data` key created
    /// for all of your parent organization's linked organizations can do this in any organization under
    /// it that has access to this API, by passing `organization_id`. The Compliance API activity feed
    /// can record such a download as a `claude_plugin_archive_accessed` event, which identifies the
    /// key, the plugin, the version, and the member. It does so only while activity events are captured
    /// for the plugin's organization, and a record is not guaranteed even then. The files are served
    /// whether or not the download is recorded. Downloads of organization-owned plugins are not recorded.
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
    /// `GET /v1/organizations/plugins/{plugin_id}/versions/{version}/content`
    ///
    /// Awaiting the call returns the response body as a [`ByteStream`](crate::streaming::ByteStream).
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::plugins::versions::VersionDownloadParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = VersionDownloadParams::builder()
    ///     .plugin_id("plugin_id")
    ///     .version("version")
    ///     .build();
    /// let bytes = client
    ///     .beta()
    ///     .organization()
    ///     .plugins()
    ///     .versions()
    ///     .download(params)
    ///     .await?
    ///     .bytes()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn download(
        &self,
        params: impl IntoParams<VersionDownloadParams>,
    ) -> Call<crate::streaming::ByteStream> {
        Call::new_download(
            &self.client,
            Borrow::<VersionDownloadParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
