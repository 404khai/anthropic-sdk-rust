// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::memory_stores::memory_versions::{
        BetaManagedAgentsMemoryVersion, MemoryVersionListParams, MemoryVersionRedactParams,
        MemoryVersionRetrieveParams,
    },
};

/// The `beta.memory_stores.memory_versions` resource.
///
/// This handle is returned by `client.beta().memory_stores().memory_versions()`.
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
    /// use anthropic::types::beta::memory_stores::memory_versions::MemoryVersionRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemoryVersionRetrieveParams::builder()
    ///     .memory_store_id("memory_store_id")
    ///     .memory_version_id("memory_version_id")
    ///     .build();
    /// let memory_version = client
    ///     .beta()
    ///     .memory_stores()
    ///     .memory_versions()
    ///     .retrieve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<MemoryVersionRetrieveParams>,
    ) -> Call<BetaManagedAgentsMemoryVersion> {
        Call::new_json(
            &self.client,
            Borrow::<MemoryVersionRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists memory versions.
    ///
    /// `GET /v1/memory_stores/{memory_store_id}/memory_versions`
    ///
    /// Accepts [`MemoryVersionListParams`], or `memory_store_id` alone instead of the struct, as in `list("…")`.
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
    ///     .memory_versions()
    ///     .list("memory_store_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<MemoryVersionListParams>,
    ) -> Call<Page<BetaManagedAgentsMemoryVersion>> {
        Call::new_page(
            &self.client,
            Borrow::<MemoryVersionListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR_OPTIONAL_ITEMS,
        )
    }

    /// Redacts a memory version.
    ///
    /// `POST /v1/memory_stores/{memory_store_id}/memory_versions/{memory_version_id}/redact`
    ///
    /// ```no_run
    /// use anthropic::types::beta::memory_stores::memory_versions::MemoryVersionRedactParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MemoryVersionRedactParams::builder()
    ///     .memory_store_id("memory_store_id")
    ///     .memory_version_id("memory_version_id")
    ///     .build();
    /// let memory_version = client
    ///     .beta()
    ///     .memory_stores()
    ///     .memory_versions()
    ///     .redact(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn redact(
        &self,
        params: impl IntoParams<MemoryVersionRedactParams>,
    ) -> Call<BetaManagedAgentsMemoryVersion> {
        Call::new_json(
            &self.client,
            Borrow::<MemoryVersionRedactParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
