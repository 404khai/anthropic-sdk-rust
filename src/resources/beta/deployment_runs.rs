// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::deployment_runs::{
        BetaManagedAgentsDeploymentRun, DeploymentRunListParams, DeploymentRunRetrieveParams,
    },
};

/// The `beta.deployment_runs` resource.
///
/// This handle is returned by `client.beta().deployment_runs()`.
#[derive(Clone, Debug)]
pub struct DeploymentRuns {
    pub(crate) client: Client,
}

impl DeploymentRuns {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets a deployment run.
    ///
    /// `GET /v1/deployment_runs/{deployment_run_id}`
    ///
    /// Accepts [`DeploymentRunRetrieveParams`], or `deployment_run_id` alone instead of the struct, as
    /// in `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deployment_run = client
    ///     .beta()
    ///     .deployment_runs()
    ///     .retrieve("deployment_run_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<DeploymentRunRetrieveParams>,
    ) -> Call<BetaManagedAgentsDeploymentRun> {
        Call::new_json(
            &self.client,
            Borrow::<DeploymentRunRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists deployment runs.
    ///
    /// `GET /v1/deployment_runs`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::deployment_runs::DeploymentRunListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .deployment_runs()
    ///     .list(DeploymentRunListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<DeploymentRunListParams>,
    ) -> Call<Page<BetaManagedAgentsDeploymentRun>> {
        Call::new_page(
            &self.client,
            Borrow::<DeploymentRunListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}
