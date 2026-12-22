// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::marker::PhantomData;

use wire_derive::StringEnum;

use crate::{
    Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownValue,
        beta::organization::analytics::{
            BetaAnalyticsClaudeTagCategory, BetaAnalyticsContextWindow,
            BetaAnalyticsInferenceGeoFilter, BetaAnalyticsProductFilter,
        },
    },
    wire::Wire,
};

/// Time bucket granularity.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum CostReportListBucketWidth {
    /// Wire value: `1d`.
    Day,
    /// Wire value: `1h`.
    Hour,
    /// Wire value: `1m`.
    Minute,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl CostReportListBucketWidth {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Day => "1d",
            Self::Hour => "1h",
            Self::Minute => "1m",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["1d", "1h", "1m"]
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
            "1d" => Some(Self::Day),
            "1h" => Some(Self::Hour),
            "1m" => Some(Self::Minute),
            _ => None,
        }
    }
}

impl TryFrom<&str> for CostReportListBucketWidth {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for CostReportListBucketWidth {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for CostReportListBucketWidth {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for CostReportListBucketWidth {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for CostReportListBucketWidth {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for CostReportListBucketWidth {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(CostReportListBucketWidth);

/// The element type of the `group_by` parameter of [`CostReportListParams`].
///
/// [`CostReportListParams`]: crate::types::beta::organization::analytics::cost_report::CostReportListParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum CostReportListGroupByItem {
    /// Wire value: `claude_tag_category`.
    ClaudeTagCategory,
    /// Wire value: `claude_tag_user_id`.
    ClaudeTagUserId,
    /// Wire value: `context_window`.
    ContextWindow,
    /// Wire value: `cost_type`.
    CostType,
    /// Wire value: `inference_geo`.
    InferenceGeo,
    /// Wire value: `model`.
    Model,
    /// Wire value: `product`.
    Product,
    /// Wire value: `rbac_group_id`.
    RbacGroupId,
    /// Wire value: `slack_channel_id`.
    SlackChannelId,
    /// Wire value: `speed`.
    Speed,
    /// Wire value: `token_type`.
    TokenType,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl CostReportListGroupByItem {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ClaudeTagCategory => "claude_tag_category",
            Self::ClaudeTagUserId => "claude_tag_user_id",
            Self::ContextWindow => "context_window",
            Self::CostType => "cost_type",
            Self::InferenceGeo => "inference_geo",
            Self::Model => "model",
            Self::Product => "product",
            Self::RbacGroupId => "rbac_group_id",
            Self::SlackChannelId => "slack_channel_id",
            Self::Speed => "speed",
            Self::TokenType => "token_type",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "claude_tag_category",
            "claude_tag_user_id",
            "context_window",
            "cost_type",
            "inference_geo",
            "model",
            "product",
            "rbac_group_id",
            "slack_channel_id",
            "speed",
            "token_type",
        ]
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
            "claude_tag_category" => Some(Self::ClaudeTagCategory),
            "claude_tag_user_id" => Some(Self::ClaudeTagUserId),
            "context_window" => Some(Self::ContextWindow),
            "cost_type" => Some(Self::CostType),
            "inference_geo" => Some(Self::InferenceGeo),
            "model" => Some(Self::Model),
            "product" => Some(Self::Product),
            "rbac_group_id" => Some(Self::RbacGroupId),
            "slack_channel_id" => Some(Self::SlackChannelId),
            "speed" => Some(Self::Speed),
            "token_type" => Some(Self::TokenType),
            _ => None,
        }
    }
}

impl TryFrom<&str> for CostReportListGroupByItem {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for CostReportListGroupByItem {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for CostReportListGroupByItem {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for CostReportListGroupByItem {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for CostReportListGroupByItem {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for CostReportListGroupByItem {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The element type of the `speeds` parameter of [`CostReportListParams`].
///
/// [`CostReportListParams`]: crate::types::beta::organization::analytics::cost_report::CostReportListParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum CostReportListSpeed {
    /// Wire value: `fast`.
    Fast,
    /// Wire value: `standard`.
    Standard,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl CostReportListSpeed {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Fast => "fast",
            Self::Standard => "standard",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["fast", "standard"]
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
            "fast" => Some(Self::Fast),
            "standard" => Some(Self::Standard),
            _ => None,
        }
    }
}

impl TryFrom<&str> for CostReportListSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for CostReportListSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for CostReportListSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for CostReportListSpeed {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for CostReportListSpeed {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for CostReportListSpeed {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`CostReport::list`](crate::resources::beta::organization::analytics::cost_report::CostReport::list).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CostReportListParams {
    /// Start of range, inclusive. RFC 3339 tz-aware. Must be no earlier than 2026-01-01T00:00:00Z and,
    /// on the first page, on a UTC day no more than 456 days before the current UTC day.
    ///
    /// Sent as the `starting_at` query parameter.
    pub starting_at: Timestamp,
    /// Time bucket granularity.
    ///
    /// Sent as the `bucket_width` query parameter.
    pub bucket_width: Option<CostReportListBucketWidth>,
    /// Filter to Claude Tag (Claude in Slack) usage in specific spend categories. Usage with no category
    /// never matches. Use `group_by[]=claude_tag_category` to break out per-category values.
    ///
    /// Sent as the `claude_tag_categories[]` query parameter, once for each item.
    pub claude_tag_categories: Option<Vec<BetaAnalyticsClaudeTagCategory>>,
    /// Filter to Claude Tag (Claude in Slack) usage attributed to specific Slack users, by Slack user
    /// ID (for example `U0123ABCDEF`), not claude.ai user ID. Usage that is not Claude Tag, and Claude
    /// Tag usage not attributed to a single user, never matches. Use `group_by[]=claude_tag_user_id`
    /// to break out per-user values.
    ///
    /// Sent as the `claude_tag_user_ids[]` query parameter, once for each item.
    pub claude_tag_user_ids: Option<Vec<String>>,
    /// Filter to specific context-window pricing tiers. Use `group_by[]=context_window` to break out
    /// per-tier values.
    ///
    /// Sent as the `context_windows[]` query parameter, once for each item.
    pub context_windows: Option<Vec<BetaAnalyticsContextWindow>>,
    /// End of range, exclusive. When omitted, defaults to the earlier of now and `starting_at` \+ 31
    /// days. The range may span at most 31 days. A `starting_at` or `ending_at` in the last second of
    /// a minute, such as 23:59:59, counts as the start of the next minute.
    ///
    /// Sent as the `ending_at` query parameter.
    pub ending_at: Option<Timestamp>,
    /// Dimensions to break each time bucket out by. Defaults to no grouping (one total per bucket).
    /// Each bucket reports at most its top 100 groups; a group beyond that cap has no row in that bucket
    /// (there is no remainder row), so grouped buckets are not exhaustive when a dimension has more
    /// than 100 distinct values.
    ///
    /// Sent as the `group_by[]` query parameter, once for each item.
    pub group_by: Option<Vec<CostReportListGroupByItem>>,
    /// Filter to specific inference regions. `not_available` matches rows where the region is unset.
    /// Use `group_by[]=inference_geo` to break out per-region values.
    ///
    /// Sent as the `inference_geos[]` query parameter, once for each item.
    pub inference_geos: Option<Vec<BetaAnalyticsInferenceGeoFilter>>,
    /// Maximum number of time buckets per page. Defaults and caps vary by `bucket_width` (`1d`: default
    /// 7, max 31; `1h`: default 24, max 168; `1m`: default 60, max 256).
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Models to include. Defaults to all models. Use `group_by[]=model` to break out per-model values.
    ///
    /// Sent as the `models[]` query parameter, once for each item.
    pub models: Option<Vec<String>>,
    /// Opaque cursor from a previous response's `next_page` field.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Product surfaces to include. Defaults to all products. Use `group_by[]=product` to break out per-product values.
    ///
    /// Sent as the `products[]` query parameter, once for each item.
    pub products: Option<Vec<BetaAnalyticsProductFilter>>,
    /// Filter to usage attributed to specific RBAC groups. Accepts tagged RBAC group IDs (`rbac_group_...`)
    /// or bare group UUIDs. A row matches when the user belonged to any of the listed groups on the (UTC)
    /// day the usage occurred; usage with no group attribution never matches.
    ///
    /// Sent as the `rbac_group_ids[]` query parameter, once for each item.
    pub rbac_group_ids: Option<Vec<String>>,
    /// Filter to usage originating from specific Slack channels. Use `group_by[]=slack_channel_id` to
    /// break out per-channel values.
    ///
    /// Sent as the `slack_channel_ids[]` query parameter, once for each item.
    pub slack_channel_ids: Option<Vec<String>>,
    /// Filter to fast or standard inference mode. Use `group_by[]=speed` to break out per-mode values.
    ///
    /// Sent as the `speeds[]` query parameter, once for each item.
    pub speeds: Option<Vec<CostReportListSpeed>>,
    /// Filter to specific users by tagged user ID.
    ///
    /// Sent as the `user_ids[]` query parameter, once for each item.
    pub user_ids: Option<Vec<String>>,
}

impl CostReportListParams {
    /// Time bucket granularity.
    #[must_use]
    pub fn bucket_width(
        mut self,
        value: impl crate::IntoOption<CostReportListBucketWidth>,
    ) -> Self {
        self.bucket_width = value.into_option();
        self
    }

