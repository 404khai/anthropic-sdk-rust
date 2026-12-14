// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`ToolUnion::ToolSearchToolBm25_20251119`] and [`MessageCountTokensTool::ToolSearchToolBm25_20251119`] variants.
///
/// On the wire: a JSON object with `"name": "tool_search_tool_bm25"`.
///
/// [`ToolUnion::ToolSearchToolBm25_20251119`]: variant@crate::types::messages::ToolUnion::ToolSearchToolBm25_20251119
/// [`MessageCountTokensTool::ToolSearchToolBm25_20251119`]: variant@crate::types::messages::MessageCountTokensTool::ToolSearchToolBm25_20251119
#[derive(Clone, Object)]
#[wire(request, constant("name" = "tool_search_tool_bm25"))]
#[non_exhaustive]
pub struct ToolSearchToolBm25_20251119 {
    /// The `type` field.
    #[wire(rename = "type")]
    pub tool_type: ToolSearchToolBm25_20251119Type,
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<AllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl ToolSearchToolBm25_20251119 {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tool_type: impl Into<ToolSearchToolBm25_20251119Type>) -> Self {
        Self {
            tool_type: tool_type.into(),
            allowed_callers: None,
            cache_control: Nullable::Unset,
            defer_loading: None,
            strict: None,
            rest: Rest::NONE,
        }
    }

    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(mut self, value: impl crate::IntoOption<Vec<AllowedCaller>>) -> Self {
        self.allowed_callers = value.into_option();
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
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

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }
}

