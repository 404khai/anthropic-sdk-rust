// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::marker::PhantomData;

use crate::{
    Date,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    wire::Wire,
};

/// Parameters for [`Summaries::list`](crate::resources::beta::organization::analytics::summaries::Summaries::list).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SummaryListParams {
    /// UTC date in YYYY-MM-DD format. Start of the date range (inclusive). Data is typically available
    /// with a 1-day lag (varies by query; the error for a too-recent date names the latest available
    /// day) and may be revised by a few percent over the following days. No earlier than 2026-01-01.
    ///
    /// Sent as the `starting_date` query parameter.
    pub starting_date: Date,
    /// UTC date in YYYY-MM-DD format. End of the date range (exclusive). Data is typically available
    /// with a 1-day lag, so this can be at most today — which is also the default when omitted, making
    /// the last entry cover the most recent available day. Data may be revised by a few percent over
    /// the following days. The range may span at most 366 days.
    ///
    /// Sent as the `ending_date` query parameter.
    pub ending_date: Option<Date>,
    /// Filters as `dimension:value`. Only `rbac_group_id` is supported (e.g. `filter[]=rbac_group_id:{id}`);
    /// repeat the param to OR across groups. Scopes the whole day series to members of the matching
    /// group(s), re-aggregated from member-level activity — org-wide seat/invite fields and the adoption
    /// rates derived from them are null on scoped rows. `rbac_group_id` accepts the tagged id (`rbac_group_...`,
    /// as emitted in responses and by the spend-limits API) or a bare group UUID, and matches users
    /// who held the group at any point during each UTC day (time-of-usage attribution). At most 100 entries.
    ///
    /// Sent as the `filter[]` query parameter, once for each item.
    pub filter: Option<Vec<String>>,
    /// Number of results per page (1-1000, default 100). The day series (at most 366 entries) is currently
    /// returned in full in a single page, so `limit` does not yet shorten it.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Opaque cursor from a previous response's `next_page` field. `next_page` is currently always null,
    /// so there is never a cursor to send.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
}

impl SummaryListParams {
    /// UTC date in YYYY-MM-DD format. End of the date range (exclusive). Data is typically available
    /// with a 1-day lag, so this can be at most today — which is also the default when omitted, making
    /// the last entry cover the most recent available day. Data may be revised by a few percent over
    /// the following days. The range may span at most 366 days.
    #[must_use]
    pub fn ending_date(mut self, value: impl crate::IntoOption<Date>) -> Self {
        self.ending_date = value.into_option();
        self
    }

    /// Filters as `dimension:value`. Only `rbac_group_id` is supported (e.g. `filter[]=rbac_group_id:{id}`);
    /// repeat the param to OR across groups. Scopes the whole day series to members of the matching
    /// group(s), re-aggregated from member-level activity — org-wide seat/invite fields and the adoption
    /// rates derived from them are null on scoped rows. `rbac_group_id` accepts the tagged id (`rbac_group_...`,
    /// as emitted in responses and by the spend-limits API) or a bare group UUID, and matches users
    /// who held the group at any point during each UTC day (time-of-usage attribution). At most 100 entries.
    #[must_use]
    pub fn filter(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.filter = value.into_option();
        self
    }

    /// Number of results per page (1-1000, default 100). The day series (at most 366 entries) is currently
    /// returned in full in a single page, so `limit` does not yet shorten it.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page` field. `next_page` is currently always null,
    /// so there is never a cursor to send.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Appends to [`filter`](field@Self::filter).
    #[must_use]
    pub fn add_filter(mut self, value: impl Into<String>) -> Self {
        self.filter.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`SummaryListParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `starting_date`
#[must_use]
pub struct SummaryListParamsBuilder<_S>(SummaryListParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum starting_date {}

    impl SummaryListParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](SummaryListParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> SummaryListParamsBuilder<(Unset<starting_date>,)> {
            let blank = Self {
                starting_date: Wire::empty(),
                ending_date: Wire::empty(),
                filter: Wire::empty(),
                limit: Wire::empty(),
                page: Wire::empty(),
            };
            SummaryListParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1> SummaryListParamsBuilder<(_S1,)> {
    /// Sets [`starting_date`](field@SummaryListParams::starting_date).
    #[inline]
    pub fn starting_date(mut self, value: impl Into<Date>) -> SummaryListParamsBuilder<(Set,)> {
        self.0.starting_date = value.into();
        SummaryListParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> SummaryListParams
    where
        _S1: IsSet,
    {
        self.0
    }
}

impl<_S> SummaryListParamsBuilder<_S> {
    /// UTC date in YYYY-MM-DD format. End of the date range (exclusive). Data is typically available
    /// with a 1-day lag, so this can be at most today — which is also the default when omitted, making
    /// the last entry cover the most recent available day. Data may be revised by a few percent over
    /// the following days. The range may span at most 366 days.
    #[inline]
    pub fn ending_date(mut self, value: impl crate::IntoOption<Date>) -> Self {
        self.0 = self.0.ending_date(value);
        self
    }

    /// Filters as `dimension:value`. Only `rbac_group_id` is supported (e.g. `filter[]=rbac_group_id:{id}`);
    /// repeat the param to OR across groups. Scopes the whole day series to members of the matching
    /// group(s), re-aggregated from member-level activity — org-wide seat/invite fields and the adoption
    /// rates derived from them are null on scoped rows. `rbac_group_id` accepts the tagged id (`rbac_group_...`,
    /// as emitted in responses and by the spend-limits API) or a bare group UUID, and matches users
    /// who held the group at any point during each UTC day (time-of-usage attribution). At most 100 entries.
    #[inline]
    pub fn filter(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.filter(value);
        self
    }

    /// Number of results per page (1-1000, default 100). The day series (at most 366 entries) is currently
    /// returned in full in a single page, so `limit` does not yet shorten it.
    #[inline]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.0 = self.0.limit(value);
        self
    }

    /// Opaque cursor from a previous response's `next_page` field. `next_page` is currently always null,
    /// so there is never a cursor to send.
    #[inline]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.page(value);
        self
    }

    /// Appends to [`filter`](field@SummaryListParams::filter).
    #[inline]
    pub fn add_filter(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_filter(value);
        self
    }
}

impl<_S> std::clone::Clone for SummaryListParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for SummaryListParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("SummaryListParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl SummaryListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.analytics.summaries.list",
                    "/v1/organizations/analytics/summaries",
                )
                .query(&[
                    "ending_date",
                    "filter",
                    "limit",
                    "page",
                    "starting_date",
                ])
            },
            http::Method::GET,
            "/v1/organizations/analytics/summaries",
        )
        .query("starting_date", &self.starting_date)
        .query("ending_date", &self.ending_date)
        .query("filter", &self.filter)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .qualifiers(&[("beta", "true")])
    }
}