    /// Filter to Claude Tag (Claude in Slack) usage in specific spend categories. Usage with no category
    /// never matches. Use `group_by[]=claude_tag_category` to break out per-category values.
    #[must_use]
    pub fn claude_tag_categories(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsClaudeTagCategory>>,
    ) -> Self {
        self.claude_tag_categories = value.into_option();
        self
    }

    /// Filter to Claude Tag (Claude in Slack) usage attributed to specific Slack users, by Slack user
    /// ID (for example `U0123ABCDEF`), not claude.ai user ID. Usage that is not Claude Tag, and Claude
    /// Tag usage not attributed to a single user, never matches. Use `group_by[]=claude_tag_user_id`
    /// to break out per-user values.
    #[must_use]
    pub fn claude_tag_user_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.claude_tag_user_ids = value.into_option();
        self
    }

    /// Filter to specific context-window pricing tiers. Use `group_by[]=context_window` to break out
    /// per-tier values.
    #[must_use]
    pub fn context_windows(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsContextWindow>>,
    ) -> Self {
        self.context_windows = value.into_option();
        self
    }

    /// End of range, exclusive. When omitted, defaults to the earlier of now and `starting_at` \+ 31
    /// days. The range may span at most 31 days. A `starting_at` or `ending_at` in the last second of
    /// a minute, such as 23:59:59, counts as the start of the next minute.
    #[must_use]
    pub fn ending_at(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.ending_at = value.into_option();
        self
    }

