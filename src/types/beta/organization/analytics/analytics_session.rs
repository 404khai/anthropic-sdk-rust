// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Per-project activity data for a given day, for projects in the new projects experience.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsSessionProjectActivity {
    /// List-price (rate-card) value of the requests sessions made in this project, as a decimal string
    /// in the minor unit of `currency`. Undiscounted, and it does not tie to billed spend. Null under
    /// the same conditions as `estimated_overage_spend`.
    #[wire(required)]
    pub attributed_list_price: Option<String>,
    /// Project creation timestamp in RFC 3339 format. Null if no creation was recorded.
    #[wire(required)]
    pub created_at: Option<Timestamp>,
    /// User who created the project. Null if no creation was recorded, or if the creator's account no
    /// longer exists.
    #[wire(required, lazy)]
    pub created_by: Option<BetaAnalyticsProjectCreatorActor>,
    /// Currency for this row's monetary fields (`estimated_overage_spend` and `attributed_list_price`),
    /// as an uppercase ISO-4217 code. Always "USD" when either amount is populated; null whenever both
    /// amounts are null.
    #[wire(required)]
    pub currency: Option<String>,
    /// Number of sessions (the project chat or a thread) that made at least one request to Claude. A
    /// failed or cancelled request counts only if its list price is above zero. Null on aggregated rows
    /// where a distinct count cannot be computed.
    #[wire(required)]
    pub distinct_session_count: Option<i64>,
    /// Number of distinct users with activity in the project on the requested day, or, in date-range
    /// mode, over the requested window — recomputed as an exact distinct count over the window, never
    /// a sum of per-day values. A user has activity if they sent a message, or if a session or routine
    /// they started made a request to Claude. A failed or cancelled request counts only if its list price
    /// is above zero.
    pub distinct_user_count: i64,
    /// Estimated overage spend attributed to this project, as a decimal string in the minor unit of
    /// `currency` (cents for USD): an allocation of each member's daily post-discount, pre-credit metered
    /// overage spend on each product these sessions billed under, across that member's projects, in proportion
    /// to the list price of the requests their sessions made in each. Usage outside a project is not
    /// represented. An estimate, not a billing number. Null when spend reporting is not enabled for this
    /// organization or spend data is temporarily unavailable. Date-range rollup mode returns the window's sum.
    #[wire(required)]
    pub estimated_overage_spend: Option<String>,
    /// Number of messages users sent in the project on the requested day
    pub message_count: i64,
    /// Tagged project identifier (e.g. `chan_...`)
    pub project_id: String,
    /// Name a member gave the project. Null when there is no name to show: the project has no name, is
    /// private, is deleted, or cannot be resolved.
    #[wire(required)]
    pub project_name: Option<String>,
    /// State of the project now, not on the requested day. `active` or `archived`, or null when the project
    /// is deleted or cannot be resolved. More values may be added.
    #[wire(required)]
    pub project_status: Option<BetaAnalyticsSessionProjectStatus>,
    /// Product the project's usage bills under for its whole life, set when the project is created:
    /// `claude_code` or `chat_cowork_unified` (Chat and Cowork unified). Omitted when the product is
    /// not known. More values may be added. Not a `group_by[]` or `filter[]` dimension here.
    pub product: Option<String>,
    /// Tagged RBAC group identifier (`rbac_group_...`), matching the spend-limits API spelling. Present
    /// only when the request grouped by `rbac_group_id`.
    pub rbac_group_id: Option<String>,
    /// Resolved RBAC group display name, alongside `rbac_group_id` when name resolution is available.
    /// Null if the group has been deleted or its name could not be resolved; `rbac_group_id` remains
    /// the stable key.
    pub rbac_group_name: Option<String>,
    /// Tagged user identifier (e.g. `user_...`). Present only when the request grouped by `user_id`.
    pub user_id: Option<String>,
    pub(crate) rest: Rest,
}

/// A dimension to group project activity by.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsSessionProjectGroupBy {
    /// Wire value: `rbac_group_id`.
    RbacGroupId,
    /// Wire value: `user_id`.
    UserId,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsSessionProjectGroupBy {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::RbacGroupId => "rbac_group_id",
            Self::UserId => "user_id",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["rbac_group_id", "user_id"]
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
            "user_id" => Some(Self::UserId),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsSessionProjectGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsSessionProjectGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsSessionProjectGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsSessionProjectGroupBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsSessionProjectGroupBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsSessionProjectGroupBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The type of the [`BetaAnalyticsSessionProjectActivity::project_status`] field.
///
/// [`BetaAnalyticsSessionProjectActivity::project_status`]: field@crate::types::beta::organization::analytics::BetaAnalyticsSessionProjectActivity::project_status
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsSessionProjectStatus {
    /// Wire value: `active`.
    Active,
    /// Wire value: `archived`.
    Archived,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsSessionProjectStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["active", "archived"]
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
            "active" => Some(Self::Active),
            "archived" => Some(Self::Archived),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsSessionProjectStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsSessionProjectStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsSessionProjectStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsSessionProjectStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsSessionProjectStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsSessionProjectStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
