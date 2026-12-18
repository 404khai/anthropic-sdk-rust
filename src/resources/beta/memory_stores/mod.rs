// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::memory_stores::{memories::Memories, memory_versions::MemoryVersions},
    types::beta::memory_stores::{
        BetaManagedAgentsDeletedMemoryStore, BetaManagedAgentsMemoryStore,
        MemoryStoreArchiveParams, MemoryStoreCreateParams, MemoryStoreDeleteParams,
        MemoryStoreListParams, MemoryStoreRetrieveParams, MemoryStoreUpdateParams,
    },
};

/// The `beta.memory_stores.memories` resource.
pub mod memories;
/// The `beta.memory_stores.memory_versions` resource.
pub mod memory_versions;

/// The `beta.memory_stores` resource.
///
/// This handle is returned by `client.beta().memory_stores()`.
#[derive(Clone, Debug)]
pub struct MemoryStores {
    pub(crate) client: Client,
}

impl MemoryStores {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.memory_stores.memories` resource.
    #[must_use]
    #[inline]
    pub fn memories(&self) -> Memories {
        Memories::new(self.client.clone())
    }

    /// Returns a handle to the `beta.memory_stores.memory_versions` resource.
    #[must_use]
    #[inline]
    pub fn memory_versions(&self) -> MemoryVersions {
        MemoryVersions::new(self.client.clone())
    }

    /// Creates a memory store.
    ///
    /// `POST /v1/memory_stores`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::memory_stores::MemoryStoreCreateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemoryStoreCreateParams::new("name");
    /// let memory_store = client.beta().memory_stores().create(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<MemoryStoreCreateParams>,
    ) -> Call<BetaManagedAgentsMemoryStore> {
        Call::new_json(
            &self.client,
            Borrow::<MemoryStoreCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Retrieves a memory store.
    ///
    /// `GET /v1/memory_stores/{memory_store_id}`
    ///
    /// Accepts [`MemoryStoreRetrieveParams`], or `memory_store_id` alone instead of the struct, as in
    /// `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let memory_store = client
    ///     .beta()
    ///     .memory_stores()
    ///     .retrieve("memory_store_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<MemoryStoreRetrieveParams>,
    ) -> Call<BetaManagedAgentsMemoryStore> {
        Call::new_json(
            &self.client,
            Borrow::<MemoryStoreRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a memory store.
    ///
    /// `POST /v1/memory_stores/{memory_store_id}`
    ///
    /// Accepts [`MemoryStoreUpdateParams`], or `memory_store_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::memory_stores::MemoryStoreUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemoryStoreUpdateParams::new("memory_store_id").name("name");
    /// let memory_store = client.beta().memory_stores().update(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<MemoryStoreUpdateParams>,
    ) -> Call<BetaManagedAgentsMemoryStore> {
        Call::new_json(
            &self.client,
            Borrow::<MemoryStoreUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists memory stores.
    ///
    /// `GET /v1/memory_stores`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::memory_stores::MemoryStoreListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .memory_stores()
    ///     .list(MemoryStoreListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<MemoryStoreListParams>,
    ) -> Call<Page<BetaManagedAgentsMemoryStore>> {
        Call::new_page(
            &self.client,
            Borrow::<MemoryStoreListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR_OPTIONAL_ITEMS,
        )
    }

    /// Deletes a memory store.
    ///
    /// `DELETE /v1/memory_stores/{memory_store_id}`
    ///
    /// Accepts [`MemoryStoreDeleteParams`], or `memory_store_id` alone instead of the struct, as in `delete("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_memory_store = client
    ///     .beta()
    ///     .memory_stores()
    ///     .delete("memory_store_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<MemoryStoreDeleteParams>,
    ) -> Call<BetaManagedAgentsDeletedMemoryStore> {
        Call::new_json(
            &self.client,
            Borrow::<MemoryStoreDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Archives a memory store.
    ///
    /// `POST /v1/memory_stores/{memory_store_id}/archive`
    ///
    /// Accepts [`MemoryStoreArchiveParams`], or `memory_store_id` alone instead of the struct, as in
    /// `archive("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let memory_store = client
    ///     .beta()
    ///     .memory_stores()
    ///     .archive("memory_store_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(
        &self,
        params: impl IntoParams<MemoryStoreArchiveParams>,
    ) -> Call<BetaManagedAgentsMemoryStore> {
        Call::new_json(
            &self.client,
            Borrow::<MemoryStoreArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
