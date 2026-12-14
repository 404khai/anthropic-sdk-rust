// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::analytics::usage::{BetaAnalyticsUsageItem, UsageListParams},
};

/// The `beta.organization.analytics.usage` resource.
///
/// This handle is returned by `client.beta().organization().analytics().usage()`.
#[derive(Clone, Debug)]
pub struct Usage {
    pub(crate) client: Client,
}

impl Usage {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets token usage across a date range, broken out by dimension.
    ///
    /// Returns one row per combination of the requested `group_by[]` dimensions (and time bucket, when
    /// `time_bucket_width` is set) that has usage in the range, ranked by the `order_by` metric or ordered
    /// by time bucket; every combination is returned across pages. With no `group_by[]` and no `time_bucket_width`,
    /// a single row aggregates the whole range. Includes all usage, whether or not it is attributable
    /// to a seat user. Requires an API key with the `read:analytics` scope, or an Admin API key. This
    /// endpoint is in beta and is not available to organizations with HIPAA readiness enabled: their
    /// API requests return a 400 error. A parent organization's report across its child organizations
    /// leaves out the child organizations that have HIPAA readiness enabled. If the parent has child
    /// organizations and all of them have HIPAA readiness enabled, the request returns a 400 error.
    ///
    /// `GET /v1/organizations/analytics/usage`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::{Timestamp, types::beta::organization::analytics::usage::UsageListParams};
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = UsageListParams::builder()
    ///     .starting_at(Timestamp::try_from("2026-09-01T00:00:00Z")?)
    ///     .build();
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .analytics()
    ///     .usage()
    ///     .list(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<UsageListParams>,
    ) -> Call<Page<BetaAnalyticsUsageItem>> {
        Call::new_page(
            &self.client,
            Borrow::<UsageListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::REPORT_PAGE_CURSOR,
        )
    }
}
