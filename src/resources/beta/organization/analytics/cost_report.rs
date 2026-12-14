// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::analytics::{
        BetaAnalyticsCostReportTimeBucket, cost_report::CostReportListParams,
    },
};

/// The `beta.organization.analytics.cost_report` resource.
///
/// This handle is returned by `client.beta().organization().analytics().cost_report()`.
#[derive(Clone, Debug)]
pub struct CostReport {
    pub(crate) client: Client,
}

impl CostReport {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets cost over time.
    ///
    /// \[Legacy\] Get cost in USD over time across a date range.
    ///
    /// Returns cost bucketed by minute, hour, or day, optionally broken down by one or more `group_by[]`
    /// dimensions, such as model or cost type. Available to organizations on a Claude Enterprise plan.
    /// Requires an API key with the `read:analytics` scope.
    ///
    /// This endpoint is one of the legacy Claude Enterprise usage and cost reports. For new integrations,
    /// use [`GET /v1/organizations/analytics/cost`](https://platform.claude.com/docs/en/api/beta/organization/analytics/cost/list)
    /// in the Usage and Cost Analytics API instead. To move an existing integration, see [Migrate from
    /// the Claude Enterprise usage and cost reports](https://platform.claude.com/docs/en/manage-claude/usage-cost-analytics-api#migrate-from-enterprise-analytics-reports).
    ///
    /// `GET /v1/organizations/analytics/cost_report`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::{
    ///     Timestamp, types::beta::organization::analytics::cost_report::CostReportListParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CostReportListParams::builder()
    ///     .starting_at(Timestamp::try_from("2026-09-01T00:00:00Z")?)
    ///     .build();
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .analytics()
    ///     .cost_report()
    ///     .list(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<CostReportListParams>,
    ) -> Call<Page<BetaAnalyticsCostReportTimeBucket>> {
        Call::new_page(
            &self.client,
            Borrow::<CostReportListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::REPORT_PAGE_CURSOR,
        )
    }
}
