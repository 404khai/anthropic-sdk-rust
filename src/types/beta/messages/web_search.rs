// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The element type carried by the [`BetaWebSearchToolResultBlockContent::Results`] variant.
///
/// On the wire: a JSON object with `"type": "web_search_result"`.
///
/// [`BetaWebSearchToolResultBlockContent::Results`]: variant@crate::types::beta::messages::BetaWebSearchToolResultBlockContent::Results
#[derive(Clone, Object)]
#[wire(reply, tag = "web_search_result")]
#[non_exhaustive]
pub struct BetaWebSearchResultBlock {
    /// The `encrypted_content` field.
    pub encrypted_content: String,
    /// The `page_age` field.
    #[wire(required)]
    pub page_age: Option<String>,
    /// The `title` field.
    pub title: String,
    /// The `url` field.
    pub url: String,
    pub(crate) rest: Rest,
}

/// The element type carried by the [`BetaWebSearchToolResultBlockParamContent::Results`] variant.
///
/// On the wire: a JSON object with `"type": "web_search_result"`.
///
/// [`BetaWebSearchToolResultBlockParamContent::Results`]: variant@crate::types::beta::messages::BetaWebSearchToolResultBlockParamContent::Results
#[derive(Clone, Object)]
#[wire(request, tag = "web_search_result")]
#[non_exhaustive]
pub struct BetaWebSearchResultBlockParam {
    /// The `encrypted_content` field.
    pub encrypted_content: String,
    /// The `title` field.
    pub title: String,
    /// The `url` field.
    pub url: String,
    /// The `page_age` field.
    pub page_age: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaWebSearchResultBlockParam {
    /// Sets [`page_age`](field@Self::page_age).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn page_age(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.page_age = value.into();
        self
    }
}

