// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// A user in the organization, identified by tagged id and email address.
///
/// On the wire: a JSON object with `"type": "user"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user")]
#[non_exhaustive]
pub struct BetaAnalyticsUser {
    /// Tagged user identifier (e.g. `user_...`)
    pub id: String,
    /// Email address of the user
    pub email_address: String,
    pub(crate) rest: Rest,
}

/// Per-user activity data for a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsUserActivity {
    /// Claude.ai activity metrics for a single user on a given day.
    #[wire(lazy)]
    pub chat_metrics: BetaAnalyticsChatMetrics,
    /// Number of the user's requests to Claude models that ran under a tag, across all products. A request
    /// in a project counts if the project has a tag. Any other request counts if its chat or session
    /// has one. A recent day's count can still grow. Null if tags aren't available to the organization,
    /// the date range is over 31 days, rows are grouped, the request filters by `rbac_group_id` or `project_id`,
    /// or the counts can't be read.
    #[wire(required)]
    pub claude_apps_tagged_request_count: Option<i64>,
    /// Claude Code activity metrics for a single user on a given day.
    #[wire(lazy)]
    pub claude_code_metrics: BetaAnalyticsClaudeCodeMetrics,
    /// Number of completed connector file downloads by the user, into any product. File content that
    /// a connector takes or returns inside a tool call does not count, which leaves out the Google Drive,
    /// Gmail and Microsoft 365 connectors. A transfer on a day when the user had no other activity is
    /// not reported. Null if the organization has a customer-managed encryption key, on a row filtered
    /// by project, when no covered day was measured, and when the value cannot be read for the request.
    /// Counted from 2026-12-14; a date range that starts earlier covers only the days since.
    #[wire(required)]
    pub connector_file_download_count: Option<i64>,
    /// Number of completed connector file uploads by the user, from any product. File content that a
    /// connector takes or returns inside a tool call does not count, which leaves out the Google Drive,
    /// Gmail and Microsoft 365 connectors. A transfer on a day when the user had no other activity is
    /// not reported. Null if the organization has a customer-managed encryption key, on a row filtered
    /// by project, when no covered day was measured, and when the value cannot be read for the request.
    /// Counted from 2026-12-14; a date range that starts earlier covers only the days since.
    #[wire(required)]
    pub connector_file_upload_count: Option<i64>,
    /// Cowork activity metrics for a single user on a given day.
    #[wire(lazy)]
    pub cowork_metrics: BetaAnalyticsCoworkMetrics,
    /// Claude Design activity metrics for a single user on a given day.
    #[wire(lazy)]
    pub design_metrics: BetaAnalyticsDesignMetrics,
    /// Number of distinct active users represented by this row. Only set for grouped rollups (`group_by[]`);
    /// null for per-user rows. In date-range mode, recomputed as an exact distinct count of the group's
    /// active members over the requested window, never a sum of per-day values.
    #[wire(required)]
    pub distinct_user_count: Option<i64>,
    /// Office Agent activity metrics for a single user on a given day, broken out by Office product.
    #[wire(lazy)]
    pub office_metrics: BetaAnalyticsOfficeMetrics,
    /// Claude Science activity metrics for a single user on a given day.
    #[wire(lazy)]
    pub science_metrics: BetaAnalyticsScienceMetrics,
    /// The user this row describes. Null on rows aggregated across users.
    #[wire(required, lazy)]
    pub user: Option<BetaAnalyticsUser>,
    /// Number of web searches performed
    pub web_search_count: i64,
    /// Activity recorded while the member had Chat and Cowork unified (Cowork's features inside claude.ai
    /// chat) turned on, split into `chat` (chat activity) and `sessions` (Cowork activity). Omitted from
    /// the response where Chat and Cowork unified is not available.
    #[wire(lazy)]
    pub chat_cowork_unified_metrics: Option<BetaAnalyticsChatCoworkUnifiedMetrics>,
    /// Claude Tag activity in Slack by a user who has linked a Claude account. Activity by Slack users
    /// who have not linked an account appears only in the `/summaries` Claude Tag counts, so these rows
    /// do not add up to those counts. Omitted from the response on deployments that do not offer Claude
    /// Tag reporting.
    #[wire(lazy)]
    pub claude_tag_metrics: Option<BetaAnalyticsClaudeTagMetrics>,
    /// Most recent UTC day (YYYY-MM-DD) on which the user had any counted activity, within the requested
    /// window: equal to the requested `date` in single-day mode, and to the latest active day from `starting_date`
    /// (inclusive) to `ending_date` (exclusive) in date-range rollup mode — never a day earlier than
    /// the window start. On filtered requests (`filter[]`) only days matching the filter count: with
    /// `filter[]=rbac_group_id:{id}` it is the last day the user was active while a member of that group,
    /// consistent with the row's other metrics. On grouped (`group_by[]`) rows it is the latest day
    /// any member of the group was active (the requested `date` in single-day mode). Omitted from the
    /// response while last-activity reporting is not enabled for this organization.
    pub last_activity_date: Option<Date>,
    /// Tagged RBAC group identifier (`rbac_group_...`), matching the spend-limits API spelling. Present
    /// only when the request grouped by `rbac_group_id`.
    pub rbac_group_id: Option<String>,
    /// Resolved RBAC group display name, alongside `rbac_group_id` when name resolution is available.
    /// Null if the group has been deleted or its name could not be resolved; `rbac_group_id` remains
    /// the stable key.
    pub rbac_group_name: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaAnalyticsCostUsersItemActor::User`] and [`BetaAnalyticsUsageUsersItemActor::User`] variants.
///
/// On the wire: a JSON object with `"type": "user_actor"`.
///
/// [`BetaAnalyticsCostUsersItemActor::User`]: variant@crate::types::beta::organization::analytics::BetaAnalyticsCostUsersItemActor::User
/// [`BetaAnalyticsUsageUsersItemActor::User`]: variant@crate::types::beta::organization::analytics::BetaAnalyticsUsageUsersItemActor::User
#[derive(Clone, Object)]
#[wire(reply, tag = "user_actor")]
#[non_exhaustive]
pub struct BetaAnalyticsUserActor {
    /// True when the account has been deleted, or when the user is no longer a member of the organization
    /// or its associated organizations (for example, their membership was removed or they were deprovisioned
    /// via your identity provider). `email_address` and `name` follow the rules described on those fields.
    /// The `user_id` is still populated for reconciliation.
    pub deleted: bool,
    /// The user's email address, including for most users who are no longer members of the organization
    /// or its associated organizations. Null when the account has been deleted and for system-minted
    /// service accounts, which have no person's mailbox behind them (check `name`). Can also be withheld
    /// (null) for a user who is no longer a member.
    #[wire(required)]
    pub email_address: Option<String>,
    /// The user's full name. Null when the user has not set a name. Returns `"Deleted User"` when the
    /// account itself has been deleted, or when the user is no longer a member of the organization or
    /// its associated organizations and the organization has chosen to hide the names of removed users.
    /// Otherwise, the name stays populated for removed users, unless `email_address` is withheld. The
    /// name is then null too. Rows for system-minted service accounts render the service name (for example,
    /// `"Claude Security"`) or null.
    #[wire(required)]
    pub name: Option<String>,
    /// Tagged user ID.
    pub user_id: String,
    pub(crate) rest: Rest,
}

/// A dimension to group user activity by.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsUserGroupBy {
    /// Wire value: `rbac_group_id`.
    RbacGroupId,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsUserGroupBy {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::RbacGroupId => "rbac_group_id",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["rbac_group_id"]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "rbac_group_id" => Some(Self::RbacGroupId),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsUserGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsUserGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsUserGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsUserGroupBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsUserGroupBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsUserGroupBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
