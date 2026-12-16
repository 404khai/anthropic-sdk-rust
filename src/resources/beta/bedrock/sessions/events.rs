// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::bedrock::sessions::events::{
        BedrockEventListParams, BedrockEventSendParams, BedrockEventStreamParams,
        BetaManagedAgentsBedrockSessionEvent, BetaManagedAgentsSendBedrockSessionEvents,
        BetaManagedAgentsStreamBedrockSessionEvents,
    },
};

/// The `beta.bedrock.sessions.events` resource.
#[derive(Clone, Debug)]
pub struct Events {
    pub(crate) client: Client,
}

impl Events {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists the session's events. The result of a built-in tool call can be a `user.tool_result` event
    /// or an `agent.tool_result` event, so handle both.
    ///
    /// `GET /v1/sessions/{session_id}/events`
    ///
    /// Accepts [`BedrockEventListParams`], or `session_id` alone instead of the struct, as in `list("…")`.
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
    ///     .events()
    ///     .list("sesn_011CZkZAtmR3yMPDzynEDxu7")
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

    /// Sends events to the session. Unless it holds only `user.interrupt` events, the request tries
    /// to start the session's sandbox if none is running. In a session that has an `s3_mount` or `s3_object`
    /// resource, the request does not wait for the sandbox: if the sandbox does not start, the request
    /// still succeeds. In such a session, `session.error` events report a failed mount or copy, or a
    /// `working_directory` that cannot be created, and can report other causes. Messages the session
    /// accepted are kept if the sandbox does not start, so do not send them again. In a session with
    /// no S3 resource and no S3 skills folder, the request can wait for the sandbox and fail if it does
    /// not start.
    ///
    /// `POST /v1/sessions/{session_id}/events`
    ///
    /// ```no_run
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::sessions::events::{
    ///         BedrockEventSendParams, BetaManagedAgentsBedrockEventParams,
    ///         BetaManagedAgentsBedrockUserContentBlock,
    ///     },
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BedrockEventSendParams::builder()
    ///     .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .events([BetaManagedAgentsBedrockEventParams::user_message([
    ///         BetaManagedAgentsBedrockUserContentBlock::text("Summarize claim 2291."),
    ///     ])])
    ///     .build();
    /// let managed_agents_send_bedrock_session_events = Bedrock::new(client.clone())
    ///     .sessions()
    ///     .events()
    ///     .send(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn send(
        &self,
        params: impl IntoParams<BedrockEventSendParams>,
    ) -> Call<BetaManagedAgentsSendBedrockSessionEvents> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockEventSendParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Streams the session's events. The result of a built-in tool call can be a `user.tool_result` event
    /// or an `agent.tool_result` event, so handle both.
    ///
    /// `GET /v1/sessions/{session_id}/events/stream`
    ///
    /// Accepts [`BedrockEventStreamParams`], or `session_id` alone instead of the struct, as in `stream("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns an [`EventStream`](crate::streaming::EventStream) as soon as the response
    /// headers arrive.
    ///
    /// ```no_run
    /// use anthropic::resources::beta::bedrock::Bedrock;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let mut stream = Bedrock::new(client.clone())
    ///     .sessions()
    ///     .events()
    ///     .stream("sesn_011CZkZAtmR3yMPDzynEDxu7")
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
    ) -> Call<crate::streaming::EventStream<BetaManagedAgentsStreamBedrockSessionEvents>> {
        Call::new_sse(
            &self.client,
            Borrow::<BedrockEventStreamParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
