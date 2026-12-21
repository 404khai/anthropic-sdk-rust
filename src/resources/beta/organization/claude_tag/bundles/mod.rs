// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::organization::claude_tag::bundles::{
        credentials::Credentials, domains::Domains, plugins::Plugins, repositories::Repositories,
        targets::Targets,
    },
    types::beta::organization::claude_tag::bundles::{
        BetaClaudeTagBundle, BundleCreateParams, BundleListParams, BundleRetrieveParams,
        BundleUpdateParams,
    },
};

/// The `beta.organization.claude_tag.bundles.credentials` resource.
pub mod credentials;
/// The `beta.organization.claude_tag.bundles.domains` resource.
pub mod domains;
/// The `beta.organization.claude_tag.bundles.plugins` resource.
pub mod plugins;
/// The `beta.organization.claude_tag.bundles.repositories` resource.
pub mod repositories;
/// The `beta.organization.claude_tag.bundles.targets` resource.
pub mod targets;

/// The `beta.organization.claude_tag.bundles` resource.
///
/// This handle is returned by `client.beta().organization().claude_tag().bundles()`.
#[derive(Clone, Debug)]
pub struct Bundles {
    pub(crate) client: Client,
}

impl Bundles {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.claude_tag.bundles.plugins` resource.
    #[must_use]
    #[inline]
    pub fn plugins(&self) -> Plugins {
        Plugins::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.claude_tag.bundles.repositories` resource.
    #[must_use]
    #[inline]
    pub fn repositories(&self) -> Repositories {
        Repositories::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.claude_tag.bundles.credentials` resource.
    #[must_use]
    #[inline]
    pub fn credentials(&self) -> Credentials {
        Credentials::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.claude_tag.bundles.domains` resource.
    #[must_use]
    #[inline]
    pub fn domains(&self) -> Domains {
        Domains::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.claude_tag.bundles.targets` resource.
    #[must_use]
    #[inline]
    pub fn targets(&self) -> Targets {
        Targets::new(self.client.clone())
    }

    /// Creates a Bundle. The new Bundle grants nothing and is not attached to anything. Two Bundles
    /// can have the same `display_name`, so sending the request again creates a second Bundle. After
    /// a timeout or a 5xx error, wait briefly, then list the Bundles before you send the request again.
    /// The request returns 400 if the organization already has 400 or more Bundles.
    ///
    /// `POST /v1/organizations/claude_tag/bundles`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::BundleCreateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BundleCreateParams::new("display_name");
    /// let claude_tag_bundle = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(&self, params: impl IntoParams<BundleCreateParams>) -> Call<BetaClaudeTagBundle> {
        Call::new_json(
            &self.client,
            Borrow::<BundleCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets one Bundle. What the Bundle grants is not returned. Get Bundle Plugins, Get Bundle Repositories,
    /// List Bundle Credentials, and List Bundle Domains return its Plugins, repositories, credentials
    /// (without any secret), and domains.
    ///
    /// `GET /v1/organizations/claude_tag/bundles/{bundle_id}`
    ///
    /// Accepts [`BundleRetrieveParams`], or `bundle_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let claude_tag_bundle = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .retrieve("capp_011CZkZjLP1cWxj5EtMmdgbq")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<BundleRetrieveParams>,
    ) -> Call<BetaClaudeTagBundle> {
        Call::new_json(
            &self.client,
            Borrow::<BundleRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a bundle.
    ///
    /// Change a Bundle's name, description, or instructions. The update is partial: a field left out
    /// is unchanged. To clear `description` or `instructions`, send null or an empty string. The later
    /// of two updates wins. Sessions that start after the change use the new instructions; sessions already
    /// running keep the ones they started with. Some Bundles are managed in claude.ai, and an update
    /// of one returns 400\.
    ///
    /// `POST /v1/organizations/claude_tag/bundles/{bundle_id}`
    ///
    /// Accepts [`BundleUpdateParams`], or `bundle_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::BundleUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params =
    ///     BundleUpdateParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq").display_name("display_name");
    /// let claude_tag_bundle = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(&self, params: impl IntoParams<BundleUpdateParams>) -> Call<BetaClaudeTagBundle> {
        Call::new_json(
            &self.client,
            Borrow::<BundleUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the organization's Bundles, newest first by `created_at`. A Bundle that Claude Tag manages
    /// for itself is not listed.
    ///
    /// `GET /v1/organizations/claude_tag/bundles`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::bundles::BundleListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .bundles()
    ///     .list(BundleListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<BundleListParams>,
    ) -> Call<Page<BetaClaudeTagBundle>> {
        Call::new_page(
            &self.client,
            Borrow::<BundleListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}
