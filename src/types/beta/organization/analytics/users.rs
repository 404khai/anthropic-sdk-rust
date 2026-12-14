// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    Date,
    dispatch::RequestParts,
    types::beta::organization::analytics::{BetaAnalyticsOrder, BetaAnalyticsUserGroupBy},
};

/// Parameters for [`Users::list`](crate::resources::beta::organization::analytics::users::Users::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct UserListParams {
    /// UTC date in YYYY-MM-DD format. The day to get user activity for. Data is typically available
    /// with a 1-day lag (varies by query; the error for a too-recent date names the latest available
    /// day) and may be revised by a few percent over the following days. No earlier than 2026-01-01.
    ///
    /// Sent as the `date` query parameter.
    pub date: Option<Date>,
    /// UTC date in YYYY-MM-DD format. End of the date range (exclusive); only valid with `starting_date`.
    /// Data is typically available with a 1-day lag (varies by query; the error for a too-recent date
    /// names the latest available day), so this can be at most today — which is also the default when
    /// omitted, resolved once when the first page is served and reused for the rest of the pagination
    /// sequence. At most 366 days after `starting_date`.
    ///
    /// Sent as the `ending_date` query parameter.
    pub ending_date: Option<Date>,
    /// Filters as `dimension:value`, e.g. `filter[]=rbac_group_id:{id}`. Repeat the param for OR within
    /// a dimension and across dimensions for AND. Supported dimensions on this endpoint: `project_id`,
    /// `rbac_group_id`, `user_id`. Value forms: `project_id` takes a tagged project id (`claude_proj_...`);
    /// `rbac_group_id` takes the tagged id (`rbac_group_...`, as emitted in responses and by the spend-limits
    /// API) or a bare group UUID, and matches users who held the group at any point during each covered
    /// UTC day (time-of-usage attribution); `user_id` takes a tagged user id (`user_...`), as emitted
    /// in responses. An unsupported dimension returns 400\. At most 100 entries. A `project_id` filter
    /// limits each member's row to their claude.ai chat activity in that project and cannot be combined
    /// with `group_by[]` or an `rbac_group_id` filter. On these rows, every count in `chat_cowork_unified_metrics.sessions`
    /// is 0, because sessions are not measured per project. On any day a member sent a chat message
    /// in Chat and Cowork unified, all of that member's project activity for the day is counted in `chat_cowork_unified_metrics.chat`
    /// instead of `chat_metrics`.
    ///
    /// Sent as the `filter[]` query parameter, once for each item.
    pub filter: Option<Vec<String>>,
    /// Dimensions to break results out by (e.g. `group_by[]=rbac_group_id`). Supported on this endpoint:
    /// `rbac_group_id`. Rows are already per-member, so the one supported grouping aggregates them per
    /// RBAC group instead. Grouped rows carry the requested dimension values as additional fields and
    /// paginate like ungrouped responses via `next_page`; an unsupported dimension returns 400\. `rbac_group_id`
    /// attributes a user to every group they held at any point during each covered UTC day, so grouped
    /// rows are not an exclusive partition and can sum above org-level totals. At most 100 entries.
    ///
    /// Sent as the `group_by[]` query parameter, once for each item.
    pub group_by: Option<Vec<BetaAnalyticsUserGroupBy>>,
    /// Number of results per page (1-1000, default 100).
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Sort direction: `asc` or `desc`. Defaults to `asc` for the endpoint's sort column and to `desc`
    /// when `order_by` names a metric (a top-N ranking). Applies to `order_by`, or to the endpoint's
    /// default sort field when `order_by` is omitted.
    ///
    /// Sent as the `order` query parameter.
    pub order: Option<BetaAnalyticsOrder>,
    /// Sort field. Supported on this endpoint: `email_address`, `chat_cowork_unified_metrics.chat.message_count`,
    /// `chat_cowork_unified_metrics.sessions.action_count`, `chat_cowork_unified_metrics.sessions.artifacts_created_count`,
    /// `chat_cowork_unified_metrics.sessions.file_edit_count`, `chat_cowork_unified_metrics.sessions.message_count`,
    /// `chat_metrics.distinct_skills_used_count`, `chat_metrics.message_count`, `claude_code_metrics.core_metrics.artifacts_created_count`,
    /// `claude_code_metrics.core_metrics.commit_count`, `claude_code_metrics.core_metrics.distinct_session_count`,
    /// `claude_code_metrics.core_metrics.lines_of_code.added_count`, `claude_code_metrics.core_metrics.lines_of_code.removed_count`,
    /// `claude_code_metrics.core_metrics.pull_request_count`, `cowork_metrics.action_count`, `cowork_metrics.artifacts_created_count`,
    /// `cowork_metrics.distinct_connectors_used_count`, `cowork_metrics.distinct_plugins_used_count`,
    /// `cowork_metrics.distinct_session_count`, `cowork_metrics.file_edit_count`, `cowork_metrics.message_count`,
    /// `design_metrics.distinct_projects_used_count`, `design_metrics.distinct_session_count`, `design_metrics.message_count`,
    /// `last_activity_date`, `office_metrics.excel.distinct_session_count`, `office_metrics.excel.message_count`,
    /// `office_metrics.outlook.distinct_session_count`, `office_metrics.outlook.message_count`, `office_metrics.powerpoint.distinct_session_count`,
    /// `office_metrics.powerpoint.message_count`, `office_metrics.word.distinct_session_count`, `office_metrics.word.message_count`,
    /// `web_search_count`. An unsupported value returns 400\. The default is `email_address`. Sending
    /// it, or `order` without `order_by`, returns 400 if the request also has `group_by[]`. `last_activity_date`
    /// can be used only with `starting_date`. The `chat_cowork_unified_metrics` values can be used only
    /// where Chat and Cowork unified is available. With a `project_id` filter, the only metrics supported
    /// are `chat_metrics.message_count`, `chat_cowork_unified_metrics.chat.message_count`, and `last_activity_date`.
    ///
    /// Sent as the `order_by` query parameter.
    pub order_by: Option<String>,
    /// Opaque cursor from a previous response's `next_page` field.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// UTC date in YYYY-MM-DD format. Start of a date range (inclusive). Enables rollup mode: one row
    /// per entity aggregated over the whole range — addable counters are summed across days, and a distinct
    /// count is never summed where summing could double-count (a field's range value is recomputed exactly
    /// over the window, approximate with typical error under 2%, null, or — for the creation-event counts,
    /// whose per-day values cannot overlap — a per-day sum that is itself exact; each field's own description
    /// says which). Use either `date` or `starting_date`, not both. Data is typically available with
    /// a 1-day lag (varies by query; the error for a too-recent date names the latest available day)
    /// and may be revised by a few percent over the following days. No earlier than 2026-01-01.
    ///
    /// Sent as the `starting_date` query parameter.
    pub starting_date: Option<Date>,
}

