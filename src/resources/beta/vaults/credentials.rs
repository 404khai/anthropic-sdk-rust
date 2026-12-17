// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::vaults::credentials::{
        BetaManagedAgentsCredential, BetaManagedAgentsCredentialValidation,
        BetaManagedAgentsDeletedCredential, CredentialArchiveParams, CredentialCreateParams,
        CredentialDeleteParams, CredentialListParams, CredentialMcpOAuthValidateParams,
        CredentialRetrieveParams, CredentialUpdateParams,
    },
};

/// The `beta.vaults.credentials` resource.
///
/// This handle is returned by `client.beta().vaults().credentials()`.
#[derive(Clone, Debug)]
pub struct Credentials {
    pub(crate) client: Client,
}

impl Credentials {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Creates a credential.
    ///
    /// `POST /v1/vaults/{vault_id}/credentials`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::vaults::credentials::{
    ///     BetaManagedAgentsStaticBearerCreateParams, CredentialCreateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CredentialCreateParams::builder()
    ///     .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
    ///     .auth(
    ///         BetaManagedAgentsStaticBearerCreateParams::builder()
    ///             .token("bearer_exampletoken")
    ///             .mcp_server_url("https://example-server.modelcontextprotocol.io/sse")
    ///             .build(),
    ///     )
    ///     .build();
    /// let credential = client.beta().vaults().credentials().create(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<CredentialCreateParams>,
    ) -> Call<BetaManagedAgentsCredential> {
        Call::new_json(
            &self.client,
            Borrow::<CredentialCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Retrieves a credential.
    ///
    /// `GET /v1/vaults/{vault_id}/credentials/{credential_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::vaults::credentials::CredentialRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CredentialRetrieveParams::builder()
    ///     .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
    ///     .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
    ///     .build();
    /// let credential = client
    ///     .beta()
    ///     .vaults()
    ///     .credentials()
    ///     .retrieve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<CredentialRetrieveParams>,
    ) -> Call<BetaManagedAgentsCredential> {
        Call::new_json(
            &self.client,
            Borrow::<CredentialRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a credential.
    ///
    /// `POST /v1/vaults/{vault_id}/credentials/{credential_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::vaults::credentials::CredentialUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CredentialUpdateParams::builder()
    ///     .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
    ///     .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
    ///     .display_name("Example credential")
    ///     .build();
    /// let credential = client.beta().vaults().credentials().update(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<CredentialUpdateParams>,
    ) -> Call<BetaManagedAgentsCredential> {
        Call::new_json(
            &self.client,
            Borrow::<CredentialUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists credentials.
    ///
    /// `GET /v1/vaults/{vault_id}/credentials`
    ///
    /// Accepts [`CredentialListParams`], or `vault_id` alone instead of the struct, as in `list("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .vaults()
    ///     .credentials()
    ///     .list("vlt_011CZkZDLs7fYzm1hXNPeRjv")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<CredentialListParams>,
    ) -> Call<Page<BetaManagedAgentsCredential>> {
        Call::new_page(
            &self.client,
            Borrow::<CredentialListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR_OPTIONAL_ITEMS,
        )
    }

    /// Deletes a credential.
    ///
    /// `DELETE /v1/vaults/{vault_id}/credentials/{credential_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::vaults::credentials::CredentialDeleteParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CredentialDeleteParams::builder()
    ///     .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
    ///     .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
    ///     .build();
    /// let deleted_credential = client.beta().vaults().credentials().delete(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<CredentialDeleteParams>,
    ) -> Call<BetaManagedAgentsDeletedCredential> {
        Call::new_json(
            &self.client,
            Borrow::<CredentialDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Archives a credential.
    ///
    /// `POST /v1/vaults/{vault_id}/credentials/{credential_id}/archive`
    ///
    /// ```no_run
    /// use anthropic::types::beta::vaults::credentials::CredentialArchiveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CredentialArchiveParams::builder()
    ///     .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
    ///     .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
    ///     .build();
    /// let credential = client.beta().vaults().credentials().archive(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(
        &self,
        params: impl IntoParams<CredentialArchiveParams>,
    ) -> Call<BetaManagedAgentsCredential> {
        Call::new_json(
            &self.client,
            Borrow::<CredentialArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Validates an MCP OAuth credential.
    ///
    /// `POST /v1/vaults/{vault_id}/credentials/{credential_id}/mcp_oauth_validate`
    ///
    /// ```no_run
    /// use anthropic::types::beta::vaults::credentials::CredentialMcpOAuthValidateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CredentialMcpOAuthValidateParams::builder()
    ///     .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
    ///     .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
    ///     .build();
    /// let credential_validation = client
    ///     .beta()
    ///     .vaults()
    ///     .credentials()
    ///     .mcp_oauth_validate(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn mcp_oauth_validate(
        &self,
        params: impl IntoParams<CredentialMcpOAuthValidateParams>,
    ) -> Call<BetaManagedAgentsCredentialValidation> {
        Call::new_json(
            &self.client,
            Borrow::<CredentialMcpOAuthValidateParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
