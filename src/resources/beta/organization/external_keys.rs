// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::external_keys::{
        BetaExternalKey, ExternalKeyCreateParams, ExternalKeyDeleteParams,
        ExternalKeyDeleteResponse, ExternalKeyListParams, ExternalKeyRetrieveParams,
        ExternalKeyUpdateParams, ExternalKeyValidateParams, ExternalKeyValidateResponse,
    },
};

/// The `beta.organization.external_keys` resource.
///
/// This handle is returned by `client.beta().organization().external_keys()`.
#[derive(Clone, Debug)]
pub struct ExternalKeys {
    pub(crate) client: Client,
}

impl ExternalKeys {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Creates an external key config owned by the caller's organization.
    ///
    /// `POST /v1/organizations/external_keys`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::external_keys::{
    ///     ExternalKeyCreateParams, ExternalKeyCreateProviderConfig,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ExternalKeyCreateParams::new(ExternalKeyCreateProviderConfig::aws(
    ///     "arn:aws:kms:us-east-1:111122223333:key/abcd1234-5678-90ab-cdef-000011112222",
    /// ));
    /// let external_key = client
    ///     .beta()
    ///     .organization()
    ///     .external_keys()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<ExternalKeyCreateParams>,
    ) -> Call<BetaExternalKey> {
        Call::new_json(
            &self.client,
            Borrow::<ExternalKeyCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Retrieves a single external key config in the caller's organization by ID.
    ///
    /// `GET /v1/organizations/external_keys/{external_key_id}`
    ///
    /// Accepts [`ExternalKeyRetrieveParams`], or `external_key_id` alone instead of the struct, as in `retrieve("…")`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let external_key = client
    ///     .beta()
    ///     .organization()
    ///     .external_keys()
    ///     .retrieve("external_key_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<ExternalKeyRetrieveParams>,
    ) -> Call<BetaExternalKey> {
        Call::new_json(
            &self.client,
            Borrow::<ExternalKeyRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates an external key.
    ///
    /// Partially update an external key config. Omitted fields are left unchanged.
    ///
    /// `display_name` is always editable. `geo` and `provider_config` cannot be changed once any workspace
    /// references this config, and a Google Cloud key's provider and `key_name` cannot be changed at all.
    ///
    /// `POST /v1/organizations/external_keys/{external_key_id}`
    ///
    /// Accepts [`ExternalKeyUpdateParams`], or `external_key_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::external_keys::ExternalKeyUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ExternalKeyUpdateParams::new("external_key_id").display_name("display_name");
    /// let external_key = client
    ///     .beta()
    ///     .organization()
    ///     .external_keys()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<ExternalKeyUpdateParams>,
    ) -> Call<BetaExternalKey> {
        Call::new_json(
            &self.client,
            Borrow::<ExternalKeyUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists external key configs in the caller's organization.
    ///
    /// Results are ordered by creation time (newest first). Use the `next_page` cursor from the response
    /// to fetch subsequent pages.
    ///
    /// `GET /v1/organizations/external_keys`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::external_keys::ExternalKeyListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .external_keys()
    ///     .list(ExternalKeyListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<ExternalKeyListParams>,
    ) -> Call<Page<BetaExternalKey>> {
        Call::new_page(
            &self.client,
            Borrow::<ExternalKeyListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes an external key config.
    ///
    /// The request is rejected if any workspace still references this config.
    ///
    /// `DELETE /v1/organizations/external_keys/{external_key_id}`
    ///
    /// Accepts [`ExternalKeyDeleteParams`], or `external_key_id` alone instead of the struct, as in `delete("…")`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let external_key = client
    ///     .beta()
    ///     .organization()
    ///     .external_keys()
    ///     .delete("external_key_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<ExternalKeyDeleteParams>,
    ) -> Call<ExternalKeyDeleteResponse> {
        Call::new_json(
            &self.client,
            Borrow::<ExternalKeyDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Validates an external key config against the customer's KMS.
    ///
    /// Anthropic performs an encrypt/decrypt roundtrip against the configured KMS key and waits up to
    /// 30 seconds for the result. The response status is `success` if the roundtrip succeeded, or `failure`
    /// with an error message if it failed or timed out.
    ///
    /// `POST /v1/organizations/external_keys/{external_key_id}/validate`
    ///
    /// Accepts [`ExternalKeyValidateParams`], or `external_key_id` alone instead of the struct, as in `validate("…")`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let response = client
    ///     .beta()
    ///     .organization()
    ///     .external_keys()
    ///     .validate("external_key_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn validate(
        &self,
        params: impl IntoParams<ExternalKeyValidateParams>,
    ) -> Call<ExternalKeyValidateResponse> {
        Call::new_json(
            &self.client,
            Borrow::<ExternalKeyValidateParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
