// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::tunnels::certificates::{
        BetaTunnelCertificate, CertificateArchiveParams, CertificateCreateParams,
        CertificateListParams, CertificateRetrieveParams,
    },
};

/// The `beta.tunnels.certificates` resource.
///
/// This handle is returned by `client.beta().tunnels().certificates()`.
#[derive(Clone, Debug)]
pub struct Certificates {
    pub(crate) client: Client,
}

impl Certificates {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Creates a tunnel certificate.
    ///
    /// The Tunnels API is in research preview. It requires the `anthropic-beta: mcp-tunnels-2026-06-22`
    /// header and may change without a deprecation period. It supersedes the Admin API endpoints at
    /// `/v1/organizations/tunnels`, which remain available during a migration window.
    ///
    /// Registers a public CA certificate on a tunnel. Anthropic verifies the gateway's server certificate
    /// against this CA when it terminates the inner TLS session. A tunnel holds at most two non-archived certificates.
    ///
    /// `POST /v1/tunnels/{tunnel_id}/certificates`
    ///
    /// ```no_run
    /// use anthropic::types::beta::tunnels::certificates::CertificateCreateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CertificateCreateParams::builder()
    ///     .tunnel_id("tunnel_id")
    ///     .ca_certificate_pem("ca_certificate_pem")
    ///     .build();
    /// let tunnel_certificate = client
    ///     .beta()
    ///     .tunnels()
    ///     .certificates()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<CertificateCreateParams>,
    ) -> Call<BetaTunnelCertificate> {
        Call::new_json(
            &self.client,
            Borrow::<CertificateCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets a tunnel certificate.
    ///
    /// The Tunnels API is in research preview. It requires the `anthropic-beta: mcp-tunnels-2026-06-22`
    /// header and may change without a deprecation period. It supersedes the Admin API endpoints at
    /// `/v1/organizations/tunnels`, which remain available during a migration window.
    ///
    /// Fetches a tunnel certificate by ID.
    ///
    /// `GET /v1/tunnels/{tunnel_id}/certificates/{certificate_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::tunnels::certificates::CertificateRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CertificateRetrieveParams::builder()
    ///     .tunnel_id("tunnel_id")
    ///     .certificate_id("certificate_id")
    ///     .build();
    /// let tunnel_certificate = client
    ///     .beta()
    ///     .tunnels()
    ///     .certificates()
    ///     .retrieve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<CertificateRetrieveParams>,
    ) -> Call<BetaTunnelCertificate> {
        Call::new_json(
            &self.client,
            Borrow::<CertificateRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists tunnel certificates.
    ///
    /// The Tunnels API is in research preview. It requires the `anthropic-beta: mcp-tunnels-2026-06-22`
    /// header and may change without a deprecation period. It supersedes the Admin API endpoints at
    /// `/v1/organizations/tunnels`, which remain available during a migration window.
    ///
    /// Lists the certificates registered on a tunnel. Archived certificates are excluded unless include_archived
    /// is set.
    ///
    /// `GET /v1/tunnels/{tunnel_id}/certificates`
    ///
    /// Accepts [`CertificateListParams`], or `tunnel_id` alone instead of the struct, as in `list("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .tunnels()
    ///     .certificates()
    ///     .list("tunnel_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<CertificateListParams>,
    ) -> Call<Page<BetaTunnelCertificate>> {
        Call::new_page(
            &self.client,
            Borrow::<CertificateListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Archives a tunnel certificate.
    ///
    /// The Tunnels API is in research preview. It requires the `anthropic-beta: mcp-tunnels-2026-06-22`
    /// header and may change without a deprecation period. It supersedes the Admin API endpoints at
    /// `/v1/organizations/tunnels`, which remain available during a migration window.
    ///
    /// Archives a tunnel certificate, removing it from the set Anthropic trusts for the tunnel. The certificate
    /// record is retained. Archiving the last non-archived certificate is permitted; the tunnel rejects
    /// MCP traffic until a new certificate is added.
    ///
    /// `POST /v1/tunnels/{tunnel_id}/certificates/{certificate_id}/archive`
    ///
    /// ```no_run
    /// use anthropic::types::beta::tunnels::certificates::CertificateArchiveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CertificateArchiveParams::builder()
    ///     .tunnel_id("tunnel_id")
    ///     .certificate_id("certificate_id")
    ///     .build();
    /// let tunnel_certificate = client
    ///     .beta()
    ///     .tunnels()
    ///     .certificates()
    ///     .archive(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(
        &self,
        params: impl IntoParams<CertificateArchiveParams>,
    ) -> Call<BetaTunnelCertificate> {
        Call::new_json(
            &self.client,
            Borrow::<CertificateArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
