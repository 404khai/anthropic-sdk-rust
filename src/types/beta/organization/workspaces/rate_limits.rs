// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownValue, UnknownVariant,
        beta::organization::rate_limits::{
            BetaOrganizationRateLimitBatchGroup, BetaOrganizationRateLimitFilesGroup,
            BetaOrganizationRateLimitModelGroup, BetaOrganizationRateLimitSkillsGroup,
            BetaOrganizationRateLimitTokenCountGroup, BetaOrganizationRateLimitWebSearchGroup,
        },
    },
    wire::{Rest, Wire},
};

/// Returned by [`RateLimits::update`].
///
/// Also the item type of pages returned by [`RateLimits::list`].
///
/// On the wire: a JSON object with `"type": "workspace_rate_limit"`.
///
/// [`RateLimits::update`]: crate::resources::beta::organization::workspaces::rate_limits::RateLimits::update
/// [`RateLimits::list`]: crate::resources::beta::organization::workspaces::rate_limits::RateLimits::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "workspace_rate_limit")]
#[non_exhaustive]
pub struct BetaWorkspaceRateLimit {
    /// The rate-limit group this entry's limits apply to.
    #[wire(lazy)]
    pub group: BetaWorkspaceRateLimitGroup,
    /// The workspace's limiter values for this group. By default only the limiter types with a workspace-level
    /// override are listed. With `include_inherited` set to `true`, the limiter types the workspace inherits
    /// from the organization are listed too, each marked by `source`.
    #[wire(lazy)]
    pub limits: Vec<BetaWorkspaceRateLimitValue>,
    /// Model names this entry's limits apply to, including aliases. `null` when `group.type` is not
    /// `"model_group"`. The list covers the models this workspace has access to, so it can differ between workspaces.
    #[wire(required)]
    pub models: Option<Vec<String>>,
    /// The `id` of the organization's RateLimit entry this entry applies to.
    pub rate_limit_id: String,
    /// ID of the Workspace this entry applies to.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

impl BetaWorkspaceRateLimit {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// The rate-limit group this entry's limits apply to.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaWorkspaceRateLimitGroup {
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

impl BetaWorkspaceRateLimitGroup {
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

impl From<BetaOrganizationRateLimitModelGroup> for BetaWorkspaceRateLimitGroup {
    #[inline]
    fn from(value: BetaOrganizationRateLimitModelGroup) -> Self {
        Self::Model(value)
    }
}

impl From<BetaOrganizationRateLimitBatchGroup> for BetaWorkspaceRateLimitGroup {
    #[inline]
    fn from(value: BetaOrganizationRateLimitBatchGroup) -> Self {
        Self::Batch(value)
    }
}

impl From<BetaOrganizationRateLimitTokenCountGroup> for BetaWorkspaceRateLimitGroup {
    #[inline]
    fn from(value: BetaOrganizationRateLimitTokenCountGroup) -> Self {
        Self::TokenCount(value)
    }
}

impl From<BetaOrganizationRateLimitFilesGroup> for BetaWorkspaceRateLimitGroup {
    #[inline]
    fn from(value: BetaOrganizationRateLimitFilesGroup) -> Self {
        Self::Files(value)
    }
}

impl From<BetaOrganizationRateLimitSkillsGroup> for BetaWorkspaceRateLimitGroup {
    #[inline]
    fn from(value: BetaOrganizationRateLimitSkillsGroup) -> Self {
        Self::Skills(value)
    }
}

impl From<BetaOrganizationRateLimitWebSearchGroup> for BetaWorkspaceRateLimitGroup {
    #[inline]
    fn from(value: BetaOrganizationRateLimitWebSearchGroup) -> Self {
        Self::WebSearch(value)
    }
}

/// Carried by the [`BetaWorkspaceRateLimitValueSource::Organization`] variant.
///
/// On the wire: a JSON object with `"type": "organization"`.
///
/// [`BetaWorkspaceRateLimitValueSource::Organization`]: variant@crate::types::beta::organization::workspaces::rate_limits::BetaWorkspaceRateLimitValueSource::Organization
#[derive(Clone, Object)]
#[wire(reply, tag = "organization")]
#[non_exhaustive]
pub struct BetaWorkspaceRateLimitOrganizationSource {
    pub(crate) rest: Rest,
}

/// Rate limiter type. `input_tokens_per_minute` counts every input token, cache reads included. `input_tokens_per_minute_cache_aware`
/// does not count cache reads, and on current models the organization's input-token limit usually has
/// this type. A workspace limit of either type applies alongside the organization's limit, not in place
/// of it. Because cache reads count toward an `input_tokens_per_minute` limit, it can reject requests
/// that read mostly from the cache while the organization's limit still has room.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaWorkspaceRateLimitType {
    /// Wire value: `fast_itpmca`.
    FastItpmca,
    /// Wire value: `fast_otpm`.
    FastOtpm,
    /// Wire value: `input_tokens_per_minute`.
    InputTokensPerMinute,
    /// Wire value: `input_tokens_per_minute_cache_aware`.
    InputTokensPerMinuteCacheAware,
    /// Wire value: `output_tokens_per_minute`.
    OutputTokensPerMinute,
    /// Wire value: `requests_per_minute`.
    RequestsPerMinute,
    /// Wire value: `tokens_per_day`.
    TokensPerDay,
    /// Wire value: `tokens_per_minute`.
    TokensPerMinute,
    /// Wire value: `tool_uses_per_second`.
    ToolUsesPerSecond,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaWorkspaceRateLimitType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::FastItpmca => "fast_itpmca",
            Self::FastOtpm => "fast_otpm",
            Self::InputTokensPerMinute => "input_tokens_per_minute",
            Self::InputTokensPerMinuteCacheAware => "input_tokens_per_minute_cache_aware",
            Self::OutputTokensPerMinute => "output_tokens_per_minute",
            Self::RequestsPerMinute => "requests_per_minute",
            Self::TokensPerDay => "tokens_per_day",
            Self::TokensPerMinute => "tokens_per_minute",
            Self::ToolUsesPerSecond => "tool_uses_per_second",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "fast_itpmca",
            "fast_otpm",
            "input_tokens_per_minute",
            "input_tokens_per_minute_cache_aware",
            "output_tokens_per_minute",
            "requests_per_minute",
            "tokens_per_day",
            "tokens_per_minute",
            "tool_uses_per_second",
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
            "fast_itpmca" => Some(Self::FastItpmca),
            "fast_otpm" => Some(Self::FastOtpm),
            "input_tokens_per_minute" => Some(Self::InputTokensPerMinute),
            "input_tokens_per_minute_cache_aware" => Some(Self::InputTokensPerMinuteCacheAware),
            "output_tokens_per_minute" => Some(Self::OutputTokensPerMinute),
            "requests_per_minute" => Some(Self::RequestsPerMinute),
            "tokens_per_day" => Some(Self::TokensPerDay),
            "tokens_per_minute" => Some(Self::TokensPerMinute),
            "tool_uses_per_second" => Some(Self::ToolUsesPerSecond),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaWorkspaceRateLimitType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaWorkspaceRateLimitType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaWorkspaceRateLimitType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaWorkspaceRateLimitType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaWorkspaceRateLimitType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaWorkspaceRateLimitType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The element type of the `limits` parameter of [`RateLimitUpdateParams`].
///
/// [`RateLimitUpdateParams`]: crate::types::beta::organization::workspaces::rate_limits::RateLimitUpdateParams
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaWorkspaceRateLimitUpdateValue {
    /// Rate limiter type. `input_tokens_per_minute` counts every input token, cache reads included. `input_tokens_per_minute_cache_aware`
    /// does not count cache reads, and on current models the organization's input-token limit usually
    /// has this type. A workspace limit of either type applies alongside the organization's limit, not
    /// in place of it. Because cache reads count toward an `input_tokens_per_minute` limit, it can reject
    /// requests that read mostly from the cache while the organization's limit still has room.
    #[wire(rename = "type")]
    pub limit_type: BetaWorkspaceRateLimitType,
    /// New limit value. Set to null to clear the workspace override and fall back to the organization limit.
    #[wire(required)]
    pub value: Option<i64>,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaWorkspaceRateLimitUpdateValue`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `limit_type`
/// - `value`
#[must_use]
pub struct BetaWorkspaceRateLimitUpdateValueBuilder<_S>(
    BetaWorkspaceRateLimitUpdateValue,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum limit_type {}

    #[derive(Debug)]
    pub enum value {}

    impl BetaWorkspaceRateLimitUpdateValue {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaWorkspaceRateLimitUpdateValueBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaWorkspaceRateLimitUpdateValueBuilder<(Unset<limit_type>, Unset<value>)> {
            let blank = Self {
                limit_type: Wire::empty(),
                value: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaWorkspaceRateLimitUpdateValueBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaWorkspaceRateLimitUpdateValueBuilder<(_S1, _S2)> {
    /// Rate limiter type. `input_tokens_per_minute` counts every input token, cache reads included. `input_tokens_per_minute_cache_aware`
    /// does not count cache reads, and on current models the organization's input-token limit usually
    /// has this type. A workspace limit of either type applies alongside the organization's limit, not
    /// in place of it. Because cache reads count toward an `input_tokens_per_minute` limit, it can reject
    /// requests that read mostly from the cache while the organization's limit still has room.
    #[inline]
    pub fn limit_type(
        mut self,
        value: impl Into<BetaWorkspaceRateLimitType>,
    ) -> BetaWorkspaceRateLimitUpdateValueBuilder<(Set, _S2)> {
        self.0.limit_type = value.into();
        BetaWorkspaceRateLimitUpdateValueBuilder(self.0, PhantomData)
    }

    /// New limit value. Set to null to clear the workspace override and fall back to the organization limit.
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn value(
        mut self,
        value: impl crate::ValueOrNull<i64>,
    ) -> BetaWorkspaceRateLimitUpdateValueBuilder<(_S1, Set)> {
        self.0.value = value.into_option();
        BetaWorkspaceRateLimitUpdateValueBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaWorkspaceRateLimitUpdateValue
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaWorkspaceRateLimitUpdateValueBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaWorkspaceRateLimitUpdateValue::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaWorkspaceRateLimitUpdateValueBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaWorkspaceRateLimitUpdateValueBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaWorkspaceRateLimitUpdateValueBuilder")
            .field(&self.0)
            .finish()
    }
}

/// The element type of the [`BetaWorkspaceRateLimit::limits`] field.
///
/// [`BetaWorkspaceRateLimit::limits`]: field@crate::types::beta::organization::workspaces::rate_limits::BetaWorkspaceRateLimit::limits
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaWorkspaceRateLimitValue {
    /// The organization-level value for the same limiter type, for reference. `null` when the organization
    /// has no limit configured for this limiter type.
    #[wire(required)]
    pub org_limit: Option<i64>,
    /// Where `value` comes from. `organization` values are listed only when `include_inherited` is `true`,
    /// and then `value` equals `org_limit`.
    #[wire(lazy)]
    pub source: BetaWorkspaceRateLimitValueSource,
    /// The limiter type (for example, `requests_per_minute` or `input_tokens_per_minute_cache_aware`).
    #[wire(rename = "type")]
    pub limit_type: String,
    /// The workspace's value for this limiter type: the workspace-level override when `source.type`
    /// is `workspace`, otherwise the organization's value.
    pub value: i64,
    pub(crate) rest: Rest,
}

/// Where `value` comes from. `organization` values are listed only when `include_inherited` is `true`,
/// and then `value` equals `org_limit`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaWorkspaceRateLimitValueSource {
    /// `"type": "workspace"`
    #[wire("workspace")]
    Workspace(BetaWorkspaceRateLimitWorkspaceSource),
    /// `"type": "organization"`
    #[wire("organization")]
    Organization(BetaWorkspaceRateLimitOrganizationSource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaWorkspaceRateLimitValueSource {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Workspace(_) => "workspace",
            Self::Organization(_) => "organization",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaWorkspaceRateLimitWorkspaceSource> for BetaWorkspaceRateLimitValueSource {
    #[inline]
    fn from(value: BetaWorkspaceRateLimitWorkspaceSource) -> Self {
        Self::Workspace(value)
    }
}

impl From<BetaWorkspaceRateLimitOrganizationSource> for BetaWorkspaceRateLimitValueSource {
    #[inline]
    fn from(value: BetaWorkspaceRateLimitOrganizationSource) -> Self {
        Self::Organization(value)
    }
}

/// Carried by the [`BetaWorkspaceRateLimitValueSource::Workspace`] variant.
///
/// On the wire: a JSON object with `"type": "workspace"`.
///
/// [`BetaWorkspaceRateLimitValueSource::Workspace`]: variant@crate::types::beta::organization::workspaces::rate_limits::BetaWorkspaceRateLimitValueSource::Workspace
#[derive(Clone, Object)]
#[wire(reply, tag = "workspace")]
#[non_exhaustive]
pub struct BetaWorkspaceRateLimitWorkspaceSource {
    pub(crate) rest: Rest,
}

/// Parameters for [`RateLimits::update`](crate::resources::beta::organization::workspaces::rate_limits::RateLimits::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct RateLimitUpdateParams {
    /// The ID of the workspace.
    #[wire(beside)]
    pub workspace_id: String,
    /// The `id` of the organization's rate-limit entry to set overrides for.
    #[wire(beside)]
    pub rate_limit_id: String,
    /// Limits to set or clear. Unspecified limit types are unchanged.
    pub limits: Vec<BetaWorkspaceRateLimitUpdateValue>,
    pub(crate) rest: Rest,
}

impl RateLimitUpdateParams {
    /// Limits to set or clear. Unspecified limit types are unchanged.
    #[must_use]
    pub fn limits(
        mut self,
        value: impl IntoIterator<Item = BetaWorkspaceRateLimitUpdateValue>,
    ) -> Self {
        self.limits = value.into_iter().collect();
        self.rest.reset(Self::SHAPE, "limits");
        self
    }

    /// Appends to [`limits`](field@Self::limits).
    #[must_use]
    pub fn add_limit(mut self, value: impl Into<BetaWorkspaceRateLimitUpdateValue>) -> Self {
        self.limits.push(value.into());
        self
    }
}

/// A builder for [`RateLimitUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `workspace_id`
/// - `rate_limit_id`
/// - `limits`
#[must_use]
pub struct RateLimitUpdateParamsBuilder<_S>(RateLimitUpdateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum workspace_id {}

    #[derive(Debug)]
    pub enum rate_limit_id {}

    #[derive(Debug)]
    pub enum limits {}

    impl RateLimitUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](RateLimitUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> RateLimitUpdateParamsBuilder<(Unset<workspace_id>, Unset<rate_limit_id>, Unset<limits>)>
        {
            let blank = Self {
                workspace_id: Wire::empty(),
                rate_limit_id: Wire::empty(),
                limits: Wire::empty(),
                rest: Rest::NONE,
            };
            RateLimitUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> RateLimitUpdateParamsBuilder<(_S1, _S2, _S3)> {
    /// Sets [`workspace_id`](field@RateLimitUpdateParams::workspace_id).
    #[inline]
    pub fn workspace_id(
        mut self,
        value: impl Into<String>,
    ) -> RateLimitUpdateParamsBuilder<(Set, _S2, _S3)> {
        self.0.workspace_id = value.into();
        RateLimitUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`rate_limit_id`](field@RateLimitUpdateParams::rate_limit_id).
    #[inline]
    pub fn rate_limit_id(
        mut self,
        value: impl Into<String>,
    ) -> RateLimitUpdateParamsBuilder<(_S1, Set, _S3)> {
        self.0.rate_limit_id = value.into();
        RateLimitUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Limits to set or clear. Unspecified limit types are unchanged.
    #[inline]
    pub fn limits(
        mut self,
        value: impl IntoIterator<Item = BetaWorkspaceRateLimitUpdateValue>,
    ) -> RateLimitUpdateParamsBuilder<(_S1, _S2, Set)> {
        self.0 = self.0.limits(value);
        RateLimitUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Appends to [`limits`](field@RateLimitUpdateParams::limits).
    #[inline]
    pub fn add_limit(
        mut self,
        value: impl Into<BetaWorkspaceRateLimitUpdateValue>,
    ) -> RateLimitUpdateParamsBuilder<(_S1, _S2, Set)> {
        self.0 = self.0.add_limit(value);
        RateLimitUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> RateLimitUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> RateLimitUpdateParamsBuilder<_S> {
    /// Sets a field by its JSON name, as [`RateLimitUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for RateLimitUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for RateLimitUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("RateLimitUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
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

/// Parameters for [`RateLimits::list`](crate::resources::beta::organization::workspaces::rate_limits::RateLimits::list).
///
/// `workspace_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RateLimitListParams {
    /// The ID of the workspace.
    pub workspace_id: String,
    /// Filter by group type.
    ///
    /// Sent as the `group_type` query parameter.
    pub group_type: Option<RateLimitListGroupType>,
    /// Also list the limiter values the workspace inherits from the organization, including groups with
    /// no workspace-level override.
    ///
    /// Sent as the `include_inherited` query parameter.
    pub include_inherited: Option<bool>,
    /// Maximum number of items to return per page. Ranges from `1` to `1000`.
    ///
    /// When omitted, every remaining entry is returned in a single page and `next_page` is `null`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Opaque cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
}

impl RateLimitListParams {
    /// Creates the params from the required `workspace_id`.
    #[must_use]
    pub fn new(workspace_id: impl Into<String>) -> Self {
        Self {
            workspace_id: workspace_id.into(),
            group_type: None,
            include_inherited: None,
            limit: None,
            page: None,
        }
    }

    /// Filter by group type.
    #[must_use]
    pub fn group_type(mut self, value: impl crate::IntoOption<RateLimitListGroupType>) -> Self {
        self.group_type = value.into_option();
        self
    }

    /// Also list the limiter values the workspace inherits from the organization, including groups with
    /// no workspace-level override.
    #[must_use]
    pub fn include_inherited(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_inherited = value.into_option();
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

    /// Opaque cursor from a previous response's `next_page`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }
}

impl IntoParams<RateLimitListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<RateLimitListParams> {
        RateLimitListParams::new(self)
    }
}

impl IntoParams<RateLimitListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<RateLimitListParams> {
        RateLimitListParams::new(self)
    }
}

impl IntoParams<RateLimitListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<RateLimitListParams> {
        RateLimitListParams::new(self)
    }
}

impl RateLimitUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/workspaces/{}/rate_limits/{}",
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?,
            crate::dispatch::path_segment("rate_limit_id", &self.rate_limit_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.workspaces.rate_limits.update",
                    "/v1/organizations/workspaces/{workspace_id}/rate_limits/{rate_limit_id}",
                )
                .path_ids(&[
                    "anthropic.organization.workspace.id",
                    "anthropic.organization.workspace.rate_limit.id",
                ])
            },
            http::Method::POST,
            path,
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl RateLimitListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/workspaces/{}/rate_limits",
            crate::dispatch::path_segment("workspace_id", &self.workspace_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.workspaces.rate_limits.list",
                    "/v1/organizations/workspaces/{workspace_id}/rate_limits",
                )
                .query(&["group_type", "include_inherited", "limit", "page"])
                .path_ids(&["anthropic.organization.workspace.id"])
            },
            http::Method::GET,
            path,
        )
        .query("group_type", &self.group_type)
        .query("include_inherited", &self.include_inherited)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .qualifiers(&[("beta", "true")]))
    }
}
