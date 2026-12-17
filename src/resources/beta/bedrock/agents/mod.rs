// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::bedrock::agents::versions::Versions,
    types::beta::bedrock::agents::{
        BedrockAgentArchiveParams, BedrockAgentCreateParams, BedrockAgentListParams,
        BedrockAgentRetrieveParams, BedrockAgentUpdateParams, BetaManagedAgentsBedrockAgent,
        BetaManagedAgentsBedrockAgentListItem,
    },
};

/// The `beta.bedrock.agents.versions` resource.
#[doc(hidden)]
pub mod versions;

/// The `beta.bedrock.agents` resource.
#[derive(Clone, Debug)]
pub struct Agents {
    pub(crate) client: Client,
}

impl Agents {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.bedrock.agents.versions` resource.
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
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::agents::{
    ///         BedrockAgentCreateParams, BetaManagedAgentsBedrockExecutionIdentityParams,
    ///     },
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BedrockAgentCreateParams::builder()
    ///     .name("My First Agent")
    ///     .model("us.anthropic.claude-sonnet-5-5")
    ///     .execution_identity(BetaManagedAgentsBedrockExecutionIdentityParams::aws_role(
    ///         "arn:aws:iam::111122223333:role/ExampleAgentRole",
    ///     ))
    ///     .build();
    /// let managed_agents_bedrock_agent =
    ///     Bedrock::new(client.clone()).agents().create(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<BedrockAgentCreateParams>,
    ) -> Call<BetaManagedAgentsBedrockAgent> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockAgentCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets an agent.
    ///
    /// `GET /v1/agents/{agent_id}`
    ///
    /// Accepts [`BedrockAgentRetrieveParams`], or `agent_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::resources::beta::bedrock::Bedrock;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let managed_agents_bedrock_agent = Bedrock::new(client.clone())
    ///     .agents()
    ///     .retrieve("agent_011CZkYpogX7uDKUyvBTophP")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<BedrockAgentRetrieveParams>,
    ) -> Call<BetaManagedAgentsBedrockAgent> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockAgentRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates an agent.
    ///
    /// `POST /v1/agents/{agent_id}`
    ///
    /// Accepts [`BedrockAgentUpdateParams`], or `agent_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock,
    ///     types::beta::bedrock::agents::BedrockAgentUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BedrockAgentUpdateParams::new("agent_011CZkYpogX7uDKUyvBTophP").name("name");
    /// let managed_agents_bedrock_agent =
    ///     Bedrock::new(client.clone()).agents().update(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<BedrockAgentUpdateParams>,
    ) -> Call<BetaManagedAgentsBedrockAgent> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockAgentUpdateParams>::borrow(&params.into_params()).to_request(),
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
    /// use anthropic::{
    ///     resources::beta::bedrock::Bedrock, types::beta::bedrock::agents::BedrockAgentListParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = Bedrock::new(client.clone())
    ///     .agents()
    ///     .list(BedrockAgentListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<BedrockAgentListParams>,
    ) -> Call<Page<BetaManagedAgentsBedrockAgentListItem>> {
        Call::new_page(
            &self.client,
            Borrow::<BedrockAgentListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Archives an agent.
    ///
    /// `POST /v1/agents/{agent_id}/archive`
    ///
    /// Accepts [`BedrockAgentArchiveParams`], or `agent_id` alone instead of the struct, as in `archive("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::resources::beta::bedrock::Bedrock;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let managed_agents_bedrock_agent = Bedrock::new(client.clone())
    ///     .agents()
    ///     .archive("agent_011CZkYpogX7uDKUyvBTophP")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(
        &self,
        params: impl IntoParams<BedrockAgentArchiveParams>,
    ) -> Call<BetaManagedAgentsBedrockAgent> {
        Call::new_json(
            &self.client,
            Borrow::<BedrockAgentArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
