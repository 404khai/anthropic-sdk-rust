// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::external_storage::{
        BetaDeletedExternalStorage, BetaExternalStorage, ExternalStorageActivateParams,
        ExternalStorageCreateParams, ExternalStorageDeleteParams, ExternalStorageListParams,
        ExternalStorageRetrieveParams, ExternalStorageUpdateParams,
    },
};

/// The `beta.organization.external_storage` resource.
///
/// This handle is returned by `client.beta().organization().external_storage()`.
#[derive(Clone, Debug)]
pub struct ExternalStorage {
    pub(crate) client: Client,
}

impl ExternalStorage {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Creates an external storage.
    ///
    /// Register a bucket in the organization's own cloud account. It is saved as `pending_configuration`
    /// and verified when activated.
    ///
    /// `POST /v1/organizations/external_storage`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::external_storage::{
    ///     BetaAwsExternalStorageConfigParam, ExternalStorageCreateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ExternalStorageCreateParams::new(
    ///     BetaAwsExternalStorageConfigParam::builder()
    ///         .account_id("111122223333")
    ///         .bucket_name("acme-safety-retention")
    ///         .region("us-east-2")
    ///         .build(),
    /// );
    /// let external_storage = client
    ///     .beta()
    ///     .organization()
    ///     .external_storage()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<ExternalStorageCreateParams>,
    ) -> Call<BetaExternalStorage> {
        Call::new_json(
            &self.client,
            Borrow::<ExternalStorageCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets one External Storage in the organization.
    ///
    /// `GET /v1/organizations/external_storage/{external_storage_id}`
    ///
    /// Accepts [`ExternalStorageRetrieveParams`], or `external_storage_id` alone instead of the struct,
    /// as in `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let external_storage = client
    ///     .beta()
    ///     .organization()
    ///     .external_storage()
    ///     .retrieve("external_storage_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<ExternalStorageRetrieveParams>,
    ) -> Call<BetaExternalStorage> {
        Call::new_json(
            &self.client,
            Borrow::<ExternalStorageRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates an external storage.
    ///
    /// Rename External Storage or clear its name, in any status.
    ///
    /// `POST /v1/organizations/external_storage/{external_storage_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::external_storage::ExternalStorageUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ExternalStorageUpdateParams::builder()
    ///     .external_storage_id("external_storage_id")
    ///     .display_name("display_name")
    ///     .build();
    /// let external_storage = client
    ///     .beta()
    ///     .organization()
    ///     .external_storage()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<ExternalStorageUpdateParams>,
    ) -> Call<BetaExternalStorage> {
        Call::new_json(
            &self.client,
            Borrow::<ExternalStorageUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the organization's External Storage, newest first.
    ///
    /// `GET /v1/organizations/external_storage`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::external_storage::ExternalStorageListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .external_storage()
    ///     .list(ExternalStorageListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<ExternalStorageListParams>,
    ) -> Call<Page<BetaExternalStorage>> {
        Call::new_page(
            &self.client,
            Borrow::<ExternalStorageListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes External Storage. Storage that is pending configuration, available, or active but never
    /// attached is deleted at once, unless an Enterprise Frontier Safeguards workspace policy lists
    /// it. Other storage gets a 400 that says what to do next. On `draining` storage that 400 can mean
    /// this delete started a removal that can't be undone. To check, get the storage: if `status.removal_started`
    /// is true, delete it again later to finish.
    ///
    /// `DELETE /v1/organizations/external_storage/{external_storage_id}`
    ///
    /// Accepts [`ExternalStorageDeleteParams`], or `external_storage_id` alone instead of the struct,
    /// as in `delete("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_external_storage = client
    ///     .beta()
    ///     .organization()
    ///     .external_storage()
    ///     .delete("external_storage_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<ExternalStorageDeleteParams>,
    ) -> Call<BetaDeletedExternalStorage> {
        Call::new_json(
            &self.client,
            Borrow::<ExternalStorageDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Activate external storage.
    ///
    /// Verify pending External Storage and make it available. Storage that is already available, active
    /// or draining comes back unchanged, without any check.
    ///
    /// `POST /v1/organizations/external_storage/{external_storage_id}/activate`
    ///
    /// Accepts [`ExternalStorageActivateParams`], or `external_storage_id` alone instead of the struct,
    /// as in `activate("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let external_storage = client
    ///     .beta()
    ///     .organization()
    ///     .external_storage()
    ///     .activate("external_storage_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn activate(
        &self,
        params: impl IntoParams<ExternalStorageActivateParams>,
    ) -> Call<BetaExternalStorage> {
        Call::new_json(
            &self.client,
            Borrow::<ExternalStorageActivateParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
