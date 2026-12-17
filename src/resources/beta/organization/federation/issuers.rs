// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::federation::issuers::{
        BetaFederationIssuer, IssuerArchiveParams, IssuerCreateParams, IssuerListParams,
        IssuerRetrieveParams, IssuerUpdateParams,
    },
};

/// The `beta.organization.federation.issuers` resource.
///
/// This handle is returned by `client.beta().organization().federation().issuers()`.
#[derive(Clone, Debug)]
pub struct Issuers {
    pub(crate) client: Client,
}

impl Issuers {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Creates a federation issuer.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Register an OIDC issuer that Anthropic will trust for workload identity federation in your organization.
    ///
    /// The `jwks` field controls how the issuer's signing keys are obtained and takes one of three shapes
    /// selected by `type`: `discovery` (resolve keys through OIDC discovery), `explicit_url` (fetch
    /// keys from a fixed JWKS URL), or `inline` (provide a static key set). When `jwks.type` is `discovery`
    /// and no `discovery_base` is set, the issuer URL must be publicly reachable over HTTPS so Anthropic
    /// can fetch the discovery document; for `explicit_url` and `inline` modes the issuer URL is only
    /// matched as the JWT's `iss` claim and is not fetched.
    ///
    /// `POST /v1/organizations/federation_issuers`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::federation::issuers::IssuerCreateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = IssuerCreateParams::builder()
    ///     .issuer_url("https://token.actions.githubusercontent.com")
    ///     .name("github-actions")
    ///     .build();
    /// let federation_issuer = client
    ///     .beta()
    ///     .organization()
    ///     .federation()
    ///     .issuers()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<IssuerCreateParams>,
    ) -> Call<BetaFederationIssuer> {
        Call::new_json(
            &self.client,
            Borrow::<IssuerCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets a federation issuer.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Retrieve a federation issuer by its ID (`fdis_...`).
    ///
    /// `GET /v1/organizations/federation_issuers/{federation_issuer_id}`
    ///
    /// Accepts [`IssuerRetrieveParams`], or `federation_issuer_id` alone instead of the struct, as in
    /// `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let federation_issuer = client
    ///     .beta()
    ///     .organization()
    ///     .federation()
    ///     .issuers()
    ///     .retrieve("federation_issuer_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<IssuerRetrieveParams>,
    ) -> Call<BetaFederationIssuer> {
        Call::new_json(
            &self.client,
            Borrow::<IssuerRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a federation issuer.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Partially update a federation issuer.
    ///
    /// Setting `jwks` replaces the full JWKS shape at once. Archived issuers cannot be updated; this
    /// returns 400\. Create a new issuer instead.
    ///
    /// Updating an issuer that backs a rule with a scope outside `workspace:developer` or `workspace:inference`
    /// requires a Console session.
    ///
    /// `POST /v1/organizations/federation_issuers/{federation_issuer_id}`
    ///
    /// Accepts [`IssuerUpdateParams`], or `federation_issuer_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::federation::issuers::IssuerUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = IssuerUpdateParams::new("federation_issuer_id").name("name");
    /// let federation_issuer = client
    ///     .beta()
    ///     .organization()
    ///     .federation()
    ///     .issuers()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<IssuerUpdateParams>,
    ) -> Call<BetaFederationIssuer> {
        Call::new_json(
            &self.client,
            Borrow::<IssuerUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists federation issuers.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// List federation issuers in your organization.
    ///
    /// Archived issuers are excluded unless `include_archived=true`.
    ///
    /// `GET /v1/organizations/federation_issuers`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::federation::issuers::IssuerListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .federation()
    ///     .issuers()
    ///     .list(IssuerListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<IssuerListParams>,
    ) -> Call<Page<BetaFederationIssuer>> {
        Call::new_page(
            &self.client,
            Borrow::<IssuerListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Archives a federation issuer.
    ///
    /// **Requires an OAuth access token with the `org:admin` scope**, from `ant auth login --scope org:admin`
    /// or a workload identity federation rule; Admin API keys are not accepted. See [Manage WIF with
    /// the Admin API](https://platform.claude.com/docs/en/manage-claude/wif-admin-api).
    ///
    /// Archive a federation issuer.
    ///
    /// Idempotent; re-archiving returns the issuer with its original `archived_at`. Rejected with 400
    /// if any live (non-archived) federation rule still references the issuer; archive those rules first
    /// (a rule's issuer cannot be changed), or recreate them against another issuer.
    ///
    /// `POST /v1/organizations/federation_issuers/{federation_issuer_id}/archive`
    ///
    /// Accepts [`IssuerArchiveParams`], or `federation_issuer_id` alone instead of the struct, as in
    /// `archive("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let federation_issuer = client
    ///     .beta()
    ///     .organization()
    ///     .federation()
    ///     .issuers()
    ///     .archive("federation_issuer_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(
        &self,
        params: impl IntoParams<IssuerArchiveParams>,
    ) -> Call<BetaFederationIssuer> {
        Call::new_json(
            &self.client,
            Borrow::<IssuerArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
