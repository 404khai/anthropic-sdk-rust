// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`ContentBlock::Text`] and [`ContentBlockStartEventContentBlock::Text`] variants.
///
/// On the wire: a JSON object with `"type": "text"`.
///
/// [`ContentBlock::Text`]: variant@crate::types::messages::ContentBlock::Text
/// [`ContentBlockStartEventContentBlock::Text`]: variant@crate::types::messages::ContentBlockStartEventContentBlock::Text
#[derive(Clone, Object)]
#[wire(reply, tag = "text")]
#[non_exhaustive]
pub struct TextBlock {
    /// Citations supporting the text block.
    ///
    /// The type of citation returned will depend on the type of document being cited. Citing a PDF results
    /// in `page_location`, plain text results in `char_location`, and content document results in `content_block_location`.
    #[wire(required, lazy)]
    pub citations: Option<Vec<TextCitation>>,
    /// The `text` field.
    pub text: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`ContentBlockParam::Text`], [`SystemMessageParamContentBlock::Text`], and 2 other variants.
///
/// Also the element type carried by the [`MessageCreateSystem::Blocks`] and [`MessageCountTokensSystem::Blocks`]
/// variants; the element type of the [`SearchResultBlockParam::content`] field.
///
/// On the wire: a JSON object with `"type": "text"`.
///
/// [`ContentBlockParam::Text`]: variant@crate::types::messages::ContentBlockParam::Text
/// [`SystemMessageParamContentBlock::Text`]: variant@crate::types::messages::SystemMessageParamContentBlock::Text
/// [`MessageCreateSystem::Blocks`]: variant@crate::types::messages::MessageCreateSystem::Blocks
/// [`MessageCountTokensSystem::Blocks`]: variant@crate::types::messages::MessageCountTokensSystem::Blocks
/// [`SearchResultBlockParam::content`]: field@crate::types::messages::SearchResultBlockParam::content
#[derive(Clone, Object)]
#[wire(request, tag = "text")]
#[non_exhaustive]
pub struct TextBlockParam {
    /// The `text` field.
    pub text: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// The `citations` field.
    pub citations: Nullable<Vec<TextCitationParam>>,
    pub(crate) rest: Rest,
}

impl TextBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            cache_control: Nullable::Unset,
            citations: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Appends to [`citations`](field@Self::citations).
    #[must_use]
    pub fn add_citation(mut self, value: impl Into<TextCitationParam>) -> Self {
        self.citations.get_or_insert_default().push(value.into());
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

    /// Sets [`citations`](field@Self::citations).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn citations(mut self, value: impl crate::IntoNullable<Vec<TextCitationParam>>) -> Self {
        self.citations = value.into();
        self
    }
}

