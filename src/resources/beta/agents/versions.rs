// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::agents::{BetaManagedAgentsAgent, versions::VersionListParams},
};

/// The `beta.agents.versions` resource.
///
/// This handle is returned by `client.beta().agents().versions()`.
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
    /// Accepts [`VersionListParams`], or `agent_id` alone instead of the struct, as in `list("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .agents()
    ///     .versions()
    ///     .list("agent_011CZkYpogX7uDKUyvBTophP")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<VersionListParams>,
    ) -> Call<Page<BetaManagedAgentsAgent>> {
        Call::new_page(
            &self.client,
            Borrow::<VersionListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}