    /// Dimensions to break each time bucket out by. Defaults to no grouping (one total per bucket).
    /// Each bucket reports at most its top 100 groups; a group beyond that cap has no row in that bucket
    /// (there is no remainder row), so grouped buckets are not exhaustive when a dimension has more
    /// than 100 distinct values.
    #[must_use]
    pub fn group_by(
        mut self,
        value: impl crate::IntoOption<Vec<CostReportListGroupByItem>>,
    ) -> Self {
        self.group_by = value.into_option();
        self
    }

    /// Filter to specific inference regions. `not_available` matches rows where the region is unset.
    /// Use `group_by[]=inference_geo` to break out per-region values.
    #[must_use]
    pub fn inference_geos(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsInferenceGeoFilter>>,
    ) -> Self {
        self.inference_geos = value.into_option();
        self
    }

    /// Maximum number of time buckets per page. Defaults and caps vary by `bucket_width` (`1d`: default
    /// 7, max 31; `1h`: default 24, max 168; `1m`: default 60, max 256).
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Models to include. Defaults to all models. Use `group_by[]=model` to break out per-model values.
    #[must_use]
    pub fn models(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.models = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page` field.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Product surfaces to include. Defaults to all products. Use `group_by[]=product` to break out per-product values.
    #[must_use]
    pub fn products(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsProductFilter>>,
    ) -> Self {
        self.products = value.into_option();
        self
    }

    /// Filter to usage attributed to specific RBAC groups. Accepts tagged RBAC group IDs (`rbac_group_...`)
    /// or bare group UUIDs. A row matches when the user belonged to any of the listed groups on the (UTC)
    /// day the usage occurred; usage with no group attribution never matches.
    #[must_use]
    pub fn rbac_group_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.rbac_group_ids = value.into_option();
        self
    }

    /// Filter to usage originating from specific Slack channels. Use `group_by[]=slack_channel_id` to
    /// break out per-channel values.
    #[must_use]
    pub fn slack_channel_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.slack_channel_ids = value.into_option();
        self
    }

    /// Filter to fast or standard inference mode. Use `group_by[]=speed` to break out per-mode values.
    #[must_use]
    pub fn speeds(mut self, value: impl crate::IntoOption<Vec<CostReportListSpeed>>) -> Self {
        self.speeds = value.into_option();
        self
    }

    /// Filter to specific users by tagged user ID.
    #[must_use]
    pub fn user_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.user_ids = value.into_option();
        self
    }

    /// Appends to [`claude_tag_categories`](field@Self::claude_tag_categories).
    #[must_use]
    pub fn add_claude_tag_category(
        mut self,
        value: impl Into<BetaAnalyticsClaudeTagCategory>,
    ) -> Self {
        self.claude_tag_categories
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`claude_tag_user_ids`](field@Self::claude_tag_user_ids).
    #[must_use]
    pub fn add_claude_tag_user_id(mut self, value: impl Into<String>) -> Self {
        self.claude_tag_user_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`context_windows`](field@Self::context_windows).
    #[must_use]
    pub fn add_context_window(mut self, value: impl Into<BetaAnalyticsContextWindow>) -> Self {
        self.context_windows
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`group_by`](field@Self::group_by).
    #[must_use]
    pub fn add_group_by(mut self, value: impl Into<CostReportListGroupByItem>) -> Self {
        self.group_by.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`inference_geos`](field@Self::inference_geos).
    #[must_use]
    pub fn add_inference_geo(mut self, value: impl Into<BetaAnalyticsInferenceGeoFilter>) -> Self {
        self.inference_geos
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`models`](field@Self::models).
    #[must_use]
    pub fn add_model(mut self, value: impl Into<String>) -> Self {
        self.models.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`products`](field@Self::products).
    #[must_use]
    pub fn add_product(mut self, value: impl Into<BetaAnalyticsProductFilter>) -> Self {
        self.products.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`rbac_group_ids`](field@Self::rbac_group_ids).
    #[must_use]
    pub fn add_rbac_group_id(mut self, value: impl Into<String>) -> Self {
        self.rbac_group_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`slack_channel_ids`](field@Self::slack_channel_ids).
    #[must_use]
    pub fn add_slack_channel_id(mut self, value: impl Into<String>) -> Self {
        self.slack_channel_ids
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`speeds`](field@Self::speeds).
    #[must_use]
    pub fn add_speed(mut self, value: impl Into<CostReportListSpeed>) -> Self {
        self.speeds.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`user_ids`](field@Self::user_ids).
    #[must_use]
    pub fn add_user_id(mut self, value: impl Into<String>) -> Self {
        self.user_ids.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`CostReportListParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `starting_at`
#[must_use]
pub struct CostReportListParamsBuilder<_S>(CostReportListParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum starting_at {}

    impl CostReportListParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CostReportListParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CostReportListParamsBuilder<(Unset<starting_at>,)> {
            let blank = Self {
                starting_at: Wire::empty(),
                bucket_width: Wire::empty(),
                claude_tag_categories: Wire::empty(),
                claude_tag_user_ids: Wire::empty(),
                context_windows: Wire::empty(),
                ending_at: Wire::empty(),
                group_by: Wire::empty(),
                inference_geos: Wire::empty(),
                limit: Wire::empty(),
                models: Wire::empty(),
                page: Wire::empty(),
                products: Wire::empty(),
                rbac_group_ids: Wire::empty(),
                slack_channel_ids: Wire::empty(),
                speeds: Wire::empty(),
                user_ids: Wire::empty(),
            };
            CostReportListParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1> CostReportListParamsBuilder<(_S1,)> {
    /// Sets [`starting_at`](field@CostReportListParams::starting_at).
    #[inline]
    pub fn starting_at(
        mut self,
        value: impl Into<Timestamp>,
    ) -> CostReportListParamsBuilder<(Set,)> {
        self.0.starting_at = value.into();
        CostReportListParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CostReportListParams
    where
        _S1: IsSet,
    {
        self.0
    }
}

impl<_S> CostReportListParamsBuilder<_S> {
    /// Time bucket granularity.
    #[inline]
    pub fn bucket_width(
        mut self,
        value: impl crate::IntoOption<CostReportListBucketWidth>,
    ) -> Self {
        self.0 = self.0.bucket_width(value);
        self
    }

    /// Filter to Claude Tag (Claude in Slack) usage in specific spend categories. Usage with no category
    /// never matches. Use `group_by[]=claude_tag_category` to break out per-category values.
    #[inline]
    pub fn claude_tag_categories(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsClaudeTagCategory>>,
    ) -> Self {
        self.0 = self.0.claude_tag_categories(value);
        self
    }

    /// Filter to Claude Tag (Claude in Slack) usage attributed to specific Slack users, by Slack user
    /// ID (for example `U0123ABCDEF`), not claude.ai user ID. Usage that is not Claude Tag, and Claude
    /// Tag usage not attributed to a single user, never matches. Use `group_by[]=claude_tag_user_id`
    /// to break out per-user values.
    #[inline]
    pub fn claude_tag_user_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.claude_tag_user_ids(value);
        self
    }

    /// Filter to specific context-window pricing tiers. Use `group_by[]=context_window` to break out
    /// per-tier values.
    #[inline]
    pub fn context_windows(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsContextWindow>>,
    ) -> Self {
        self.0 = self.0.context_windows(value);
        self
    }

    /// End of range, exclusive. When omitted, defaults to the earlier of now and `starting_at` \+ 31
    /// days. The range may span at most 31 days. A `starting_at` or `ending_at` in the last second of
    /// a minute, such as 23:59:59, counts as the start of the next minute.
    #[inline]
    pub fn ending_at(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.0 = self.0.ending_at(value);
        self
    }

    /// Dimensions to break each time bucket out by. Defaults to no grouping (one total per bucket).
    /// Each bucket reports at most its top 100 groups; a group beyond that cap has no row in that bucket
    /// (there is no remainder row), so grouped buckets are not exhaustive when a dimension has more
    /// than 100 distinct values.
    #[inline]
    pub fn group_by(
        mut self,
        value: impl crate::IntoOption<Vec<CostReportListGroupByItem>>,
    ) -> Self {
        self.0 = self.0.group_by(value);
        self
    }

    /// Filter to specific inference regions. `not_available` matches rows where the region is unset.
    /// Use `group_by[]=inference_geo` to break out per-region values.
    #[inline]
    pub fn inference_geos(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsInferenceGeoFilter>>,
    ) -> Self {
        self.0 = self.0.inference_geos(value);
        self
    }

    /// Maximum number of time buckets per page. Defaults and caps vary by `bucket_width` (`1d`: default
    /// 7, max 31; `1h`: default 24, max 168; `1m`: default 60, max 256).
    #[inline]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.0 = self.0.limit(value);
        self
    }

    /// Models to include. Defaults to all models. Use `group_by[]=model` to break out per-model values.
    #[inline]
    pub fn models(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.models(value);
        self
    }

    /// Opaque cursor from a previous response's `next_page` field.
    #[inline]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.page(value);
        self
    }

    /// Product surfaces to include. Defaults to all products. Use `group_by[]=product` to break out per-product values.
    #[inline]
    pub fn products(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAnalyticsProductFilter>>,
    ) -> Self {
        self.0 = self.0.products(value);
        self
    }

    /// Filter to usage attributed to specific RBAC groups. Accepts tagged RBAC group IDs (`rbac_group_...`)
    /// or bare group UUIDs. A row matches when the user belonged to any of the listed groups on the (UTC)
    /// day the usage occurred; usage with no group attribution never matches.
    #[inline]
    pub fn rbac_group_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.rbac_group_ids(value);
        self
    }

    /// Filter to usage originating from specific Slack channels. Use `group_by[]=slack_channel_id` to
    /// break out per-channel values.
    #[inline]
    pub fn slack_channel_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.slack_channel_ids(value);
        self
    }

