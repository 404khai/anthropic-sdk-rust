// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::claude_tag::bundles::credentials::{
        BetaClaudeTagBundleCredential, BetaClaudeTagDeletedBundleCredential,
        CredentialCreateParams, CredentialDeleteParams, CredentialListParams,
        CredentialRetrieveParams, CredentialUpdateParams,
    },
};

/// The `beta.organization.claude_tag.bundles.credentials` resource.
///
/// This handle is returned by `client.beta().organization().claude_tag().bundles().credentials()`.
#[derive(Clone, Debug)]
pub struct Credentials {
    pub(crate) client: Client,
}

impl Credentials {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Adds a credential to a Bundle. Sessions that use the Bundle can then reach the credential's hosts
    /// and paths with any HTTP method. Claude Tag adds the credential to those requests. In an Anthropic-hosted
    /// environment, this does not apply to Claude's fetch tool or to API requests and Git operations
    /// on GitHub. The secret is not tried against the service, and no response returns it. The request
    /// can be sent again after a timeout or a 5xx: it returns 409 if the credential was stored.
    ///
    /// `POST /v1/organizations/claude_tag/bundles/{bundle_id}/credentials`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::credentials::{
    ///     BetaClaudeTagBundleCredentialAuthParam, BetaClaudeTagBundleCredentialHeaderParam,
    ///     CredentialCreateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CredentialCreateParams::builder()
    ///     .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .display_name("Internal billing API")
    ///     .allowed_hosts(["api.example.com"])
    ///     .auth(BetaClaudeTagBundleCredentialAuthParam::bearer([
    ///         BetaClaudeTagBundleCredentialHeaderParam::builder()
    ///             .name("Authorization")
    ///             .value("Bearer YOUR_TOKEN")
    ///             .build(),
    ///     ]))
    ///     .build();
    /// let claude_tag_bundle_credential = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .credentials()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<CredentialCreateParams>,
    ) -> Call<BetaClaudeTagBundleCredential> {
        Call::new_json(
            &self.client,
            Borrow::<CredentialCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets one credential of a Bundle. No secret is returned.
    ///
    /// `GET /v1/organizations/claude_tag/bundles/{bundle_id}/credentials/{credential_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::credentials::CredentialRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CredentialRetrieveParams::builder()
    ///     .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .credential_id("apc_01SvpyRQK3nN6eH9uhRA7n1q")
    ///     .build();
    /// let claude_tag_bundle_credential = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .credentials()
    ///     .retrieve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<CredentialRetrieveParams>,
    ) -> Call<BetaClaudeTagBundleCredential> {
        Call::new_json(
            &self.client,
            Borrow::<CredentialRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a bundle credential.
    ///
    /// Change a credential of a Bundle. It keeps its identifier. If any field is refused, no field is
    /// stored. A field left out is unchanged. You must include the secret if the update lets the credential
    /// match requests that it did not match before or changes a setting in `auth`. A credential whose
    /// `read_only` is true is changed in claude.ai.
    ///
    /// `POST /v1/organizations/claude_tag/bundles/{bundle_id}/credentials/{credential_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::credentials::CredentialUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CredentialUpdateParams::builder()
    ///     .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .credential_id("apc_01SvpyRQK3nN6eH9uhRA7n1q")
    ///     .display_name("Internal billing API")
    ///     .build();
    /// let claude_tag_bundle_credential = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .credentials()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<CredentialUpdateParams>,
    ) -> Call<BetaClaudeTagBundleCredential> {
        Call::new_json(
            &self.client,
            Borrow::<CredentialUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the credentials a Bundle holds, newest first by `created_at`. No secret is returned.
    ///
    /// `GET /v1/organizations/claude_tag/bundles/{bundle_id}/credentials`
    ///
    /// Accepts [`CredentialListParams`], or `bundle_id` alone instead of the struct, as in `list("…")`.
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
    ///     .claude_tag()
    ///     .bundles()
    ///     .credentials()
    ///     .list("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<CredentialListParams>,
    ) -> Call<Page<BetaClaudeTagBundleCredential>> {
        Call::new_page(
            &self.client,
            Borrow::<CredentialListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes a credential and the access to hosts that it gave. Claude Tag stops sending it within
    /// about a minute. This does not revoke the secret at the service. You cannot undo a deletion.
    ///
    /// `DELETE /v1/organizations/claude_tag/bundles/{bundle_id}/credentials/{credential_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::credentials::CredentialDeleteParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CredentialDeleteParams::builder()
    ///     .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .credential_id("apc_01SvpyRQK3nN6eH9uhRA7n1q")
    ///     .build();
    /// let claude_tag_deleted_bundle_credential = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .credentials()
    ///     .delete(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<CredentialDeleteParams>,
    ) -> Call<BetaClaudeTagDeletedBundleCredential> {
        Call::new_json(
            &self.client,
            Borrow::<CredentialDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
