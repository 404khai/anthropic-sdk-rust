// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaContentBlock::Text`] and [`BetaContentBlockStartEventContentBlock::Text`] variants.
///
/// Also the element type carried by the [`BetaMcpToolResultBlockContent::Blocks`] variant.
///
/// On the wire: a JSON object with `"type": "text"`.
///
/// [`BetaContentBlock::Text`]: variant@crate::types::beta::messages::BetaContentBlock::Text
/// [`BetaContentBlockStartEventContentBlock::Text`]: variant@crate::types::beta::messages::BetaContentBlockStartEventContentBlock::Text
/// [`BetaMcpToolResultBlockContent::Blocks`]: variant@crate::types::beta::messages::BetaMcpToolResultBlockContent::Blocks
#[derive(Clone, Object)]
#[wire(reply, tag = "text")]
#[non_exhaustive]
pub struct BetaTextBlock {
    /// Citations supporting the text block.
    ///
    /// The type of citation returned will depend on the type of document being cited. Citing a PDF results
    /// in `page_location`, plain text results in `char_location`, and content document results in `content_block_location`.
    #[wire(required, lazy)]
    pub citations: Option<Vec<BetaTextCitation>>,
    /// The `text` field.
    pub text: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaContentBlockParam::Text`], [`BetaSystemMessageParamContentBlock::Text`], and
/// 2 other variants.
///
/// Also the element type carried by the [`MessageCreateSystem::Blocks`], [`MessageCountTokensSystem::Blocks`],
/// and [`BetaRequestMcpToolResultBlockParamContent::Blocks`] variants; the element type of the [`BetaSearchResultBlockParam::content`] field.
///
/// On the wire: a JSON object with `"type": "text"`.
///
/// [`BetaContentBlockParam::Text`]: variant@crate::types::beta::messages::BetaContentBlockParam::Text
/// [`BetaSystemMessageParamContentBlock::Text`]: variant@crate::types::beta::messages::BetaSystemMessageParamContentBlock::Text
/// [`BetaRequestMcpToolResultBlockParamContent::Blocks`]: variant@crate::types::beta::messages::BetaRequestMcpToolResultBlockParamContent::Blocks
/// [`MessageCreateSystem::Blocks`]: variant@crate::types::beta::messages::MessageCreateSystem::Blocks
/// [`MessageCountTokensSystem::Blocks`]: variant@crate::types::beta::messages::MessageCountTokensSystem::Blocks
/// [`BetaSearchResultBlockParam::content`]: field@crate::types::beta::messages::BetaSearchResultBlockParam::content
#[derive(Clone, Object)]
#[wire(request, tag = "text")]
#[non_exhaustive]
pub struct BetaTextBlockParam {
    /// The `text` field.
    pub text: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    /// The `citations` field.
    pub citations: Nullable<Vec<BetaTextCitationParam>>,
    pub(crate) rest: Rest,
}

impl BetaTextBlockParam {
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
    pub fn add_citation(mut self, value: impl Into<BetaTextCitationParam>) -> Self {
        self.citations.get_or_insert_default().push(value.into());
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

    /// Sets [`citations`](field@Self::citations).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn citations(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaTextCitationParam>>,
    ) -> Self {
        self.citations = value.into();
        self
    }
}

impl From<String> for BetaTextBlockParam {
    #[inline]
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl From<&str> for BetaTextBlockParam {
    #[inline]
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<&String> for BetaTextBlockParam {
    #[inline]
    fn from(value: &String) -> Self {
        Self::new(value)
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaTextBlock> for BetaTextBlockParam {
    #[inline]
    fn from(value: BetaTextBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            text: value.text,
            cache_control: Nullable::Unset,
            citations: Nullable::some_or_unset(
                value
                    .citations
                    .map(|item| item.into_iter().map(Into::into).collect()),
            ),
            rest: value.rest.convert(BetaTextBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The element type of the [`BetaTextBlock::citations`] field.
///
/// [`BetaTextBlock::citations`]: field@crate::types::beta::messages::BetaTextBlock::citations
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaTextCitation {
    /// `"type": "char_location"`
    #[wire("char_location")]
    CharLocation(BetaCitationCharLocation),
    /// `"type": "page_location"`
    #[wire("page_location")]
    PageLocation(BetaCitationPageLocation),
    /// `"type": "content_block_location"`
    #[wire("content_block_location")]
    ContentBlockLocation(BetaCitationContentBlockLocation),
    /// `"type": "web_search_result_location"`
    #[wire("web_search_result_location")]
    WebSearchResultLocation(BetaCitationsWebSearchResultLocation),
    /// `"type": "search_result_location"`
    #[wire("search_result_location")]
    SearchResultLocation(BetaCitationSearchResultLocation),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaTextCitation {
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

impl From<BetaCitationCharLocation> for BetaTextCitation {
    #[inline]
    fn from(value: BetaCitationCharLocation) -> Self {
        Self::CharLocation(value)
    }
}

impl From<BetaCitationPageLocation> for BetaTextCitation {
    #[inline]
    fn from(value: BetaCitationPageLocation) -> Self {
        Self::PageLocation(value)
    }
}

impl From<BetaCitationContentBlockLocation> for BetaTextCitation {
    #[inline]
    fn from(value: BetaCitationContentBlockLocation) -> Self {
        Self::ContentBlockLocation(value)
    }
}

impl From<BetaCitationsWebSearchResultLocation> for BetaTextCitation {
    #[inline]
    fn from(value: BetaCitationsWebSearchResultLocation) -> Self {
        Self::WebSearchResultLocation(value)
    }
}

impl From<BetaCitationSearchResultLocation> for BetaTextCitation {
    #[inline]
    fn from(value: BetaCitationSearchResultLocation) -> Self {
        Self::SearchResultLocation(value)
    }
}

/// The element type of the [`BetaTextBlockParam::citations`] field.
///
/// [`BetaTextBlockParam::citations`]: field@crate::types::beta::messages::BetaTextBlockParam::citations
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaTextCitationParam {
    /// `"type": "char_location"`
    #[wire("char_location")]
    CharLocation(BetaCitationCharLocationParam),
    /// `"type": "page_location"`
    #[wire("page_location")]
    PageLocation(BetaCitationPageLocationParam),
    /// `"type": "content_block_location"`
    #[wire("content_block_location")]
    ContentBlockLocation(BetaCitationContentBlockLocationParam),
    /// `"type": "web_search_result_location"`
    #[wire("web_search_result_location")]
    WebSearchResultLocation(BetaCitationWebSearchResultLocationParam),
    /// `"type": "search_result_location"`
    #[wire("search_result_location")]
    SearchResultLocation(BetaCitationSearchResultLocationParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaTextCitationParam {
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

impl From<BetaCitationCharLocationParam> for BetaTextCitationParam {
    #[inline]
    fn from(value: BetaCitationCharLocationParam) -> Self {
        Self::CharLocation(value)
    }
}

impl From<BetaCitationPageLocationParam> for BetaTextCitationParam {
    #[inline]
    fn from(value: BetaCitationPageLocationParam) -> Self {
        Self::PageLocation(value)
    }
}

impl From<BetaCitationContentBlockLocationParam> for BetaTextCitationParam {
    #[inline]
    fn from(value: BetaCitationContentBlockLocationParam) -> Self {
        Self::ContentBlockLocation(value)
    }
}

impl From<BetaCitationWebSearchResultLocationParam> for BetaTextCitationParam {
    #[inline]
    fn from(value: BetaCitationWebSearchResultLocationParam) -> Self {
        Self::WebSearchResultLocation(value)
    }
}

impl From<BetaCitationSearchResultLocationParam> for BetaTextCitationParam {
    #[inline]
    fn from(value: BetaCitationSearchResultLocationParam) -> Self {
        Self::SearchResultLocation(value)
    }
}

impl TryFrom<serde_json::Value> for BetaTextCitationParam {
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
impl From<BetaTextCitation> for BetaTextCitationParam {
    #[inline]
    fn from(value: BetaTextCitation) -> Self {
        match value {
            BetaTextCitation::CharLocation(value) => Self::CharLocation(value.into()),
            BetaTextCitation::PageLocation(value) => Self::PageLocation(value.into()),
            BetaTextCitation::ContentBlockLocation(value) => {
                Self::ContentBlockLocation(value.into())
            }
            BetaTextCitation::WebSearchResultLocation(value) => {
                Self::WebSearchResultLocation(value.into())
            }
            BetaTextCitation::SearchResultLocation(value) => {
                Self::SearchResultLocation(value.into())
            }
            BetaTextCitation::Unknown(value) => crate::wire::from_value(value.as_json().clone()),
        }
    }
}

/// Carried by the [`BetaContentBlockDelta::Text`] variant.
///
/// On the wire: a JSON object with `"type": "text_delta"`.
///
/// [`BetaContentBlockDelta::Text`]: variant@crate::types::beta::messages::BetaContentBlockDelta::Text
#[derive(Clone, Object)]
#[wire(reply, tag = "text_delta")]
#[non_exhaustive]
pub struct BetaTextDelta {
    /// The `text` field.
    pub text: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaTextEditorCodeExecutionToolResultBlockContent::CreateResult`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_create_result"`.
///
/// [`BetaTextEditorCodeExecutionToolResultBlockContent::CreateResult`]: variant@crate::types::beta::messages::BetaTextEditorCodeExecutionToolResultBlockContent::CreateResult
#[derive(Clone, Object)]
#[wire(reply, tag = "text_editor_code_execution_create_result")]
#[non_exhaustive]
pub struct BetaTextEditorCodeExecutionCreateResultBlock {
    /// The `is_file_update` field.
    pub is_file_update: bool,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaTextEditorCodeExecutionToolResultBlockParamContent::CreateResult`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_create_result"`.
///
/// [`BetaTextEditorCodeExecutionToolResultBlockParamContent::CreateResult`]: variant@crate::types::beta::messages::BetaTextEditorCodeExecutionToolResultBlockParamContent::CreateResult
#[derive(Clone, Object)]
#[wire(request, tag = "text_editor_code_execution_create_result")]
#[non_exhaustive]
pub struct BetaTextEditorCodeExecutionCreateResultBlockParam {
    /// The `is_file_update` field.
    pub is_file_update: bool,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaTextEditorCodeExecutionCreateResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `is_file_update`
#[must_use]
pub struct BetaTextEditorCodeExecutionCreateResultBlockParamBuilder<_S>(
    BetaTextEditorCodeExecutionCreateResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum is_file_update {}

    impl BetaTextEditorCodeExecutionCreateResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaTextEditorCodeExecutionCreateResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaTextEditorCodeExecutionCreateResultBlockParamBuilder<(Unset<is_file_update>,)>
        {
            let blank = Self {
                is_file_update: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaTextEditorCodeExecutionCreateResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1> BetaTextEditorCodeExecutionCreateResultBlockParamBuilder<(_S1,)> {
    /// Sets [`is_file_update`](field@BetaTextEditorCodeExecutionCreateResultBlockParam::is_file_update).
    #[inline]
    pub fn is_file_update(
        mut self,
        value: bool,
    ) -> BetaTextEditorCodeExecutionCreateResultBlockParamBuilder<(Set,)> {
        self.0.is_file_update = value;
        BetaTextEditorCodeExecutionCreateResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaTextEditorCodeExecutionCreateResultBlockParam
    where
        _S1: IsSet,
    {
        self.0
    }
}

impl<_S> BetaTextEditorCodeExecutionCreateResultBlockParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaTextEditorCodeExecutionCreateResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaTextEditorCodeExecutionCreateResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaTextEditorCodeExecutionCreateResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaTextEditorCodeExecutionCreateResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaTextEditorCodeExecutionCreateResultBlock>
    for BetaTextEditorCodeExecutionCreateResultBlockParam
{
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionCreateResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            is_file_update: value.is_file_update,
            rest: value.rest.convert(
                BetaTextEditorCodeExecutionCreateResultBlock::SHAPE,
                Self::SHAPE,
            ),
        })
    }
}

/// Carried by the [`BetaTextEditorCodeExecutionToolResultBlockContent::StrReplaceResult`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_str_replace_result"`.
///
/// [`BetaTextEditorCodeExecutionToolResultBlockContent::StrReplaceResult`]: variant@crate::types::beta::messages::BetaTextEditorCodeExecutionToolResultBlockContent::StrReplaceResult
#[derive(Clone, Object)]
#[wire(reply, tag = "text_editor_code_execution_str_replace_result")]
#[non_exhaustive]
pub struct BetaTextEditorCodeExecutionStrReplaceResultBlock {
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

/// Carried by the [`BetaTextEditorCodeExecutionToolResultBlockParamContent::StrReplaceResult`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_str_replace_result"`.
///
/// [`BetaTextEditorCodeExecutionToolResultBlockParamContent::StrReplaceResult`]: variant@crate::types::beta::messages::BetaTextEditorCodeExecutionToolResultBlockParamContent::StrReplaceResult
#[derive(Clone, Default, Object)]
#[wire(request, tag = "text_editor_code_execution_str_replace_result")]
#[non_exhaustive]
pub struct BetaTextEditorCodeExecutionStrReplaceResultBlockParam {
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

impl BetaTextEditorCodeExecutionStrReplaceResultBlockParam {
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
impl From<BetaTextEditorCodeExecutionStrReplaceResultBlock>
    for BetaTextEditorCodeExecutionStrReplaceResultBlockParam
{
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionStrReplaceResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            lines: Nullable::some_or_unset(value.lines),
            new_lines: Nullable::some_or_unset(value.new_lines),
            new_start: Nullable::some_or_unset(value.new_start),
            old_lines: Nullable::some_or_unset(value.old_lines),
            old_start: Nullable::some_or_unset(value.old_start),
            rest: value.rest.convert(
                BetaTextEditorCodeExecutionStrReplaceResultBlock::SHAPE,
                Self::SHAPE,
            ),
        })
    }
}

/// Carried by the [`BetaContentBlock::TextEditorCodeExecutionToolResult`] and [`BetaContentBlockStartEventContentBlock::TextEditorCodeExecutionToolResult`] variants.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_tool_result"`.
///
/// [`BetaContentBlock::TextEditorCodeExecutionToolResult`]: variant@crate::types::beta::messages::BetaContentBlock::TextEditorCodeExecutionToolResult
/// [`BetaContentBlockStartEventContentBlock::TextEditorCodeExecutionToolResult`]: variant@crate::types::beta::messages::BetaContentBlockStartEventContentBlock::TextEditorCodeExecutionToolResult
#[derive(Clone, Object)]
#[wire(reply, tag = "text_editor_code_execution_tool_result")]
#[non_exhaustive]
pub struct BetaTextEditorCodeExecutionToolResultBlock {
    /// The `content` field.
    #[wire(lazy)]
    pub content: BetaTextEditorCodeExecutionToolResultBlockContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaTextEditorCodeExecutionToolResultBlock::content`] field.
///
/// [`BetaTextEditorCodeExecutionToolResultBlock::content`]: field@crate::types::beta::messages::BetaTextEditorCodeExecutionToolResultBlock::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum BetaTextEditorCodeExecutionToolResultBlockContent {
    /// A JSON object with `"type": "text_editor_code_execution_tool_result_error"`.
    Error(BetaTextEditorCodeExecutionToolResultErrorObject),
    /// A JSON object with `"type": "text_editor_code_execution_view_result"`.
    ViewResult(BetaTextEditorCodeExecutionViewResultBlock),
    /// A JSON object with `"type": "text_editor_code_execution_create_result"`.
    CreateResult(BetaTextEditorCodeExecutionCreateResultBlock),
    /// A JSON object with `"type": "text_editor_code_execution_str_replace_result"`.
    StrReplaceResult(BetaTextEditorCodeExecutionStrReplaceResultBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaTextEditorCodeExecutionToolResultBlockContent {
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

impl From<BetaTextEditorCodeExecutionToolResultErrorObject>
    for BetaTextEditorCodeExecutionToolResultBlockContent
{
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionToolResultErrorObject) -> Self {
        Self::Error(value)
    }
}

impl From<BetaTextEditorCodeExecutionViewResultBlock>
    for BetaTextEditorCodeExecutionToolResultBlockContent
{
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionViewResultBlock) -> Self {
        Self::ViewResult(value)
    }
}

impl From<BetaTextEditorCodeExecutionCreateResultBlock>
    for BetaTextEditorCodeExecutionToolResultBlockContent
{
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionCreateResultBlock) -> Self {
        Self::CreateResult(value)
    }
}

impl From<BetaTextEditorCodeExecutionStrReplaceResultBlock>
    for BetaTextEditorCodeExecutionToolResultBlockContent
{
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionStrReplaceResultBlock) -> Self {
        Self::StrReplaceResult(value)
    }
}

/// Carried by the [`BetaContentBlockParam::TextEditorCodeExecutionToolResult`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_tool_result"`.
///
/// [`BetaContentBlockParam::TextEditorCodeExecutionToolResult`]: variant@crate::types::beta::messages::BetaContentBlockParam::TextEditorCodeExecutionToolResult
#[derive(Clone, Object)]
#[wire(request, tag = "text_editor_code_execution_tool_result")]
#[non_exhaustive]
pub struct BetaTextEditorCodeExecutionToolResultBlockParam {
    /// The `content` field.
    pub content: BetaTextEditorCodeExecutionToolResultBlockParamContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    pub(crate) rest: Rest,
}

impl BetaTextEditorCodeExecutionToolResultBlockParam {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }
}

/// A builder for [`BetaTextEditorCodeExecutionToolResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `tool_use_id`
#[must_use]
pub struct BetaTextEditorCodeExecutionToolResultBlockParamBuilder<_S>(
    BetaTextEditorCodeExecutionToolResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum tool_use_id {}

    impl BetaTextEditorCodeExecutionToolResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaTextEditorCodeExecutionToolResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaTextEditorCodeExecutionToolResultBlockParamBuilder<(
            Unset<content>,
            Unset<tool_use_id>,
        )> {
            let blank = Self {
                content: Wire::empty(),
                tool_use_id: Wire::empty(),
                cache_control: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaTextEditorCodeExecutionToolResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaTextEditorCodeExecutionToolResultBlockParamBuilder<(_S1, _S2)> {
    /// Sets [`content`](field@BetaTextEditorCodeExecutionToolResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl Into<BetaTextEditorCodeExecutionToolResultBlockParamContent>,
    ) -> BetaTextEditorCodeExecutionToolResultBlockParamBuilder<(Set, _S2)> {
        self.0.content = value.into();
        BetaTextEditorCodeExecutionToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`tool_use_id`](field@BetaTextEditorCodeExecutionToolResultBlockParam::tool_use_id).
    #[inline]
    pub fn tool_use_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaTextEditorCodeExecutionToolResultBlockParamBuilder<(_S1, Set)> {
        self.0.tool_use_id = value.into();
        BetaTextEditorCodeExecutionToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaTextEditorCodeExecutionToolResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaTextEditorCodeExecutionToolResultBlockParamBuilder<_S> {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaTextEditorCodeExecutionToolResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaTextEditorCodeExecutionToolResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaTextEditorCodeExecutionToolResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaTextEditorCodeExecutionToolResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaTextEditorCodeExecutionToolResultBlock>
    for BetaTextEditorCodeExecutionToolResultBlockParam
{
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionToolResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content.into(),
            tool_use_id: value.tool_use_id,
            cache_control: Nullable::Unset,
            rest: value.rest.convert(
                BetaTextEditorCodeExecutionToolResultBlock::SHAPE,
                Self::SHAPE,
            ),
        })
    }
}

/// The type of the [`BetaTextEditorCodeExecutionToolResultBlockParam::content`] field.
///
/// [`BetaTextEditorCodeExecutionToolResultBlockParam::content`]: field@crate::types::beta::messages::BetaTextEditorCodeExecutionToolResultBlockParam::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaTextEditorCodeExecutionToolResultBlockParamContent {
    /// A JSON object with `"type": "text_editor_code_execution_tool_result_error"`.
    Error(BetaTextEditorCodeExecutionToolResultErrorParam),
    /// A JSON object with `"type": "text_editor_code_execution_view_result"`.
    ViewResult(BetaTextEditorCodeExecutionViewResultBlockParam),
    /// A JSON object with `"type": "text_editor_code_execution_create_result"`.
    CreateResult(BetaTextEditorCodeExecutionCreateResultBlockParam),
    /// A JSON object with `"type": "text_editor_code_execution_str_replace_result"`.
    StrReplaceResult(BetaTextEditorCodeExecutionStrReplaceResultBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaTextEditorCodeExecutionToolResultBlockParamContent {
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

impl From<BetaTextEditorCodeExecutionToolResultErrorParam>
    for BetaTextEditorCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionToolResultErrorParam) -> Self {
        Self::Error(value)
    }
}

impl From<BetaTextEditorCodeExecutionViewResultBlockParam>
    for BetaTextEditorCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionViewResultBlockParam) -> Self {
        Self::ViewResult(value)
    }
}

impl From<BetaTextEditorCodeExecutionCreateResultBlockParam>
    for BetaTextEditorCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionCreateResultBlockParam) -> Self {
        Self::CreateResult(value)
    }
}

impl From<BetaTextEditorCodeExecutionStrReplaceResultBlockParam>
    for BetaTextEditorCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionStrReplaceResultBlockParam) -> Self {
        Self::StrReplaceResult(value)
    }
}