    /// Filter to fast or standard inference mode. Use `group_by[]=speed` to break out per-mode values.
    #[inline]
    pub fn speeds(mut self, value: impl crate::IntoOption<Vec<CostReportListSpeed>>) -> Self {
        self.0 = self.0.speeds(value);
        self
    }

    /// Filter to specific users by tagged user ID.
    #[inline]
    pub fn user_ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.user_ids(value);
        self
    }

    /// Appends to [`claude_tag_categories`](field@CostReportListParams::claude_tag_categories).
    #[inline]
    pub fn add_claude_tag_category(
        mut self,
        value: impl Into<BetaAnalyticsClaudeTagCategory>,
    ) -> Self {
        self.0 = self.0.add_claude_tag_category(value);
        self
    }

    /// Appends to [`claude_tag_user_ids`](field@CostReportListParams::claude_tag_user_ids).
    #[inline]
    pub fn add_claude_tag_user_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_claude_tag_user_id(value);
        self
    }

    /// Appends to [`context_windows`](field@CostReportListParams::context_windows).
    #[inline]
    pub fn add_context_window(mut self, value: impl Into<BetaAnalyticsContextWindow>) -> Self {
        self.0 = self.0.add_context_window(value);
        self
    }

    /// Appends to [`group_by`](field@CostReportListParams::group_by).
    #[inline]
    pub fn add_group_by(mut self, value: impl Into<CostReportListGroupByItem>) -> Self {
        self.0 = self.0.add_group_by(value);
        self
    }

