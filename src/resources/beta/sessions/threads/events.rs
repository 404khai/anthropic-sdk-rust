// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::sessions::{
        events::BetaManagedAgentsSessionEvent,
        threads::{
            BetaManagedAgentsStreamSessionThreadEvents,
            events::{EventListParams, EventStreamParams},
        },
    },
};

/// The `beta.sessions.threads.events` resource.
///
/// This handle is returned by `client.beta().sessions().threads().events()`.
#[derive(Clone, Debug)]
pub struct Events {
    pub(crate) client: Client,
}

impl Events {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists session thread events.
    ///
    /// `GET /v1/sessions/{session_id}/threads/{thread_id}/events`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::sessions::threads::events::EventListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = EventListParams::builder()
    ///     .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
    ///     .build();
    /// let page = client
    ///     .beta()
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
        params: impl IntoParams<EventListParams>,
    ) -> Call<Page<BetaManagedAgentsSessionEvent>> {
        Call::new_page(
            &self.client,
            Borrow::<EventListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR_OPTIONAL_ITEMS,
        )
    }

    /// Streams session thread events.
    ///
    /// `GET /v1/sessions/{session_id}/threads/{thread_id}/stream`
    ///
    /// Awaiting the call returns an [`EventStream`](crate::streaming::EventStream) as soon as the response
    /// headers arrive.
    ///
    /// ```no_run
    /// use anthropic::types::beta::sessions::threads::events::EventStreamParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = EventStreamParams::builder()
    ///     .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
    ///     .build();
    /// let mut stream = client
    ///     .beta()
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
        params: impl IntoParams<EventStreamParams>,
    ) -> Call<crate::streaming::EventStream<BetaManagedAgentsStreamSessionThreadEvents>> {
        Call::new_sse(
            &self.client,
            Borrow::<EventStreamParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
