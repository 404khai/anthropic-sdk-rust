// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::environments::work::{
        BetaSelfHostedWork, BetaSelfHostedWorkHeartbeatResponse, BetaSelfHostedWorkQueueStats,
        WorkAckParams, WorkHeartbeatParams, WorkListParams, WorkPollParams, WorkRetrieveParams,
        WorkStatsParams, WorkStopParams, WorkUpdateParams,
    },
};

/// The `beta.environments.work` resource.
///
/// This handle is returned by `client.beta().environments().work()`.
#[derive(Clone, Debug)]
pub struct Work {
    pub(crate) client: Client,
}

impl Work {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Retrieves detailed information about a specific work item.
    ///
    /// This endpoint accepts a Claude API key. It rejects the environment key and the work item's `secret`.
    /// On [Claude Platform on AWS](https://platform.claude.com/docs/en/build-with-claude/claude-platform-on-aws)
    /// or [Claude Models on Google Cloud (Anthropic managed)](https://platform.claude.com/docs/en/build-with-claude/claude-models-on-google-cloud/anthropic-managed),
    /// use that platform's credentials instead.
    ///
    /// `GET /v1/environments/{environment_id}/work/{work_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::environments::work::WorkRetrieveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = WorkRetrieveParams::builder()
    ///     .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
    ///     .work_id("work_id")
    ///     .build();
    /// let self_hosted_work = client.beta().environments().work().retrieve(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<WorkRetrieveParams>,
    ) -> Call<BetaSelfHostedWork> {
        Call::new_json(
            &self.client,
            Borrow::<WorkRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates work item metadata with merge semantics.
    ///
    /// This endpoint accepts a Claude API key. It rejects the environment key and the work item's `secret`.
    /// On [Claude Platform on AWS](https://platform.claude.com/docs/en/build-with-claude/claude-platform-on-aws)
    /// or [Claude Models on Google Cloud (Anthropic managed)](https://platform.claude.com/docs/en/build-with-claude/claude-models-on-google-cloud/anthropic-managed),
    /// use that platform's credentials instead.
    ///
    /// `POST /v1/environments/{environment_id}/work/{work_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::environments::work::WorkUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = WorkUpdateParams::builder()
    ///     .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
    ///     .work_id("work_id")
    ///     .metadata([("foo".to_string(), Some("string".to_string()))])
    ///     .build();
    /// let self_hosted_work = client.beta().environments().work().update(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(&self, params: impl IntoParams<WorkUpdateParams>) -> Call<BetaSelfHostedWork> {
        Call::new_json(
            &self.client,
            Borrow::<WorkUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists work items in an environment.
    ///
    /// This endpoint accepts the environment key as a bearer token. It rejects a Claude API key. On [Claude
    /// Platform on AWS](https://platform.claude.com/docs/en/build-with-claude/claude-platform-on-aws)
    /// or [Claude Models on Google Cloud (Anthropic managed)](https://platform.claude.com/docs/en/build-with-claude/claude-models-on-google-cloud/anthropic-managed),
    /// use that platform's credentials instead.
    ///
    /// `GET /v1/environments/{environment_id}/work`
    ///
    /// Accepts [`WorkListParams`], or `environment_id` alone instead of the struct, as in `list("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .environments()
    ///     .work()
    ///     .list("env_011CZkZ9X2dpNyB7HsEFoRfW")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<WorkListParams>) -> Call<Page<BetaSelfHostedWork>> {
        Call::new_page(
            &self.client,
            Borrow::<WorkListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Acknowledges work.
    ///
    /// Note: these endpoints are called automatically by the pre-built environment worker provided in
    /// the SDKs and CLI, for orchestrating sessions with self-hosted sandbox environments. They are
    /// included here as a reference; you do not need to invoke them directly.
    ///
    /// Acknowledge receipt of a work item, transitioning it from 'queued' to 'starting' and removing
    /// it from the queue.
    ///
    /// `POST /v1/environments/{environment_id}/work/{work_id}/ack`
    ///
    /// ```no_run
    /// use anthropic::types::beta::environments::work::WorkAckParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = WorkAckParams::builder()
    ///     .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
    ///     .work_id("work_id")
    ///     .build();
    /// let self_hosted_work = client.beta().environments().work().ack(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn ack(&self, params: impl IntoParams<WorkAckParams>) -> Call<BetaSelfHostedWork> {
        Call::new_json(
            &self.client,
            Borrow::<WorkAckParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Records a heartbeat.
    ///
    /// Note: these endpoints are called automatically by the pre-built environment worker provided in
    /// the SDKs and CLI, for orchestrating sessions with self-hosted sandbox environments. They are
    /// included here as a reference; you do not need to invoke them directly.
    ///
    /// Record a heartbeat for a work item to maintain the lease.
    ///
    /// `POST /v1/environments/{environment_id}/work/{work_id}/heartbeat`
    ///
    /// ```no_run
    /// use anthropic::types::beta::environments::work::WorkHeartbeatParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = WorkHeartbeatParams::builder()
    ///     .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
    ///     .work_id("work_id")
    ///     .build();
    /// let self_hosted_work_heartbeat_response = client
    ///     .beta()
    ///     .environments()
    ///     .work()
    ///     .heartbeat(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn heartbeat(
        &self,
        params: impl IntoParams<WorkHeartbeatParams>,
    ) -> Call<BetaSelfHostedWorkHeartbeatResponse> {
        Call::new_json(
            &self.client,
            Borrow::<WorkHeartbeatParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Polls for work.
    ///
    /// Note: these endpoints are called automatically by the pre-built environment worker provided in
    /// the SDKs and CLI, for orchestrating sessions with self-hosted sandbox environments. They are
    /// included here as a reference; you do not need to invoke them directly.
    ///
    /// Long poll for work items in the queue.
    ///
    /// `GET /v1/environments/{environment_id}/work/poll`
    ///
    /// Accepts [`WorkPollParams`], or `environment_id` alone instead of the struct, as in `poll("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns `None` if the response body is empty or JSON `null`.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let self_hosted_work = client
    ///     .beta()
    ///     .environments()
    ///     .work()
    ///     .poll("env_011CZkZ9X2dpNyB7HsEFoRfW")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn poll(
        &self,
        params: impl IntoParams<WorkPollParams>,
    ) -> Call<Option<BetaSelfHostedWork>> {
        Call::new_json(
            &self.client,
            Borrow::<WorkPollParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets statistics about the work queue for an environment.
    ///
    /// `GET /v1/environments/{environment_id}/work/stats`
    ///
    /// Accepts [`WorkStatsParams`], or `environment_id` alone instead of the struct, as in `stats("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let self_hosted_work_queue_stats = client
    ///     .beta()
    ///     .environments()
    ///     .work()
    ///     .stats("env_011CZkZ9X2dpNyB7HsEFoRfW")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn stats(
        &self,
        params: impl IntoParams<WorkStatsParams>,
    ) -> Call<BetaSelfHostedWorkQueueStats> {
        Call::new_json(
            &self.client,
            Borrow::<WorkStatsParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Stops a work item, initiating graceful or forced shutdown.
    ///
    /// `POST /v1/environments/{environment_id}/work/{work_id}/stop`
    ///
    /// ```no_run
    /// use anthropic::types::beta::environments::work::WorkStopParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = WorkStopParams::builder()
    ///     .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
    ///     .work_id("work_id")
    ///     .build();
    /// let self_hosted_work = client.beta().environments().work().stop(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn stop(&self, params: impl IntoParams<WorkStopParams>) -> Call<BetaSelfHostedWork> {
        Call::new_json(
            &self.client,
            Borrow::<WorkStopParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