    /// Appends to [`inference_geos`](field@CostReportListParams::inference_geos).
    #[inline]
    pub fn add_inference_geo(mut self, value: impl Into<BetaAnalyticsInferenceGeoFilter>) -> Self {
        self.0 = self.0.add_inference_geo(value);
        self
    }

    /// Appends to [`models`](field@CostReportListParams::models).
    #[inline]
    pub fn add_model(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_model(value);
        self
    }

    /// Appends to [`products`](field@CostReportListParams::products).
    #[inline]
    pub fn add_product(mut self, value: impl Into<BetaAnalyticsProductFilter>) -> Self {
        self.0 = self.0.add_product(value);
        self
    }

    /// Appends to [`rbac_group_ids`](field@CostReportListParams::rbac_group_ids).
    #[inline]
    pub fn add_rbac_group_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_rbac_group_id(value);
        self
    }

    /// Appends to [`slack_channel_ids`](field@CostReportListParams::slack_channel_ids).
    #[inline]
    pub fn add_slack_channel_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_slack_channel_id(value);
        self
    }

    /// Appends to [`speeds`](field@CostReportListParams::speeds).
    #[inline]
    pub fn add_speed(mut self, value: impl Into<CostReportListSpeed>) -> Self {
        self.0 = self.0.add_speed(value);
        self
    }

