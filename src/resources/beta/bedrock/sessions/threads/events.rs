// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::bedrock::sessions::{
        events::BetaManagedAgentsBedrockSessionEvent,
        threads::{
            BetaManagedAgentsStreamBedrockSessionThreadEvents,
            events::{BedrockEventListParams, BedrockEventStreamParams},
        },
    },
};

/// The `beta.bedrock.sessions.threads.events` resource.
#[derive(Clone, Debug)]
pub struct Events {
    pub(crate) client: Client,
}

impl Events {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists the thread's events. The result of a built-in tool call can be a `user.tool_result` event
    /// or an `agent.tool_result` event, so handle both.
    ///
    /// `GET /v1/sessions/{session_id}/threads/{thread_id}/events`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::sessions::threads::events::BedrockEventListParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BedrockEventListParams::builder()
    ///     .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
    ///     .build();
    /// let page = Bedrock::new(client.clone())
    ///     .sessions()
    ///     .threads()
    ///     .events()
    ///     .list(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<BedrockEventListParams>,
    ) -> Call<Page<BetaManagedAgentsBedrockSessionEvent>> {
        Call::new_page(
            &self.client,
            Borrow::<BedrockEventListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Streams the thread's events. The result of a built-in tool call can be a `user.tool_result` event
    /// or an `agent.tool_result` event, so handle both.
    ///
    /// `GET /v1/sessions/{session_id}/threads/{thread_id}/stream`
    ///
    /// Awaiting the call returns an [`EventStream`](crate::streaming::EventStream) as soon as the response
    /// headers arrive.
    ///
    /// ```no_run
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::sessions::threads::events::BedrockEventStreamParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BedrockEventStreamParams::builder()
    ///     .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
    ///     .build();
    /// let mut stream = Bedrock::new(client.clone())
    ///     .sessions()
    ///     .threads()
    ///     .events()
    ///     .stream(params)
    ///     .await?;
    /// while let Some(event) = stream.try_next().await? {
    ///     println!("{event:#?}");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn stream(
        &self,
        params: impl IntoParams<BedrockEventStreamParams>,
    ) -> Call<crate::streaming::EventStream<BetaManagedAgentsStreamBedrockSessionThreadEvents>>
    {
        Call::new_sse(
            &self.client,
            Borrow::<BedrockEventStreamParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