/// A builder for [`BetaWebSearchResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `encrypted_content`
/// - `title`
/// - `url`
#[must_use]
pub struct BetaWebSearchResultBlockParamBuilder<_S>(
    BetaWebSearchResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum encrypted_content {}

    #[derive(Debug)]
    pub enum title {}

    #[derive(Debug)]
    pub enum url {}

    impl BetaWebSearchResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaWebSearchResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaWebSearchResultBlockParamBuilder<(
            Unset<encrypted_content>,
            Unset<title>,
            Unset<url>,
        )> {
            let blank = Self {
                encrypted_content: Wire::empty(),
                title: Wire::empty(),
                url: Wire::empty(),
                page_age: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaWebSearchResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> BetaWebSearchResultBlockParamBuilder<(_S1, _S2, _S3)> {
    /// Sets [`encrypted_content`](field@BetaWebSearchResultBlockParam::encrypted_content).
    #[inline]
    pub fn encrypted_content(
        mut self,
        value: impl Into<String>,
    ) -> BetaWebSearchResultBlockParamBuilder<(Set, _S2, _S3)> {
        self.0.encrypted_content = value.into();
        BetaWebSearchResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`title`](field@BetaWebSearchResultBlockParam::title).
    #[inline]
    pub fn title(
        mut self,
        value: impl Into<String>,
    ) -> BetaWebSearchResultBlockParamBuilder<(_S1, Set, _S3)> {
        self.0.title = value.into();
        BetaWebSearchResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`url`](field@BetaWebSearchResultBlockParam::url).
    #[inline]
    pub fn url(
        mut self,
        value: impl Into<String>,
    ) -> BetaWebSearchResultBlockParamBuilder<(_S1, _S2, Set)> {
        self.0.url = value.into();
        BetaWebSearchResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaWebSearchResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> BetaWebSearchResultBlockParamBuilder<_S> {
    /// Sets [`page_age`](field@BetaWebSearchResultBlockParam::page_age).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn page_age(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.page_age(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaWebSearchResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaWebSearchResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaWebSearchResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaWebSearchResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaWebSearchResultBlock> for BetaWebSearchResultBlockParam {
    #[inline]
    fn from(value: BetaWebSearchResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            encrypted_content: value.encrypted_content,
            title: value.title,
            url: value.url,
            page_age: Nullable::some_or_unset(value.page_age),
            rest: value
                .rest
                .convert(BetaWebSearchResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`BetaToolUnion::WebSearch20250305`], [`MessageCountTokensTool::WebSearch20250305`],
/// and [`BetaResponseToolUnion::WebSearch20250305`] variants.
///
/// On the wire: a JSON object with `"type": "web_search_20250305"` and `"name": "web_search"`.
///
/// [`BetaToolUnion::WebSearch20250305`]: variant@crate::types::beta::messages::BetaToolUnion::WebSearch20250305
/// [`BetaResponseToolUnion::WebSearch20250305`]: variant@crate::types::beta::messages::BetaResponseToolUnion::WebSearch20250305
/// [`MessageCountTokensTool::WebSearch20250305`]: variant@crate::types::beta::messages::MessageCountTokensTool::WebSearch20250305
#[derive(Clone, Default, Object)]
#[wire(both, tag = "web_search_20250305", constant("name" = "web_search"))]
#[non_exhaustive]
pub struct BetaWebSearchTool20250305 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// If provided, only these domains will be included in results. Cannot be used alongside `blocked_domains`.
    pub allowed_domains: Nullable<Vec<String>>,
    /// If provided, these domains will never appear in results. Cannot be used alongside `allowed_domains`.
    pub blocked_domains: Nullable<Vec<String>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// Maximum number of times the tool can be used in the API request.
    pub max_uses: Nullable<i64>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    /// Parameters for the user's location. Used to provide more relevant search results.
    #[wire(lazy)]
    pub user_location: Nullable<BetaUserLocation>,
    pub(crate) rest: Rest,
}

impl BetaWebSearchTool20250305 {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.allowed_callers = value.into_option();
        self
    }

    /// If provided, only these domains will be included in results. Cannot be used alongside `blocked_domains`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn allowed_domains(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.allowed_domains = value.into();
        self
    }

    /// If provided, these domains will never appear in results. Cannot be used alongside `allowed_domains`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn blocked_domains(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.blocked_domains = value.into();
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// Maximum number of times the tool can be used in the API request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_uses(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_uses = value.into();
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Parameters for the user's location. Used to provide more relevant search results.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn user_location(mut self, value: impl crate::IntoNullable<BetaUserLocation>) -> Self {
        self.user_location = value.into();
        self
    }

    /// Returns the `name` field. It is normally `web_search`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Carried by the [`BetaToolUnion::WebSearch20260209`], [`MessageCountTokensTool::WebSearch20260209`],
/// and [`BetaResponseToolUnion::WebSearch20260209`] variants.
///
/// On the wire: a JSON object with `"type": "web_search_20260209"` and `"name": "web_search"`.
///
/// [`BetaToolUnion::WebSearch20260209`]: variant@crate::types::beta::messages::BetaToolUnion::WebSearch20260209
/// [`BetaResponseToolUnion::WebSearch20260209`]: variant@crate::types::beta::messages::BetaResponseToolUnion::WebSearch20260209
/// [`MessageCountTokensTool::WebSearch20260209`]: variant@crate::types::beta::messages::MessageCountTokensTool::WebSearch20260209
#[derive(Clone, Default, Object)]
#[wire(both, tag = "web_search_20260209", constant("name" = "web_search"))]
#[non_exhaustive]
pub struct BetaWebSearchTool20260209 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// If provided, only these domains will be included in results. Cannot be used alongside `blocked_domains`.
    pub allowed_domains: Nullable<Vec<String>>,
    /// If provided, these domains will never appear in results. Cannot be used alongside `allowed_domains`.
    pub blocked_domains: Nullable<Vec<String>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// Maximum number of times the tool can be used in the API request.
    pub max_uses: Nullable<i64>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    /// Parameters for the user's location. Used to provide more relevant search results.
    #[wire(lazy)]
    pub user_location: Nullable<BetaUserLocation>,
    pub(crate) rest: Rest,
}

impl BetaWebSearchTool20260209 {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.allowed_callers = value.into_option();
        self
    }

    /// If provided, only these domains will be included in results. Cannot be used alongside `blocked_domains`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn allowed_domains(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.allowed_domains = value.into();
        self
    }

    /// If provided, these domains will never appear in results. Cannot be used alongside `allowed_domains`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn blocked_domains(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.blocked_domains = value.into();
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// Maximum number of times the tool can be used in the API request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_uses(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_uses = value.into();
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Parameters for the user's location. Used to provide more relevant search results.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn user_location(mut self, value: impl crate::IntoNullable<BetaUserLocation>) -> Self {
        self.user_location = value.into();
        self
    }

    /// Returns the `name` field. It is normally `web_search`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Carried by the [`BetaToolUnion::WebSearch20260318`], [`MessageCountTokensTool::WebSearch20260318`],
/// and [`BetaResponseToolUnion::WebSearch20260318`] variants.
///
/// On the wire: a JSON object with `"type": "web_search_20260318"` and `"name": "web_search"`.
///
/// [`BetaToolUnion::WebSearch20260318`]: variant@crate::types::beta::messages::BetaToolUnion::WebSearch20260318
/// [`BetaResponseToolUnion::WebSearch20260318`]: variant@crate::types::beta::messages::BetaResponseToolUnion::WebSearch20260318
/// [`MessageCountTokensTool::WebSearch20260318`]: variant@crate::types::beta::messages::MessageCountTokensTool::WebSearch20260318
#[derive(Clone, Default, Object)]
#[wire(both, tag = "web_search_20260318", constant("name" = "web_search"))]
#[non_exhaustive]
pub struct BetaWebSearchTool20260318 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// If provided, only these domains will be included in results. Cannot be used alongside `blocked_domains`.
    pub allowed_domains: Nullable<Vec<String>>,
    /// If provided, these domains will never appear in results. Cannot be used alongside `allowed_domains`.
    pub blocked_domains: Nullable<Vec<String>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// Maximum number of times the tool can be used in the API request.
    pub max_uses: Nullable<i64>,
    /// How this tool's result blocks appear in the API response when the result was consumed by a completed
    /// code_execution call in the same turn. 'full' returns the complete content (default). 'excluded'
    /// drops the nested server_tool_use and result block pair entirely. Results from direct calls, or
    /// from code_execution calls that paused before completing, are always returned in full so they can
    /// be sent back on the next turn.
    pub response_inclusion: Option<BetaWebSearchTool20260318ResponseInclusion>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    /// Parameters for the user's location. Used to provide more relevant search results.
    #[wire(lazy)]
    pub user_location: Nullable<BetaUserLocation>,
    pub(crate) rest: Rest,
}

