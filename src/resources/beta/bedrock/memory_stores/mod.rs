// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::bedrock::memory_stores::{
        memories::Memories, memory_versions::MemoryVersions,
    },
    types::beta::{
        bedrock::memory_stores::{
            BedrockMemoryStoreArchiveParams, BedrockMemoryStoreCreateParams,
            BedrockMemoryStoreDeleteParams, BedrockMemoryStoreListParams,
            BedrockMemoryStoreRetrieveParams, BedrockMemoryStoreUpdateParams,
            BetaManagedAgentsBedrockMemoryStore, BetaManagedAgentsBedrockMemoryStoreListItem,
        },
        memory_stores::BetaManagedAgentsDeletedMemoryStore,
    },
};

/// The `beta.bedrock.memory_stores.memories` resource.
#[doc(hidden)]
pub mod memories;
/// The `beta.bedrock.memory_stores.memory_versions` resource.
#[doc(hidden)]
pub mod memory_versions;

/// The `beta.bedrock.memory_stores` resource.
#[derive(Clone, Debug)]
pub struct MemoryStores {
    pub(crate) client: Client,
}

impl MemoryStores {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.bedrock.memory_stores.memories` resource.
    #[must_use]
    #[inline]
    pub fn memories(&self) -> Memories {
        Memories::new(self.client.clone())
    }

    /// Returns a handle to the `beta.bedrock.memory_stores.memory_versions` resource.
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
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::memory_stores::BedrockMemoryStoreCreateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BedrockMemoryStoreCreateParams::new("User Preferences");
    /// let managed_agents_bedrock_memory_store = Bedrock::new(client.clone())
    ///     .memory_stores()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<BedrockMemoryStoreCreateParams>,
    ) -> Call<BetaManagedAgentsBedrockMemoryStore> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockMemoryStoreCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Retrieves a memory store.
    ///
    /// `GET /v1/memory_stores/{memory_store_id}`
    ///
    /// Accepts [`BedrockMemoryStoreRetrieveParams`], or `memory_store_id` alone instead of the struct,
    /// as in `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::resources::beta::bedrock::Bedrock;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let managed_agents_bedrock_memory_store = Bedrock::new(client.clone())
    ///     .memory_stores()
    ///     .retrieve("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<BedrockMemoryStoreRetrieveParams>,
    ) -> Call<BetaManagedAgentsBedrockMemoryStore> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockMemoryStoreRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a memory store.
    ///
    /// `POST /v1/memory_stores/{memory_store_id}`
    ///
    /// Accepts [`BedrockMemoryStoreUpdateParams`], or `memory_store_id` alone instead of the struct,
    /// as in `update("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::memory_stores::BedrockMemoryStoreUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params =
    ///     BedrockMemoryStoreUpdateParams::new("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd").name("name");
    /// let managed_agents_bedrock_memory_store = Bedrock::new(client.clone())
    ///     .memory_stores()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<BedrockMemoryStoreUpdateParams>,
    ) -> Call<BetaManagedAgentsBedrockMemoryStore> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockMemoryStoreUpdateParams>::borrow(&params.into_params()).to_request(),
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
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::memory_stores::BedrockMemoryStoreListParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = Bedrock::new(client.clone())
    ///     .memory_stores()
    ///     .list(BedrockMemoryStoreListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<BedrockMemoryStoreListParams>,
    ) -> Call<Page<BetaManagedAgentsBedrockMemoryStoreListItem>> {
        Call::new_page(
            &self.client,
            Borrow::<BedrockMemoryStoreListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes a memory store.
    ///
    /// `DELETE /v1/memory_stores/{memory_store_id}`
    ///
    /// Accepts [`BedrockMemoryStoreDeleteParams`], or `memory_store_id` alone instead of the struct,
    /// as in `delete("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::resources::beta::bedrock::Bedrock;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_memory_store = Bedrock::new(client.clone())
    ///     .memory_stores()
    ///     .delete("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<BedrockMemoryStoreDeleteParams>,
    ) -> Call<BetaManagedAgentsDeletedMemoryStore> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockMemoryStoreDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Archives a memory store.
    ///
    /// `POST /v1/memory_stores/{memory_store_id}/archive`
    ///
    /// Accepts [`BedrockMemoryStoreArchiveParams`], or `memory_store_id` alone instead of the struct,
    /// as in `archive("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::resources::beta::bedrock::Bedrock;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let managed_agents_bedrock_memory_store = Bedrock::new(client.clone())
    ///     .memory_stores()
    ///     .archive("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(
        &self,
        params: impl IntoParams<BedrockMemoryStoreArchiveParams>,
    ) -> Call<BetaManagedAgentsBedrockMemoryStore> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockMemoryStoreArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
