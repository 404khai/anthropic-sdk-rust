// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Claude Code activity metrics for a single user on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsClaudeCodeMetrics {
    /// Core Claude Code activity metrics for a single user on a given day.
    #[wire(lazy)]
    pub core_metrics: BetaAnalyticsCoreCodeMetrics,
    /// Per-tool accepted/rejected counts for Claude Code file modification tools.
    #[wire(lazy)]
    pub tool_actions: BetaAnalyticsToolActions,
    pub(crate) rest: Rest,
}

/// The element type of the `claude_tag_categories` parameter of [`UsageListParams`], [`CostListParams`],
/// and 4 other params structs.
///
/// Also the type of the [`BetaAnalyticsCostUsersItem::claude_tag_category`], [`BetaAnalyticsUsageUsersItem::claude_tag_category`],
/// and 4 other `claude_tag_category` fields.
///
/// [`UsageListParams`]: crate::types::beta::organization::analytics::usage::UsageListParams
/// [`CostListParams`]: crate::types::beta::organization::analytics::cost::CostListParams
/// [`BetaAnalyticsCostUsersItem::claude_tag_category`]: field@crate::types::beta::organization::analytics::BetaAnalyticsCostUsersItem::claude_tag_category
/// [`BetaAnalyticsUsageUsersItem::claude_tag_category`]: field@crate::types::beta::organization::analytics::BetaAnalyticsUsageUsersItem::claude_tag_category
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsClaudeTagCategory {
    /// Wire value: `dm`.
    Dm,
    /// Wire value: `engaged`.
    Engaged,
    /// Wire value: `monitoring`.
    Monitoring,
    /// Wire value: `proactive`.
    Proactive,
    /// Wire value: `scheduled`.
    Scheduled,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsClaudeTagCategory {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Dm => "dm",
            Self::Engaged => "engaged",
            Self::Monitoring => "monitoring",
            Self::Proactive => "proactive",
            Self::Scheduled => "scheduled",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["dm", "engaged", "monitoring", "proactive", "scheduled"]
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
            "dm" => Some(Self::Dm),
            "engaged" => Some(Self::Engaged),
            "monitoring" => Some(Self::Monitoring),
            "proactive" => Some(Self::Proactive),
            "scheduled" => Some(Self::Scheduled),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsClaudeTagCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsClaudeTagCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsClaudeTagCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsClaudeTagCategory {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsClaudeTagCategory {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsClaudeTagCategory {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Claude Tag activity metrics for a single linked user on a given day.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsClaudeTagMetrics {
    /// 1 on a day the user was active in Claude Tag in Slack, otherwise 0\. Summed over the window in
    /// date-range mode, so it is the number of active days; on grouped rows, the total of each member's
    /// active days. Null when Claude Tag data cannot be read for the request. Otherwise, 0 on a row
    /// filtered by project, and null on any other row when no covered day was measured.
    #[wire(required)]
    pub active_day_count: Option<i64>,
    /// Number of the user's Slack messages that made them active: @-mentions, direct messages, group
    /// direct message asks, and thread posts Claude answered. Other messages are not counted. Null when
    /// Claude Tag data cannot be read for the request. Otherwise, 0 on a row filtered by project, and
    /// null on any other row when no covered day was measured.
    #[wire(required)]
    pub active_message_count: Option<i64>,
    pub(crate) rest: Rest,
}