impl BetaWebSearchTool20260318 {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.allowed_callers = value.into_option();
        self
    }

    /// If provided, only these domains will be included in results. Cannot be used alongside `blocked_domains`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn allowed_domains(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.allowed_domains = value.into();
        self
    }

    /// If provided, these domains will never appear in results. Cannot be used alongside `allowed_domains`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn blocked_domains(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.blocked_domains = value.into();
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// Maximum number of times the tool can be used in the API request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_uses(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_uses = value.into();
        self
    }

    /// How this tool's result blocks appear in the API response when the result was consumed by a completed
    /// code_execution call in the same turn. 'full' returns the complete content (default). 'excluded'
    /// drops the nested server_tool_use and result block pair entirely. Results from direct calls, or
    /// from code_execution calls that paused before completing, are always returned in full so they can
    /// be sent back on the next turn.
    #[must_use]
    pub fn response_inclusion(
        mut self,
        value: impl crate::IntoOption<BetaWebSearchTool20260318ResponseInclusion>,
    ) -> Self {
        self.response_inclusion = value.into_option();
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Parameters for the user's location. Used to provide more relevant search results.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn user_location(mut self, value: impl crate::IntoNullable<BetaUserLocation>) -> Self {
        self.user_location = value.into();
        self
    }

    /// Returns the `name` field. It is normally `web_search`, but a newer version of the API may send
    /// another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// How this tool's result blocks appear in the API response when the result was consumed by a completed
