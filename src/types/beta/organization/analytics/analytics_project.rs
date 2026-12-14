// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Per-project activity data for a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsProjectActivity {
    /// Project creation timestamp in RFC 3339 format. Null if the project was deleted before attribution
    /// was recorded.
    #[wire(required)]
    pub created_at: Option<Timestamp>,
    /// User who created the project. Null if the project was deleted before attribution was recorded,
    /// or if the creator's account no longer exists.
    #[wire(required, lazy)]
    pub created_by: Option<BetaAnalyticsUser>,
    /// Number of distinct conversations in the project. Null on aggregated rows where a distinct count
    /// cannot be computed.
    #[wire(required)]
    pub distinct_conversation_count: Option<i64>,
    /// Number of distinct users who used the project on the requested day, or, in date-range mode, over
    /// the requested window — recomputed as an exact distinct count over the window, never a sum of
    /// per-day values.
    pub distinct_user_count: i64,
    /// Number of messages sent in the project on the requested day
    pub message_count: i64,
    /// Tagged project identifier (e.g. `claude_proj_...`)
    pub project_id: String,
    /// Name of the project
    pub project_name: String,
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

/// The user who created the project, identified by user ID and email address.
///
/// On the wire: a JSON object with `"type": "user_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user_actor")]
#[non_exhaustive]
pub struct BetaAnalyticsProjectCreatorActor {
    /// Email address of the user
    pub email_address: String,
    /// Tagged user identifier (e.g. `user_...`)
    pub user_id: String,
    pub(crate) rest: Rest,
}

/// A dimension to group chat project activity by.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsProjectGroupBy {
    /// Wire value: `rbac_group_id`.
    RbacGroupId,
    /// Wire value: `user_id`.
    UserId,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsProjectGroupBy {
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

impl TryFrom<&str> for BetaAnalyticsProjectGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsProjectGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsProjectGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsProjectGroupBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsProjectGroupBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsProjectGroupBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
