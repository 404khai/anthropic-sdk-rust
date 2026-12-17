// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::sessions::{events::Events, resources::Resources, threads::Threads},
    types::beta::sessions::{
        BetaManagedAgentsDeletedSession, BetaManagedAgentsSession, SessionArchiveParams,
        SessionCreateParams, SessionDeleteParams, SessionListParams, SessionRetrieveParams,
        SessionUpdateParams,
    },
};

/// The `beta.sessions.events` resource.
pub mod events;
/// The `beta.sessions.resources` resource.
pub mod resources;
/// The `beta.sessions.threads` resource.
pub mod threads;

/// The `beta.sessions` resource.
///
/// This handle is returned by `client.beta().sessions()`.
#[derive(Clone, Debug)]
pub struct Sessions {
    pub(crate) client: Client,
}

impl Sessions {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.sessions.events` resource.
    #[must_use]
    #[inline]
    pub fn events(&self) -> Events {
        Events::new(self.client.clone())
    }

    /// Returns a handle to the `beta.sessions.resources` resource.
    #[must_use]
    #[inline]
    pub fn resources(&self) -> Resources {
        Resources::new(self.client.clone())
    }

    /// Returns a handle to the `beta.sessions.threads` resource.
    #[must_use]
    #[inline]
    pub fn threads(&self) -> Threads {
        Threads::new(self.client.clone())
    }

    /// Creates a session.
    ///
    /// `POST /v1/sessions`
    ///
    /// ```no_run
    /// use anthropic::types::beta::sessions::{
    ///     BetaManagedAgentsSessionInitialEventParams, SessionCreateParams,
    ///     events::BetaManagedAgentsUserContentBlock,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = SessionCreateParams::builder()
    ///     .agent("agent_011CZkYpogX7uDKUyvBTophP")
    ///     .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
    ///     .initial_events([BetaManagedAgentsSessionInitialEventParams::user_message([
    ///         BetaManagedAgentsUserContentBlock::text("Where is my order #1234?"),
    ///     ])])
    ///     .build();
    /// let session = client.beta().sessions().create(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<SessionCreateParams>,
    ) -> Call<BetaManagedAgentsSession> {
        Call::new_json(
            &self.client,
            Borrow::<SessionCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets a session.
    ///
    /// `GET /v1/sessions/{session_id}`
    ///
    /// Accepts [`SessionRetrieveParams`], or `session_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let session = client
    ///     .beta()
    ///     .sessions()
    ///     .retrieve("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<SessionRetrieveParams>,
    ) -> Call<BetaManagedAgentsSession> {
        Call::new_json(
            &self.client,
            Borrow::<SessionRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a session.
    ///
    /// `POST /v1/sessions/{session_id}`
    ///
    /// Accepts [`SessionUpdateParams`], or `session_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::sessions::SessionUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params =
    ///     SessionUpdateParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7").title("Order #1234 inquiry");
    /// let session = client.beta().sessions().update(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<SessionUpdateParams>,
    ) -> Call<BetaManagedAgentsSession> {
        Call::new_json(
            &self.client,
            Borrow::<SessionUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists sessions.
    ///
    /// `GET /v1/sessions`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::sessions::SessionListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .sessions()
    ///     .list(SessionListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<SessionListParams>,
    ) -> Call<Page<BetaManagedAgentsSession>> {
        Call::new_page(
            &self.client,
            Borrow::<SessionListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::BIDIRECTIONAL_PAGE_CURSOR_OPTIONAL_ITEMS,
        )
    }

    /// Deletes a session.
    ///
    /// `DELETE /v1/sessions/{session_id}`
    ///
    /// Accepts [`SessionDeleteParams`], or `session_id` alone instead of the struct, as in `delete("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_session = client
    ///     .beta()
    ///     .sessions()
    ///     .delete("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<SessionDeleteParams>,
    ) -> Call<BetaManagedAgentsDeletedSession> {
        Call::new_json(
            &self.client,
            Borrow::<SessionDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Archives a session.
    ///
    /// `POST /v1/sessions/{session_id}/archive`
    ///
    /// Accepts [`SessionArchiveParams`], or `session_id` alone instead of the struct, as in `archive("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let session = client
    ///     .beta()
    ///     .sessions()
    ///     .archive("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(
        &self,
        params: impl IntoParams<SessionArchiveParams>,
    ) -> Call<BetaManagedAgentsSession> {
        Call::new_json(
            &self.client,
            Borrow::<SessionArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
