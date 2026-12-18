// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::vaults::credentials::Credentials,
    types::beta::vaults::{
        BetaManagedAgentsDeletedVault, BetaManagedAgentsVault, VaultArchiveParams,
        VaultCreateParams, VaultDeleteParams, VaultListParams, VaultRetrieveParams,
        VaultUpdateParams,
    },
};

/// The `beta.vaults.credentials` resource.
pub mod credentials;

/// The `beta.vaults` resource.
///
/// This handle is returned by `client.beta().vaults()`.
#[derive(Clone, Debug)]
pub struct Vaults {
    pub(crate) client: Client,
}

impl Vaults {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.vaults.credentials` resource.
    #[must_use]
    #[inline]
    pub fn credentials(&self) -> Credentials {
        Credentials::new(self.client.clone())
    }

    /// Creates a vault.
    ///
    /// `POST /v1/vaults`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::vaults::VaultCreateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = VaultCreateParams::new("Example vault");
    /// let vault = client.beta().vaults().create(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<VaultCreateParams>,
    ) -> Call<BetaManagedAgentsVault> {
        Call::new_json(
            &self.client,
            Borrow::<VaultCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Retrieves a vault.
    ///
    /// `GET /v1/vaults/{vault_id}`
    ///
    /// Accepts [`VaultRetrieveParams`], or `vault_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let vault = client
    ///     .beta()
    ///     .vaults()
    ///     .retrieve("vlt_011CZkZDLs7fYzm1hXNPeRjv")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<VaultRetrieveParams>,
    ) -> Call<BetaManagedAgentsVault> {
        Call::new_json(
            &self.client,
            Borrow::<VaultRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a vault.
    ///
    /// `POST /v1/vaults/{vault_id}`
    ///
    /// Accepts [`VaultUpdateParams`], or `vault_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::vaults::VaultUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params =
    ///     VaultUpdateParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv").display_name("Example vault");
    /// let vault = client.beta().vaults().update(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<VaultUpdateParams>,
    ) -> Call<BetaManagedAgentsVault> {
        Call::new_json(
            &self.client,
            Borrow::<VaultUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists vaults.
    ///
    /// `GET /v1/vaults`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::vaults::VaultListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client.beta().vaults().list(VaultListParams::new()).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<VaultListParams>,
    ) -> Call<Page<BetaManagedAgentsVault>> {
        Call::new_page(
            &self.client,
            Borrow::<VaultListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR_OPTIONAL_ITEMS,
        )
    }

    /// Deletes a vault.
    ///
    /// `DELETE /v1/vaults/{vault_id}`
    ///
    /// Accepts [`VaultDeleteParams`], or `vault_id` alone instead of the struct, as in `delete("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_vault = client
    ///     .beta()
    ///     .vaults()
    ///     .delete("vlt_011CZkZDLs7fYzm1hXNPeRjv")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<VaultDeleteParams>,
    ) -> Call<BetaManagedAgentsDeletedVault> {
        Call::new_json(
            &self.client,
            Borrow::<VaultDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Archives a vault.
    ///
    /// `POST /v1/vaults/{vault_id}/archive`
    ///
    /// Accepts [`VaultArchiveParams`], or `vault_id` alone instead of the struct, as in `archive("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let vault = client
    ///     .beta()
    ///     .vaults()
    ///     .archive("vlt_011CZkZDLs7fYzm1hXNPeRjv")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(
        &self,
        params: impl IntoParams<VaultArchiveParams>,
    ) -> Call<BetaManagedAgentsVault> {
        Call::new_json(
            &self.client,
            Borrow::<VaultArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
