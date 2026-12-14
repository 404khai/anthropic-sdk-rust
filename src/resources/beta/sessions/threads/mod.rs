// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::sessions::threads::events::Events,
    types::beta::sessions::threads::{
        BetaManagedAgentsSessionThread, ThreadArchiveParams, ThreadListParams, ThreadRetrieveParams,
    },
};

/// The `beta.sessions.threads.events` resource.
pub mod events;

/// The `beta.sessions.threads` resource.
///
/// This handle is returned by `client.beta().sessions().threads()`.
#[derive(Clone, Debug)]
pub struct Threads {
    pub(crate) client: Client,
}

impl Threads {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.sessions.threads.events` resource.
    #[must_use]
    #[inline]
    pub fn events(&self) -> Events {
        Events::new(self.client.clone())
    }

    /// Gets a session thread.
    ///
    /// `GET /v1/sessions/{session_id}/threads/{thread_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::sessions::threads::ThreadRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ThreadRetrieveParams::builder()
    ///     .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
    ///     .build();
    /// let session_thread = client.beta().sessions().threads().retrieve(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<ThreadRetrieveParams>,
    ) -> Call<BetaManagedAgentsSessionThread> {
        Call::new_json(
            &self.client,
            Borrow::<ThreadRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists session threads.
    ///
    /// `GET /v1/sessions/{session_id}/threads`
    ///
    /// Accepts [`ThreadListParams`], or `session_id` alone instead of the struct, as in `list("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .sessions()
    ///     .threads()
    ///     .list("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<ThreadListParams>,
    ) -> Call<Page<BetaManagedAgentsSessionThread>> {
        Call::new_page(
            &self.client,
            Borrow::<ThreadListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR_OPTIONAL_ITEMS,
        )
    }

    /// Archives a session thread.
    ///
    /// `POST /v1/sessions/{session_id}/threads/{thread_id}/archive`
    ///
    /// ```no_run
    /// use anthropic::types::beta::sessions::threads::ThreadArchiveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ThreadArchiveParams::builder()
    ///     .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
    ///     .build();
    /// let session_thread = client.beta().sessions().threads().archive(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(
        &self,
        params: impl IntoParams<ThreadArchiveParams>,
    ) -> Call<BetaManagedAgentsSessionThread> {
        Call::new_json(
            &self.client,
            Borrow::<ThreadArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
