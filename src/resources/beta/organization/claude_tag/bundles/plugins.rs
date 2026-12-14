// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    types::beta::organization::claude_tag::bundles::plugins::{
        BetaClaudeTagBundlePlugins, PluginRetrieveParams, PluginUpdateParams,
    },
};

/// The `beta.organization.claude_tag.bundles.plugins` resource.
///
/// This handle is returned by `client.beta().organization().claude_tag().bundles().plugins()`.
#[derive(Clone, Debug)]
pub struct Plugins {
    pub(crate) client: Client,
}

impl Plugins {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets the identifiers of the Plugins a Bundle holds.
    ///
    /// `GET /v1/organizations/claude_tag/bundles/{bundle_id}/plugins`
    ///
    /// Accepts [`PluginRetrieveParams`], or `bundle_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let claude_tag_bundle_plugins = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .plugins()
    ///     .retrieve("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<PluginRetrieveParams>,
    ) -> Call<BetaClaudeTagBundlePlugins> {
        Call::new_json(
            &self.client,
            Borrow::<PluginRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Replaces the Plugins a Bundle holds. `plugin_ids` replaces the whole list, null or an empty list
    /// clears it, and leaving it out changes nothing. Each Plugin the update adds must be available
    /// to the organization; one the Bundle already holds can always be kept. The later of two updates
    /// wins. Some Bundles are managed in claude.ai, and an update of one returns 400\.
    ///
    /// `POST /v1/organizations/claude_tag/bundles/{bundle_id}/plugins`
    ///
    /// Accepts [`PluginUpdateParams`], or `bundle_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::plugins::PluginUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = PluginUpdateParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .plugin_ids(["plugin_01JyHfbRkZvD1gW7oTqXc3Ne"]);
    /// let claude_tag_bundle_plugins = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .plugins()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<PluginUpdateParams>,
    ) -> Call<BetaClaudeTagBundlePlugins> {
        Call::new_json(
            &self.client,
            Borrow::<PluginUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
