// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::bedrock::agents::{
        BetaManagedAgentsBedrockAgentListItem, versions::BedrockVersionListParams,
    },
};

/// The `beta.bedrock.agents.versions` resource.
#[derive(Clone, Debug)]
pub struct Versions {
    pub(crate) client: Client,
}

impl Versions {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists agent versions.
    ///
    /// `GET /v1/agents/{agent_id}/versions`
    ///
    /// Accepts [`BedrockVersionListParams`], or `agent_id` alone instead of the struct, as in `list("…")`.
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
    ///     .agents()
    ///     .versions()
    ///     .list("agent_011CZkYpogX7uDKUyvBTophP")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<BedrockVersionListParams>,
    ) -> Call<Page<BetaManagedAgentsBedrockAgentListItem>> {
        Call::new_page(
            &self.client,
            Borrow::<BedrockVersionListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}
