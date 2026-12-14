// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::bedrock::sessions::threads::events::Events,
    types::beta::bedrock::sessions::threads::{
        BedrockThreadArchiveParams, BedrockThreadListParams, BedrockThreadRetrieveParams,
        BetaManagedAgentsBedrockSessionThread,
    },
};

/// The `beta.bedrock.sessions.threads.events` resource.
#[doc(hidden)]
pub mod events;

/// The `beta.bedrock.sessions.threads` resource.
#[derive(Clone, Debug)]
pub struct Threads {
    pub(crate) client: Client,
}

impl Threads {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.bedrock.sessions.threads.events` resource.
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
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::sessions::threads::BedrockThreadRetrieveParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BedrockThreadRetrieveParams::builder()
    ///     .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
    ///     .build();
    /// let managed_agents_bedrock_session_thread = Bedrock::new(client.clone())
    ///     .sessions()
    ///     .threads()
    ///     .retrieve(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<BedrockThreadRetrieveParams>,
    ) -> Call<BetaManagedAgentsBedrockSessionThread> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockThreadRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists session threads.
    ///
    /// `GET /v1/sessions/{session_id}/threads`
    ///
    /// Accepts [`BedrockThreadListParams`], or `session_id` alone instead of the struct, as in `list("…")`.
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
    ///     .sessions()
    ///     .threads()
    ///     .list("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<BedrockThreadListParams>,
    ) -> Call<Page<BetaManagedAgentsBedrockSessionThread>> {
        Call::new_page(
            &self.client,
            Borrow::<BedrockThreadListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Archives a session thread.
    ///
    /// `POST /v1/sessions/{session_id}/threads/{thread_id}/archive`
    ///
    /// ```no_run
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::sessions::threads::BedrockThreadArchiveParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BedrockThreadArchiveParams::builder()
    ///     .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
    ///     .build();
    /// let managed_agents_bedrock_session_thread = Bedrock::new(client.clone())
    ///     .sessions()
    ///     .threads()
    ///     .archive(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(
        &self,
        params: impl IntoParams<BedrockThreadArchiveParams>,
    ) -> Call<BetaManagedAgentsBedrockSessionThread> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockThreadArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