/// code_execution call in the same turn. 'full' returns the complete content (default). 'excluded' drops
/// the nested server_tool_use and result block pair entirely. Results from direct calls, or from code_execution
/// calls that paused before completing, are always returned in full so they can be sent back on the next turn.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaWebSearchTool20260318ResponseInclusion {
    /// Wire value: `full`.
    Full,
    /// Wire value: `excluded`.
    Excluded,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaWebSearchTool20260318ResponseInclusion {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Full => "full",
            Self::Excluded => "excluded",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["full", "excluded"]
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
            "full" => Some(Self::Full),
            "excluded" => Some(Self::Excluded),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaWebSearchTool20260318ResponseInclusion {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaWebSearchTool20260318ResponseInclusion {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaWebSearchTool20260318ResponseInclusion {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaWebSearchTool20260318ResponseInclusion {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaWebSearchTool20260318ResponseInclusion {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaWebSearchTool20260318ResponseInclusion {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaWebSearchTool20260318ResponseInclusion);

/// Carried by the [`BetaWebSearchToolResultBlockParamContent::RequestError`] variant.
///
/// On the wire: a JSON object with `"type": "web_search_tool_result_error"`.
///
/// [`BetaWebSearchToolResultBlockParamContent::RequestError`]: variant@crate::types::beta::messages::BetaWebSearchToolResultBlockParamContent::RequestError
#[derive(Clone, Object)]
#[wire(request, tag = "web_search_tool_result_error")]
#[non_exhaustive]
pub struct BetaWebSearchToolRequestErrorObject {
    /// The `error_code` field.
    pub error_code: BetaWebSearchToolResultErrorCode,
    pub(crate) rest: Rest,
}

impl BetaWebSearchToolRequestErrorObject {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(error_code: impl Into<BetaWebSearchToolResultErrorCode>) -> Self {
        Self {
            error_code: error_code.into(),
            rest: Rest::NONE,
        }
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaWebSearchToolResultErrorObject> for BetaWebSearchToolRequestErrorObject {
    #[inline]
    fn from(value: BetaWebSearchToolResultErrorObject) -> Self {
        crate::wire::promote_unknown_fields(Self {
            error_code: value.error_code,
            rest: value
                .rest
                .convert(BetaWebSearchToolResultErrorObject::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`BetaContentBlock::WebSearchToolResult`] and [`BetaContentBlockStartEventContentBlock::WebSearchToolResult`] variants.
///
/// On the wire: a JSON object with `"type": "web_search_tool_result"`.
///
/// [`BetaContentBlock::WebSearchToolResult`]: variant@crate::types::beta::messages::BetaContentBlock::WebSearchToolResult
/// [`BetaContentBlockStartEventContentBlock::WebSearchToolResult`]: variant@crate::types::beta::messages::BetaContentBlockStartEventContentBlock::WebSearchToolResult
#[derive(Clone, Object)]
#[wire(reply, tag = "web_search_tool_result")]
#[non_exhaustive]
pub struct BetaWebSearchToolResultBlock {
    /// The `content` field.
    #[wire(lazy)]
    pub content: BetaWebSearchToolResultBlockContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    /// The `caller` field.
    #[wire(lazy)]
    pub caller: Option<BetaWebSearchToolResultBlockCaller>,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaWebSearchToolResultBlock::caller`] field.
///
/// [`BetaWebSearchToolResultBlock::caller`]: field@crate::types::beta::messages::BetaWebSearchToolResultBlock::caller
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaWebSearchToolResultBlockCaller {
    /// Tool invocation directly from the model.
    ///
    /// `"type": "direct"`
    #[wire("direct")]
    Direct(BetaDirectCaller),
    /// Tool invocation generated by a server-side tool.
    ///
    /// `"type": "code_execution_20250825"`
    #[wire("code_execution_20250825", getter_name = "as_code_execution_20250825")]
    CodeExecution20250825(BetaServerToolCaller),
    /// `"type": "code_execution_20260120"`
    #[wire("code_execution_20260120", getter_name = "as_code_execution_20260120")]
    CodeExecution20260120(BetaServerToolCaller20260120),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaWebSearchToolResultBlockCaller {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Direct(_) => "direct",
            Self::CodeExecution20250825(_) => "code_execution_20250825",
            Self::CodeExecution20260120(_) => "code_execution_20260120",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `tool_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn tool_id(&self) -> Option<&str> {
        match self {
            Self::CodeExecution20250825(value) => Some(value.tool_id.as_str()),
            Self::CodeExecution20260120(value) => Some(value.tool_id.as_str()),
            Self::Unknown(value) => value.as_json()["tool_id"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaDirectCaller> for BetaWebSearchToolResultBlockCaller {
    #[inline]
    fn from(value: BetaDirectCaller) -> Self {
        Self::Direct(value)
    }
}

impl From<BetaServerToolCaller> for BetaWebSearchToolResultBlockCaller {
    #[inline]
    fn from(value: BetaServerToolCaller) -> Self {
        Self::CodeExecution20250825(value)
    }
}

impl From<BetaServerToolCaller20260120> for BetaWebSearchToolResultBlockCaller {
    #[inline]
    fn from(value: BetaServerToolCaller20260120) -> Self {
        Self::CodeExecution20260120(value)
    }
}

/// The type of the [`BetaWebSearchToolResultBlock::content`] field.
///
/// [`BetaWebSearchToolResultBlock::content`]: field@crate::types::beta::messages::BetaWebSearchToolResultBlock::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum BetaWebSearchToolResultBlockContent {
    /// A JSON object with `"type": "web_search_tool_result_error"`.
    Error(BetaWebSearchToolResultErrorObject),
    /// A JSON array.
    Results(Vec<BetaWebSearchResultBlock>),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl From<BetaWebSearchToolResultErrorObject> for BetaWebSearchToolResultBlockContent {
    #[inline]
    fn from(value: BetaWebSearchToolResultErrorObject) -> Self {
        Self::Error(value)
    }
}

impl From<Vec<BetaWebSearchResultBlock>> for BetaWebSearchToolResultBlockContent {
    #[inline]
    fn from(value: Vec<BetaWebSearchResultBlock>) -> Self {
        Self::Results(value)
    }
}

/// Carried by the [`BetaContentBlockParam::WebSearchToolResult`] variant.
///
/// On the wire: a JSON object with `"type": "web_search_tool_result"`.
///
/// [`BetaContentBlockParam::WebSearchToolResult`]: variant@crate::types::beta::messages::BetaContentBlockParam::WebSearchToolResult
#[derive(Clone, Object)]
#[wire(request, tag = "web_search_tool_result")]
#[non_exhaustive]
pub struct BetaWebSearchToolResultBlockParam {
    /// The `content` field.
    pub content: BetaWebSearchToolResultBlockParamContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    /// The `caller` field.
    pub caller: Option<BetaWebSearchToolResultBlockParamCaller>,
    pub(crate) rest: Rest,
}

impl BetaWebSearchToolResultBlockParam {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// Sets [`caller`](field@Self::caller).
    #[must_use]
    pub fn caller(
        mut self,
        value: impl crate::IntoOption<BetaWebSearchToolResultBlockParamCaller>,
    ) -> Self {
        self.caller = value.into_option();
        self
    }
}

/// A builder for [`BetaWebSearchToolResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `tool_use_id`
#[must_use]
pub struct BetaWebSearchToolResultBlockParamBuilder<_S>(
    BetaWebSearchToolResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum tool_use_id {}

    impl BetaWebSearchToolResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaWebSearchToolResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaWebSearchToolResultBlockParamBuilder<(Unset<content>, Unset<tool_use_id>)> {
            let blank = Self {
                content: Wire::empty(),
                tool_use_id: Wire::empty(),
                cache_control: Wire::empty(),
                caller: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaWebSearchToolResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaWebSearchToolResultBlockParamBuilder<(_S1, _S2)> {
    /// Sets [`content`](field@BetaWebSearchToolResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl Into<BetaWebSearchToolResultBlockParamContent>,
    ) -> BetaWebSearchToolResultBlockParamBuilder<(Set, _S2)> {
        self.0.content = value.into();
        BetaWebSearchToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`tool_use_id`](field@BetaWebSearchToolResultBlockParam::tool_use_id).
    #[inline]
    pub fn tool_use_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaWebSearchToolResultBlockParamBuilder<(_S1, Set)> {
        self.0.tool_use_id = value.into();
        BetaWebSearchToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaWebSearchToolResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaWebSearchToolResultBlockParamBuilder<_S> {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// Sets [`caller`](field@BetaWebSearchToolResultBlockParam::caller).
    #[inline]
    pub fn caller(
        mut self,
        value: impl crate::IntoOption<BetaWebSearchToolResultBlockParamCaller>,
    ) -> Self {
        self.0 = self.0.caller(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaWebSearchToolResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaWebSearchToolResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaWebSearchToolResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaWebSearchToolResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaWebSearchToolResultBlock> for BetaWebSearchToolResultBlockParam {
    #[inline]
    fn from(value: BetaWebSearchToolResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content.into(),
            tool_use_id: value.tool_use_id,
            cache_control: Nullable::Unset,
            caller: value.caller.map(Into::into),
            rest: value
                .rest
                .convert(BetaWebSearchToolResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`BetaWebSearchToolResultBlockParam::caller`] field.
///
/// [`BetaWebSearchToolResultBlockParam::caller`]: field@crate::types::beta::messages::BetaWebSearchToolResultBlockParam::caller
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaWebSearchToolResultBlockParamCaller {
    /// Tool invocation directly from the model.
    ///
    /// `"type": "direct"`
    #[wire("direct")]
    Direct(BetaDirectCaller),
    /// Tool invocation generated by a server-side tool.
    ///
    /// `"type": "code_execution_20250825"`
    #[wire("code_execution_20250825")]
    CodeExecution20250825(BetaServerToolCaller),
    /// `"type": "code_execution_20260120"`
    #[wire("code_execution_20260120")]
    CodeExecution20260120(BetaServerToolCaller20260120),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaWebSearchToolResultBlockParamCaller {
    /// Creates a value whose `type` field is `direct`.
    ///
    /// Tool invocation directly from the model.
    #[must_use]
    #[inline]
    pub fn direct() -> Self {
        Self::Direct(BetaDirectCaller::new())
    }

    /// Creates a value whose `type` field is `code_execution_20250825`.
    ///
    /// Tool invocation generated by a server-side tool.
    #[must_use]
    pub fn code_execution_20250825(tool_id: impl Into<String>) -> Self {
        Self::CodeExecution20250825(BetaServerToolCaller::new(tool_id))
    }

    /// Creates a value whose `type` field is `code_execution_20260120`.
    #[must_use]
    pub fn code_execution_20260120(tool_id: impl Into<String>) -> Self {
        Self::CodeExecution20260120(BetaServerToolCaller20260120::new(tool_id))
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Direct(_) => "direct",
            Self::CodeExecution20250825(_) => "code_execution_20250825",
            Self::CodeExecution20260120(_) => "code_execution_20260120",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `tool_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn tool_id(&self) -> Option<&str> {
        match self {
            Self::CodeExecution20250825(value) => Some(value.tool_id.as_str()),
            Self::CodeExecution20260120(value) => Some(value.tool_id.as_str()),
            Self::Unknown(value) => value.as_json()["tool_id"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaDirectCaller> for BetaWebSearchToolResultBlockParamCaller {
    #[inline]
    fn from(value: BetaDirectCaller) -> Self {
        Self::Direct(value)
    }
}

impl From<BetaServerToolCaller> for BetaWebSearchToolResultBlockParamCaller {
    #[inline]
    fn from(value: BetaServerToolCaller) -> Self {
        Self::CodeExecution20250825(value)
    }
}

impl From<BetaServerToolCaller20260120> for BetaWebSearchToolResultBlockParamCaller {
    #[inline]
    fn from(value: BetaServerToolCaller20260120) -> Self {
        Self::CodeExecution20260120(value)
    }
}

impl TryFrom<serde_json::Value> for BetaWebSearchToolResultBlockParamCaller {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<BetaWebSearchToolResultBlockCaller> for BetaWebSearchToolResultBlockParamCaller {
    #[inline]
    fn from(value: BetaWebSearchToolResultBlockCaller) -> Self {
        match value {
            BetaWebSearchToolResultBlockCaller::Direct(value) => Self::Direct(value),
            BetaWebSearchToolResultBlockCaller::CodeExecution20250825(value) => {
                Self::CodeExecution20250825(value)
            }
            BetaWebSearchToolResultBlockCaller::CodeExecution20260120(value) => {
                Self::CodeExecution20260120(value)
            }
            BetaWebSearchToolResultBlockCaller::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

crate::optional::values!(BetaWebSearchToolResultBlockParamCaller);

/// The type of the [`BetaWebSearchToolResultBlockParam::content`] field.
///
/// [`BetaWebSearchToolResultBlockParam::content`]: field@crate::types::beta::messages::BetaWebSearchToolResultBlockParam::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaWebSearchToolResultBlockParamContent {
    /// A JSON array.
    Results(Vec<BetaWebSearchResultBlockParam>),
    /// A JSON object with `"type": "web_search_tool_result_error"`.
    RequestError(BetaWebSearchToolRequestErrorObject),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaWebSearchToolResultBlockParamContent {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }
}

impl From<BetaWebSearchToolRequestErrorObject> for BetaWebSearchToolResultBlockParamContent {
    #[inline]
    fn from(value: BetaWebSearchToolRequestErrorObject) -> Self {
        Self::RequestError(value)
    }
}

impl TryFrom<serde_json::Value> for BetaWebSearchToolResultBlockParamContent {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

impl<T: Into<BetaWebSearchResultBlockParam>, const N: usize> From<[T; N]>
    for BetaWebSearchToolResultBlockParamContent
{
    fn from(values: [T; N]) -> Self {
        Self::Results(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaWebSearchResultBlockParam>> From<Vec<T>>
    for BetaWebSearchToolResultBlockParamContent
{
    #[inline]
    fn from(values: Vec<T>) -> Self {
        Self::Results(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaWebSearchResultBlockParam>> FromIterator<T>
    for BetaWebSearchToolResultBlockParamContent
{
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        Self::Results(values.into_iter().map(Into::into).collect())
    }
}

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<BetaWebSearchToolResultBlockContent> for BetaWebSearchToolResultBlockParamContent {
    #[inline]
    fn from(value: BetaWebSearchToolResultBlockContent) -> Self {
        match value {
            BetaWebSearchToolResultBlockContent::Error(value) => Self::RequestError(value.into()),
            BetaWebSearchToolResultBlockContent::Results(value) => {
                Self::Results(value.into_iter().map(Into::into).collect())
            }
            BetaWebSearchToolResultBlockContent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// The type of the [`BetaWebSearchToolResultErrorObject::error_code`] and [`BetaWebSearchToolRequestErrorObject::error_code`] fields.
///
/// [`BetaWebSearchToolRequestErrorObject::error_code`]: field@crate::types::beta::messages::BetaWebSearchToolRequestErrorObject::error_code
/// [`BetaWebSearchToolResultErrorObject::error_code`]: field@crate::types::beta::messages::BetaWebSearchToolResultErrorObject::error_code
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaWebSearchToolResultErrorCode {
    /// Wire value: `invalid_tool_input`.
    InvalidToolInput,
    /// Wire value: `unavailable`.
    Unavailable,
    /// Wire value: `max_uses_exceeded`.
    MaxUsesExceeded,
    /// Wire value: `too_many_requests`.
    TooManyRequests,
    /// Wire value: `query_too_long`.
    QueryTooLong,
    /// Wire value: `request_too_large`.
    RequestTooLarge,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaWebSearchToolResultErrorCode {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::InvalidToolInput => "invalid_tool_input",
            Self::Unavailable => "unavailable",
            Self::MaxUsesExceeded => "max_uses_exceeded",
            Self::TooManyRequests => "too_many_requests",
            Self::QueryTooLong => "query_too_long",
            Self::RequestTooLarge => "request_too_large",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "invalid_tool_input",
            "unavailable",
            "max_uses_exceeded",
            "too_many_requests",
            "query_too_long",
            "request_too_large",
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
            "invalid_tool_input" => Some(Self::InvalidToolInput),
            "unavailable" => Some(Self::Unavailable),
            "max_uses_exceeded" => Some(Self::MaxUsesExceeded),
            "too_many_requests" => Some(Self::TooManyRequests),
            "query_too_long" => Some(Self::QueryTooLong),
            "request_too_large" => Some(Self::RequestTooLarge),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaWebSearchToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaWebSearchToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaWebSearchToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaWebSearchToolResultErrorCode {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaWebSearchToolResultErrorCode {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaWebSearchToolResultErrorCode {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaWebSearchToolResultBlockContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "web_search_tool_result_error"`.
///
/// [`BetaWebSearchToolResultBlockContent::Error`]: variant@crate::types::beta::messages::BetaWebSearchToolResultBlockContent::Error
#[derive(Clone, Object)]
#[wire(reply, tag = "web_search_tool_result_error")]
#[non_exhaustive]
pub struct BetaWebSearchToolResultErrorObject {
    /// The `error_code` field.
    pub error_code: BetaWebSearchToolResultErrorCode,
    pub(crate) rest: Rest,
}
