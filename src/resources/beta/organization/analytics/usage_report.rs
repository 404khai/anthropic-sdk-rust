// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::analytics::{
        BetaAnalyticsUsageReportTimeBucket, usage_report::UsageReportListParams,
    },
};

/// The `beta.organization.analytics.usage_report` resource.
///
/// This handle is returned by `client.beta().organization().analytics().usage_report()`.
#[derive(Clone, Debug)]
pub struct UsageReport {
    pub(crate) client: Client,
}

impl UsageReport {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets token usage over time.
    ///
    /// \[Legacy\] Get token usage over time across a date range.
    ///
    /// Returns token usage bucketed by minute, hour, or day, optionally broken down by one or more `group_by[]`
    /// dimensions, such as product or model. Available to organizations on a Claude Enterprise plan.
    /// Requires an API key with the `read:analytics` scope.
    ///
    /// This endpoint is one of the legacy Claude Enterprise usage and cost reports. For new integrations,
    /// use [`GET /v1/organizations/analytics/usage`](https://platform.claude.com/docs/en/api/beta/organization/analytics/usage/list)
    /// in the Usage and Cost Analytics API instead. To move an existing integration, see [Migrate from
    /// the Claude Enterprise usage and cost reports](https://platform.claude.com/docs/en/manage-claude/usage-cost-analytics-api#migrate-from-enterprise-analytics-reports).
    ///
    /// `GET /v1/organizations/analytics/usage_report`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::{
    ///     Timestamp, types::beta::organization::analytics::usage_report::UsageReportListParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = UsageReportListParams::builder()
    ///     .starting_at(Timestamp::try_from("2026-09-01T00:00:00Z")?)
    ///     .build();
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .analytics()
    ///     .usage_report()
    ///     .list(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<UsageReportListParams>,
    ) -> Call<Page<BetaAnalyticsUsageReportTimeBucket>> {
        Call::new_page(
            &self.client,
            Borrow::<UsageReportListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::REPORT_PAGE_CURSOR,
        )
    }
}