/// The type of the [`ToolSearchToolBm25_20251119::tool_type`] field.
///
/// [`ToolSearchToolBm25_20251119::tool_type`]: field@crate::types::messages::ToolSearchToolBm25_20251119::tool_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ToolSearchToolBm25_20251119Type {
    /// Wire value: `tool_search_tool_bm25_20251119`.
    ToolSearchToolBm25_20251119,
    /// Wire value: `tool_search_tool_bm25`.
    ToolSearchToolBm25,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl ToolSearchToolBm25_20251119Type {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ToolSearchToolBm25_20251119 => "tool_search_tool_bm25_20251119",
            Self::ToolSearchToolBm25 => "tool_search_tool_bm25",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["tool_search_tool_bm25_20251119", "tool_search_tool_bm25"]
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
            "tool_search_tool_bm25_20251119" => Some(Self::ToolSearchToolBm25_20251119),
            "tool_search_tool_bm25" => Some(Self::ToolSearchToolBm25),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ToolSearchToolBm25_20251119Type {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ToolSearchToolBm25_20251119Type {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ToolSearchToolBm25_20251119Type {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ToolSearchToolBm25_20251119Type {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ToolSearchToolBm25_20251119Type {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ToolSearchToolBm25_20251119Type {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`ToolUnion::ToolSearchToolRegex20251119`] and [`MessageCountTokensTool::ToolSearchToolRegex20251119`] variants.
///
/// On the wire: a JSON object with `"name": "tool_search_tool_regex"`.
///
/// [`ToolUnion::ToolSearchToolRegex20251119`]: variant@crate::types::messages::ToolUnion::ToolSearchToolRegex20251119
/// [`MessageCountTokensTool::ToolSearchToolRegex20251119`]: variant@crate::types::messages::MessageCountTokensTool::ToolSearchToolRegex20251119
#[derive(Clone, Object)]
#[wire(request, constant("name" = "tool_search_tool_regex"))]
#[non_exhaustive]
pub struct ToolSearchToolRegex20251119 {
    /// The `type` field.
    #[wire(rename = "type")]
    pub tool_type: ToolSearchToolRegex20251119Type,
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<AllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl ToolSearchToolRegex20251119 {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tool_type: impl Into<ToolSearchToolRegex20251119Type>) -> Self {
        Self {
            tool_type: tool_type.into(),
            allowed_callers: None,
            cache_control: Nullable::Unset,
            defer_loading: None,
            strict: None,
            rest: Rest::NONE,
        }
    }

    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(mut self, value: impl crate::IntoOption<Vec<AllowedCaller>>) -> Self {
        self.allowed_callers = value.into_option();
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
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

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }
}

/// The type of the [`ToolSearchToolRegex20251119::tool_type`] field.
///
/// [`ToolSearchToolRegex20251119::tool_type`]: field@crate::types::messages::ToolSearchToolRegex20251119::tool_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ToolSearchToolRegex20251119Type {
    /// Wire value: `tool_search_tool_regex_20251119`.
    ToolSearchToolRegex20251119,
    /// Wire value: `tool_search_tool_regex`.
    ToolSearchToolRegex,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl ToolSearchToolRegex20251119Type {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ToolSearchToolRegex20251119 => "tool_search_tool_regex_20251119",
            Self::ToolSearchToolRegex => "tool_search_tool_regex",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["tool_search_tool_regex_20251119", "tool_search_tool_regex"]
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
            "tool_search_tool_regex_20251119" => Some(Self::ToolSearchToolRegex20251119),
            "tool_search_tool_regex" => Some(Self::ToolSearchToolRegex),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ToolSearchToolRegex20251119Type {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ToolSearchToolRegex20251119Type {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ToolSearchToolRegex20251119Type {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ToolSearchToolRegex20251119Type {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ToolSearchToolRegex20251119Type {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ToolSearchToolRegex20251119Type {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`ContentBlock::ToolSearchToolResult`] and [`ContentBlockStartEventContentBlock::ToolSearchToolResult`] variants.
///
/// On the wire: a JSON object with `"type": "tool_search_tool_result"`.
///
/// [`ContentBlock::ToolSearchToolResult`]: variant@crate::types::messages::ContentBlock::ToolSearchToolResult
/// [`ContentBlockStartEventContentBlock::ToolSearchToolResult`]: variant@crate::types::messages::ContentBlockStartEventContentBlock::ToolSearchToolResult
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_search_tool_result")]
#[non_exhaustive]
pub struct ToolSearchToolResultBlock {
    /// The `content` field.
    #[wire(lazy)]
    pub content: ToolSearchToolResultBlockContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    pub(crate) rest: Rest,
}

/// The type of the [`ToolSearchToolResultBlock::content`] field.
///
/// [`ToolSearchToolResultBlock::content`]: field@crate::types::messages::ToolSearchToolResultBlock::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum ToolSearchToolResultBlockContent {
    /// A JSON object with `"type": "tool_search_tool_result_error"`.
    Error(ToolSearchToolResultErrorObject),
    /// A JSON object with `"type": "tool_search_tool_search_result"`.
    SearchResult(ToolSearchToolSearchResultBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ToolSearchToolResultBlockContent {
    /// Returns the `type` of the variant, or `""` if it has none (for example, if the value is not
    /// a JSON object). For `Unknown`, returns the `type` field of the JSON.
    #[must_use]
    #[inline]
    pub fn kind(&self) -> &str {
        match self {
            Self::Error(_) => "tool_search_tool_result_error",
            Self::SearchResult(_) => "tool_search_tool_search_result",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<ToolSearchToolResultErrorObject> for ToolSearchToolResultBlockContent {
    #[inline]
    fn from(value: ToolSearchToolResultErrorObject) -> Self {
        Self::Error(value)
    }
}

impl From<ToolSearchToolSearchResultBlock> for ToolSearchToolResultBlockContent {
    #[inline]
    fn from(value: ToolSearchToolSearchResultBlock) -> Self {
        Self::SearchResult(value)
    }
}

/// Carried by the [`ContentBlockParam::ToolSearchToolResult`] variant.
///
/// On the wire: a JSON object with `"type": "tool_search_tool_result"`.
///
/// [`ContentBlockParam::ToolSearchToolResult`]: variant@crate::types::messages::ContentBlockParam::ToolSearchToolResult
#[derive(Clone, Object)]
#[wire(request, tag = "tool_search_tool_result")]
#[non_exhaustive]
pub struct ToolSearchToolResultBlockParam {
    /// The `content` field.
    pub content: ToolSearchToolResultBlockParamContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    pub(crate) rest: Rest,
}

impl ToolSearchToolResultBlockParam {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }
}

/// A builder for [`ToolSearchToolResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `tool_use_id`
#[must_use]
pub struct ToolSearchToolResultBlockParamBuilder<_S>(
    ToolSearchToolResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum tool_use_id {}

    impl ToolSearchToolResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](ToolSearchToolResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> ToolSearchToolResultBlockParamBuilder<(Unset<content>, Unset<tool_use_id>)> {
            let blank = Self {
                content: Wire::empty(),
                tool_use_id: Wire::empty(),
                cache_control: Wire::empty(),
                rest: Rest::NONE,
            };
            ToolSearchToolResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> ToolSearchToolResultBlockParamBuilder<(_S1, _S2)> {
    /// Sets [`content`](field@ToolSearchToolResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl Into<ToolSearchToolResultBlockParamContent>,
    ) -> ToolSearchToolResultBlockParamBuilder<(Set, _S2)> {
        self.0.content = value.into();
        ToolSearchToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`tool_use_id`](field@ToolSearchToolResultBlockParam::tool_use_id).
    #[inline]
    pub fn tool_use_id(
        mut self,
        value: impl Into<String>,
    ) -> ToolSearchToolResultBlockParamBuilder<(_S1, Set)> {
        self.0.tool_use_id = value.into();
        ToolSearchToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> ToolSearchToolResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> ToolSearchToolResultBlockParamBuilder<_S> {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// Sets a field by its JSON name, as [`ToolSearchToolResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for ToolSearchToolResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ToolSearchToolResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ToolSearchToolResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<ToolSearchToolResultBlock> for ToolSearchToolResultBlockParam {
    #[inline]
    fn from(value: ToolSearchToolResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content.into(),
            tool_use_id: value.tool_use_id,
            cache_control: Nullable::Unset,
            rest: value
                .rest
                .convert(ToolSearchToolResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`ToolSearchToolResultBlockParam::content`] field.
///
/// [`ToolSearchToolResultBlockParam::content`]: field@crate::types::messages::ToolSearchToolResultBlockParam::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum ToolSearchToolResultBlockParamContent {
    /// A JSON object with `"type": "tool_search_tool_result_error"`.
    Error(ToolSearchToolResultErrorParam),
    /// A JSON object with `"type": "tool_search_tool_search_result"`.
    SearchResult(ToolSearchToolSearchResultBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ToolSearchToolResultBlockParamContent {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant, or `""` if it has none (for example, if the value is not
    /// a JSON object). For `Unknown`, returns the `type` field of the JSON.
    #[must_use]
    #[inline]
    pub fn kind(&self) -> &str {
        match self {
            Self::Error(_) => "tool_search_tool_result_error",
            Self::SearchResult(_) => "tool_search_tool_search_result",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<ToolSearchToolResultErrorParam> for ToolSearchToolResultBlockParamContent {
    #[inline]
    fn from(value: ToolSearchToolResultErrorParam) -> Self {
        Self::Error(value)
    }
}

impl From<ToolSearchToolSearchResultBlockParam> for ToolSearchToolResultBlockParamContent {
    #[inline]
    fn from(value: ToolSearchToolSearchResultBlockParam) -> Self {
        Self::SearchResult(value)
    }
}

impl TryFrom<serde_json::Value> for ToolSearchToolResultBlockParamContent {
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
impl From<ToolSearchToolResultBlockContent> for ToolSearchToolResultBlockParamContent {
    #[inline]
    fn from(value: ToolSearchToolResultBlockContent) -> Self {
        match value {
            ToolSearchToolResultBlockContent::Error(value) => Self::Error(value.into()),
            ToolSearchToolResultBlockContent::SearchResult(value) => {
                Self::SearchResult(value.into())
            }
            ToolSearchToolResultBlockContent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// The type of the [`ToolSearchToolResultErrorObject::error_code`] and [`ToolSearchToolResultErrorParam::error_code`] fields.
///
/// [`ToolSearchToolResultErrorParam::error_code`]: field@crate::types::messages::ToolSearchToolResultErrorParam::error_code
/// [`ToolSearchToolResultErrorObject::error_code`]: field@crate::types::messages::ToolSearchToolResultErrorObject::error_code
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ToolSearchToolResultErrorCode {
    /// Wire value: `invalid_tool_input`.
    InvalidToolInput,
    /// Wire value: `unavailable`.
    Unavailable,
    /// Wire value: `too_many_requests`.
    TooManyRequests,
    /// Wire value: `execution_time_exceeded`.
    ExecutionTimeExceeded,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl ToolSearchToolResultErrorCode {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::InvalidToolInput => "invalid_tool_input",
            Self::Unavailable => "unavailable",
            Self::TooManyRequests => "too_many_requests",
            Self::ExecutionTimeExceeded => "execution_time_exceeded",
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
            "too_many_requests",
            "execution_time_exceeded",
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
            "too_many_requests" => Some(Self::TooManyRequests),
            "execution_time_exceeded" => Some(Self::ExecutionTimeExceeded),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ToolSearchToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ToolSearchToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ToolSearchToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ToolSearchToolResultErrorCode {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ToolSearchToolResultErrorCode {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ToolSearchToolResultErrorCode {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`ToolSearchToolResultBlockContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "tool_search_tool_result_error"`.
///
/// [`ToolSearchToolResultBlockContent::Error`]: variant@crate::types::messages::ToolSearchToolResultBlockContent::Error
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_search_tool_result_error")]
#[non_exhaustive]
pub struct ToolSearchToolResultErrorObject {
    /// The `error_code` field.
    pub error_code: ToolSearchToolResultErrorCode,
    /// The `error_message` field.
    #[wire(required)]
    pub error_message: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`ToolSearchToolResultBlockParamContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "tool_search_tool_result_error"`.
///
/// [`ToolSearchToolResultBlockParamContent::Error`]: variant@crate::types::messages::ToolSearchToolResultBlockParamContent::Error
#[derive(Clone, Object)]
#[wire(request, tag = "tool_search_tool_result_error")]
#[non_exhaustive]
pub struct ToolSearchToolResultErrorParam {
    /// The `error_code` field.
    pub error_code: ToolSearchToolResultErrorCode,
    /// The `error_message` field.
    pub error_message: Nullable<String>,
    pub(crate) rest: Rest,
}

impl ToolSearchToolResultErrorParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(error_code: impl Into<ToolSearchToolResultErrorCode>) -> Self {
        Self {
            error_code: error_code.into(),
            error_message: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Sets [`error_message`](field@Self::error_message).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn error_message(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.error_message = value.into();
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<ToolSearchToolResultErrorObject> for ToolSearchToolResultErrorParam {
    #[inline]
    fn from(value: ToolSearchToolResultErrorObject) -> Self {
        crate::wire::promote_unknown_fields(Self {
            error_code: value.error_code,
            error_message: Nullable::some_or_unset(value.error_message),
            rest: value
                .rest
                .convert(ToolSearchToolResultErrorObject::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`ToolSearchToolResultBlockContent::SearchResult`] variant.
///
/// On the wire: a JSON object with `"type": "tool_search_tool_search_result"`.
///
/// [`ToolSearchToolResultBlockContent::SearchResult`]: variant@crate::types::messages::ToolSearchToolResultBlockContent::SearchResult
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_search_tool_search_result")]
#[non_exhaustive]
pub struct ToolSearchToolSearchResultBlock {
    /// The `tool_references` field.
    #[wire(lazy)]
    pub tool_references: Vec<ToolReferenceBlock>,
    pub(crate) rest: Rest,
}

/// Carried by the [`ToolSearchToolResultBlockParamContent::SearchResult`] variant.
///
/// On the wire: a JSON object with `"type": "tool_search_tool_search_result"`.
///
/// [`ToolSearchToolResultBlockParamContent::SearchResult`]: variant@crate::types::messages::ToolSearchToolResultBlockParamContent::SearchResult
#[derive(Clone, Object)]
#[wire(request, tag = "tool_search_tool_search_result")]
#[non_exhaustive]
pub struct ToolSearchToolSearchResultBlockParam {
    /// The `tool_references` field.
    pub tool_references: Vec<ToolReferenceBlockParam>,
    pub(crate) rest: Rest,
}

impl ToolSearchToolSearchResultBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tool_references: impl IntoIterator<Item = ToolReferenceBlockParam>) -> Self {
        Self {
            tool_references: tool_references.into_iter().collect(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`tool_references`](field@Self::tool_references).
    #[must_use]
    pub fn add_tool_reference(mut self, value: impl Into<ToolReferenceBlockParam>) -> Self {
        self.tool_references.push(value.into());
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<ToolSearchToolSearchResultBlock> for ToolSearchToolSearchResultBlockParam {
    #[inline]
    fn from(value: ToolSearchToolSearchResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            tool_references: value.tool_references.into_iter().map(Into::into).collect(),
            rest: value
                .rest
                .convert(ToolSearchToolSearchResultBlock::SHAPE, Self::SHAPE),
        })
    }
}
