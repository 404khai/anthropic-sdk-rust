// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::sessions::events::{
        BetaManagedAgentsSendSessionEvents, BetaManagedAgentsSessionEvent,
        BetaManagedAgentsStreamSessionEvents, EventListParams, EventSendParams, EventStreamParams,
    },
};

/// The `beta.sessions.events` resource.
///
/// This handle is returned by `client.beta().sessions().events()`.
#[derive(Clone, Debug)]
pub struct Events {
    pub(crate) client: Client,
}

impl Events {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists events.
    ///
    /// `GET /v1/sessions/{session_id}/events`
    ///
    /// Accepts [`EventListParams`], or `session_id` alone instead of the struct, as in `list("…")`.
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
    ///     .events()
    ///     .list("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<EventListParams>,
    ) -> Call<Page<BetaManagedAgentsSessionEvent>> {
        Call::new_page(
            &self.client,
            Borrow::<EventListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR_OPTIONAL_ITEMS,
        )
    }

    /// Sends events.
    ///
    /// `POST /v1/sessions/{session_id}/events`
    ///
    /// ```no_run
    /// use anthropic::types::beta::sessions::events::{
    ///     BetaManagedAgentsEventParams, BetaManagedAgentsUserContentBlock, EventSendParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = EventSendParams::builder()
    ///     .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .events([BetaManagedAgentsEventParams::user_message([
    ///         BetaManagedAgentsUserContentBlock::text("Where is my order #1234?"),
    ///     ])])
    ///     .build();
    /// let send_session_events = client.beta().sessions().events().send(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn send(
        &self,
        params: impl IntoParams<EventSendParams>,
    ) -> Call<BetaManagedAgentsSendSessionEvents> {
        Call::new_json(
            &self.client,
            Borrow::<EventSendParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Streams events.
    ///
    /// `GET /v1/sessions/{session_id}/events/stream`
    ///
    /// Accepts [`EventStreamParams`], or `session_id` alone instead of the struct, as in `stream("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns an [`EventStream`](crate::streaming::EventStream) as soon as the response
    /// headers arrive.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let mut stream = client
    ///     .beta()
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
        params: impl IntoParams<EventStreamParams>,
    ) -> Call<crate::streaming::EventStream<BetaManagedAgentsStreamSessionEvents>> {
        Call::new_sse(
            &self.client,
            Borrow::<EventStreamParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