impl From<String> for TextBlockParam {
    #[inline]
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl From<&str> for TextBlockParam {
    #[inline]
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<&String> for TextBlockParam {
    #[inline]
    fn from(value: &String) -> Self {
        Self::new(value)
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<TextBlock> for TextBlockParam {
    #[inline]
    fn from(value: TextBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            text: value.text,
            cache_control: Nullable::Unset,
            citations: Nullable::some_or_unset(
                value
                    .citations
                    .map(|item| item.into_iter().map(Into::into).collect()),
            ),
            rest: value.rest.convert(TextBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The element type of the [`TextBlock::citations`] field.
///
/// [`TextBlock::citations`]: field@crate::types::messages::TextBlock::citations
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum TextCitation {
    /// `"type": "char_location"`
    #[wire("char_location")]
    CharLocation(CitationCharLocation),
    /// `"type": "page_location"`
    #[wire("page_location")]
    PageLocation(CitationPageLocation),
    /// `"type": "content_block_location"`
    #[wire("content_block_location")]
    ContentBlockLocation(CitationContentBlockLocation),
    /// `"type": "web_search_result_location"`
    #[wire("web_search_result_location")]
    WebSearchResultLocation(CitationsWebSearchResultLocation),
    /// `"type": "search_result_location"`
    #[wire("search_result_location")]
    SearchResultLocation(CitationsSearchResultLocation),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl TextCitation {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::CharLocation(_) => "char_location",
            Self::PageLocation(_) => "page_location",
            Self::ContentBlockLocation(_) => "content_block_location",
            Self::WebSearchResultLocation(_) => "web_search_result_location",
            Self::SearchResultLocation(_) => "search_result_location",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `cited_text` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn cited_text(&self) -> Option<&str> {
        match self {
            Self::CharLocation(value) => Some(value.cited_text.as_str()),
            Self::PageLocation(value) => Some(value.cited_text.as_str()),
            Self::ContentBlockLocation(value) => Some(value.cited_text.as_str()),
            Self::WebSearchResultLocation(value) => Some(value.cited_text.as_str()),
            Self::SearchResultLocation(value) => Some(value.cited_text.as_str()),
            Self::Unknown(value) => value.as_json()["cited_text"].as_str(),
        }
    }

    /// Returns the variant's `document_index` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn document_index(&self) -> Option<i64> {
        match self {
            Self::CharLocation(value) => Some(value.document_index),
            Self::PageLocation(value) => Some(value.document_index),
            Self::ContentBlockLocation(value) => Some(value.document_index),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["document_index"]),
            _ => None,
        }
    }

    /// Returns the variant's `document_title` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn document_title(&self) -> Option<&str> {
        match self {
            Self::CharLocation(value) => value.document_title.as_deref(),
            Self::PageLocation(value) => value.document_title.as_deref(),
            Self::ContentBlockLocation(value) => value.document_title.as_deref(),
            Self::Unknown(value) => value.as_json()["document_title"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `file_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn file_id(&self) -> Option<&str> {
        match self {
            Self::CharLocation(value) => value.file_id.as_deref(),
            Self::PageLocation(value) => value.file_id.as_deref(),
            Self::ContentBlockLocation(value) => value.file_id.as_deref(),
            Self::Unknown(value) => value.as_json()["file_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `end_block_index` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn end_block_index(&self) -> Option<i64> {
        match self {
            Self::ContentBlockLocation(value) => Some(value.end_block_index),
            Self::SearchResultLocation(value) => Some(value.end_block_index),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["end_block_index"]),
            _ => None,
        }
    }

    /// Returns the variant's `start_block_index` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn start_block_index(&self) -> Option<i64> {
        match self {
            Self::ContentBlockLocation(value) => Some(value.start_block_index),
            Self::SearchResultLocation(value) => Some(value.start_block_index),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["start_block_index"]),
            _ => None,
        }
    }

    /// Returns the variant's `title` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn title(&self) -> Option<&str> {
        match self {
            Self::WebSearchResultLocation(value) => value.title.as_deref(),
            Self::SearchResultLocation(value) => value.title.as_deref(),
            Self::Unknown(value) => value.as_json()["title"].as_str(),
            _ => None,
        }
    }
}

impl From<CitationCharLocation> for TextCitation {
    #[inline]
    fn from(value: CitationCharLocation) -> Self {
        Self::CharLocation(value)
    }
}

impl From<CitationPageLocation> for TextCitation {
    #[inline]
    fn from(value: CitationPageLocation) -> Self {
        Self::PageLocation(value)
    }
}

impl From<CitationContentBlockLocation> for TextCitation {
    #[inline]
    fn from(value: CitationContentBlockLocation) -> Self {
        Self::ContentBlockLocation(value)
    }
}

impl From<CitationsWebSearchResultLocation> for TextCitation {
    #[inline]
    fn from(value: CitationsWebSearchResultLocation) -> Self {
        Self::WebSearchResultLocation(value)
    }
}

impl From<CitationsSearchResultLocation> for TextCitation {
    #[inline]
    fn from(value: CitationsSearchResultLocation) -> Self {
        Self::SearchResultLocation(value)
    }
}

/// The element type of the [`TextBlockParam::citations`] field.
///
/// [`TextBlockParam::citations`]: field@crate::types::messages::TextBlockParam::citations
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum TextCitationParam {
    /// `"type": "char_location"`
    #[wire("char_location")]
    CharLocation(CitationCharLocationParam),
    /// `"type": "page_location"`
    #[wire("page_location")]
    PageLocation(CitationPageLocationParam),
    /// `"type": "content_block_location"`
    #[wire("content_block_location")]
    ContentBlockLocation(CitationContentBlockLocationParam),
    /// `"type": "web_search_result_location"`
    #[wire("web_search_result_location")]
    WebSearchResultLocation(CitationWebSearchResultLocationParam),
    /// `"type": "search_result_location"`
    #[wire("search_result_location")]
    SearchResultLocation(CitationSearchResultLocationParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl TextCitationParam {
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
            Self::CharLocation(_) => "char_location",
            Self::PageLocation(_) => "page_location",
            Self::ContentBlockLocation(_) => "content_block_location",
            Self::WebSearchResultLocation(_) => "web_search_result_location",
            Self::SearchResultLocation(_) => "search_result_location",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `cited_text` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn cited_text(&self) -> Option<&str> {
        match self {
            Self::CharLocation(value) => Some(value.cited_text.as_str()),
            Self::PageLocation(value) => Some(value.cited_text.as_str()),
            Self::ContentBlockLocation(value) => Some(value.cited_text.as_str()),
            Self::WebSearchResultLocation(value) => Some(value.cited_text.as_str()),
            Self::SearchResultLocation(value) => Some(value.cited_text.as_str()),
            Self::Unknown(value) => value.as_json()["cited_text"].as_str(),
        }
    }

    /// Returns the variant's `document_index` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn document_index(&self) -> Option<i64> {
        match self {
            Self::CharLocation(value) => Some(value.document_index),
            Self::PageLocation(value) => Some(value.document_index),
            Self::ContentBlockLocation(value) => Some(value.document_index),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["document_index"]),
            _ => None,
        }
    }

    /// Returns the variant's `document_title` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn document_title(&self) -> Option<&str> {
        match self {
            Self::CharLocation(value) => value.document_title.as_deref(),
            Self::PageLocation(value) => value.document_title.as_deref(),
            Self::ContentBlockLocation(value) => value.document_title.as_deref(),
            Self::Unknown(value) => value.as_json()["document_title"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `end_block_index` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn end_block_index(&self) -> Option<i64> {
        match self {
            Self::ContentBlockLocation(value) => Some(value.end_block_index),
            Self::SearchResultLocation(value) => Some(value.end_block_index),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["end_block_index"]),
            _ => None,
        }
    }

    /// Returns the variant's `start_block_index` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn start_block_index(&self) -> Option<i64> {
        match self {
            Self::ContentBlockLocation(value) => Some(value.start_block_index),
            Self::SearchResultLocation(value) => Some(value.start_block_index),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["start_block_index"]),
            _ => None,
        }
    }

    /// Returns the variant's `title` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn title(&self) -> Option<&str> {
        match self {
            Self::WebSearchResultLocation(value) => value.title.as_deref(),
            Self::SearchResultLocation(value) => value.title.as_deref(),
            Self::Unknown(value) => value.as_json()["title"].as_str(),
            _ => None,
        }
    }
}

impl From<CitationCharLocationParam> for TextCitationParam {
    #[inline]
    fn from(value: CitationCharLocationParam) -> Self {
        Self::CharLocation(value)
    }
}

impl From<CitationPageLocationParam> for TextCitationParam {
    #[inline]
    fn from(value: CitationPageLocationParam) -> Self {
        Self::PageLocation(value)
    }
}

impl From<CitationContentBlockLocationParam> for TextCitationParam {
    #[inline]
    fn from(value: CitationContentBlockLocationParam) -> Self {
        Self::ContentBlockLocation(value)
    }
}

impl From<CitationWebSearchResultLocationParam> for TextCitationParam {
    #[inline]
    fn from(value: CitationWebSearchResultLocationParam) -> Self {
        Self::WebSearchResultLocation(value)
    }
}

impl From<CitationSearchResultLocationParam> for TextCitationParam {
    #[inline]
    fn from(value: CitationSearchResultLocationParam) -> Self {
        Self::SearchResultLocation(value)
    }
}

impl TryFrom<serde_json::Value> for TextCitationParam {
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
impl From<TextCitation> for TextCitationParam {
    #[inline]
    fn from(value: TextCitation) -> Self {
        match value {
            TextCitation::CharLocation(value) => Self::CharLocation(value.into()),
            TextCitation::PageLocation(value) => Self::PageLocation(value.into()),
            TextCitation::ContentBlockLocation(value) => Self::ContentBlockLocation(value.into()),
            TextCitation::WebSearchResultLocation(value) => {
                Self::WebSearchResultLocation(value.into())
            }
            TextCitation::SearchResultLocation(value) => Self::SearchResultLocation(value.into()),
            TextCitation::Unknown(value) => crate::wire::from_value(value.as_json().clone()),
        }
    }
}

/// Carried by the [`ContentBlockDelta::Text`] variant.
///
/// On the wire: a JSON object with `"type": "text_delta"`.
///
/// [`ContentBlockDelta::Text`]: variant@crate::types::messages::ContentBlockDelta::Text
#[derive(Clone, Object)]
#[wire(reply, tag = "text_delta")]
#[non_exhaustive]
pub struct TextDelta {
    /// The `text` field.
    pub text: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`TextEditorCodeExecutionToolResultBlockContent::CreateResult`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_create_result"`.
///
/// [`TextEditorCodeExecutionToolResultBlockContent::CreateResult`]: variant@crate::types::messages::TextEditorCodeExecutionToolResultBlockContent::CreateResult
#[derive(Clone, Object)]
#[wire(reply, tag = "text_editor_code_execution_create_result")]
#[non_exhaustive]
pub struct TextEditorCodeExecutionCreateResultBlock {
    /// The `is_file_update` field.
    pub is_file_update: bool,
    pub(crate) rest: Rest,
}

/// Carried by the [`TextEditorCodeExecutionToolResultBlockParamContent::CreateResult`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_create_result"`.
///
/// [`TextEditorCodeExecutionToolResultBlockParamContent::CreateResult`]: variant@crate::types::messages::TextEditorCodeExecutionToolResultBlockParamContent::CreateResult
#[derive(Clone, Object)]
#[wire(request, tag = "text_editor_code_execution_create_result")]
#[non_exhaustive]
pub struct TextEditorCodeExecutionCreateResultBlockParam {
    /// The `is_file_update` field.
    pub is_file_update: bool,
    pub(crate) rest: Rest,
}

/// A builder for [`TextEditorCodeExecutionCreateResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `is_file_update`
#[must_use]
pub struct TextEditorCodeExecutionCreateResultBlockParamBuilder<_S>(
    TextEditorCodeExecutionCreateResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum is_file_update {}

    impl TextEditorCodeExecutionCreateResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](TextEditorCodeExecutionCreateResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> TextEditorCodeExecutionCreateResultBlockParamBuilder<(Unset<is_file_update>,)> {
            let blank = Self {
                is_file_update: Wire::empty(),
                rest: Rest::NONE,
            };
            TextEditorCodeExecutionCreateResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1> TextEditorCodeExecutionCreateResultBlockParamBuilder<(_S1,)> {
    /// Sets [`is_file_update`](field@TextEditorCodeExecutionCreateResultBlockParam::is_file_update).
    #[inline]
    pub fn is_file_update(
        mut self,
        value: bool,
    ) -> TextEditorCodeExecutionCreateResultBlockParamBuilder<(Set,)> {
        self.0.is_file_update = value;
        TextEditorCodeExecutionCreateResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> TextEditorCodeExecutionCreateResultBlockParam
    where
        _S1: IsSet,
    {
        self.0
    }
}

impl<_S> TextEditorCodeExecutionCreateResultBlockParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`TextEditorCodeExecutionCreateResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for TextEditorCodeExecutionCreateResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for TextEditorCodeExecutionCreateResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("TextEditorCodeExecutionCreateResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<TextEditorCodeExecutionCreateResultBlock>
    for TextEditorCodeExecutionCreateResultBlockParam
{
    #[inline]
    fn from(value: TextEditorCodeExecutionCreateResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            is_file_update: value.is_file_update,
            rest: value
                .rest
                .convert(TextEditorCodeExecutionCreateResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`TextEditorCodeExecutionToolResultBlockContent::StrReplaceResult`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_str_replace_result"`.
///
/// [`TextEditorCodeExecutionToolResultBlockContent::StrReplaceResult`]: variant@crate::types::messages::TextEditorCodeExecutionToolResultBlockContent::StrReplaceResult
#[derive(Clone, Object)]
#[wire(reply, tag = "text_editor_code_execution_str_replace_result")]
#[non_exhaustive]
pub struct TextEditorCodeExecutionStrReplaceResultBlock {
    /// The `lines` field.
    #[wire(required)]
    pub lines: Option<Vec<String>>,
    /// The `new_lines` field.
    #[wire(required)]
    pub new_lines: Option<i64>,
    /// The `new_start` field.
    #[wire(required)]
    pub new_start: Option<i64>,
    /// The `old_lines` field.
    #[wire(required)]
    pub old_lines: Option<i64>,
    /// The `old_start` field.
    #[wire(required)]
    pub old_start: Option<i64>,
    pub(crate) rest: Rest,
}

/// Carried by the [`TextEditorCodeExecutionToolResultBlockParamContent::StrReplaceResult`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_str_replace_result"`.
///
/// [`TextEditorCodeExecutionToolResultBlockParamContent::StrReplaceResult`]: variant@crate::types::messages::TextEditorCodeExecutionToolResultBlockParamContent::StrReplaceResult
#[derive(Clone, Default, Object)]
#[wire(request, tag = "text_editor_code_execution_str_replace_result")]
#[non_exhaustive]
pub struct TextEditorCodeExecutionStrReplaceResultBlockParam {
    /// The `lines` field.
    pub lines: Nullable<Vec<String>>,
    /// The `new_lines` field.
    pub new_lines: Nullable<i64>,
    /// The `new_start` field.
    pub new_start: Nullable<i64>,
    /// The `old_lines` field.
    pub old_lines: Nullable<i64>,
    /// The `old_start` field.
    pub old_start: Nullable<i64>,
    pub(crate) rest: Rest,
}

impl TextEditorCodeExecutionStrReplaceResultBlockParam {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`lines`](field@Self::lines).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn lines(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.lines = value.into();
        self
    }

    /// Sets [`new_lines`](field@Self::new_lines).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn new_lines(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.new_lines = value.into();
        self
    }

    /// Sets [`new_start`](field@Self::new_start).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn new_start(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.new_start = value.into();
        self
    }

    /// Sets [`old_lines`](field@Self::old_lines).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn old_lines(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.old_lines = value.into();
        self
    }

    /// Sets [`old_start`](field@Self::old_start).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn old_start(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.old_start = value.into();
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<TextEditorCodeExecutionStrReplaceResultBlock>
    for TextEditorCodeExecutionStrReplaceResultBlockParam
{
    #[inline]
    fn from(value: TextEditorCodeExecutionStrReplaceResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            lines: Nullable::some_or_unset(value.lines),
            new_lines: Nullable::some_or_unset(value.new_lines),
            new_start: Nullable::some_or_unset(value.new_start),
            old_lines: Nullable::some_or_unset(value.old_lines),
            old_start: Nullable::some_or_unset(value.old_start),
            rest: value.rest.convert(
                TextEditorCodeExecutionStrReplaceResultBlock::SHAPE,
                Self::SHAPE,
            ),
        })
    }
}

/// Carried by the [`ContentBlock::TextEditorCodeExecutionToolResult`] and [`ContentBlockStartEventContentBlock::TextEditorCodeExecutionToolResult`] variants.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_tool_result"`.
///
/// [`ContentBlock::TextEditorCodeExecutionToolResult`]: variant@crate::types::messages::ContentBlock::TextEditorCodeExecutionToolResult
/// [`ContentBlockStartEventContentBlock::TextEditorCodeExecutionToolResult`]: variant@crate::types::messages::ContentBlockStartEventContentBlock::TextEditorCodeExecutionToolResult
#[derive(Clone, Object)]
#[wire(reply, tag = "text_editor_code_execution_tool_result")]
#[non_exhaustive]
pub struct TextEditorCodeExecutionToolResultBlock {
    /// The `content` field.
    #[wire(lazy)]
    pub content: TextEditorCodeExecutionToolResultBlockContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    pub(crate) rest: Rest,
}

/// The type of the [`TextEditorCodeExecutionToolResultBlock::content`] field.
///
/// [`TextEditorCodeExecutionToolResultBlock::content`]: field@crate::types::messages::TextEditorCodeExecutionToolResultBlock::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum TextEditorCodeExecutionToolResultBlockContent {
    /// A JSON object with `"type": "text_editor_code_execution_tool_result_error"`.
    Error(TextEditorCodeExecutionToolResultErrorObject),
    /// A JSON object with `"type": "text_editor_code_execution_view_result"`.
    ViewResult(TextEditorCodeExecutionViewResultBlock),
    /// A JSON object with `"type": "text_editor_code_execution_create_result"`.
    CreateResult(TextEditorCodeExecutionCreateResultBlock),
    /// A JSON object with `"type": "text_editor_code_execution_str_replace_result"`.
    StrReplaceResult(TextEditorCodeExecutionStrReplaceResultBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl TextEditorCodeExecutionToolResultBlockContent {
    /// Returns the `type` of the variant, or `""` if it has none (for example, if the value is not
    /// a JSON object). For `Unknown`, returns the `type` field of the JSON.
    #[must_use]
    #[inline]
    pub fn kind(&self) -> &str {
        match self {
            Self::Error(_) => "text_editor_code_execution_tool_result_error",
            Self::ViewResult(_) => "text_editor_code_execution_view_result",
            Self::CreateResult(_) => "text_editor_code_execution_create_result",
            Self::StrReplaceResult(_) => "text_editor_code_execution_str_replace_result",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<TextEditorCodeExecutionToolResultErrorObject>
    for TextEditorCodeExecutionToolResultBlockContent
{
    #[inline]
    fn from(value: TextEditorCodeExecutionToolResultErrorObject) -> Self {
        Self::Error(value)
    }
}

impl From<TextEditorCodeExecutionViewResultBlock>
    for TextEditorCodeExecutionToolResultBlockContent
{
    #[inline]
    fn from(value: TextEditorCodeExecutionViewResultBlock) -> Self {
        Self::ViewResult(value)
    }
}

impl From<TextEditorCodeExecutionCreateResultBlock>
    for TextEditorCodeExecutionToolResultBlockContent
{
    #[inline]
    fn from(value: TextEditorCodeExecutionCreateResultBlock) -> Self {
        Self::CreateResult(value)
    }
}

impl From<TextEditorCodeExecutionStrReplaceResultBlock>
    for TextEditorCodeExecutionToolResultBlockContent
{
    #[inline]
    fn from(value: TextEditorCodeExecutionStrReplaceResultBlock) -> Self {
        Self::StrReplaceResult(value)
    }
}

/// Carried by the [`ContentBlockParam::TextEditorCodeExecutionToolResult`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_tool_result"`.
///
/// [`ContentBlockParam::TextEditorCodeExecutionToolResult`]: variant@crate::types::messages::ContentBlockParam::TextEditorCodeExecutionToolResult
#[derive(Clone, Object)]
#[wire(request, tag = "text_editor_code_execution_tool_result")]
#[non_exhaustive]
pub struct TextEditorCodeExecutionToolResultBlockParam {
    /// The `content` field.
    pub content: TextEditorCodeExecutionToolResultBlockParamContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    pub(crate) rest: Rest,
}

impl TextEditorCodeExecutionToolResultBlockParam {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }
}

/// A builder for [`TextEditorCodeExecutionToolResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `tool_use_id`
#[must_use]
pub struct TextEditorCodeExecutionToolResultBlockParamBuilder<_S>(
    TextEditorCodeExecutionToolResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum tool_use_id {}

    impl TextEditorCodeExecutionToolResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](TextEditorCodeExecutionToolResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> TextEditorCodeExecutionToolResultBlockParamBuilder<(Unset<content>, Unset<tool_use_id>)>
        {
            let blank = Self {
                content: Wire::empty(),
                tool_use_id: Wire::empty(),
                cache_control: Wire::empty(),
                rest: Rest::NONE,
            };
            TextEditorCodeExecutionToolResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> TextEditorCodeExecutionToolResultBlockParamBuilder<(_S1, _S2)> {
    /// Sets [`content`](field@TextEditorCodeExecutionToolResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl Into<TextEditorCodeExecutionToolResultBlockParamContent>,
    ) -> TextEditorCodeExecutionToolResultBlockParamBuilder<(Set, _S2)> {
        self.0.content = value.into();
        TextEditorCodeExecutionToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`tool_use_id`](field@TextEditorCodeExecutionToolResultBlockParam::tool_use_id).
    #[inline]
    pub fn tool_use_id(
        mut self,
        value: impl Into<String>,
    ) -> TextEditorCodeExecutionToolResultBlockParamBuilder<(_S1, Set)> {
        self.0.tool_use_id = value.into();
        TextEditorCodeExecutionToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> TextEditorCodeExecutionToolResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> TextEditorCodeExecutionToolResultBlockParamBuilder<_S> {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// Sets a field by its JSON name, as [`TextEditorCodeExecutionToolResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for TextEditorCodeExecutionToolResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for TextEditorCodeExecutionToolResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("TextEditorCodeExecutionToolResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<TextEditorCodeExecutionToolResultBlock> for TextEditorCodeExecutionToolResultBlockParam {
    #[inline]
    fn from(value: TextEditorCodeExecutionToolResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content.into(),
            tool_use_id: value.tool_use_id,
            cache_control: Nullable::Unset,
            rest: value
                .rest
                .convert(TextEditorCodeExecutionToolResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`TextEditorCodeExecutionToolResultBlockParam::content`] field.
///
/// [`TextEditorCodeExecutionToolResultBlockParam::content`]: field@crate::types::messages::TextEditorCodeExecutionToolResultBlockParam::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum TextEditorCodeExecutionToolResultBlockParamContent {
    /// A JSON object with `"type": "text_editor_code_execution_tool_result_error"`.
    Error(TextEditorCodeExecutionToolResultErrorParam),
    /// A JSON object with `"type": "text_editor_code_execution_view_result"`.
    ViewResult(TextEditorCodeExecutionViewResultBlockParam),
    /// A JSON object with `"type": "text_editor_code_execution_create_result"`.
    CreateResult(TextEditorCodeExecutionCreateResultBlockParam),
    /// A JSON object with `"type": "text_editor_code_execution_str_replace_result"`.
    StrReplaceResult(TextEditorCodeExecutionStrReplaceResultBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl TextEditorCodeExecutionToolResultBlockParamContent {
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
            Self::Error(_) => "text_editor_code_execution_tool_result_error",
            Self::ViewResult(_) => "text_editor_code_execution_view_result",
            Self::CreateResult(_) => "text_editor_code_execution_create_result",
            Self::StrReplaceResult(_) => "text_editor_code_execution_str_replace_result",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<TextEditorCodeExecutionToolResultErrorParam>
    for TextEditorCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: TextEditorCodeExecutionToolResultErrorParam) -> Self {
        Self::Error(value)
    }
}

impl From<TextEditorCodeExecutionViewResultBlockParam>
    for TextEditorCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: TextEditorCodeExecutionViewResultBlockParam) -> Self {
        Self::ViewResult(value)
    }
}

impl From<TextEditorCodeExecutionCreateResultBlockParam>
    for TextEditorCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: TextEditorCodeExecutionCreateResultBlockParam) -> Self {
        Self::CreateResult(value)
    }
}

impl From<TextEditorCodeExecutionStrReplaceResultBlockParam>
    for TextEditorCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: TextEditorCodeExecutionStrReplaceResultBlockParam) -> Self {
        Self::StrReplaceResult(value)
    }
}

impl TryFrom<serde_json::Value> for TextEditorCodeExecutionToolResultBlockParamContent {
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
impl From<TextEditorCodeExecutionToolResultBlockContent>
    for TextEditorCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: TextEditorCodeExecutionToolResultBlockContent) -> Self {
        match value {
            TextEditorCodeExecutionToolResultBlockContent::Error(value) => {
                Self::Error(value.into())
            }
            TextEditorCodeExecutionToolResultBlockContent::ViewResult(value) => {
                Self::ViewResult(value.into())
            }
            TextEditorCodeExecutionToolResultBlockContent::CreateResult(value) => {
                Self::CreateResult(value.into())
            }
            TextEditorCodeExecutionToolResultBlockContent::StrReplaceResult(value) => {
                Self::StrReplaceResult(value.into())
            }
            TextEditorCodeExecutionToolResultBlockContent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// The type of the [`TextEditorCodeExecutionToolResultErrorObject::error_code`] and [`TextEditorCodeExecutionToolResultErrorParam::error_code`] fields.
///
/// [`TextEditorCodeExecutionToolResultErrorParam::error_code`]: field@crate::types::messages::TextEditorCodeExecutionToolResultErrorParam::error_code
/// [`TextEditorCodeExecutionToolResultErrorObject::error_code`]: field@crate::types::messages::TextEditorCodeExecutionToolResultErrorObject::error_code
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum TextEditorCodeExecutionToolResultErrorCode {
    /// Wire value: `invalid_tool_input`.
    InvalidToolInput,
    /// Wire value: `unavailable`.
    Unavailable,
    /// Wire value: `too_many_requests`.
    TooManyRequests,
    /// Wire value: `execution_time_exceeded`.
    ExecutionTimeExceeded,
    /// Wire value: `file_not_found`.
    FileNotFound,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl TextEditorCodeExecutionToolResultErrorCode {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::InvalidToolInput => "invalid_tool_input",
            Self::Unavailable => "unavailable",
            Self::TooManyRequests => "too_many_requests",
            Self::ExecutionTimeExceeded => "execution_time_exceeded",
            Self::FileNotFound => "file_not_found",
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
            "file_not_found",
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
            "file_not_found" => Some(Self::FileNotFound),
            _ => None,
        }
    }
}

impl TryFrom<&str> for TextEditorCodeExecutionToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for TextEditorCodeExecutionToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for TextEditorCodeExecutionToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for TextEditorCodeExecutionToolResultErrorCode {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for TextEditorCodeExecutionToolResultErrorCode {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for TextEditorCodeExecutionToolResultErrorCode {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`TextEditorCodeExecutionToolResultBlockContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_tool_result_error"`.
///
/// [`TextEditorCodeExecutionToolResultBlockContent::Error`]: variant@crate::types::messages::TextEditorCodeExecutionToolResultBlockContent::Error
#[derive(Clone, Object)]
#[wire(reply, tag = "text_editor_code_execution_tool_result_error")]
#[non_exhaustive]
pub struct TextEditorCodeExecutionToolResultErrorObject {
    /// The `error_code` field.
    pub error_code: TextEditorCodeExecutionToolResultErrorCode,
    /// The `error_message` field.
    #[wire(required)]
    pub error_message: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`TextEditorCodeExecutionToolResultBlockParamContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_tool_result_error"`.
///
/// [`TextEditorCodeExecutionToolResultBlockParamContent::Error`]: variant@crate::types::messages::TextEditorCodeExecutionToolResultBlockParamContent::Error
#[derive(Clone, Object)]
#[wire(request, tag = "text_editor_code_execution_tool_result_error")]
#[non_exhaustive]
pub struct TextEditorCodeExecutionToolResultErrorParam {
    /// The `error_code` field.
    pub error_code: TextEditorCodeExecutionToolResultErrorCode,
    /// The `error_message` field.
    pub error_message: Nullable<String>,
    pub(crate) rest: Rest,
}

impl TextEditorCodeExecutionToolResultErrorParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(error_code: impl Into<TextEditorCodeExecutionToolResultErrorCode>) -> Self {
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
impl From<TextEditorCodeExecutionToolResultErrorObject>
    for TextEditorCodeExecutionToolResultErrorParam
{
    #[inline]
    fn from(value: TextEditorCodeExecutionToolResultErrorObject) -> Self {
        crate::wire::promote_unknown_fields(Self {
            error_code: value.error_code,
            error_message: Nullable::some_or_unset(value.error_message),
            rest: value.rest.convert(
                TextEditorCodeExecutionToolResultErrorObject::SHAPE,
                Self::SHAPE,
            ),
        })
    }
}

/// Carried by the [`TextEditorCodeExecutionToolResultBlockContent::ViewResult`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_view_result"`.
///
/// [`TextEditorCodeExecutionToolResultBlockContent::ViewResult`]: variant@crate::types::messages::TextEditorCodeExecutionToolResultBlockContent::ViewResult
#[derive(Clone, Object)]
#[wire(reply, tag = "text_editor_code_execution_view_result")]
#[non_exhaustive]
pub struct TextEditorCodeExecutionViewResultBlock {
    /// The `content` field.
    pub content: String,
    /// The `file_type` field.
    pub file_type: TextEditorCodeExecutionViewResultBlockFileType,
    /// The `num_lines` field.
    #[wire(required)]
    pub num_lines: Option<i64>,
    /// The `start_line` field.
    #[wire(required)]
    pub start_line: Option<i64>,
    /// The `total_lines` field.
    #[wire(required)]
    pub total_lines: Option<i64>,
    pub(crate) rest: Rest,
}

/// The type of the [`TextEditorCodeExecutionViewResultBlock::file_type`] field.
///
/// [`TextEditorCodeExecutionViewResultBlock::file_type`]: field@crate::types::messages::TextEditorCodeExecutionViewResultBlock::file_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum TextEditorCodeExecutionViewResultBlockFileType {
    /// Wire value: `text`.
    Text,
    /// Wire value: `image`.
    Image,
    /// Wire value: `pdf`.
    Pdf,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl TextEditorCodeExecutionViewResultBlockFileType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Text => "text",
            Self::Image => "image",
            Self::Pdf => "pdf",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["text", "image", "pdf"]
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
            "text" => Some(Self::Text),
            "image" => Some(Self::Image),
            "pdf" => Some(Self::Pdf),
            _ => None,
        }
    }
}

impl TryFrom<&str> for TextEditorCodeExecutionViewResultBlockFileType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for TextEditorCodeExecutionViewResultBlockFileType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for TextEditorCodeExecutionViewResultBlockFileType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for TextEditorCodeExecutionViewResultBlockFileType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for TextEditorCodeExecutionViewResultBlockFileType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for TextEditorCodeExecutionViewResultBlockFileType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`TextEditorCodeExecutionToolResultBlockParamContent::ViewResult`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_view_result"`.
///
/// [`TextEditorCodeExecutionToolResultBlockParamContent::ViewResult`]: variant@crate::types::messages::TextEditorCodeExecutionToolResultBlockParamContent::ViewResult
#[derive(Clone, Object)]
#[wire(request, tag = "text_editor_code_execution_view_result")]
#[non_exhaustive]
pub struct TextEditorCodeExecutionViewResultBlockParam {
    /// The `content` field.
    pub content: String,
    /// The `file_type` field.
    pub file_type: TextEditorCodeExecutionViewResultBlockParamFileType,
    /// The `num_lines` field.
    pub num_lines: Nullable<i64>,
    /// The `start_line` field.
    pub start_line: Nullable<i64>,
    /// The `total_lines` field.
    pub total_lines: Nullable<i64>,
    pub(crate) rest: Rest,
}

impl TextEditorCodeExecutionViewResultBlockParam {
    /// Sets [`num_lines`](field@Self::num_lines).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn num_lines(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.num_lines = value.into();
        self
    }

    /// Sets [`start_line`](field@Self::start_line).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn start_line(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.start_line = value.into();
        self
    }

    /// Sets [`total_lines`](field@Self::total_lines).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn total_lines(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.total_lines = value.into();
        self
    }
}

/// A builder for [`TextEditorCodeExecutionViewResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `file_type`
#[must_use]
pub struct TextEditorCodeExecutionViewResultBlockParamBuilder<_S>(
    TextEditorCodeExecutionViewResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum file_type {}

    impl TextEditorCodeExecutionViewResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](TextEditorCodeExecutionViewResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> TextEditorCodeExecutionViewResultBlockParamBuilder<(Unset<content>, Unset<file_type>)>
        {
            let blank = Self {
                content: Wire::empty(),
                file_type: Wire::empty(),
                num_lines: Wire::empty(),
                start_line: Wire::empty(),
                total_lines: Wire::empty(),
                rest: Rest::NONE,
            };
            TextEditorCodeExecutionViewResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> TextEditorCodeExecutionViewResultBlockParamBuilder<(_S1, _S2)> {
    /// Sets [`content`](field@TextEditorCodeExecutionViewResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl Into<String>,
    ) -> TextEditorCodeExecutionViewResultBlockParamBuilder<(Set, _S2)> {
        self.0.content = value.into();
        TextEditorCodeExecutionViewResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`file_type`](field@TextEditorCodeExecutionViewResultBlockParam::file_type).
    #[inline]
    pub fn file_type(
        mut self,
        value: impl Into<TextEditorCodeExecutionViewResultBlockParamFileType>,
    ) -> TextEditorCodeExecutionViewResultBlockParamBuilder<(_S1, Set)> {
        self.0.file_type = value.into();
        TextEditorCodeExecutionViewResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> TextEditorCodeExecutionViewResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> TextEditorCodeExecutionViewResultBlockParamBuilder<_S> {
    /// Sets [`num_lines`](field@TextEditorCodeExecutionViewResultBlockParam::num_lines).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn num_lines(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.0 = self.0.num_lines(value);
        self
    }

    /// Sets [`start_line`](field@TextEditorCodeExecutionViewResultBlockParam::start_line).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn start_line(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.0 = self.0.start_line(value);
        self
    }

    /// Sets [`total_lines`](field@TextEditorCodeExecutionViewResultBlockParam::total_lines).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn total_lines(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.0 = self.0.total_lines(value);
        self
    }

    /// Sets a field by its JSON name, as [`TextEditorCodeExecutionViewResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for TextEditorCodeExecutionViewResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for TextEditorCodeExecutionViewResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("TextEditorCodeExecutionViewResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<TextEditorCodeExecutionViewResultBlock> for TextEditorCodeExecutionViewResultBlockParam {
    #[inline]
    fn from(value: TextEditorCodeExecutionViewResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content,
            file_type: TextEditorCodeExecutionViewResultBlockParamFileType::from_raw(
                value.file_type.as_str(),
            ),
            num_lines: Nullable::some_or_unset(value.num_lines),
            start_line: Nullable::some_or_unset(value.start_line),
            total_lines: Nullable::some_or_unset(value.total_lines),
            rest: value
                .rest
                .convert(TextEditorCodeExecutionViewResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`TextEditorCodeExecutionViewResultBlockParam::file_type`] field.
///
/// [`TextEditorCodeExecutionViewResultBlockParam::file_type`]: field@crate::types::messages::TextEditorCodeExecutionViewResultBlockParam::file_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum TextEditorCodeExecutionViewResultBlockParamFileType {
    /// Wire value: `text`.
    Text,
    /// Wire value: `image`.
    Image,
    /// Wire value: `pdf`.
    Pdf,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl TextEditorCodeExecutionViewResultBlockParamFileType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Text => "text",
            Self::Image => "image",
            Self::Pdf => "pdf",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["text", "image", "pdf"]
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
            "text" => Some(Self::Text),
            "image" => Some(Self::Image),
            "pdf" => Some(Self::Pdf),
            _ => None,
        }
    }
}

impl TryFrom<&str> for TextEditorCodeExecutionViewResultBlockParamFileType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for TextEditorCodeExecutionViewResultBlockParamFileType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for TextEditorCodeExecutionViewResultBlockParamFileType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for TextEditorCodeExecutionViewResultBlockParamFileType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for TextEditorCodeExecutionViewResultBlockParamFileType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for TextEditorCodeExecutionViewResultBlockParamFileType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
