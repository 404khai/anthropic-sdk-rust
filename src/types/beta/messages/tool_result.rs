// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaContentBlockParam::ToolResult`] variant.
///
/// On the wire: a JSON object with `"type": "tool_result"`.
///
/// [`BetaContentBlockParam::ToolResult`]: variant@crate::types::beta::messages::BetaContentBlockParam::ToolResult
#[derive(Clone, Object)]
#[wire(request, tag = "tool_result")]
#[non_exhaustive]
pub struct BetaToolResultBlockParam {
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    /// The `content` field.
    pub content: Option<BetaToolResultBlockParamContent>,
    /// The `is_error` field.
    pub is_error: Option<bool>,
    /// The state of the tool call after this result. `running` keeps the call open, so that later `user`
    /// messages can send more results for it. `running` works only for a call to a custom tool that
    /// the request defines, and only when the model made that call directly, not from code execution.
    /// The request must then declare the `wait_20261101` tool. `completed` and `failed` end the call,
    /// and `failed` means the same as `is_error: true`. `status` and `is_error` cannot be sent together.
    /// Without `status`, the call ends as `failed` if `is_error` is true, and as `completed` otherwise.
    pub status: Option<BetaToolResultBlockParamStatus>,
    /// For a toolset member tool_result, the toolset family of the paired tool_use.
    pub toolset_name: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaToolResultBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tool_use_id: impl Into<String>) -> Self {
        Self {
            tool_use_id: tool_use_id.into(),
            cache_control: Nullable::Unset,
            content: None,
            is_error: None,
            status: None,
            toolset_name: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Appends to [`content`](field@Self::content). If the field is a string, even an empty one, it
    /// becomes the first item.
    #[must_use]
    pub fn add_block(mut self, value: impl Into<BetaToolResultBlockParamContentItem>) -> Self {
        self.content
            .get_or_insert_with(|| BetaToolResultBlockParamContent::Blocks(Vec::new()))
            .push(value);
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

    /// Sets [`content`](field@Self::content).
    #[must_use]
    pub fn content(
        mut self,
        value: impl crate::IntoOption<BetaToolResultBlockParamContent>,
    ) -> Self {
        self.content = value.into_option();
        self
    }

    /// Sets [`is_error`](field@Self::is_error).
    #[must_use]
    pub fn is_error(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.is_error = value.into_option();
        self
    }

    /// The state of the tool call after this result. `running` keeps the call open, so that later `user`
    /// messages can send more results for it. `running` works only for a call to a custom tool that
    /// the request defines, and only when the model made that call directly, not from code execution.
    /// The request must then declare the `wait_20261101` tool. `completed` and `failed` end the call,
    /// and `failed` means the same as `is_error: true`. `status` and `is_error` cannot be sent together.
    /// Without `status`, the call ends as `failed` if `is_error` is true, and as `completed` otherwise.
    #[must_use]
    pub fn status(mut self, value: impl crate::IntoOption<BetaToolResultBlockParamStatus>) -> Self {
        self.status = value.into_option();
        self
    }

    /// For a toolset member tool_result, the toolset family of the paired tool_use.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn toolset_name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.toolset_name = value.into();
        self
    }
}

/// The type of the [`BetaToolResultBlockParam::content`] field.
///
/// [`BetaToolResultBlockParam::content`]: field@crate::types::beta::messages::BetaToolResultBlockParam::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaToolResultBlockParamContent {
    /// A JSON string.
    Text(String),
    /// A JSON array.
    Blocks(Vec<BetaToolResultBlockParamContentItem>),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaToolResultBlockParamContent {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Appends an item. If `self` is a string, even an empty one, it becomes the first item.
    pub fn push(&mut self, value: impl Into<BetaToolResultBlockParamContentItem>) {
        let value = value.into();
        match self {
            Self::Blocks(list) => list.push(value),
            Self::Text(text) => {
                *self = Self::Blocks(vec![std::mem::take(text).into(), value]);
            }
            Self::Unknown(kind) => kind.push(&value),
        }
    }
}

impl From<String> for BetaToolResultBlockParamContent {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for BetaToolResultBlockParamContent {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for BetaToolResultBlockParamContent {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

/// Converts JSON to text: a string is used unchanged, and anything else is serialized to a string.
/// To send blocks as JSON, use [`from_raw`](Self::from_raw). `try_from` does the same as `from` and
/// never fails.
impl From<serde_json::Value> for BetaToolResultBlockParamContent {
    fn from(json: serde_json::Value) -> Self {
        match json {
            serde_json::Value::String(text) => text.into(),
            json => json.to_string().into(),
        }
    }
}

impl<T: Into<BetaToolResultBlockParamContentItem>, const N: usize> From<[T; N]>
    for BetaToolResultBlockParamContent
{
    fn from(values: [T; N]) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaToolResultBlockParamContentItem>> From<Vec<T>>
    for BetaToolResultBlockParamContent
{
    #[inline]
    fn from(values: Vec<T>) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaToolResultBlockParamContentItem>> FromIterator<T>
    for BetaToolResultBlockParamContent
{
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

crate::optional::values!(BetaToolResultBlockParamContent);

/// The element type carried by the [`BetaToolResultBlockParamContent::Blocks`] variant.
///
/// [`BetaToolResultBlockParamContent::Blocks`]: variant@crate::types::beta::messages::BetaToolResultBlockParamContent::Blocks
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaToolResultBlockParamContentItem {
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaTextBlockParam),
    /// `"type": "image"`
    #[wire("image")]
    Image(BetaImageBlockParam),
    /// `"type": "search_result"`
    #[wire("search_result")]
    SearchResult(BetaSearchResultBlockParam),
    /// `"type": "document"`
    #[wire("document")]
    Document(BetaRequestDocumentBlock),
    /// Tool reference block that can be included in tool_result content.
    ///
    /// `"type": "tool_reference"`
    #[wire("tool_reference")]
    ToolReference(BetaToolReferenceBlockParam),
    /// The caller's browser state after a browser toolset member call — the full inventory of open tabs,
    /// which tab is active, and any side effects (tabs opened, download state changes) the call produced.
    ///
    /// `"type": "browser_state"`
    #[wire("browser_state")]
    BrowserState(BetaBrowserStateBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaToolResultBlockParamContentItem {
    /// Creates a value whose `type` field is `text`.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(BetaTextBlockParam::new(text))
    }

    /// Creates a value whose `type` field is `image`.
    #[must_use]
    pub fn image(source: impl Into<BetaImageBlockParamSource>) -> Self {
        Self::Image(BetaImageBlockParam::new(source))
    }

    /// Creates a value whose `type` field is `document`.
    #[must_use]
    pub fn document(source: impl Into<BetaRequestDocumentBlockSource>) -> Self {
        Self::Document(BetaRequestDocumentBlock::new(source))
    }

    /// Creates a value whose `type` field is `tool_reference`.
    ///
    /// Tool reference block that can be included in tool_result content.
    #[must_use]
    pub fn tool_reference(tool_name: impl Into<String>) -> Self {
        Self::ToolReference(BetaToolReferenceBlockParam::new(tool_name))
    }

    /// Creates a value whose `type` field is `browser_state`.
    ///
    /// The caller's browser state after a browser toolset member call — the full inventory of open tabs,
    /// which tab is active, and any side effects (tabs opened, download state changes) the call produced.
    #[must_use]
    pub fn browser_state(tabs: impl IntoIterator<Item = BetaBrowserStateTabEntry>) -> Self {
        Self::BrowserState(BetaBrowserStateBlockParam::new(tabs))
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
            Self::Text(_) => "text",
            Self::Image(_) => "image",
            Self::SearchResult(_) => "search_result",
            Self::Document(_) => "document",
            Self::ToolReference(_) => "tool_reference",
            Self::BrowserState(_) => "browser_state",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `cache_control` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn cache_control(&self) -> Option<Cow<'_, BetaCacheControl>> {
        match self {
            Self::Text(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Image(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::SearchResult(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Document(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::ToolReference(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::BrowserState(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["cache_control"]).map(Cow::Owned)
            }
        }
    }

    /// Returns the variant's `title` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn title(&self) -> Option<&str> {
        match self {
            Self::SearchResult(value) => Some(value.title.as_str()),
            Self::Document(value) => value.title.as_deref().into_option(),
            Self::Unknown(value) => value.as_json()["title"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `citations` field, or `None` if there is none or the field has a different type.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn citations(&self) -> Option<Cow<'_, BetaCitationsConfigParam>> {
        match self {
            Self::SearchResult(value) => value.citations.as_ref().map(Cow::Borrowed),
            Self::Document(value) => value.citations.as_option().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["citations"]).map(Cow::Owned)
            }
            _ => None,
        }
    }
}

impl From<String> for BetaToolResultBlockParamContentItem {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value.into())
    }
}

impl From<&str> for BetaToolResultBlockParamContentItem {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for BetaToolResultBlockParamContentItem {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl From<BetaTextBlockParam> for BetaToolResultBlockParamContentItem {
    #[inline]
    fn from(value: BetaTextBlockParam) -> Self {
        Self::Text(value)
    }
}

impl From<BetaImageBlockParam> for BetaToolResultBlockParamContentItem {
    #[inline]
    fn from(value: BetaImageBlockParam) -> Self {
        Self::Image(value)
    }
}

impl From<BetaSearchResultBlockParam> for BetaToolResultBlockParamContentItem {
    #[inline]
    fn from(value: BetaSearchResultBlockParam) -> Self {
        Self::SearchResult(value)
    }
}

impl From<BetaRequestDocumentBlock> for BetaToolResultBlockParamContentItem {
    #[inline]
    fn from(value: BetaRequestDocumentBlock) -> Self {
        Self::Document(value)
    }
}

impl From<BetaToolReferenceBlockParam> for BetaToolResultBlockParamContentItem {
    #[inline]
    fn from(value: BetaToolReferenceBlockParam) -> Self {
        Self::ToolReference(value)
    }
}

impl From<BetaBrowserStateBlockParam> for BetaToolResultBlockParamContentItem {
    #[inline]
    fn from(value: BetaBrowserStateBlockParam) -> Self {
        Self::BrowserState(value)
    }
}

impl TryFrom<serde_json::Value> for BetaToolResultBlockParamContentItem {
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

/// The state of the tool call after this result. `running` keeps the call open, so that later `user`
/// messages can send more results for it. `running` works only for a call to a custom tool that the request
/// defines, and only when the model made that call directly, not from code execution. The request must
/// then declare the `wait_20261101` tool. `completed` and `failed` end the call, and `failed` means the
/// same as `is_error: true`. `status` and `is_error` cannot be sent together. Without `status`, the call
/// ends as `failed` if `is_error` is true, and as `completed` otherwise.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaToolResultBlockParamStatus {
    /// Wire value: `running`.
    Running,
    /// Wire value: `completed`.
    Completed,
    /// Wire value: `failed`.
    Failed,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaToolResultBlockParamStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["running", "completed", "failed"]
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
            "running" => Some(Self::Running),
            "completed" => Some(Self::Completed),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaToolResultBlockParamStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaToolResultBlockParamStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaToolResultBlockParamStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaToolResultBlockParamStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaToolResultBlockParamStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaToolResultBlockParamStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaToolResultBlockParamStatus);
