// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::tunnels::certificates::Certificates,
    types::beta::tunnels::{
        BetaTunnel, BetaTunnelToken, TunnelArchiveParams, TunnelCreateParams, TunnelListParams,
        TunnelRetrieveParams, TunnelRevealTokenParams, TunnelRotateTokenParams,
    },
};

/// The `beta.tunnels.certificates` resource.
pub mod certificates;

/// The `beta.tunnels` resource.
///
/// This handle is returned by `client.beta().tunnels()`.
#[derive(Clone, Debug)]
pub struct Tunnels {
    pub(crate) client: Client,
}

impl Tunnels {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.tunnels.certificates` resource.
    #[must_use]
    #[inline]
    pub fn certificates(&self) -> Certificates {
        Certificates::new(self.client.clone())
    }

    /// Creates a tunnel.
    ///
    /// The Tunnels API is in research preview. It requires the `anthropic-beta: mcp-tunnels-2026-06-22`
    /// header and may change without a deprecation period. It supersedes the Admin API endpoints at
    /// `/v1/organizations/tunnels`, which remain available during a migration window.
    ///
    /// Creates a tunnel. Creation allocates a fresh hostname and provisions the tunnel; it is not idempotent.
    /// The new tunnel rejects MCP traffic until at least one CA certificate is added.
    ///
    /// `POST /v1/tunnels`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::tunnels::TunnelCreateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = TunnelCreateParams::new().display_name("Internal MCP servers");
    /// let tunnel = client.beta().tunnels().create(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(&self, params: impl IntoParams<TunnelCreateParams>) -> Call<BetaTunnel> {
        Call::new_json(
            &self.client,
            Borrow::<TunnelCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets a tunnel.
    ///
    /// The Tunnels API is in research preview. It requires the `anthropic-beta: mcp-tunnels-2026-06-22`
    /// header and may change without a deprecation period. It supersedes the Admin API endpoints at
    /// `/v1/organizations/tunnels`, which remain available during a migration window.
    ///
    /// Fetches a tunnel by ID.
    ///
    /// `GET /v1/tunnels/{tunnel_id}`
    ///
    /// Accepts [`TunnelRetrieveParams`], or `tunnel_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let tunnel = client.beta().tunnels().retrieve("tunnel_id").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(&self, params: impl IntoParams<TunnelRetrieveParams>) -> Call<BetaTunnel> {
        Call::new_json(
            &self.client,
            Borrow::<TunnelRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists tunnels.
    ///
    /// The Tunnels API is in research preview. It requires the `anthropic-beta: mcp-tunnels-2026-06-22`
    /// header and may change without a deprecation period. It supersedes the Admin API endpoints at
    /// `/v1/organizations/tunnels`, which remain available during a migration window.
    ///
    /// Lists tunnels. Results are ordered by creation time, newest first; archived tunnels are excluded
    /// unless include_archived is set.
    ///
    /// `GET /v1/tunnels`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::tunnels::TunnelListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .tunnels()
    ///     .list(TunnelListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<TunnelListParams>) -> Call<Page<BetaTunnel>> {
        Call::new_page(
            &self.client,
            Borrow::<TunnelListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Archives a tunnel.
    ///
    /// The Tunnels API is in research preview. It requires the `anthropic-beta: mcp-tunnels-2026-06-22`
    /// header and may change without a deprecation period. It supersedes the Admin API endpoints at
    /// `/v1/organizations/tunnels`, which remain available during a migration window.
    ///
    /// Archives a tunnel. Archival is irreversible: every non-archived certificate on the tunnel is archived
    /// in the same operation, the hostname is retired and never re-allocated, and the tunnel token is
    /// invalidated. Retrying against an already-archived tunnel returns the existing record unchanged.
    ///
    /// `POST /v1/tunnels/{tunnel_id}/archive`
    ///
    /// Accepts [`TunnelArchiveParams`], or `tunnel_id` alone instead of the struct, as in `archive("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let tunnel = client.beta().tunnels().archive("tunnel_id").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(&self, params: impl IntoParams<TunnelArchiveParams>) -> Call<BetaTunnel> {
        Call::new_json(
            &self.client,
            Borrow::<TunnelArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Reveals a tunnel token.
    ///
    /// The Tunnels API is in research preview. It requires the `anthropic-beta: mcp-tunnels-2026-06-22`
    /// header and may change without a deprecation period. It supersedes the Admin API endpoints at
    /// `/v1/organizations/tunnels`, which remain available during a migration window.
    ///
    /// Reveals a tunnel's connector token. The value is fetched live on each call; Anthropic does not
    /// store it. Repeated calls return the same value until the token is rotated. Exposed as POST so
    /// the token does not appear in intermediary access logs.
    ///
    /// `POST /v1/tunnels/{tunnel_id}/reveal_token`
    ///
    /// Accepts [`TunnelRevealTokenParams`], or `tunnel_id` alone instead of the struct, as in `reveal_token("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let tunnel_token = client.beta().tunnels().reveal_token("tunnel_id").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn reveal_token(
        &self,
        params: impl IntoParams<TunnelRevealTokenParams>,
    ) -> Call<BetaTunnelToken> {
        Call::new_json(
            &self.client,
            Borrow::<TunnelRevealTokenParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Rotates a tunnel token.
    ///
    /// The Tunnels API is in research preview. It requires the `anthropic-beta: mcp-tunnels-2026-06-22`
    /// header and may change without a deprecation period. It supersedes the Admin API endpoints at
    /// `/v1/organizations/tunnels`, which remain available during a migration window.
    ///
    /// Rotates a tunnel's connector token. Rotation invalidates the current token for new connections
    /// and returns a fresh value; established connections are not severed. A connector restarted after
    /// rotation must use the new value.
    ///
    /// `POST /v1/tunnels/{tunnel_id}/rotate_token`
    ///
    /// Accepts [`TunnelRotateTokenParams`], or `tunnel_id` alone instead of the struct, as in `rotate_token("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let tunnel_token = client.beta().tunnels().rotate_token("tunnel_id").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn rotate_token(
        &self,
        params: impl IntoParams<TunnelRotateTokenParams>,
    ) -> Call<BetaTunnelToken> {
        Call::new_json(
            &self.client,
            Borrow::<TunnelRotateTokenParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
