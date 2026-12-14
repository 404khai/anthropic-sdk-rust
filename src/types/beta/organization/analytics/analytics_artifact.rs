// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Artifact-creation activity for one (`artifact_type`, `is_shared`) bucket on a given day.
///
/// Artifacts form a small finite cube — the canonical MIME type (8 values incl. `other`) crossed with
/// shared-vs-private — so the response is the full set of non-empty buckets, not a ranked/paginated
/// list. Claude Code and Cowork artifacts report under `text/html` and are counted from 2026-08-17 onward;
/// earlier days contain claude.ai chat artifacts only. With `group_by[]=product` / `user_id` / `rbac_group_id`
/// each row is further split by the flat group keys and counts are scoped to that cut.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaAnalyticsArtifactActivity {
    /// Canonical artifact MIME type (e.g. `text/markdown`, `application/vnd.ant.react`, `image/svg+xml`),
    /// or `other`. Claude Code and Cowork artifacts report as `text/html`.
    pub artifact_type: String,
    /// Number of artifacts created in this bucket on the requested day
    pub artifacts_created_count: i64,
    /// Number of distinct users who created artifacts in this bucket on the requested day
    pub distinct_user_count: i64,
    /// Whether the artifacts in this bucket have ever been shared (a Claude Code / Cowork artifact is
    /// shared once anyone beyond its creator may open it: named members, the whole organization, or
    /// anyone with the link).
    pub is_shared: bool,
    /// Number of those artifacts that have been published (for Claude Code / Cowork artifacts: open to
    /// anyone with the link); never exceeds `artifacts_created_count`
    pub published_artifacts_created_count: i64,
    /// Product that produced this row's activity: one of `chat`, `claude_code`, `cowork`, `office_agent`,
    /// or `chat_cowork_unified` (Chat and Cowork unified). These are the canonical Cost & Usage product
    /// names; an `office_agent` row's per-surface breakdown is in its `office_metrics`. On `/plugins`
    /// only `cowork`, `claude_code` and `chat_cowork_unified` occur (the only surfaces with plugin attribution);
    /// on `/artifacts` only `chat`, `claude_code`, `cowork` and `chat_cowork_unified` occur (the surfaces
    /// that create artifacts); `/apps/chat/projects` does not support the product dimension (a `product`
    /// entry in `group_by[]` or `filter[]` there is rejected). Present only when the request grouped
    /// by `product`.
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

/// A dimension to group artifact activity by.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAnalyticsArtifactGroupBy {
    /// Wire value: `product`.
    Product,
    /// Wire value: `rbac_group_id`.
    RbacGroupId,
    /// Wire value: `user_id`.
    UserId,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAnalyticsArtifactGroupBy {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Product => "product",
            Self::RbacGroupId => "rbac_group_id",
            Self::UserId => "user_id",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["product", "rbac_group_id", "user_id"]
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
            "product" => Some(Self::Product),
            "rbac_group_id" => Some(Self::RbacGroupId),
            "user_id" => Some(Self::UserId),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAnalyticsArtifactGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAnalyticsArtifactGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAnalyticsArtifactGroupBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAnalyticsArtifactGroupBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAnalyticsArtifactGroupBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAnalyticsArtifactGroupBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
