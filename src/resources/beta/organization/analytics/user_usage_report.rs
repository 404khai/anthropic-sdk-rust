// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::analytics::{
        BetaAnalyticsUsageUsersItem, user_usage_report::UserUsageReportListParams,
    },
};

/// The `beta.organization.analytics.user_usage_report` resource.
///
/// This handle is returned by `client.beta().organization().analytics().user_usage_report()`.
#[derive(Clone, Debug)]
pub struct UserUsageReport {
    pub(crate) client: Client,
}

impl UserUsageReport {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets per-user token usage.
    ///
    /// \[Legacy\] Get per-user token usage across a date range.
    ///
    /// Returns usage per user, ranked by the chosen token metric; `group_by[]` or `bucket_width` splits
    /// a user across several rows. Use this to see which users consume the most tokens. Only usage attributed
    /// to a user account is included, so usage with no user account, such as Code Review usage and Claude
    /// Tag usage in Slack channels, is left out. Claude Tag one-to-one direct messages are included,
    /// with product `claude-tag`, only for members who have connected a Claude account. To see all usage
    /// by product, call `GET /v1/organizations/analytics/usage_report` with `group_by[]=product`. Available
    /// to organizations on a Claude Enterprise plan. Requires an API key with the `read:analytics` scope.
    ///
    /// This endpoint is one of the legacy Claude Enterprise usage and cost reports. For new integrations,
    /// use [`GET /v1/organizations/analytics/usage`](https://platform.claude.com/docs/en/api/beta/organization/analytics/usage/list)
    /// in the Usage and Cost Analytics API instead. To move an existing integration, see [Migrate from
    /// the Claude Enterprise usage and cost reports](https://platform.claude.com/docs/en/manage-claude/usage-cost-analytics-api#migrate-from-enterprise-analytics-reports).
    ///
    /// `GET /v1/organizations/analytics/user_usage_report`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::{
    ///     Timestamp,
    ///     types::beta::organization::analytics::user_usage_report::UserUsageReportListParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = UserUsageReportListParams::builder()
    ///     .starting_at(Timestamp::try_from("2026-09-01T00:00:00Z")?)
    ///     .build();
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .analytics()
    ///     .user_usage_report()
    ///     .list(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<UserUsageReportListParams>,
    ) -> Call<Page<BetaAnalyticsUsageUsersItem>> {
        Call::new_page(
            &self.client,
            Borrow::<UserUsageReportListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::REPORT_PAGE_CURSOR,
        )
    }
}
