// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    dispatch::RequestParts, types::beta::organization::spend_limits::BetaSpendLimitPeriod,
};

/// Parameters for [`Effective::list`](crate::resources::beta::organization::spend_limits::effective::Effective::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct EffectiveListParams {
    /// Maximum number of members per page. A member's period rows never split across pages, so a page
    /// may carry more rows than this. Defaults to `20`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Opaque cursor from a previous response's `next_page` field.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Restrict the report to these limit periods. Omit to return one row per period each member resolves
    /// a spend limit for.
    ///
    /// Sent as the `period[]` query parameter, once for each item.
    pub period: Option<Vec<BetaSpendLimitPeriod>>,
    /// Restrict the report to these members, by tagged user ID (`user_...`). At most 100 entries.
    ///
    /// Sent as the `user_ids[]` query parameter, once for each item.
    pub user_ids: Option<Vec<String>>,
}

impl EffectiveListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Maximum number of members per page. A member's period rows never split across pages, so a page
    /// may carry more rows than this. Defaults to `20`.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page` field.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Restrict the report to these limit periods. Omit to return one row per period each member resolves
    /// a spend limit for.
    #[must_use]
    pub fn period(mut self, value: impl crate::IntoOption<Vec<BetaSpendLimitPeriod>>) -> Self {
        self.period = value.into_option();
        self
    }

    /// Restrict the report to these members, by tagged user ID (`user_...`). At most 100 entries.
    #[must_use]
    pub fn user_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.user_ids = value.into_option();
        self
    }

    /// Appends to [`period`](field@Self::period).
    #[must_use]
    pub fn add_period(mut self, value: impl Into<BetaSpendLimitPeriod>) -> Self {
        self.period.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`user_ids`](field@Self::user_ids).
    #[must_use]
    pub fn add_user_id(mut self, value: impl Into<String>) -> Self {
        self.user_ids.get_or_insert_default().push(value.into());
        self
    }
}

impl EffectiveListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.spend_limits.effective.list",
                    "/v1/organizations/spend_limits/effective",
                )
                .query(&["limit", "page", "period", "user_ids"])
            },
            http::Method::GET,
            "/v1/organizations/spend_limits/effective",
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .query("period", &self.period)
        .query("user_ids", &self.user_ids)
        .qualifiers(&[("beta", "true")])
    }
}
