// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use wire_derive::{Object, StringEnum, Union};

use crate::{
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant},
    wire::Rest,
};

/// The item type of pages returned by [`RateLimits::list`].
///
/// On the wire: a JSON object with `"type": "rate_limit"`.
///
/// [`RateLimits::list`]: crate::resources::beta::organization::rate_limits::RateLimits::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "rate_limit")]
#[non_exhaustive]
pub struct BetaOrganizationRateLimit {
    /// Identifier of this rate-limit entry. It is stable within the organization and differs between
    /// organizations; the group's own identifier is `group.id`. Pass it as `rate_limit_id` to set a
    /// workspace's overrides for this group.
    pub id: String,
    /// The rate-limit group this entry's limits apply to.
    #[wire(lazy)]
    pub group: BetaOrganizationRateLimitGroup,
    /// The limiter values that apply to this group.
    #[wire(lazy)]
    pub limits: Vec<BetaOrganizationRateLimitValue>,
    /// Model names this entry's limits apply to, including aliases. `null` when `group.type` is not
    /// `"model_group"`. The list covers the models your organization has access to, so it can differ
    /// between organizations.
    #[wire(required)]
    pub models: Option<Vec<String>>,
    pub(crate) rest: Rest,
}

/// The rate-limit group this entry's limits apply to.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaOrganizationRateLimitGroup {
    /// `"type": "model_group"`
    #[doc(alias = "model_group")]
    #[wire("model_group")]
    Model(BetaOrganizationRateLimitModelGroup),
    /// `"type": "batch"`
    #[wire("batch")]
    Batch(BetaOrganizationRateLimitBatchGroup),
    /// `"type": "token_count"`
    #[wire("token_count")]
    TokenCount(BetaOrganizationRateLimitTokenCountGroup),
    /// `"type": "files"`
    #[wire("files")]
    Files(BetaOrganizationRateLimitFilesGroup),
    /// `"type": "skills"`
    #[wire("skills")]
    Skills(BetaOrganizationRateLimitSkillsGroup),
    /// `"type": "web_search"`
    #[wire("web_search")]
    WebSearch(BetaOrganizationRateLimitWebSearchGroup),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaOrganizationRateLimitGroup {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Model(_) => "model_group",
            Self::Batch(_) => "batch",
            Self::TokenCount(_) => "token_count",
            Self::Files(_) => "files",
            Self::Skills(_) => "skills",
            Self::WebSearch(_) => "web_search",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Model(value) => Some(value.id.as_str()),
            Self::Batch(value) => Some(value.id.as_str()),
            Self::TokenCount(value) => Some(value.id.as_str()),
            Self::Files(value) => Some(value.id.as_str()),
            Self::Skills(value) => Some(value.id.as_str()),
            Self::WebSearch(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
        }
    }
}

impl From<BetaOrganizationRateLimitModelGroup> for BetaOrganizationRateLimitGroup {
    #[inline]
    fn from(value: BetaOrganizationRateLimitModelGroup) -> Self {
        Self::Model(value)
    }
}

impl From<BetaOrganizationRateLimitBatchGroup> for BetaOrganizationRateLimitGroup {
    #[inline]
    fn from(value: BetaOrganizationRateLimitBatchGroup) -> Self {
        Self::Batch(value)
    }
}

impl From<BetaOrganizationRateLimitTokenCountGroup> for BetaOrganizationRateLimitGroup {
    #[inline]
    fn from(value: BetaOrganizationRateLimitTokenCountGroup) -> Self {
        Self::TokenCount(value)
    }
}

impl From<BetaOrganizationRateLimitFilesGroup> for BetaOrganizationRateLimitGroup {
    #[inline]
    fn from(value: BetaOrganizationRateLimitFilesGroup) -> Self {
        Self::Files(value)
    }
}

impl From<BetaOrganizationRateLimitSkillsGroup> for BetaOrganizationRateLimitGroup {
    #[inline]
    fn from(value: BetaOrganizationRateLimitSkillsGroup) -> Self {
        Self::Skills(value)
    }
}

impl From<BetaOrganizationRateLimitWebSearchGroup> for BetaOrganizationRateLimitGroup {
    #[inline]
    fn from(value: BetaOrganizationRateLimitWebSearchGroup) -> Self {
        Self::WebSearch(value)
    }
}

