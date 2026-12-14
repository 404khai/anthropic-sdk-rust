// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::claude_tag::bundles::targets::{
        BetaClaudeTagBundleTarget, BetaClaudeTagDeletedBundleTarget, TargetCreateParams,
        TargetDeleteParams, TargetListParams, TargetRetrieveParams,
    },
};

/// The `beta.organization.claude_tag.bundles.targets` resource.
///
/// This handle is returned by `client.beta().organization().claude_tag().bundles().targets()`.
#[derive(Clone, Debug)]
pub struct Targets {
    pub(crate) client: Client,
}

impl Targets {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Attaches a Bundle to a Slack channel or a Slack workspace. A Bundle attached to a workspace can
    /// be used in the workspace and in every channel in it. Attaching a Bundle to a channel or workspace
    /// it is already attached to returns the existing Bundle Target. The channel or workspace must be
    /// set up: attaching never sets a channel up. A group direct message takes no Bundle and returns 400\.
    ///
    /// `POST /v1/organizations/claude_tag/bundles/{bundle_id}/targets`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::targets::{
    ///     BetaClaudeTagBundleTargetCreate, TargetCreateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = TargetCreateParams::builder()
    ///     .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .target(BetaClaudeTagBundleTargetCreate::slack_channel(
    ///         "slch_01SvpyRQK3nN6eH9uhRA7n1q",
    ///     ))
    ///     .build();
    /// let claude_tag_bundle_target = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .targets()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<TargetCreateParams>,
    ) -> Call<BetaClaudeTagBundleTarget> {
        Call::new_json(
            &self.client,
            Borrow::<TargetCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets one Bundle Target. Returns 404 when `target_id` is the identifier of another Bundle's Bundle
    /// Target, or the Bundle Target was detached.
    ///
    /// `GET /v1/organizations/claude_tag/bundles/{bundle_id}/targets/{target_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::targets::TargetRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = TargetRetrieveParams::builder()
    ///     .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .target_id("btgt_01SvpyRQK3nN6eH9uhRA7n1qHq8TzW5mKc2YbX7vNd4RfJ")
    ///     .build();
    /// let claude_tag_bundle_target = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .targets()
    ///     .retrieve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<TargetRetrieveParams>,
    ) -> Call<BetaClaudeTagBundleTarget> {
        Call::new_json(
            &self.client,
            Borrow::<TargetRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the Slack channels and Slack workspaces a Bundle is attached to, newest first by `created_at`.
    /// Only channels and workspaces the organization owns are listed; a Bundle that is attached to anything
    /// else has no Bundle Target for it.
    ///
    /// `GET /v1/organizations/claude_tag/bundles/{bundle_id}/targets`
    ///
    /// Accepts [`TargetListParams`], or `bundle_id` alone instead of the struct, as in `list("…")`.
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
    ///     .targets()
    ///     .list("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<TargetListParams>,
    ) -> Call<Page<BetaClaudeTagBundleTarget>> {
        Call::new_page(
            &self.client,
            Borrow::<TargetListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Detaches a Bundle from a Slack channel or a Slack workspace. A repeated detach returns 404\.
    ///
    /// `DELETE /v1/organizations/claude_tag/bundles/{bundle_id}/targets/{target_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::targets::TargetDeleteParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = TargetDeleteParams::builder()
    ///     .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .target_id("btgt_01SvpyRQK3nN6eH9uhRA7n1qHq8TzW5mKc2YbX7vNd4RfJ")
    ///     .build();
    /// let claude_tag_deleted_bundle_target = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .targets()
    ///     .delete(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<TargetDeleteParams>,
    ) -> Call<BetaClaudeTagDeletedBundleTarget> {
        Call::new_json(
            &self.client,
            Borrow::<TargetDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