impl UserListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// UTC date in YYYY-MM-DD format. The day to get user activity for. Data is typically available
    /// with a 1-day lag (varies by query; the error for a too-recent date names the latest available
    /// day) and may be revised by a few percent over the following days. No earlier than 2026-01-01.
    #[must_use]
    pub fn date(mut self, value: impl crate::IntoOption<Date>) -> Self {
        self.date = value.into_option();
        self
    }

    /// UTC date in YYYY-MM-DD format. End of the date range (exclusive); only valid with `starting_date`.
    /// Data is typically available with a 1-day lag (varies by query; the error for a too-recent date
    /// names the latest available day), so this can be at most today — which is also the default when
    /// omitted, resolved once when the first page is served and reused for the rest of the pagination
    /// sequence. At most 366 days after `starting_date`.
    #[must_use]
    pub fn ending_date(mut self, value: impl crate::IntoOption<Date>) -> Self {
        self.ending_date = value.into_option();
        self
    }

    /// Filters as `dimension:value`, e.g. `filter[]=rbac_group_id:{id}`. Repeat the param for OR within
    /// a dimension and across dimensions for AND. Supported dimensions on this endpoint: `project_id`,
    /// `rbac_group_id`, `user_id`. Value forms: `project_id` takes a tagged project id (`claude_proj_...`);
    /// `rbac_group_id` takes the tagged id (`rbac_group_...`, as emitted in responses and by the spend-limits
    /// API) or a bare group UUID, and matches users who held the group at any point during each covered
    /// UTC day (time-of-usage attribution); `user_id` takes a tagged user id (`user_...`), as emitted
    /// in responses. An unsupported dimension returns 400\. At most 100 entries. A `project_id` filter
    /// limits each member's row to their claude.ai chat activity in that project and cannot be combined
    /// with `group_by[]` or an `rbac_group_id` filter. On these rows, every count in `chat_cowork_unified_metrics.sessions`
    /// is 0, because sessions are not measured per project. On any day a member sent a chat message
    /// in Chat and Cowork unified, all of that member's project activity for the day is counted in `chat_cowork_unified_metrics.chat`
    /// instead of `chat_metrics`.
    #[must_use]
    pub fn filter(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.filter = value.into_option();
        self
    }

    /// Dimensions to break results out by (e.g. `group_by[]=rbac_group_id`). Supported on this endpoint:
    /// `rbac_group_id`. Rows are already per-member, so the one supported grouping aggregates them per
    /// RBAC group instead. Grouped rows carry the requested dimension values as additional fields and
    /// paginate like ungrouped responses via `next_page`; an unsupported dimension returns 400\. `rbac_group_id`
    /// attributes a user to every group they held at any point during each covered UTC day, so grouped
    /// rows are not an exclusive partition and can sum above org-level totals. At most 100 entries.
    #[must_use]
    pub fn group_by(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsUserGroupBy>>,
    ) -> Self {
        self.group_by = value.into_option();
        self
    }

    /// Number of results per page (1-1000, default 100).
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Sort direction: `asc` or `desc`. Defaults to `asc` for the endpoint's sort column and to `desc`
    /// when `order_by` names a metric (a top-N ranking). Applies to `order_by`, or to the endpoint's
    /// default sort field when `order_by` is omitted.
    #[must_use]
    pub fn order(mut self, value: impl crate::IntoOption<BetaAnalyticsOrder>) -> Self {
        self.order = value.into_option();
        self
    }

    /// Sort field. Supported on this endpoint: `email_address`, `chat_cowork_unified_metrics.chat.message_count`,
    /// `chat_cowork_unified_metrics.sessions.action_count`, `chat_cowork_unified_metrics.sessions.artifacts_created_count`,
    /// `chat_cowork_unified_metrics.sessions.file_edit_count`, `chat_cowork_unified_metrics.sessions.message_count`,
    /// `chat_metrics.distinct_skills_used_count`, `chat_metrics.message_count`, `claude_code_metrics.core_metrics.artifacts_created_count`,
    /// `claude_code_metrics.core_metrics.commit_count`, `claude_code_metrics.core_metrics.distinct_session_count`,
    /// `claude_code_metrics.core_metrics.lines_of_code.added_count`, `claude_code_metrics.core_metrics.lines_of_code.removed_count`,
    /// `claude_code_metrics.core_metrics.pull_request_count`, `cowork_metrics.action_count`, `cowork_metrics.artifacts_created_count`,
    /// `cowork_metrics.distinct_connectors_used_count`, `cowork_metrics.distinct_plugins_used_count`,
    /// `cowork_metrics.distinct_session_count`, `cowork_metrics.file_edit_count`, `cowork_metrics.message_count`,
    /// `design_metrics.distinct_projects_used_count`, `design_metrics.distinct_session_count`, `design_metrics.message_count`,
    /// `last_activity_date`, `office_metrics.excel.distinct_session_count`, `office_metrics.excel.message_count`,
    /// `office_metrics.outlook.distinct_session_count`, `office_metrics.outlook.message_count`, `office_metrics.powerpoint.distinct_session_count`,
    /// `office_metrics.powerpoint.message_count`, `office_metrics.word.distinct_session_count`, `office_metrics.word.message_count`,
    /// `web_search_count`. An unsupported value returns 400\. The default is `email_address`. Sending
    /// it, or `order` without `order_by`, returns 400 if the request also has `group_by[]`. `last_activity_date`
    /// can be used only with `starting_date`. The `chat_cowork_unified_metrics` values can be used only
    /// where Chat and Cowork unified is available. With a `project_id` filter, the only metrics supported
    /// are `chat_metrics.message_count`, `chat_cowork_unified_metrics.chat.message_count`, and `last_activity_date`.
    #[must_use]
    pub fn order_by(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.order_by = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page` field.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// UTC date in YYYY-MM-DD format. Start of a date range (inclusive). Enables rollup mode: one row
    /// per entity aggregated over the whole range — addable counters are summed across days, and a distinct
    /// count is never summed where summing could double-count (a field's range value is recomputed exactly
    /// over the window, approximate with typical error under 2%, null, or — for the creation-event counts,
    /// whose per-day values cannot overlap — a per-day sum that is itself exact; each field's own description
    /// says which). Use either `date` or `starting_date`, not both. Data is typically available with
    /// a 1-day lag (varies by query; the error for a too-recent date names the latest available day)
    /// and may be revised by a few percent over the following days. No earlier than 2026-01-01.
    #[must_use]
    pub fn starting_date(mut self, value: impl crate::IntoOption<Date>) -> Self {
        self.starting_date = value.into_option();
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
    pub fn add_group_by(mut self, value: impl Into<BetaAnalyticsUserGroupBy>) -> Self {
        self.group_by.get_or_insert_default().push(value.into());
        self
    }
}

impl UserListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.analytics.users.list",
                    "/v1/organizations/analytics/users",
                )
                .query(&[
                    "date",
                    "ending_date",
                    "filter",
                    "group_by",
                    "limit",
                    "order",
                    "order_by",
                    "page",
                    "starting_date",
                ])
                .content_query(&["page"])
            },
            http::Method::GET,
            "/v1/organizations/analytics/users",
        )
        .query("date", &self.date)
        .query("ending_date", &self.ending_date)
        .query("filter", &self.filter)
        .query("group_by", &self.group_by)
        .query("limit", &self.limit)
        .query("order", &self.order)
        .query("order_by", &self.order_by)
        .query("page", &self.page)
        .query("starting_date", &self.starting_date)
        .qualifiers(&[("beta", "true")])
    }
}
