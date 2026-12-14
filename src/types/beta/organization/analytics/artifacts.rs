// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::marker::PhantomData;

use crate::{
    Date,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::beta::organization::analytics::BetaAnalyticsArtifactGroupBy,
    wire::Wire,
};

/// Parameters for [`Artifacts::list`](crate::resources::beta::organization::analytics::artifacts::Artifacts::list).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ArtifactListParams {
    /// UTC date in YYYY-MM-DD format. The day to get artifact activity for. Data is typically available
    /// with a 1-day lag (varies by query; the error for a too-recent date names the latest available
    /// day) and may be revised by a few percent over the following days. No earlier than 2026-01-01.
    ///
    /// Sent as the `date` query parameter.
    pub date: Date,
    /// Filters as `dimension:value`, e.g. `filter[]=rbac_group_id:{id}`. Repeat the param for OR within
    /// a dimension and across dimensions for AND. Supported dimensions on this endpoint: `artifact_type`,
    /// `is_shared`, `product`, `rbac_group_id`, `user_id`. Value forms: `artifact_type` is a canonical
    /// artifact MIME type (e.g. `text/markdown`) or `other`; `is_shared` is `true` or `false`; `product`
    /// is `chat_cowork_unified`, `chat`, `claude_code`, or `cowork` (the surfaces that create artifacts);
    /// `rbac_group_id` takes the tagged id (`rbac_group_...`, as emitted in responses and by the spend-limits
    /// API) or a bare group UUID, and matches users who held the group at any point during each covered
    /// UTC day (time-of-usage attribution); `user_id` takes a tagged user id (`user_...`), as emitted
    /// in responses. An unsupported dimension returns 400\. At most 100 entries. `chat_cowork_unified`
    /// is accepted as a `product` value only where Chat and Cowork unified is available.
    ///
    /// Sent as the `filter[]` query parameter, once for each item.
    pub filter: Option<Vec<String>>,
    /// Dimensions to break results out by: `product`, `user_id` and/or `rbac_group_id`. The ungrouped
    /// artifact-type cube is finite and returned in full; grouped queries multiply the cube and paginate
    /// via `next_page`. `product` takes the values `chat_cowork_unified`, `chat`, `claude_code`, or `cowork`
    /// (the surfaces that create artifacts). `rbac_group_id` attributes a user to every group they held
    /// at any point during the requested UTC day, so grouped rows are not an exclusive partition. At
    /// most 100 entries.
    ///
    /// Sent as the `group_by[]` query parameter, once for each item.
    pub group_by: Option<Vec<BetaAnalyticsArtifactGroupBy>>,
    /// Maximum rows to return (1-1000, default 100). The ungrouped artifact-type cube is finite and
    /// returned in full; `limit` is the page size only when `group_by[]` multiplies the cube.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Opaque cursor from a previous response's `next_page` field. Only valid with `group_by[]` — the
    /// ungrouped cube is never paginated.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
}

impl ArtifactListParams {
    /// Filters as `dimension:value`, e.g. `filter[]=rbac_group_id:{id}`. Repeat the param for OR within
    /// a dimension and across dimensions for AND. Supported dimensions on this endpoint: `artifact_type`,
    /// `is_shared`, `product`, `rbac_group_id`, `user_id`. Value forms: `artifact_type` is a canonical
    /// artifact MIME type (e.g. `text/markdown`) or `other`; `is_shared` is `true` or `false`; `product`
    /// is `chat_cowork_unified`, `chat`, `claude_code`, or `cowork` (the surfaces that create artifacts);
    /// `rbac_group_id` takes the tagged id (`rbac_group_...`, as emitted in responses and by the spend-limits
    /// API) or a bare group UUID, and matches users who held the group at any point during each covered
    /// UTC day (time-of-usage attribution); `user_id` takes a tagged user id (`user_...`), as emitted
    /// in responses. An unsupported dimension returns 400\. At most 100 entries. `chat_cowork_unified`
    /// is accepted as a `product` value only where Chat and Cowork unified is available.
    #[must_use]
    pub fn filter(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.filter = value.into_option();
        self
    }

    /// Dimensions to break results out by: `product`, `user_id` and/or `rbac_group_id`. The ungrouped
    /// artifact-type cube is finite and returned in full; grouped queries multiply the cube and paginate
    /// via `next_page`. `product` takes the values `chat_cowork_unified`, `chat`, `claude_code`, or `cowork`
    /// (the surfaces that create artifacts). `rbac_group_id` attributes a user to every group they held
    /// at any point during the requested UTC day, so grouped rows are not an exclusive partition. At
    /// most 100 entries.
    #[must_use]
    pub fn group_by(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsArtifactGroupBy>>,
    ) -> Self {
        self.group_by = value.into_option();
        self
    }

