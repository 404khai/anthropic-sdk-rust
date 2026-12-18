// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::{
        deployment_runs::BetaManagedAgentsDeploymentRun,
        deployments::{
            BetaManagedAgentsDeployment, DeploymentArchiveParams, DeploymentCreateParams,
            DeploymentListParams, DeploymentPauseParams, DeploymentRetrieveParams,
            DeploymentRunParams, DeploymentUnpauseParams, DeploymentUpdateParams,
        },
    },
};

/// The `beta.deployments` resource.
///
/// This handle is returned by `client.beta().deployments()`.
#[derive(Clone, Debug)]
pub struct Deployments {
    pub(crate) client: Client,
}

impl Deployments {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Creates a deployment.
    ///
    /// `POST /v1/deployments`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::{
    ///     deployments::{BetaManagedAgentsDeploymentInitialEventParams, DeploymentCreateParams},
    ///     sessions::{BetaManagedAgentsAgentParams, events::BetaManagedAgentsUserContentBlock},
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = DeploymentCreateParams::builder()
    ///     .name("Daily order report")
    ///     .agent(BetaManagedAgentsAgentParams::new(
    ///         "agent_011CZkYpogX7uDKUyvBTophP",
    ///     ))
    ///     .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
    ///     .initial_events(
    ///         [BetaManagedAgentsDeploymentInitialEventParams::user_message(
    ///             [BetaManagedAgentsUserContentBlock::text(
    ///                 "Compile yesterday's orders into report.md.",
    ///             )],
    ///         )],
    ///     )
    ///     .build();
    /// let deployment = client.beta().deployments().create(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<DeploymentCreateParams>,
    ) -> Call<BetaManagedAgentsDeployment> {
        Call::new_json(
            &self.client,
            Borrow::<DeploymentCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets a deployment.
    ///
    /// `GET /v1/deployments/{deployment_id}`
    ///
    /// Accepts [`DeploymentRetrieveParams`], or `deployment_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deployment = client
    ///     .beta()
    ///     .deployments()
    ///     .retrieve("depl_011CZkZcDH3vPqd7xnEfwTai")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<DeploymentRetrieveParams>,
    ) -> Call<BetaManagedAgentsDeployment> {
        Call::new_json(
            &self.client,
            Borrow::<DeploymentRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a deployment.
    ///
    /// `POST /v1/deployments/{deployment_id}`
    ///
    /// Accepts [`DeploymentUpdateParams`], or `deployment_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::deployments::DeploymentUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = DeploymentUpdateParams::new("depl_011CZkZcDH3vPqd7xnEfwTai").name("name");
    /// let deployment = client.beta().deployments().update(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<DeploymentUpdateParams>,
    ) -> Call<BetaManagedAgentsDeployment> {
        Call::new_json(
            &self.client,
            Borrow::<DeploymentUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists deployments.
    ///
    /// `GET /v1/deployments`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::deployments::DeploymentListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .deployments()
    ///     .list(DeploymentListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<DeploymentListParams>,
    ) -> Call<Page<BetaManagedAgentsDeployment>> {
        Call::new_page(
            &self.client,
            Borrow::<DeploymentListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Archives a deployment.
    ///
    /// `POST /v1/deployments/{deployment_id}/archive`
    ///
    /// Accepts [`DeploymentArchiveParams`], or `deployment_id` alone instead of the struct, as in `archive("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deployment = client
    ///     .beta()
    ///     .deployments()
    ///     .archive("depl_011CZkZcDH3vPqd7xnEfwTai")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn archive(
        &self,
        params: impl IntoParams<DeploymentArchiveParams>,
    ) -> Call<BetaManagedAgentsDeployment> {
        Call::new_json(
            &self.client,
            Borrow::<DeploymentArchiveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Pauses a deployment.
    ///
    /// `POST /v1/deployments/{deployment_id}/pause`
    ///
    /// Accepts [`DeploymentPauseParams`], or `deployment_id` alone instead of the struct, as in `pause("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deployment = client
    ///     .beta()
    ///     .deployments()
    ///     .pause("depl_011CZkZcDH3vPqd7xnEfwTai")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn pause(
        &self,
        params: impl IntoParams<DeploymentPauseParams>,
    ) -> Call<BetaManagedAgentsDeployment> {
        Call::new_json(
            &self.client,
            Borrow::<DeploymentPauseParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Runs a deployment now.
    ///
    /// `POST /v1/deployments/{deployment_id}/run`
    ///
    /// Accepts [`DeploymentRunParams`], or `deployment_id` alone instead of the struct, as in `run("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deployment_run = client
    ///     .beta()
    ///     .deployments()
    ///     .run("depl_011CZkZcDH3vPqd7xnEfwTai")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn run(
        &self,
        params: impl IntoParams<DeploymentRunParams>,
    ) -> Call<BetaManagedAgentsDeploymentRun> {
        Call::new_json(
            &self.client,
            Borrow::<DeploymentRunParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Unpauses a deployment.
    ///
    /// `POST /v1/deployments/{deployment_id}/unpause`
    ///
    /// Accepts [`DeploymentUnpauseParams`], or `deployment_id` alone instead of the struct, as in `unpause("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deployment = client
    ///     .beta()
    ///     .deployments()
    ///     .unpause("depl_011CZkZcDH3vPqd7xnEfwTai")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn unpause(
        &self,
        params: impl IntoParams<DeploymentUnpauseParams>,
    ) -> Call<BetaManagedAgentsDeployment> {
        Call::new_json(
            &self.client,
            Borrow::<DeploymentUnpauseParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
