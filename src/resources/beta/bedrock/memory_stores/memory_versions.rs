// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::bedrock::memory_stores::memory_versions::{
        BedrockMemoryVersionListParams, BedrockMemoryVersionRedactParams,
        BedrockMemoryVersionRetrieveParams, BetaManagedAgentsBedrockMemoryVersion,
    },
};

/// The `beta.bedrock.memory_stores.memory_versions` resource.
#[derive(Clone, Debug)]
pub struct MemoryVersions {
    pub(crate) client: Client,
}

impl MemoryVersions {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Retrieves a memory version.
    ///
    /// `GET /v1/memory_stores/{memory_store_id}/memory_versions/{memory_version_id}`
    ///
    /// ```no_run
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::memory_stores::memory_versions::BedrockMemoryVersionRetrieveParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BedrockMemoryVersionRetrieveParams::builder()
    ///     .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
    ///     .memory_version_id("memver_011CZkZBJq5dWxk9fVLNcPht")
    ///     .build();
    /// let managed_agents_bedrock_memory_version = Bedrock::new(client.clone())
    ///     .memory_stores()
    ///     .memory_versions()
    ///     .retrieve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<BedrockMemoryVersionRetrieveParams>,
    ) -> Call<BetaManagedAgentsBedrockMemoryVersion> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockMemoryVersionRetrieveParams>::borrow(&params.into_params())
                .to_request(),
        )
    }

    /// Lists memory versions.
    ///
    /// `GET /v1/memory_stores/{memory_store_id}/memory_versions`
    ///
    /// Accepts [`BedrockMemoryVersionListParams`], or `memory_store_id` alone instead of the struct,
    /// as in `list("…")`. Use the struct to set optional parameters.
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
    ///     .memory_versions()
    ///     .list("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<BedrockMemoryVersionListParams>,
    ) -> Call<Page<BetaManagedAgentsBedrockMemoryVersion>> {
        Call::new_page(
            &self.client,
            Borrow::<BedrockMemoryVersionListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Redacts a memory version.
    ///
    /// `POST /v1/memory_stores/{memory_store_id}/memory_versions/{memory_version_id}/redact`
    ///
    /// ```no_run
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::memory_stores::memory_versions::BedrockMemoryVersionRedactParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BedrockMemoryVersionRedactParams::builder()
    ///     .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
    ///     .memory_version_id("memver_011CZkZBJq5dWxk9fVLNcPht")
    ///     .build();
    /// let managed_agents_bedrock_memory_version = Bedrock::new(client.clone())
    ///     .memory_stores()
    ///     .memory_versions()
    ///     .redact(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn redact(
        &self,
        params: impl IntoParams<BedrockMemoryVersionRedactParams>,
    ) -> Call<BetaManagedAgentsBedrockMemoryVersion> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockMemoryVersionRedactParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
