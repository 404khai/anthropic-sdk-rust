// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::analytics::cost::{BetaAnalyticsCostItem, CostListParams},
};

/// The `beta.organization.analytics.cost` resource.
///
/// This handle is returned by `client.beta().organization().analytics().cost()`.
#[derive(Clone, Debug)]
pub struct Cost {
    pub(crate) client: Client,
}

impl Cost {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets cost in USD across a date range, broken out by dimension.
    ///
    /// Returns one row per combination of the requested `group_by[]` dimensions (and time bucket, when
    /// `time_bucket_width` is set) that has cost in the range, ranked by spend or ordered by time bucket;
    /// every combination is returned across pages. With no `group_by[]` and no `time_bucket_width`, a
    /// single row aggregates the whole range. Includes all cost, whether or not it is attributable to
    /// a seat user. Requires an API key with the `read:analytics` scope, or an Admin API key. This endpoint
    /// is in beta and is not available to organizations with HIPAA readiness enabled: their API requests
    /// return a 400 error. A parent organization's report across its child organizations leaves out
    /// the child organizations that have HIPAA readiness enabled. If the parent has child organizations
    /// and all of them have HIPAA readiness enabled, the request returns a 400 error.
    ///
    /// `GET /v1/organizations/analytics/cost`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::{Timestamp, types::beta::organization::analytics::cost::CostListParams};
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = CostListParams::builder()
    ///     .starting_at(Timestamp::try_from("2026-09-01T00:00:00Z")?)
    ///     .build();
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .analytics()
    ///     .cost()
    ///     .list(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<CostListParams>,
    ) -> Call<Page<BetaAnalyticsCostItem>> {
        Call::new_page(
            &self.client,
            Borrow::<CostListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::REPORT_PAGE_CURSOR,
        )
    }
}