/// Carried by the [`BetaWorkspaceRateLimitGroup::Batch`] and [`BetaOrganizationRateLimitGroup::Batch`] variants.
///
/// On the wire: a JSON object with `"type": "batch"`.
///
/// [`BetaWorkspaceRateLimitGroup::Batch`]: variant@crate::types::beta::organization::workspaces::rate_limits::BetaWorkspaceRateLimitGroup::Batch
/// [`BetaOrganizationRateLimitGroup::Batch`]: variant@crate::types::beta::organization::rate_limits::BetaOrganizationRateLimitGroup::Batch
#[derive(Clone, Object)]
#[wire(reply, tag = "batch")]
#[non_exhaustive]
pub struct BetaOrganizationRateLimitBatchGroup {
    /// Opaque identifier of the rate-limit group (for example, `rlg_01VPTCmyiu5ZLsWkcxYG2pY8`). It is
    /// the same in every organization and never changes, unlike the entry's own identifier, which differs
    /// per organization.
    pub id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWorkspaceRateLimitGroup::Files`] and [`BetaOrganizationRateLimitGroup::Files`] variants.
///
/// On the wire: a JSON object with `"type": "files"`.
///
/// [`BetaWorkspaceRateLimitGroup::Files`]: variant@crate::types::beta::organization::workspaces::rate_limits::BetaWorkspaceRateLimitGroup::Files
/// [`BetaOrganizationRateLimitGroup::Files`]: variant@crate::types::beta::organization::rate_limits::BetaOrganizationRateLimitGroup::Files
#[derive(Clone, Object)]
#[wire(reply, tag = "files")]
#[non_exhaustive]
pub struct BetaOrganizationRateLimitFilesGroup {
    /// Opaque identifier of the rate-limit group (for example, `rlg_01VPTCmyiu5ZLsWkcxYG2pY8`). It is
    /// the same in every organization and never changes, unlike the entry's own identifier, which differs
    /// per organization.
    pub id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWorkspaceRateLimitGroup::Model`] and [`BetaOrganizationRateLimitGroup::Model`] variants.
///
/// On the wire: a JSON object with `"type": "model_group"`.
///
/// [`BetaWorkspaceRateLimitGroup::Model`]: variant@crate::types::beta::organization::workspaces::rate_limits::BetaWorkspaceRateLimitGroup::Model
/// [`BetaOrganizationRateLimitGroup::Model`]: variant@crate::types::beta::organization::rate_limits::BetaOrganizationRateLimitGroup::Model
#[derive(Clone, Object)]
#[wire(reply, tag = "model_group")]
#[non_exhaustive]
pub struct BetaOrganizationRateLimitModelGroup {
    /// Opaque identifier of the rate-limit group (for example, `rlg_01VPTCmyiu5ZLsWkcxYG2pY8`). It is
    /// the same in every organization and never changes, unlike the entry's own identifier, which differs
    /// per organization.
    pub id: String,
    /// Human-readable name of the model group (for example, `Claude Sonnet 4.x`). For display only;
    /// it may change.
    pub display_name: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWorkspaceRateLimitGroup::Skills`] and [`BetaOrganizationRateLimitGroup::Skills`] variants.
///
/// On the wire: a JSON object with `"type": "skills"`.
///
/// [`BetaWorkspaceRateLimitGroup::Skills`]: variant@crate::types::beta::organization::workspaces::rate_limits::BetaWorkspaceRateLimitGroup::Skills
/// [`BetaOrganizationRateLimitGroup::Skills`]: variant@crate::types::beta::organization::rate_limits::BetaOrganizationRateLimitGroup::Skills
#[derive(Clone, Object)]
#[wire(reply, tag = "skills")]
#[non_exhaustive]
pub struct BetaOrganizationRateLimitSkillsGroup {
    /// Opaque identifier of the rate-limit group (for example, `rlg_01VPTCmyiu5ZLsWkcxYG2pY8`). It is
    /// the same in every organization and never changes, unlike the entry's own identifier, which differs
    /// per organization.
    pub id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWorkspaceRateLimitGroup::TokenCount`] and [`BetaOrganizationRateLimitGroup::TokenCount`] variants.
///
/// On the wire: a JSON object with `"type": "token_count"`.
///
/// [`BetaWorkspaceRateLimitGroup::TokenCount`]: variant@crate::types::beta::organization::workspaces::rate_limits::BetaWorkspaceRateLimitGroup::TokenCount
/// [`BetaOrganizationRateLimitGroup::TokenCount`]: variant@crate::types::beta::organization::rate_limits::BetaOrganizationRateLimitGroup::TokenCount
#[derive(Clone, Object)]
#[wire(reply, tag = "token_count")]
#[non_exhaustive]
pub struct BetaOrganizationRateLimitTokenCountGroup {
    /// Opaque identifier of the rate-limit group (for example, `rlg_01VPTCmyiu5ZLsWkcxYG2pY8`). It is
    /// the same in every organization and never changes, unlike the entry's own identifier, which differs
    /// per organization.
    pub id: String,
    pub(crate) rest: Rest,
}