    /// Maximum rows to return (1-1000, default 100). The ungrouped artifact-type cube is finite and
    /// returned in full; `limit` is the page size only when `group_by[]` multiplies the cube.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page` field. Only valid with `group_by[]` — the
    /// ungrouped cube is never paginated.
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

    /// Appends to [`group_by`](field@Self::group_by).
    #[must_use]
    pub fn add_group_by(mut self, value: impl Into<BetaAnalyticsArtifactGroupBy>) -> Self {
        self.group_by.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`ArtifactListParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `date`
#[must_use]
pub struct ArtifactListParamsBuilder<_S>(ArtifactListParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum date {}

    impl ArtifactListParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](ArtifactListParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> ArtifactListParamsBuilder<(Unset<date>,)> {
            let blank = Self {
                date: Wire::empty(),
                filter: Wire::empty(),
                group_by: Wire::empty(),
                limit: Wire::empty(),
                page: Wire::empty(),
            };
            ArtifactListParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1> ArtifactListParamsBuilder<(_S1,)> {
    /// Sets [`date`](field@ArtifactListParams::date).
    #[inline]
    pub fn date(mut self, value: impl Into<Date>) -> ArtifactListParamsBuilder<(Set,)> {
        self.0.date = value.into();
        ArtifactListParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> ArtifactListParams
    where
        _S1: IsSet,
    {
        self.0
    }
}

impl<_S> ArtifactListParamsBuilder<_S> {
    /// Filters as `dimension:value`, e.g. `filter[]=rbac_group_id:{id}`. Repeat the param for OR within
    /// a dimension and across dimensions for AND. Supported dimensions on this endpoint: `artifact_type`,
    /// `is_shared`, `product`, `rbac_group_id`, `user_id`. Value forms: `artifact_type` is a canonical
    /// artifact MIME type (e.g. `text/markdown`) or `other`; `is_shared` is `true` or `false`; `product`
    /// is `chat_cowork_unified`, `chat`, `claude_code`, or `cowork` (the surfaces that create artifacts);
    /// `rbac_group_id` takes the tagged id (`rbac_group_...`, as emitted in responses and by the spend-limits
    /// API) or a bare group UUID, and matches users who held the group at any point during each covered
    /// UTC day (time-of-usage attribution); `user_id` takes a tagged user id (`user_...`), as emitted
    /// in responses. An unsupported dimension returns 400\. At most 100 entries. `chat_cowork_unified`
    /// is accepted as a `product` value only where Chat and Cowork unified is available.
    #[inline]
    pub fn filter(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.filter(value);
        self
    }

    /// Dimensions to break results out by: `product`, `user_id` and/or `rbac_group_id`. The ungrouped
    /// artifact-type cube is finite and returned in full; grouped queries multiply the cube and paginate
    /// via `next_page`. `product` takes the values `chat_cowork_unified`, `chat`, `claude_code`, or `cowork`
    /// (the surfaces that create artifacts). `rbac_group_id` attributes a user to every group they held
    /// at any point during the requested UTC day, so grouped rows are not an exclusive partition. At
    /// most 100 entries.
    #[inline]
    pub fn group_by(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsArtifactGroupBy>>,
    ) -> Self {
        self.0 = self.0.group_by(value);
        self
    }

    /// Maximum rows to return (1-1000, default 100). The ungrouped artifact-type cube is finite and
    /// returned in full; `limit` is the page size only when `group_by[]` multiplies the cube.
    #[inline]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.0 = self.0.limit(value);
        self
    }

    /// Opaque cursor from a previous response's `next_page` field. Only valid with `group_by[]` — the
    /// ungrouped cube is never paginated.
    #[inline]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.page(value);
        self
    }

    /// Appends to [`filter`](field@ArtifactListParams::filter).
    #[inline]
    pub fn add_filter(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_filter(value);
        self
    }

    /// Appends to [`group_by`](field@ArtifactListParams::group_by).
    #[inline]
    pub fn add_group_by(mut self, value: impl Into<BetaAnalyticsArtifactGroupBy>) -> Self {
        self.0 = self.0.add_group_by(value);
        self
    }
}

impl<_S> std::clone::Clone for ArtifactListParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ArtifactListParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ArtifactListParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl ArtifactListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.analytics.artifacts.list",
                    "/v1/organizations/analytics/artifacts",
                )
                .query(&["date", "filter", "group_by", "limit", "page"])
            },
            http::Method::GET,
            "/v1/organizations/analytics/artifacts",
        )
        .query("date", &self.date)
        .query("filter", &self.filter)
        .query("group_by", &self.group_by)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .qualifiers(&[("beta", "true")])
    }
}
