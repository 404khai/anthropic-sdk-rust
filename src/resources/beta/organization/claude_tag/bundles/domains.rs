// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::claude_tag::bundles::domains::{
        BetaClaudeTagBundleDomain, BetaClaudeTagDeletedBundleDomain, DomainCreateParams,
        DomainDeleteParams, DomainListParams, DomainRetrieveParams, DomainUpdateParams,
    },
};

/// The `beta.organization.claude_tag.bundles.domains` resource.
///
/// This handle is returned by `client.beta().organization().claude_tag().bundles().domains()`.
#[derive(Clone, Debug)]
pub struct Domains {
    pub(crate) client: Client,
}

impl Domains {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Creates a bundle domain.
    ///
    /// Allow or block requests in the sessions that can use a Bundle. In an Anthropic-hosted environment,
    /// this does not apply to Claude's fetch tool or to API requests and Git operations on GitHub. A
    /// Bundle attached closer to the channel can override a block. Allowing a named host covers only
    /// `GET`, `HEAD`, and `OPTIONS` by default and stops other methods that only the environment allowed.
    /// The request can be sent again after a timeout or a 5xx: it returns 409 if the Bundle Domain was stored.
    ///
    /// `POST /v1/organizations/claude_tag/bundles/{bundle_id}/domains`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::domains::{
    ///     BetaClaudeTagBundleDomainAction, BetaClaudeTagBundleDomainMatchParam,
    ///     DomainCreateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = DomainCreateParams::builder()
    ///     .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .request_match(BetaClaudeTagBundleDomainMatchParam::new(["example.com"]))
    ///     .action(BetaClaudeTagBundleDomainAction::allow())
    ///     .build();
    /// let claude_tag_bundle_domain = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .domains()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<DomainCreateParams>,
    ) -> Call<BetaClaudeTagBundleDomain> {
        Call::new_json(
            &self.client,
            Borrow::<DomainCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets one bundle domain.
    ///
    /// `GET /v1/organizations/claude_tag/bundles/{bundle_id}/domains/{domain_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::domains::DomainRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = DomainRetrieveParams::builder()
    ///     .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .domain_id("apr_01SvpyRQK3nN6eH9uhRA7n1q")
    ///     .build();
    /// let claude_tag_bundle_domain = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .domains()
    ///     .retrieve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<DomainRetrieveParams>,
    ) -> Call<BetaClaudeTagBundleDomain> {
        Call::new_json(
            &self.client,
            Borrow::<DomainRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a bundle domain.
    ///
    /// Change a Bundle Domain. It keeps its identifier. A field left out is unchanged, also inside `match`.
    /// A change of `action` must also send `ports`, `methods`, and `path_patterns`.
    ///
    /// `POST /v1/organizations/claude_tag/bundles/{bundle_id}/domains/{domain_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::domains::{
    ///     BetaClaudeTagBundleDomainMatchUpdate, DomainUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = DomainUpdateParams::builder()
    ///     .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .domain_id("apr_01SvpyRQK3nN6eH9uhRA7n1q")
    ///     .request_match(
    ///         BetaClaudeTagBundleDomainMatchUpdate::new().hosts(["example.com", "*.example.com"]),
    ///     )
    ///     .build();
    /// let claude_tag_bundle_domain = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .domains()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<DomainUpdateParams>,
    ) -> Call<BetaClaudeTagBundleDomain> {
        Call::new_json(
            &self.client,
            Borrow::<DomainUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the hosts that a Bundle allows or blocks, newest first by `created_at`.
    ///
    /// `GET /v1/organizations/claude_tag/bundles/{bundle_id}/domains`
    ///
    /// Accepts [`DomainListParams`], or `bundle_id` alone instead of the struct, as in `list("…")`.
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
    ///     .domains()
    ///     .list("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<DomainListParams>,
    ) -> Call<Page<BetaClaudeTagBundleDomain>> {
        Call::new_page(
            &self.client,
            Borrow::<DomainListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes a Bundle Domain. Requests that it allowed or blocked are then decided by what else covers them.
    ///
    /// `DELETE /v1/organizations/claude_tag/bundles/{bundle_id}/domains/{domain_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::domains::DomainDeleteParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = DomainDeleteParams::builder()
    ///     .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .domain_id("apr_01SvpyRQK3nN6eH9uhRA7n1q")
    ///     .build();
    /// let claude_tag_deleted_bundle_domain = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .domains()
    ///     .delete(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<DomainDeleteParams>,
    ) -> Call<BetaClaudeTagDeletedBundleDomain> {
        Call::new_json(
            &self.client,
            Borrow::<DomainDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
