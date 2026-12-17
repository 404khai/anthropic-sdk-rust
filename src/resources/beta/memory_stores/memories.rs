// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::memory_stores::memories::{
        BetaManagedAgentsDeletedMemory, BetaManagedAgentsMemory, BetaManagedAgentsMemoryListItem,
        MemoryCreateParams, MemoryDeleteParams, MemoryListParams, MemoryRetrieveParams,
        MemoryUpdateParams,
    },
};

/// The `beta.memory_stores.memories` resource.
///
/// This handle is returned by `client.beta().memory_stores().memories()`.
#[derive(Clone, Debug)]
pub struct Memories {
    pub(crate) client: Client,
}

impl Memories {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Creates a memory.
    ///
    /// `POST /v1/memory_stores/{memory_store_id}/memories`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::memory_stores::memories::MemoryCreateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemoryCreateParams::builder()
    ///     .memory_store_id("memory_store_id")
    ///     .path("/P")
    ///     .content("content")
    ///     .build();
    /// let memory = client
    ///     .beta()
    ///     .memory_stores()
    ///     .memories()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<MemoryCreateParams>,
    ) -> Call<BetaManagedAgentsMemory> {
        Call::new_json(
            &self.client,
            Borrow::<MemoryCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Retrieves a memory.
    ///
    /// `GET /v1/memory_stores/{memory_store_id}/memories/{memory_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::memory_stores::memories::MemoryRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemoryRetrieveParams::builder()
    ///     .memory_store_id("memory_store_id")
    ///     .memory_id("memory_id")
    ///     .build();
    /// let memory = client
    ///     .beta()
    ///     .memory_stores()
    ///     .memories()
    ///     .retrieve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<MemoryRetrieveParams>,
    ) -> Call<BetaManagedAgentsMemory> {
        Call::new_json(
            &self.client,
            Borrow::<MemoryRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a memory.
    ///
    /// `POST /v1/memory_stores/{memory_store_id}/memories/{memory_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::memory_stores::memories::MemoryUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemoryUpdateParams::builder()
    ///     .memory_store_id("memory_store_id")
    ///     .memory_id("memory_id")
    ///     .content("content")
    ///     .build();
    /// let memory = client
    ///     .beta()
    ///     .memory_stores()
    ///     .memories()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<MemoryUpdateParams>,
    ) -> Call<BetaManagedAgentsMemory> {
        Call::new_json(
            &self.client,
            Borrow::<MemoryUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists memories.
    ///
    /// `GET /v1/memory_stores/{memory_store_id}/memories`
    ///
    /// Accepts [`MemoryListParams`], or `memory_store_id` alone instead of the struct, as in `list("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .memory_stores()
    ///     .memories()
    ///     .list("memory_store_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<MemoryListParams>,
    ) -> Call<Page<BetaManagedAgentsMemoryListItem>> {
        Call::new_page(
            &self.client,
            Borrow::<MemoryListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR_OPTIONAL_ITEMS,
        )
    }

    /// Deletes a memory.
    ///
    /// `DELETE /v1/memory_stores/{memory_store_id}/memories/{memory_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::memory_stores::memories::MemoryDeleteParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemoryDeleteParams::builder()
    ///     .memory_store_id("memory_store_id")
    ///     .memory_id("memory_id")
    ///     .build();
    /// let deleted_memory = client
    ///     .beta()
    ///     .memory_stores()
    ///     .memories()
    ///     .delete(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<MemoryDeleteParams>,
    ) -> Call<BetaManagedAgentsDeletedMemory> {
        Call::new_json(
            &self.client,
            Borrow::<MemoryDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
