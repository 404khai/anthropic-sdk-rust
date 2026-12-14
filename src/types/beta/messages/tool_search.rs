// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaToolUnion::ToolSearchToolBm25_20251119`], [`MessageCountTokensTool::ToolSearchToolBm25_20251119`],
/// and [`BetaResponseToolUnion::ToolSearchToolBm25_20251119`] variants.
///
/// On the wire: a JSON object with `"name": "tool_search_tool_bm25"`.
///
/// [`BetaToolUnion::ToolSearchToolBm25_20251119`]: variant@crate::types::beta::messages::BetaToolUnion::ToolSearchToolBm25_20251119
/// [`BetaResponseToolUnion::ToolSearchToolBm25_20251119`]: variant@crate::types::beta::messages::BetaResponseToolUnion::ToolSearchToolBm25_20251119
/// [`MessageCountTokensTool::ToolSearchToolBm25_20251119`]: variant@crate::types::beta::messages::MessageCountTokensTool::ToolSearchToolBm25_20251119
#[derive(Clone, Object)]
#[wire(both, constant("name" = "tool_search_tool_bm25"))]
#[non_exhaustive]
pub struct BetaToolSearchToolBm25_20251119 {
    /// The `type` field.
    #[wire(rename = "type")]
    pub tool_type: BetaToolSearchToolBm25_20251119Type,
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaToolSearchToolBm25_20251119 {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tool_type: impl Into<BetaToolSearchToolBm25_20251119Type>) -> Self {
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
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.allowed_callers = value.into_option();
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

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Returns the `name` field. It is normally `tool_search_tool_bm25`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// The type of the [`BetaToolSearchToolBm25_20251119::tool_type`] field.
///
/// [`BetaToolSearchToolBm25_20251119::tool_type`]: field@crate::types::beta::messages::BetaToolSearchToolBm25_20251119::tool_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaToolSearchToolBm25_20251119Type {
    /// Wire value: `tool_search_tool_bm25_20251119`.
    ToolSearchToolBm25_20251119,
    /// Wire value: `tool_search_tool_bm25`.
    ToolSearchToolBm25,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaToolSearchToolBm25_20251119Type {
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

impl TryFrom<&str> for BetaToolSearchToolBm25_20251119Type {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaToolSearchToolBm25_20251119Type {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaToolSearchToolBm25_20251119Type {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaToolSearchToolBm25_20251119Type {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaToolSearchToolBm25_20251119Type {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaToolSearchToolBm25_20251119Type {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaToolUnion::ToolSearchToolRegex20251119`], [`MessageCountTokensTool::ToolSearchToolRegex20251119`],
/// and [`BetaResponseToolUnion::ToolSearchToolRegex20251119`] variants.
///
/// On the wire: a JSON object with `"name": "tool_search_tool_regex"`.
///
/// [`BetaToolUnion::ToolSearchToolRegex20251119`]: variant@crate::types::beta::messages::BetaToolUnion::ToolSearchToolRegex20251119
/// [`BetaResponseToolUnion::ToolSearchToolRegex20251119`]: variant@crate::types::beta::messages::BetaResponseToolUnion::ToolSearchToolRegex20251119
/// [`MessageCountTokensTool::ToolSearchToolRegex20251119`]: variant@crate::types::beta::messages::MessageCountTokensTool::ToolSearchToolRegex20251119
#[derive(Clone, Object)]
#[wire(both, constant("name" = "tool_search_tool_regex"))]
#[non_exhaustive]
pub struct BetaToolSearchToolRegex20251119 {
    /// The `type` field.
    #[wire(rename = "type")]
    pub tool_type: BetaToolSearchToolRegex20251119Type,
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaToolSearchToolRegex20251119 {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tool_type: impl Into<BetaToolSearchToolRegex20251119Type>) -> Self {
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
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.allowed_callers = value.into_option();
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

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Returns the `name` field. It is normally `tool_search_tool_regex`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// The type of the [`BetaToolSearchToolRegex20251119::tool_type`] field.
///
/// [`BetaToolSearchToolRegex20251119::tool_type`]: field@crate::types::beta::messages::BetaToolSearchToolRegex20251119::tool_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaToolSearchToolRegex20251119Type {
    /// Wire value: `tool_search_tool_regex_20251119`.
    ToolSearchToolRegex20251119,
    /// Wire value: `tool_search_tool_regex`.
    ToolSearchToolRegex,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaToolSearchToolRegex20251119Type {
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

impl TryFrom<&str> for BetaToolSearchToolRegex20251119Type {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaToolSearchToolRegex20251119Type {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaToolSearchToolRegex20251119Type {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaToolSearchToolRegex20251119Type {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaToolSearchToolRegex20251119Type {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaToolSearchToolRegex20251119Type {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaContentBlock::ToolSearchToolResult`] and [`BetaContentBlockStartEventContentBlock::ToolSearchToolResult`] variants.
///
/// On the wire: a JSON object with `"type": "tool_search_tool_result"`.
///
/// [`BetaContentBlock::ToolSearchToolResult`]: variant@crate::types::beta::messages::BetaContentBlock::ToolSearchToolResult
/// [`BetaContentBlockStartEventContentBlock::ToolSearchToolResult`]: variant@crate::types::beta::messages::BetaContentBlockStartEventContentBlock::ToolSearchToolResult
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_search_tool_result")]
#[non_exhaustive]
pub struct BetaToolSearchToolResultBlock {
    /// The `content` field.
    #[wire(lazy)]
    pub content: BetaToolSearchToolResultBlockContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaToolSearchToolResultBlock::content`] field.
///
/// [`BetaToolSearchToolResultBlock::content`]: field@crate::types::beta::messages::BetaToolSearchToolResultBlock::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum BetaToolSearchToolResultBlockContent {
    /// A JSON object with `"type": "tool_search_tool_result_error"`.
    Error(BetaToolSearchToolResultErrorObject),
    /// A JSON object with `"type": "tool_search_tool_search_result"`.
    SearchResult(BetaToolSearchToolSearchResultBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaToolSearchToolResultBlockContent {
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

impl From<BetaToolSearchToolResultErrorObject> for BetaToolSearchToolResultBlockContent {
    #[inline]
    fn from(value: BetaToolSearchToolResultErrorObject) -> Self {
        Self::Error(value)
    }
}

impl From<BetaToolSearchToolSearchResultBlock> for BetaToolSearchToolResultBlockContent {
    #[inline]
    fn from(value: BetaToolSearchToolSearchResultBlock) -> Self {
        Self::SearchResult(value)
    }
}

/// Carried by the [`BetaContentBlockParam::ToolSearchToolResult`] variant.
///
/// On the wire: a JSON object with `"type": "tool_search_tool_result"`.
///
/// [`BetaContentBlockParam::ToolSearchToolResult`]: variant@crate::types::beta::messages::BetaContentBlockParam::ToolSearchToolResult
#[derive(Clone, Object)]
#[wire(request, tag = "tool_search_tool_result")]
#[non_exhaustive]
pub struct BetaToolSearchToolResultBlockParam {
    /// The `content` field.
    pub content: BetaToolSearchToolResultBlockParamContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    pub(crate) rest: Rest,
}

impl BetaToolSearchToolResultBlockParam {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }
}

/// A builder for [`BetaToolSearchToolResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `tool_use_id`
#[must_use]
pub struct BetaToolSearchToolResultBlockParamBuilder<_S>(
    BetaToolSearchToolResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum tool_use_id {}

    impl BetaToolSearchToolResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaToolSearchToolResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaToolSearchToolResultBlockParamBuilder<(Unset<content>, Unset<tool_use_id>)> {
            let blank = Self {
                content: Wire::empty(),
                tool_use_id: Wire::empty(),
                cache_control: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaToolSearchToolResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaToolSearchToolResultBlockParamBuilder<(_S1, _S2)> {
    /// Sets [`content`](field@BetaToolSearchToolResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl Into<BetaToolSearchToolResultBlockParamContent>,
    ) -> BetaToolSearchToolResultBlockParamBuilder<(Set, _S2)> {
        self.0.content = value.into();
        BetaToolSearchToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`tool_use_id`](field@BetaToolSearchToolResultBlockParam::tool_use_id).
    #[inline]
    pub fn tool_use_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaToolSearchToolResultBlockParamBuilder<(_S1, Set)> {
        self.0.tool_use_id = value.into();
        BetaToolSearchToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaToolSearchToolResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaToolSearchToolResultBlockParamBuilder<_S> {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaToolSearchToolResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaToolSearchToolResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaToolSearchToolResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaToolSearchToolResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaToolSearchToolResultBlock> for BetaToolSearchToolResultBlockParam {
    #[inline]
    fn from(value: BetaToolSearchToolResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content.into(),
            tool_use_id: value.tool_use_id,
            cache_control: Nullable::Unset,
            rest: value
                .rest
                .convert(BetaToolSearchToolResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`BetaToolSearchToolResultBlockParam::content`] field.
///
/// [`BetaToolSearchToolResultBlockParam::content`]: field@crate::types::beta::messages::BetaToolSearchToolResultBlockParam::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaToolSearchToolResultBlockParamContent {
    /// A JSON object with `"type": "tool_search_tool_result_error"`.
    Error(BetaToolSearchToolResultErrorParam),
    /// A JSON object with `"type": "tool_search_tool_search_result"`.
    SearchResult(BetaToolSearchToolSearchResultBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaToolSearchToolResultBlockParamContent {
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

impl From<BetaToolSearchToolResultErrorParam> for BetaToolSearchToolResultBlockParamContent {
    #[inline]
    fn from(value: BetaToolSearchToolResultErrorParam) -> Self {
        Self::Error(value)
    }
}

impl From<BetaToolSearchToolSearchResultBlockParam> for BetaToolSearchToolResultBlockParamContent {
    #[inline]
    fn from(value: BetaToolSearchToolSearchResultBlockParam) -> Self {
        Self::SearchResult(value)
    }
}

impl TryFrom<serde_json::Value> for BetaToolSearchToolResultBlockParamContent {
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
impl From<BetaToolSearchToolResultBlockContent> for BetaToolSearchToolResultBlockParamContent {
    #[inline]
    fn from(value: BetaToolSearchToolResultBlockContent) -> Self {
        match value {
            BetaToolSearchToolResultBlockContent::Error(value) => Self::Error(value.into()),
            BetaToolSearchToolResultBlockContent::SearchResult(value) => {
                Self::SearchResult(value.into())
            }
            BetaToolSearchToolResultBlockContent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// The type of the [`BetaToolSearchToolResultErrorObject::error_code`] and [`BetaToolSearchToolResultErrorParam::error_code`] fields.
///
/// [`BetaToolSearchToolResultErrorParam::error_code`]: field@crate::types::beta::messages::BetaToolSearchToolResultErrorParam::error_code
/// [`BetaToolSearchToolResultErrorObject::error_code`]: field@crate::types::beta::messages::BetaToolSearchToolResultErrorObject::error_code
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaToolSearchToolResultErrorCode {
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

impl BetaToolSearchToolResultErrorCode {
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

impl TryFrom<&str> for BetaToolSearchToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaToolSearchToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaToolSearchToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaToolSearchToolResultErrorCode {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaToolSearchToolResultErrorCode {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaToolSearchToolResultErrorCode {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaToolSearchToolResultBlockContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "tool_search_tool_result_error"`.
///
/// [`BetaToolSearchToolResultBlockContent::Error`]: variant@crate::types::beta::messages::BetaToolSearchToolResultBlockContent::Error
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_search_tool_result_error")]
#[non_exhaustive]
pub struct BetaToolSearchToolResultErrorObject {
    /// The `error_code` field.
    pub error_code: BetaToolSearchToolResultErrorCode,
    /// The `error_message` field.
    #[wire(required)]
    pub error_message: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaToolSearchToolResultBlockParamContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "tool_search_tool_result_error"`.
///
/// [`BetaToolSearchToolResultBlockParamContent::Error`]: variant@crate::types::beta::messages::BetaToolSearchToolResultBlockParamContent::Error
#[derive(Clone, Object)]
#[wire(request, tag = "tool_search_tool_result_error")]
#[non_exhaustive]
pub struct BetaToolSearchToolResultErrorParam {
    /// The `error_code` field.
    pub error_code: BetaToolSearchToolResultErrorCode,
    /// The `error_message` field.
    pub error_message: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaToolSearchToolResultErrorParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(error_code: impl Into<BetaToolSearchToolResultErrorCode>) -> Self {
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
impl From<BetaToolSearchToolResultErrorObject> for BetaToolSearchToolResultErrorParam {
    #[inline]
    fn from(value: BetaToolSearchToolResultErrorObject) -> Self {
        crate::wire::promote_unknown_fields(Self {
            error_code: value.error_code,
            error_message: Nullable::some_or_unset(value.error_message),
            rest: value
                .rest
                .convert(BetaToolSearchToolResultErrorObject::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`BetaToolSearchToolResultBlockContent::SearchResult`] variant.
///
/// On the wire: a JSON object with `"type": "tool_search_tool_search_result"`.
///
/// [`BetaToolSearchToolResultBlockContent::SearchResult`]: variant@crate::types::beta::messages::BetaToolSearchToolResultBlockContent::SearchResult
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_search_tool_search_result")]
#[non_exhaustive]
pub struct BetaToolSearchToolSearchResultBlock {
    /// The `tool_references` field.
    #[wire(lazy)]
    pub tool_references: Vec<BetaToolReferenceBlock>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaToolSearchToolResultBlockParamContent::SearchResult`] variant.
///
/// On the wire: a JSON object with `"type": "tool_search_tool_search_result"`.
///
/// [`BetaToolSearchToolResultBlockParamContent::SearchResult`]: variant@crate::types::beta::messages::BetaToolSearchToolResultBlockParamContent::SearchResult
#[derive(Clone, Object)]
#[wire(request, tag = "tool_search_tool_search_result")]
#[non_exhaustive]
pub struct BetaToolSearchToolSearchResultBlockParam {
    /// The `tool_references` field.
    pub tool_references: Vec<BetaToolReferenceBlockParam>,
    pub(crate) rest: Rest,
}

impl BetaToolSearchToolSearchResultBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tool_references: impl IntoIterator<Item = BetaToolReferenceBlockParam>) -> Self {
        Self {
            tool_references: tool_references.into_iter().collect(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`tool_references`](field@Self::tool_references).
    #[must_use]
    pub fn add_tool_reference(mut self, value: impl Into<BetaToolReferenceBlockParam>) -> Self {
        self.tool_references.push(value.into());
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaToolSearchToolSearchResultBlock> for BetaToolSearchToolSearchResultBlockParam {
    #[inline]
    fn from(value: BetaToolSearchToolSearchResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            tool_references: value.tool_references.into_iter().map(Into::into).collect(),
            rest: value
                .rest
                .convert(BetaToolSearchToolSearchResultBlock::SHAPE, Self::SHAPE),
        })
    }
}
