// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::analytics::{
        BetaAnalyticsSingleDayActivitySummary, summaries::SummaryListParams,
    },
};

/// The `beta.organization.analytics.summaries` resource.
///
/// This handle is returned by `client.beta().organization().analytics().summaries()`.
#[derive(Clone, Debug)]
pub struct Summaries {
    pub(crate) client: Client,
}

impl Summaries {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets organization-wide activity summaries for a date range.
    ///
    /// Returns one entry per day from `starting_date` (inclusive) to `ending_date` (exclusive) in `data`,
    /// the same `data` / `next_page` envelope as the other analytics list endpoints; the series is currently
    /// returned in full, so `next_page` is always null. Data is typically available with a 1-day lag
    /// and may be revised by a few percent over the following days: when `ending_date` is omitted it
    /// defaults to the most recent available day \+ 1, so the last entry covers the most recent available
    /// day. The series can be scoped to an RBAC group via `filter[]=rbac_group_id:{id}`. Available to
    /// organizations on a Claude Enterprise plan. Requires an API key with the `read:analytics` scope.
    ///
    /// `GET /v1/organizations/analytics/summaries`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::{Date, types::beta::organization::analytics::summaries::SummaryListParams};
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = SummaryListParams::builder()
    ///     .starting_date(Date::try_from("2026-09-01")?)
    ///     .build();
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .analytics()
    ///     .summaries()
    ///     .list(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<SummaryListParams>,
    ) -> Call<Page<BetaAnalyticsSingleDayActivitySummary>> {
        Call::new_page(
            &self.client,
            Borrow::<SummaryListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}
