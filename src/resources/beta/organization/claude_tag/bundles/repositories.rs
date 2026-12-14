// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    types::beta::organization::claude_tag::bundles::repositories::{
        BetaClaudeTagBundleRepositories, RepositoryRetrieveParams, RepositoryUpdateParams,
    },
};

/// The `beta.organization.claude_tag.bundles.repositories` resource.
///
/// This handle is returned by `client.beta().organization().claude_tag().bundles().repositories()`.
#[derive(Clone, Debug)]
pub struct Repositories {
    pub(crate) client: Client,
}

impl Repositories {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets the GitHub repositories a Bundle grants Claude write access or read-only access to, by their
    /// current names. Access to a personal account's repositories and access that Claude's GitHub App
    /// cannot use now are not returned.
    ///
    /// `GET /v1/organizations/claude_tag/bundles/{bundle_id}/repositories`
    ///
    /// Accepts [`RepositoryRetrieveParams`], or `bundle_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let claude_tag_bundle_repositories = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .repositories()
    ///     .retrieve("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<RepositoryRetrieveParams>,
    ) -> Call<BetaClaudeTagBundleRepositories> {
        Call::new_json(
            &self.client,
            Borrow::<RepositoryRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Replaces the GitHub repositories a Bundle grants Claude write access or read-only access to.
    /// A list left out is unchanged, and null or an empty list clears it. To move a repository from one
    /// list to the other, send both lists. An entry the list does not hold must be available to the organization.
    /// Access that a read does not return is left as it is, except that adding `owner/*` removes access
    /// to a repository that Claude's GitHub App no longer reaches in that GitHub organization. The later
    /// of two updates wins. Some Bundles are managed in claude.ai, and an update of one returns 400\.
    ///
    /// `POST /v1/organizations/claude_tag/bundles/{bundle_id}/repositories`
    ///
    /// Accepts [`RepositoryUpdateParams`], or `bundle_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::repositories::RepositoryUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = RepositoryUpdateParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .read_only_repositories(["acme/docs"])
    ///     .repositories(["acme/api", "acme-labs/*"]);
    /// let claude_tag_bundle_repositories = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .repositories()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<RepositoryUpdateParams>,
    ) -> Call<BetaClaudeTagBundleRepositories> {
        Call::new_json(
            &self.client,
            Borrow::<RepositoryUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