    /// Appends to [`user_ids`](field@CostReportListParams::user_ids).
    #[inline]
    pub fn add_user_id(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_user_id(value);
        self
    }
}

impl<_S> std::clone::Clone for CostReportListParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CostReportListParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CostReportListParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl CostReportListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.analytics.cost_report.list",
                    "/v1/organizations/analytics/cost_report",
                )
                .query(&[
                    "bucket_width",
                    "claude_tag_categories",
                    "claude_tag_user_ids",
                    "context_windows",
                    "ending_at",
                    "group_by",
                    "inference_geos",
                    "limit",
                    "models",
                    "page",
                    "products",
                    "rbac_group_ids",
                    "slack_channel_ids",
                    "speeds",
                    "starting_at",
                    "user_ids",
                ])
            },
            http::Method::GET,
            "/v1/organizations/analytics/cost_report",
        )
        .query("starting_at", &self.starting_at)
        .query("bucket_width", &self.bucket_width)
        .query("claude_tag_categories", &self.claude_tag_categories)
        .query("claude_tag_user_ids", &self.claude_tag_user_ids)
        .query("context_windows", &self.context_windows)
        .query("ending_at", &self.ending_at)
        .query("group_by", &self.group_by)
        .query("inference_geos", &self.inference_geos)
        .query("limit", &self.limit)
        .query("models", &self.models)
        .query("page", &self.page)
        .query("products", &self.products)
        .query("rbac_group_ids", &self.rbac_group_ids)
        .query("slack_channel_ids", &self.slack_channel_ids)
        .query("speeds", &self.speeds)
        .query("user_ids", &self.user_ids)
        .qualifiers(&[("beta", "true")])
    }
}
