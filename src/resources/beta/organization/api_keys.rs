// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::api_keys::{
        ApiKeyDeleteParams, ApiKeyListParams, ApiKeyRetrieveParams, ApiKeyUpdateParams, BetaApiKey,
        BetaDeletedApiKey,
    },
};

/// The `beta.organization.api_keys` resource.
///
/// This handle is returned by `client.beta().organization().api_keys()`.
#[derive(Clone, Debug)]
pub struct ApiKeys {
    pub(crate) client: Client,
}

impl ApiKeys {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets an API key.
    ///
    /// `GET /v1/organizations/api_keys/{api_key_id}`
    ///
    /// Accepts [`ApiKeyRetrieveParams`], or `api_key_id` alone instead of the struct, as in `retrieve("…")`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let api_key = client
    ///     .beta()
    ///     .organization()
    ///     .api_keys()
    ///     .retrieve("api_key_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(&self, params: impl IntoParams<ApiKeyRetrieveParams>) -> Call<BetaApiKey> {
        Call::new_json(
            &self.client,
            Borrow::<ApiKeyRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates an API key.
    ///
    /// `POST /v1/organizations/api_keys/{api_key_id}`
    ///
    /// Accepts [`ApiKeyUpdateParams`], or `api_key_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::api_keys::ApiKeyUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ApiKeyUpdateParams::new("api_key_id").name("name");
    /// let api_key = client
    ///     .beta()
    ///     .organization()
    ///     .api_keys()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(&self, params: impl IntoParams<ApiKeyUpdateParams>) -> Call<BetaApiKey> {
        Call::new_json(
            &self.client,
            Borrow::<ApiKeyUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists API keys.
    ///
    /// `GET /v1/organizations/api_keys`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::api_keys::ApiKeyListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .api_keys()
    ///     .list(ApiKeyListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<ApiKeyListParams>) -> Call<Page<BetaApiKey>> {
        Call::new_page(
            &self.client,
            Borrow::<ApiKeyListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE,
        )
    }

    /// Deletes an admin API key.
    ///
    /// Only an Admin API key can be deleted. Archive any other API key instead.
    ///
    /// Requires an API key that acts as a user or service account.
    ///
    /// `DELETE /v1/organizations/api_keys/{api_key_id}`
    ///
    /// Accepts [`ApiKeyDeleteParams`], or `api_key_id` alone instead of the struct, as in `delete("…")`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_api_key = client
    ///     .beta()
    ///     .organization()
    ///     .api_keys()
    ///     .delete("api_key_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(&self, params: impl IntoParams<ApiKeyDeleteParams>) -> Call<BetaDeletedApiKey> {
        Call::new_json(
            &self.client,
            Borrow::<ApiKeyDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
