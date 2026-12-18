// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::bedrock::sessions::{events::Events, threads::Threads},
    types::beta::{
        bedrock::sessions::{
            BedrockSessionArchiveParams, BedrockSessionCreateParams, BedrockSessionDeleteParams,
            BedrockSessionListParams, BedrockSessionRetrieveParams, BedrockSessionUpdateParams,
            BetaManagedAgentsBedrockSession, BetaManagedAgentsBedrockSessionListItem,
        },
        sessions::BetaManagedAgentsDeletedSession,
    },
};

/// The `beta.bedrock.sessions.events` resource.
#[doc(hidden)]
pub mod events;
/// The `beta.bedrock.sessions.threads` resource.
#[doc(hidden)]
pub mod threads;

/// The `beta.bedrock.sessions` resource.
#[derive(Clone, Debug)]
pub struct Sessions {
    pub(crate) client: Client,
}

impl Sessions {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.bedrock.sessions.events` resource.
    #[must_use]
    #[inline]
    pub fn events(&self) -> Events {
        Events::new(self.client.clone())
    }

    /// Returns a handle to the `beta.bedrock.sessions.threads` resource.
    #[must_use]
    #[inline]
    pub fn threads(&self) -> Threads {
        Threads::new(self.client.clone())
    }

    /// Creates a session. In a session that has an `s3_mount` or `s3_object` resource, a request with
    /// `initial_events` tries to start the sandbox and does not wait for it: if the sandbox does not
    /// start, the session is still created. In such a session, `session.error` events report a failed
    /// mount or copy, or a `working_directory` that cannot be created, and can report other causes. Messages
    /// the session accepted in `initial_events` are kept if the sandbox does not start, so do not send
    /// them again. In a session with no S3 resource and no S3 skills folder, a request with `initial_events`
    /// can wait for the sandbox and fail if it does not start.
    ///
    /// `POST /v1/sessions`
    ///
    /// ```no_run
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::sessions::BedrockSessionCreateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BedrockSessionCreateParams::builder()
    ///     .agent("agent_011CZkYpogX7uDKUyvBTophP")
    ///     .environment_id(
    ///         "arn:aws:bedrock-agentcore:us-east-1:111122223333:runtime/example-sandbox-a1b2c3d4e5",
    ///     )
    ///     .build();
    /// let managed_agents_bedrock_session = Bedrock::new(client.clone())
    ///     .sessions()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<BedrockSessionCreateParams>,
    ) -> Call<BetaManagedAgentsBedrockSession> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockSessionCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets a session.
    ///
    /// `GET /v1/sessions/{session_id}`
    ///
    /// Accepts [`BedrockSessionRetrieveParams`], or `session_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::resources::beta::bedrock::Bedrock;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let managed_agents_bedrock_session = Bedrock::new(client.clone())
    ///     .sessions()
    ///     .retrieve("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<BedrockSessionRetrieveParams>,
    ) -> Call<BetaManagedAgentsBedrockSession> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockSessionRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a session.
    ///
    /// `POST /v1/sessions/{session_id}`
    ///
    /// Accepts [`BedrockSessionUpdateParams`], or `session_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::sessions::BedrockSessionUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params =
    ///     BedrockSessionUpdateParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7").title("Claim 2291");
    /// let managed_agents_bedrock_session = Bedrock::new(client.clone())
    ///     .sessions()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<BedrockSessionUpdateParams>,
    ) -> Call<BetaManagedAgentsBedrockSession> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockSessionUpdateParams>::borrow(&params.into_params()).to_request(),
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
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::sessions::BedrockSessionListParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = Bedrock::new(client.clone())
    ///     .sessions()
    ///     .list(BedrockSessionListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<BedrockSessionListParams>,
    ) -> Call<Page<BetaManagedAgentsBedrockSessionListItem>> {
        Call::new_page(
            &self.client,
            Borrow::<BedrockSessionListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::BIDIRECTIONAL_PAGE_CURSOR,
        )
    }

    /// Deletes a session.
    ///
    /// `DELETE /v1/sessions/{session_id}`
    ///
    /// Accepts [`BedrockSessionDeleteParams`], or `session_id` alone instead of the struct, as in `delete("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::resources::beta::bedrock::Bedrock;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_session = Bedrock::new(client.clone())
    ///     .sessions()
    ///     .delete("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<BedrockSessionDeleteParams>,
    ) -> Call<BetaManagedAgentsDeletedSession> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockSessionDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Archives a session.
    ///
    /// `POST /v1/sessions/{session_id}/archive`
    ///
    /// Accepts [`BedrockSessionArchiveParams`], or `session_id` alone instead of the struct, as in `archive("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::resources::beta::bedrock::Bedrock;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let managed_agents_bedrock_session = Bedrock::new(client.clone())
    ///     .sessions()
    ///     .archive("sesn_011CZkZAtmR3yMPDzynEDxu7")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(
        &self,
        params: impl IntoParams<BedrockSessionArchiveParams>,
    ) -> Call<BetaManagedAgentsBedrockSession> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockSessionArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