/// The element type of the [`BetaOrganizationRateLimit::limits`] field.
///
/// [`BetaOrganizationRateLimit::limits`]: field@crate::types::beta::organization::rate_limits::BetaOrganizationRateLimit::limits
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaOrganizationRateLimitValue {
    /// The limiter type (for example, `requests_per_minute` or `input_tokens_per_minute_cache_aware`).
    #[wire(rename = "type")]
    pub limit_type: String,
    /// The configured limit value for this limiter type.
    pub value: i64,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWorkspaceRateLimitGroup::WebSearch`] and [`BetaOrganizationRateLimitGroup::WebSearch`] variants.
///
/// On the wire: a JSON object with `"type": "web_search"`.
///
/// [`BetaWorkspaceRateLimitGroup::WebSearch`]: variant@crate::types::beta::organization::workspaces::rate_limits::BetaWorkspaceRateLimitGroup::WebSearch
/// [`BetaOrganizationRateLimitGroup::WebSearch`]: variant@crate::types::beta::organization::rate_limits::BetaOrganizationRateLimitGroup::WebSearch
#[derive(Clone, Object)]
#[wire(reply, tag = "web_search")]
#[non_exhaustive]
pub struct BetaOrganizationRateLimitWebSearchGroup {
    /// Opaque identifier of the rate-limit group (for example, `rlg_01VPTCmyiu5ZLsWkcxYG2pY8`). It is
    /// the same in every organization and never changes, unlike the entry's own identifier, which differs
    /// per organization.
    pub id: String,
    pub(crate) rest: Rest,
}

/// Filter by group type.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum RateLimitListGroupType {
    /// Wire value: `batch`.
    Batch,
    /// Wire value: `files`.
    Files,
    /// Wire value: `model_group`.
    ModelGroup,
    /// Wire value: `skills`.
    Skills,
    /// Wire value: `token_count`.
    TokenCount,
    /// Wire value: `web_search`.
    WebSearch,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl RateLimitListGroupType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Batch => "batch",
            Self::Files => "files",
            Self::ModelGroup => "model_group",
            Self::Skills => "skills",
            Self::TokenCount => "token_count",
            Self::WebSearch => "web_search",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "batch",
            "files",
            "model_group",
            "skills",
            "token_count",
            "web_search",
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
            "batch" => Some(Self::Batch),
            "files" => Some(Self::Files),
            "model_group" => Some(Self::ModelGroup),
            "skills" => Some(Self::Skills),
            "token_count" => Some(Self::TokenCount),
            "web_search" => Some(Self::WebSearch),
            _ => None,
        }
    }
}

impl TryFrom<&str> for RateLimitListGroupType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for RateLimitListGroupType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for RateLimitListGroupType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for RateLimitListGroupType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for RateLimitListGroupType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for RateLimitListGroupType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(RateLimitListGroupType);

/// Parameters for [`RateLimits::list`](crate::resources::beta::organization::rate_limits::RateLimits::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct RateLimitListParams {
    /// Filter by group type.
    ///
    /// Sent as the `group_type` query parameter.
    pub group_type: Option<RateLimitListGroupType>,
    /// Maximum number of items to return per page. Ranges from `1` to `1000`.
    ///
    /// When omitted, every remaining entry is returned in a single page and `next_page` is `null`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Filter to the single entry containing this model. Accepts full model names and aliases. Returns
    /// 404 if the model is not found or has no rate limits for this organization.
    ///
    /// Sent as the `model` query parameter.
    pub model: Option<String>,
    /// Opaque cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
}

impl RateLimitListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter by group type.
    #[must_use]
    pub fn group_type(mut self, value: impl crate::IntoOption<RateLimitListGroupType>) -> Self {
        self.group_type = value.into_option();
        self
    }

    /// Maximum number of items to return per page. Ranges from `1` to `1000`.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Filter to the single entry containing this model. Accepts full model names and aliases. Returns
    /// 404 if the model is not found or has no rate limits for this organization.
    #[must_use]
    pub fn model(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.model = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }
}

impl RateLimitListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.rate_limits.list",
                    "/v1/organizations/rate_limits",
                )
                .query(&["group_type", "limit", "model", "page"])
            },
            http::Method::GET,
            "/v1/organizations/rate_limits",
        )
        .query("group_type", &self.group_type)
        .query("limit", &self.limit)
        .query("model", &self.model)
        .query("page", &self.page)
        .qualifiers(&[("beta", "true")])
    }
}
