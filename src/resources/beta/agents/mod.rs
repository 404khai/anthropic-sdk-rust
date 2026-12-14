// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::agents::versions::Versions,
    types::beta::agents::{
        AgentArchiveParams, AgentCreateParams, AgentListParams, AgentRetrieveParams,
        AgentUpdateParams, BetaManagedAgentsAgent,
    },
};

/// The `beta.agents.versions` resource.
pub mod versions;

/// The `beta.agents` resource.
///
/// This handle is returned by `client.beta().agents()`.
#[derive(Clone, Debug)]
pub struct Agents {
    pub(crate) client: Client,
}

impl Agents {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.agents.versions` resource.
    #[must_use]
    #[inline]
    pub fn versions(&self) -> Versions {
        Versions::new(self.client.clone())
    }

    /// Creates an agent.
    ///
    /// `POST /v1/agents`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::agents::{
    ///     AgentCreateParams, BetaManagedAgentsEffortLevel, BetaManagedAgentsModel,
    ///     BetaManagedAgentsModelConfigParams, BetaManagedAgentsSpeed,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = AgentCreateParams::builder()
    ///     .name("My First Agent")
    ///     .model(
    ///         BetaManagedAgentsModelConfigParams::new(BetaManagedAgentsModel::ClaudeOpus5_5)
    ///             .effort(BetaManagedAgentsEffortLevel::High)
    ///             .speed(BetaManagedAgentsSpeed::Standard),
    ///     )
    ///     .build();
    /// let agent = client.beta().agents().create(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<AgentCreateParams>,
    ) -> Call<BetaManagedAgentsAgent> {
        Call::new_json(
            &self.client,
            Borrow::<AgentCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets an agent.
    ///
    /// `GET /v1/agents/{agent_id}`
    ///
    /// Accepts [`AgentRetrieveParams`], or `agent_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let agent = client
    ///     .beta()
    ///     .agents()
    ///     .retrieve("agent_011CZkYpogX7uDKUyvBTophP")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<AgentRetrieveParams>,
    ) -> Call<BetaManagedAgentsAgent> {
        Call::new_json(
            &self.client,
            Borrow::<AgentRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates an agent.
    ///
    /// `POST /v1/agents/{agent_id}`
    ///
    /// Accepts [`AgentUpdateParams`], or `agent_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::agents::AgentUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params =
    ///     AgentUpdateParams::new("agent_011CZkYpogX7uDKUyvBTophP").description("updated");
    /// let agent = client.beta().agents().update(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<AgentUpdateParams>,
    ) -> Call<BetaManagedAgentsAgent> {
        Call::new_json(
            &self.client,
            Borrow::<AgentUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists agents.
    ///
    /// `GET /v1/agents`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::agents::AgentListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client.beta().agents().list(AgentListParams::new()).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<AgentListParams>,
    ) -> Call<Page<BetaManagedAgentsAgent>> {
        Call::new_page(
            &self.client,
            Borrow::<AgentListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Archives an agent.
    ///
    /// `POST /v1/agents/{agent_id}/archive`
    ///
    /// Accepts [`AgentArchiveParams`], or `agent_id` alone instead of the struct, as in `archive("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let agent = client
    ///     .beta()
    ///     .agents()
    ///     .archive("agent_011CZkYpogX7uDKUyvBTophP")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(
        &self,
        params: impl IntoParams<AgentArchiveParams>,
    ) -> Call<BetaManagedAgentsAgent> {
        Call::new_json(
            &self.client,
            Borrow::<AgentArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
