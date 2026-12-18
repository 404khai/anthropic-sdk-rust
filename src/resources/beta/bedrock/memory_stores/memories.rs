// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::{
        bedrock::memory_stores::memories::{
            BedrockMemoryCreateParams, BedrockMemoryDeleteParams, BedrockMemoryListParams,
            BedrockMemoryRetrieveParams, BedrockMemoryUpdateParams,
        },
        memory_stores::memories::{
            BetaManagedAgentsDeletedMemory, BetaManagedAgentsMemory,
            BetaManagedAgentsMemoryListItem,
        },
    },
};

/// The `beta.bedrock.memory_stores.memories` resource.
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
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::memory_stores::memories::BedrockMemoryCreateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BedrockMemoryCreateParams::builder()
    ///     .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
    ///     .path("/P")
    ///     .content("content")
    ///     .build();
    /// let memory = Bedrock::new(client.clone())
    ///     .memory_stores()
    ///     .memories()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<BedrockMemoryCreateParams>,
    ) -> Call<BetaManagedAgentsMemory> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockMemoryCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Retrieves a memory.
    ///
    /// `GET /v1/memory_stores/{memory_store_id}/memories/{memory_id}`
    ///
    /// ```no_run
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::memory_stores::memories::BedrockMemoryRetrieveParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BedrockMemoryRetrieveParams::builder()
    ///     .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
    ///     .memory_id("mem_011CZkZ9X2dpNyB6YbtxvB6e")
    ///     .build();
    /// let memory = Bedrock::new(client.clone())
    ///     .memory_stores()
    ///     .memories()
    ///     .retrieve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<BedrockMemoryRetrieveParams>,
    ) -> Call<BetaManagedAgentsMemory> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockMemoryRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a memory.
    ///
    /// `POST /v1/memory_stores/{memory_store_id}/memories/{memory_id}`
    ///
    /// ```no_run
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::memory_stores::memories::BedrockMemoryUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BedrockMemoryUpdateParams::builder()
    ///     .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
    ///     .memory_id("mem_011CZkZ9X2dpNyB6YbtxvB6e")
    ///     .content("content")
    ///     .build();
    /// let memory = Bedrock::new(client.clone())
    ///     .memory_stores()
    ///     .memories()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<BedrockMemoryUpdateParams>,
    ) -> Call<BetaManagedAgentsMemory> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockMemoryUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists memories.
    ///
    /// `GET /v1/memory_stores/{memory_store_id}/memories`
    ///
    /// Accepts [`BedrockMemoryListParams`], or `memory_store_id` alone instead of the struct, as in `list("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::resources::beta::bedrock::Bedrock;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = Bedrock::new(client.clone())
    ///     .memory_stores()
    ///     .memories()
    ///     .list("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<BedrockMemoryListParams>,
    ) -> Call<Page<BetaManagedAgentsMemoryListItem>> {
        Call::new_page(
            &self.client,
            Borrow::<BedrockMemoryListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR_OPTIONAL_ITEMS,
        )
    }

    /// Deletes a memory.
    ///
    /// `DELETE /v1/memory_stores/{memory_store_id}/memories/{memory_id}`
    ///
    /// ```no_run
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::memory_stores::memories::BedrockMemoryDeleteParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BedrockMemoryDeleteParams::builder()
    ///     .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
    ///     .memory_id("mem_011CZkZ9X2dpNyB6YbtxvB6e")
    ///     .build();
    /// let deleted_memory = Bedrock::new(client.clone())
    ///     .memory_stores()
    ///     .memories()
    ///     .delete(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<BedrockMemoryDeleteParams>,
    ) -> Call<BetaManagedAgentsDeletedMemory> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockMemoryDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