impl TryFrom<serde_json::Value> for BetaTextEditorCodeExecutionToolResultBlockParamContent {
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
impl From<BetaTextEditorCodeExecutionToolResultBlockContent>
    for BetaTextEditorCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionToolResultBlockContent) -> Self {
        match value {
            BetaTextEditorCodeExecutionToolResultBlockContent::Error(value) => {
                Self::Error(value.into())
            }
            BetaTextEditorCodeExecutionToolResultBlockContent::ViewResult(value) => {
                Self::ViewResult(value.into())
            }
            BetaTextEditorCodeExecutionToolResultBlockContent::CreateResult(value) => {
                Self::CreateResult(value.into())
            }
            BetaTextEditorCodeExecutionToolResultBlockContent::StrReplaceResult(value) => {
                Self::StrReplaceResult(value.into())
            }
            BetaTextEditorCodeExecutionToolResultBlockContent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// The type of the [`BetaTextEditorCodeExecutionToolResultErrorObject::error_code`] and [`BetaTextEditorCodeExecutionToolResultErrorParam::error_code`] fields.
///
/// [`BetaTextEditorCodeExecutionToolResultErrorParam::error_code`]: field@crate::types::beta::messages::BetaTextEditorCodeExecutionToolResultErrorParam::error_code
/// [`BetaTextEditorCodeExecutionToolResultErrorObject::error_code`]: field@crate::types::beta::messages::BetaTextEditorCodeExecutionToolResultErrorObject::error_code
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaTextEditorCodeExecutionToolResultErrorCode {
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

impl BetaTextEditorCodeExecutionToolResultErrorCode {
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

impl TryFrom<&str> for BetaTextEditorCodeExecutionToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaTextEditorCodeExecutionToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaTextEditorCodeExecutionToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaTextEditorCodeExecutionToolResultErrorCode {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaTextEditorCodeExecutionToolResultErrorCode {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaTextEditorCodeExecutionToolResultErrorCode {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaTextEditorCodeExecutionToolResultBlockContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_tool_result_error"`.
///
/// [`BetaTextEditorCodeExecutionToolResultBlockContent::Error`]: variant@crate::types::beta::messages::BetaTextEditorCodeExecutionToolResultBlockContent::Error
#[derive(Clone, Object)]
#[wire(reply, tag = "text_editor_code_execution_tool_result_error")]
#[non_exhaustive]
pub struct BetaTextEditorCodeExecutionToolResultErrorObject {
    /// The `error_code` field.
    pub error_code: BetaTextEditorCodeExecutionToolResultErrorCode,
    /// The `error_message` field.
    #[wire(required)]
    pub error_message: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaTextEditorCodeExecutionToolResultBlockParamContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_tool_result_error"`.
///
/// [`BetaTextEditorCodeExecutionToolResultBlockParamContent::Error`]: variant@crate::types::beta::messages::BetaTextEditorCodeExecutionToolResultBlockParamContent::Error
#[derive(Clone, Object)]
#[wire(request, tag = "text_editor_code_execution_tool_result_error")]
#[non_exhaustive]
pub struct BetaTextEditorCodeExecutionToolResultErrorParam {
    /// The `error_code` field.
    pub error_code: BetaTextEditorCodeExecutionToolResultErrorCode,
    /// The `error_message` field.
    pub error_message: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaTextEditorCodeExecutionToolResultErrorParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(error_code: impl Into<BetaTextEditorCodeExecutionToolResultErrorCode>) -> Self {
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
impl From<BetaTextEditorCodeExecutionToolResultErrorObject>
    for BetaTextEditorCodeExecutionToolResultErrorParam
{
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionToolResultErrorObject) -> Self {
        crate::wire::promote_unknown_fields(Self {
            error_code: value.error_code,
            error_message: Nullable::some_or_unset(value.error_message),
            rest: value.rest.convert(
                BetaTextEditorCodeExecutionToolResultErrorObject::SHAPE,
                Self::SHAPE,
            ),
        })
    }
}

/// Carried by the [`BetaTextEditorCodeExecutionToolResultBlockContent::ViewResult`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_view_result"`.
///
/// [`BetaTextEditorCodeExecutionToolResultBlockContent::ViewResult`]: variant@crate::types::beta::messages::BetaTextEditorCodeExecutionToolResultBlockContent::ViewResult
#[derive(Clone, Object)]
#[wire(reply, tag = "text_editor_code_execution_view_result")]
#[non_exhaustive]
pub struct BetaTextEditorCodeExecutionViewResultBlock {
    /// The `content` field.
    pub content: String,
    /// The `file_type` field.
    pub file_type: BetaTextEditorCodeExecutionViewResultBlockFileType,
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

/// The type of the [`BetaTextEditorCodeExecutionViewResultBlock::file_type`] field.
///
/// [`BetaTextEditorCodeExecutionViewResultBlock::file_type`]: field@crate::types::beta::messages::BetaTextEditorCodeExecutionViewResultBlock::file_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaTextEditorCodeExecutionViewResultBlockFileType {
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

impl BetaTextEditorCodeExecutionViewResultBlockFileType {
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

impl TryFrom<&str> for BetaTextEditorCodeExecutionViewResultBlockFileType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaTextEditorCodeExecutionViewResultBlockFileType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaTextEditorCodeExecutionViewResultBlockFileType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaTextEditorCodeExecutionViewResultBlockFileType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaTextEditorCodeExecutionViewResultBlockFileType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaTextEditorCodeExecutionViewResultBlockFileType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaTextEditorCodeExecutionToolResultBlockParamContent::ViewResult`] variant.
///
/// On the wire: a JSON object with `"type": "text_editor_code_execution_view_result"`.
///
/// [`BetaTextEditorCodeExecutionToolResultBlockParamContent::ViewResult`]: variant@crate::types::beta::messages::BetaTextEditorCodeExecutionToolResultBlockParamContent::ViewResult
#[derive(Clone, Object)]
#[wire(request, tag = "text_editor_code_execution_view_result")]
#[non_exhaustive]
pub struct BetaTextEditorCodeExecutionViewResultBlockParam {
    /// The `content` field.
    pub content: String,
    /// The `file_type` field.
    pub file_type: BetaTextEditorCodeExecutionViewResultBlockParamFileType,
    /// The `num_lines` field.
    pub num_lines: Nullable<i64>,
    /// The `start_line` field.
    pub start_line: Nullable<i64>,
    /// The `total_lines` field.
    pub total_lines: Nullable<i64>,
    pub(crate) rest: Rest,
}

impl BetaTextEditorCodeExecutionViewResultBlockParam {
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

/// A builder for [`BetaTextEditorCodeExecutionViewResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `file_type`
#[must_use]
pub struct BetaTextEditorCodeExecutionViewResultBlockParamBuilder<_S>(
    BetaTextEditorCodeExecutionViewResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum file_type {}

    impl BetaTextEditorCodeExecutionViewResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaTextEditorCodeExecutionViewResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaTextEditorCodeExecutionViewResultBlockParamBuilder<(
            Unset<content>,
            Unset<file_type>,
        )> {
            let blank = Self {
                content: Wire::empty(),
                file_type: Wire::empty(),
                num_lines: Wire::empty(),
                start_line: Wire::empty(),
                total_lines: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaTextEditorCodeExecutionViewResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaTextEditorCodeExecutionViewResultBlockParamBuilder<(_S1, _S2)> {
    /// Sets [`content`](field@BetaTextEditorCodeExecutionViewResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl Into<String>,
    ) -> BetaTextEditorCodeExecutionViewResultBlockParamBuilder<(Set, _S2)> {
        self.0.content = value.into();
        BetaTextEditorCodeExecutionViewResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`file_type`](field@BetaTextEditorCodeExecutionViewResultBlockParam::file_type).
    #[inline]
    pub fn file_type(
        mut self,
        value: impl Into<BetaTextEditorCodeExecutionViewResultBlockParamFileType>,
    ) -> BetaTextEditorCodeExecutionViewResultBlockParamBuilder<(_S1, Set)> {
        self.0.file_type = value.into();
        BetaTextEditorCodeExecutionViewResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaTextEditorCodeExecutionViewResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaTextEditorCodeExecutionViewResultBlockParamBuilder<_S> {
    /// Sets [`num_lines`](field@BetaTextEditorCodeExecutionViewResultBlockParam::num_lines).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn num_lines(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.0 = self.0.num_lines(value);
        self
    }

    /// Sets [`start_line`](field@BetaTextEditorCodeExecutionViewResultBlockParam::start_line).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn start_line(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.0 = self.0.start_line(value);
        self
    }

    /// Sets [`total_lines`](field@BetaTextEditorCodeExecutionViewResultBlockParam::total_lines).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn total_lines(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.0 = self.0.total_lines(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaTextEditorCodeExecutionViewResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaTextEditorCodeExecutionViewResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaTextEditorCodeExecutionViewResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaTextEditorCodeExecutionViewResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaTextEditorCodeExecutionViewResultBlock>
    for BetaTextEditorCodeExecutionViewResultBlockParam
{
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionViewResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content,
            file_type: BetaTextEditorCodeExecutionViewResultBlockParamFileType::from_raw(
                value.file_type.as_str(),
            ),
            num_lines: Nullable::some_or_unset(value.num_lines),
            start_line: Nullable::some_or_unset(value.start_line),
            total_lines: Nullable::some_or_unset(value.total_lines),
            rest: value.rest.convert(
                BetaTextEditorCodeExecutionViewResultBlock::SHAPE,
                Self::SHAPE,
            ),
        })
    }
}

/// The type of the [`BetaTextEditorCodeExecutionViewResultBlockParam::file_type`] field.
///
/// [`BetaTextEditorCodeExecutionViewResultBlockParam::file_type`]: field@crate::types::beta::messages::BetaTextEditorCodeExecutionViewResultBlockParam::file_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaTextEditorCodeExecutionViewResultBlockParamFileType {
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

impl BetaTextEditorCodeExecutionViewResultBlockParamFileType {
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

impl TryFrom<&str> for BetaTextEditorCodeExecutionViewResultBlockParamFileType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaTextEditorCodeExecutionViewResultBlockParamFileType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaTextEditorCodeExecutionViewResultBlockParamFileType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaTextEditorCodeExecutionViewResultBlockParamFileType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaTextEditorCodeExecutionViewResultBlockParamFileType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaTextEditorCodeExecutionViewResultBlockParamFileType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
