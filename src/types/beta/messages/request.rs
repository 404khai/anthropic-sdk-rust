// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaContentBlockParam::Document`] and [`BetaToolResultBlockParamContentItem::Document`] variants.
///
/// Also the type of the [`BetaWebFetchBlockParam::content`] field.
///
/// On the wire: a JSON object with `"type": "document"`.
///
/// [`BetaContentBlockParam::Document`]: variant@crate::types::beta::messages::BetaContentBlockParam::Document
/// [`BetaToolResultBlockParamContentItem::Document`]: variant@crate::types::beta::messages::BetaToolResultBlockParamContentItem::Document
/// [`BetaWebFetchBlockParam::content`]: field@crate::types::beta::messages::BetaWebFetchBlockParam::content
#[derive(Clone, Object)]
#[wire(request, tag = "document")]
#[non_exhaustive]
pub struct BetaRequestDocumentBlock {
    /// The `source` field.
    pub source: BetaRequestDocumentBlockSource,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    /// The `citations` field.
    pub citations: Nullable<BetaCitationsConfigParam>,
    /// The `context` field.
    pub context: Nullable<String>,
    /// The `title` field.
    pub title: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaRequestDocumentBlock {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(source: impl Into<BetaRequestDocumentBlockSource>) -> Self {
        Self {
            source: source.into(),
            cache_control: Nullable::Unset,
            citations: Nullable::Unset,
            context: Nullable::Unset,
            title: Nullable::Unset,
            rest: Rest::NONE,
        }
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
    pub fn citations(mut self, value: impl crate::IntoNullable<BetaCitationsConfigParam>) -> Self {
        self.citations = value.into();
        self
    }

    /// Sets [`context`](field@Self::context).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn context(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.context = value.into();
        self
    }

    /// Sets [`title`](field@Self::title).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn title(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.title = value.into();
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaDocumentBlock> for BetaRequestDocumentBlock {
    #[inline]
    fn from(value: BetaDocumentBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            source: value.source.into(),
            cache_control: Nullable::Unset,
            citations: Nullable::some_or_unset(value.citations.map(Into::into)),
            context: Nullable::Unset,
            title: Nullable::some_or_unset(value.title),
            rest: value.rest.convert(BetaDocumentBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`BetaRequestDocumentBlock::source`] field.
///
/// [`BetaRequestDocumentBlock::source`]: field@crate::types::beta::messages::BetaRequestDocumentBlock::source
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaRequestDocumentBlockSource {
    /// `"type": "base64"`
    #[wire("base64")]
    Base64(BetaBase64PdfSource),
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaPlainTextSource),
    /// `"type": "content"`
    #[wire("content")]
    Content(BetaContentBlockSource),
    /// `"type": "url"`
    #[wire("url")]
    Url(BetaUrlPdfSource),
    /// `"type": "file"`
    #[wire("file")]
    File(BetaFileDocumentSource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaRequestDocumentBlockSource {
    /// Creates a value whose `type` field is `base64`.
    #[must_use]
    pub fn base64(data: impl Into<String>) -> Self {
        Self::Base64(BetaBase64PdfSource::new(data))
    }

    /// Creates a value whose `type` field is `text`.
    #[must_use]
    pub fn text(data: impl Into<String>) -> Self {
        Self::Text(BetaPlainTextSource::new(data))
    }

    /// Creates a value whose `type` field is `content`.
    #[must_use]
    pub fn content(content: impl Into<BetaContentBlockSourceContentUnion>) -> Self {
        Self::Content(BetaContentBlockSource::new(content))
    }

    /// Creates a value whose `type` field is `url`.
    #[must_use]
    pub fn url(url: impl Into<String>) -> Self {
        Self::Url(BetaUrlPdfSource::new(url))
    }

    /// Creates a value whose `type` field is `file`.
    #[must_use]
    pub fn file(file_id: impl Into<String>) -> Self {
        Self::File(BetaFileDocumentSource::new(file_id))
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
            Self::Base64(_) => "base64",
            Self::Text(_) => "text",
            Self::Content(_) => "content",
            Self::Url(_) => "url",
            Self::File(_) => "file",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `data` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn data(&self) -> Option<&str> {
        match self {
            Self::Base64(value) => Some(value.data.as_str()),
            Self::Text(value) => Some(value.data.as_str()),
            Self::Unknown(value) => value.as_json()["data"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaBase64PdfSource> for BetaRequestDocumentBlockSource {
    #[inline]
    fn from(value: BetaBase64PdfSource) -> Self {
        Self::Base64(value)
    }
}

impl From<BetaPlainTextSource> for BetaRequestDocumentBlockSource {
    #[inline]
    fn from(value: BetaPlainTextSource) -> Self {
        Self::Text(value)
    }
}

impl From<BetaContentBlockSource> for BetaRequestDocumentBlockSource {
    #[inline]
    fn from(value: BetaContentBlockSource) -> Self {
        Self::Content(value)
    }
}

impl From<BetaUrlPdfSource> for BetaRequestDocumentBlockSource {
    #[inline]
    fn from(value: BetaUrlPdfSource) -> Self {
        Self::Url(value)
    }
}

impl From<BetaFileDocumentSource> for BetaRequestDocumentBlockSource {
    #[inline]
    fn from(value: BetaFileDocumentSource) -> Self {
        Self::File(value)
    }
}

impl TryFrom<serde_json::Value> for BetaRequestDocumentBlockSource {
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
impl From<BetaDocumentBlockSource> for BetaRequestDocumentBlockSource {
    #[inline]
    fn from(value: BetaDocumentBlockSource) -> Self {
        match value {
            BetaDocumentBlockSource::Base64(value) => Self::Base64(value),
            BetaDocumentBlockSource::Text(value) => Self::Text(value),
            BetaDocumentBlockSource::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// The type of the [`BetaRequestMcpServerUrlDefinition::tool_configuration`] field.
///
/// [`BetaRequestMcpServerUrlDefinition::tool_configuration`]: field@crate::types::beta::messages::BetaRequestMcpServerUrlDefinition::tool_configuration
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaRequestMcpServerToolConfiguration {
    /// The `allowed_tools` field.
    pub allowed_tools: Nullable<Vec<String>>,
    /// The `enabled` field.
    pub enabled: Nullable<bool>,
    pub(crate) rest: Rest,
}

impl BetaRequestMcpServerToolConfiguration {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`allowed_tools`](field@Self::allowed_tools).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn allowed_tools(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.allowed_tools = value.into();
        self
    }

    /// Sets [`enabled`](field@Self::enabled).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }
}

impl<T: Into<BetaRequestMcpServerToolConfiguration>> From<T>
    for Nullable<BetaRequestMcpServerToolConfiguration>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The element type of the `mcp_servers` parameter of [`MessageCreateParams`] and [`MessageCountTokensParams`].
///
/// Also the element type of the [`BatchCreateRequestParams::mcp_servers`] field.
///
/// On the wire: a JSON object with `"type": "url"`.
///
/// [`MessageCreateParams`]: crate::types::beta::messages::MessageCreateParams
/// [`MessageCountTokensParams`]: crate::types::beta::messages::MessageCountTokensParams
/// [`BatchCreateRequestParams::mcp_servers`]: field@crate::types::beta::messages::batches::BatchCreateRequestParams::mcp_servers
#[derive(Clone, Object)]
#[wire(request, tag = "url")]
#[non_exhaustive]
pub struct BetaRequestMcpServerUrlDefinition {
    /// The `name` field.
    pub name: String,
    /// The `url` field.
    #[wire(secret)]
    pub url: String,
    /// The `authorization_token` field.
    #[wire(secret)]
    pub authorization_token: Nullable<String>,
    /// The `tool_configuration` field.
    pub tool_configuration: Nullable<BetaRequestMcpServerToolConfiguration>,
    pub(crate) rest: Rest,
}

impl BetaRequestMcpServerUrlDefinition {
    /// Sets [`authorization_token`](field@Self::authorization_token).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn authorization_token(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.authorization_token = value.into();
        self
    }

    /// Sets [`tool_configuration`](field@Self::tool_configuration).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn tool_configuration(
        mut self,
        value: impl crate::IntoNullable<BetaRequestMcpServerToolConfiguration>,
    ) -> Self {
        self.tool_configuration = value.into();
        self
    }
}

/// A builder for [`BetaRequestMcpServerUrlDefinition`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `name`
/// - `url`
#[must_use]
pub struct BetaRequestMcpServerUrlDefinitionBuilder<_S>(
    BetaRequestMcpServerUrlDefinition,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum name {}

    #[derive(Debug)]
    pub enum url {}

    impl BetaRequestMcpServerUrlDefinition {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaRequestMcpServerUrlDefinitionBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaRequestMcpServerUrlDefinitionBuilder<(Unset<name>, Unset<url>)> {
            let blank = Self {
                name: Wire::empty(),
                url: Wire::empty(),
                authorization_token: Wire::empty(),
                tool_configuration: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaRequestMcpServerUrlDefinitionBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaRequestMcpServerUrlDefinitionBuilder<(_S1, _S2)> {
    /// Sets [`name`](field@BetaRequestMcpServerUrlDefinition::name).
    #[inline]
    pub fn name(
        mut self,
        value: impl Into<String>,
    ) -> BetaRequestMcpServerUrlDefinitionBuilder<(Set, _S2)> {
        self.0.name = value.into();
        BetaRequestMcpServerUrlDefinitionBuilder(self.0, PhantomData)
    }

    /// Sets [`url`](field@BetaRequestMcpServerUrlDefinition::url).
    #[inline]
    pub fn url(
        mut self,
        value: impl Into<String>,
    ) -> BetaRequestMcpServerUrlDefinitionBuilder<(_S1, Set)> {
        self.0.url = value.into();
        BetaRequestMcpServerUrlDefinitionBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaRequestMcpServerUrlDefinition
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaRequestMcpServerUrlDefinitionBuilder<_S> {
    /// Sets [`authorization_token`](field@BetaRequestMcpServerUrlDefinition::authorization_token).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn authorization_token(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.authorization_token(value);
        self
    }

    /// Sets [`tool_configuration`](field@BetaRequestMcpServerUrlDefinition::tool_configuration).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn tool_configuration(
        mut self,
        value: impl crate::IntoNullable<BetaRequestMcpServerToolConfiguration>,
    ) -> Self {
        self.0 = self.0.tool_configuration(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaRequestMcpServerUrlDefinition::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaRequestMcpServerUrlDefinitionBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaRequestMcpServerUrlDefinitionBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaRequestMcpServerUrlDefinitionBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Carried by the [`BetaContentBlockParam::McpToolResult`] variant.
///
/// On the wire: a JSON object with `"type": "mcp_tool_result"`.
///
/// [`BetaContentBlockParam::McpToolResult`]: variant@crate::types::beta::messages::BetaContentBlockParam::McpToolResult
#[derive(Clone, Object)]
#[wire(request, tag = "mcp_tool_result")]
#[non_exhaustive]
pub struct BetaRequestMcpToolResultBlockParam {
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    /// The `content` field.
    pub content: Option<BetaRequestMcpToolResultBlockParamContent>,
    /// The `is_error` field.
    pub is_error: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaRequestMcpToolResultBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tool_use_id: impl Into<String>) -> Self {
        Self {
            tool_use_id: tool_use_id.into(),
            cache_control: Nullable::Unset,
            content: None,
            is_error: None,
            rest: Rest::NONE,
        }
    }

    /// Appends to [`content`](field@Self::content). If the field is a string, even an empty one, it
    /// becomes the first item.
    #[must_use]
    pub fn add_block(mut self, value: impl Into<BetaTextBlockParam>) -> Self {
        self.content
            .get_or_insert_with(|| BetaRequestMcpToolResultBlockParamContent::Blocks(Vec::new()))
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
        value: impl crate::IntoOption<BetaRequestMcpToolResultBlockParamContent>,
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
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaMcpToolResultBlock> for BetaRequestMcpToolResultBlockParam {
    #[inline]
    fn from(value: BetaMcpToolResultBlock) -> Self {
        let has_content = crate::wire::is_present(&value, "content");
        let has_is_error = crate::wire::is_present(&value, "is_error");
        crate::wire::promote_unknown_fields(Self {
            tool_use_id: value.tool_use_id,
            cache_control: Nullable::Unset,
            content: has_content.then(|| value.content.into()),
            is_error: has_is_error.then_some(value.is_error),
            rest: value
                .rest
                .convert(BetaMcpToolResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`BetaRequestMcpToolResultBlockParam::content`] field.
///
/// [`BetaRequestMcpToolResultBlockParam::content`]: field@crate::types::beta::messages::BetaRequestMcpToolResultBlockParam::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaRequestMcpToolResultBlockParamContent {
    /// A JSON string.
    Text(String),
    /// A JSON array.
    Blocks(Vec<BetaTextBlockParam>),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaRequestMcpToolResultBlockParamContent {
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
    pub fn push(&mut self, value: impl Into<BetaTextBlockParam>) {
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

impl From<String> for BetaRequestMcpToolResultBlockParamContent {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for BetaRequestMcpToolResultBlockParamContent {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for BetaRequestMcpToolResultBlockParamContent {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

/// Converts JSON to text: a string is used unchanged, and anything else is serialized to a string.
/// To send blocks as JSON, use [`from_raw`](Self::from_raw). `try_from` does the same as `from` and
/// never fails.
impl From<serde_json::Value> for BetaRequestMcpToolResultBlockParamContent {
    fn from(json: serde_json::Value) -> Self {
        match json {
            serde_json::Value::String(text) => text.into(),
            json => json.to_string().into(),
        }
    }
}

impl<T: Into<BetaTextBlockParam>, const N: usize> From<[T; N]>
    for BetaRequestMcpToolResultBlockParamContent
{
    fn from(values: [T; N]) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaTextBlockParam>> From<Vec<T>> for BetaRequestMcpToolResultBlockParamContent {
    #[inline]
    fn from(values: Vec<T>) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaTextBlockParam>> FromIterator<T> for BetaRequestMcpToolResultBlockParamContent {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<BetaMcpToolResultBlockContent> for BetaRequestMcpToolResultBlockParamContent {
    #[inline]
    fn from(value: BetaMcpToolResultBlockContent) -> Self {
        match value {
            BetaMcpToolResultBlockContent::Text(value) => Self::Text(value),
            BetaMcpToolResultBlockContent::Blocks(value) => {
                Self::Blocks(value.into_iter().map(Into::into).collect())
            }
            BetaMcpToolResultBlockContent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

crate::optional::values!(BetaRequestMcpToolResultBlockParamContent);

/// Mid-conversation directive to make a tool available.
///
/// `tool` is a reference to a tool (or MCP toolset) declared in the request's `tools`. Under the `inline-tools-2026-09-15`
/// beta it may instead be a reference to a tool defined earlier in `messages`, or a `tool_definition`
/// object that carries an inline tool definition in `definition` (the same object a `tools` entry holds).
/// An `mcp_toolset` definition also requires the `mcp-client-2026-09-15` beta. The tool is offered to
/// the model from this point in the conversation onward.
///
/// On the wire: a JSON object with `"type": "tool_addition"`.
#[derive(Clone, Object)]
#[wire(request, tag = "tool_addition")]
#[non_exhaustive]
pub struct BetaRequestToolAdditionBlock {
    /// The `tool` field.
    pub tool: BetaRequestToolAdditionBlockTool,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    pub(crate) rest: Rest,
}

impl BetaRequestToolAdditionBlock {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tool: impl Into<BetaRequestToolAdditionBlockTool>) -> Self {
        Self {
            tool: tool.into(),
            cache_control: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaResponseToolAdditionBlock> for BetaRequestToolAdditionBlock {
    #[inline]
    fn from(value: BetaResponseToolAdditionBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            tool: value.tool.into(),
            cache_control: Nullable::Unset,
            rest: value
                .rest
                .convert(BetaResponseToolAdditionBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`BetaRequestToolAdditionBlock::tool`] field.
///
/// [`BetaRequestToolAdditionBlock::tool`]: field@crate::types::beta::messages::BetaRequestToolAdditionBlock::tool
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaRequestToolAdditionBlockTool {
    /// Reference to a single tool, by the name the model uses to call it: a tool declared in `tools`
    /// or defined by an earlier `tool_addition` block. Does not accept the composed `{server}_{name}`
    /// form the server assigns to MCP-resolved tools; use `mcp_tool_reference` or `mcp_toolset_reference`
    /// for those.
    ///
    /// `"type": "tool_reference"`
    #[wire("tool_reference")]
    ToolReference(BetaToolChangeToolReference),
    /// Reference to a single MCP tool by its server and remote name; the same `server_name`/`name` pair
    /// `mcp_tool_use` carries.
    ///
    /// `"type": "mcp_tool_reference"`
    #[wire("mcp_tool_reference")]
    McpToolReference(BetaToolChangeMcpToolReference),
    /// Reference to every tool in the named MCP server's toolset.
    ///
    /// `"type": "mcp_toolset_reference"`
    #[wire("mcp_toolset_reference")]
    McpToolsetReference(BetaToolChangeMcpToolsetReference),
    /// A tool defined by value: `definition` is a `tools` entry (any kind `tools` accepts, an MCP toolset
    /// included). An `mcp_toolset` given here also requires the `mcp-client-2026-09-15` beta.
    ///
    /// `"type": "tool_definition"`
    #[wire("tool_definition")]
    ToolDefinition(BetaToolChangeToolDefinitionParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaRequestToolAdditionBlockTool {
    /// Creates a value whose `type` field is `tool_reference`.
    ///
    /// Reference to a single tool, by the name the model uses to call it: a tool declared in `tools`
    /// or defined by an earlier `tool_addition` block. Does not accept the composed `{server}_{name}`
    /// form the server assigns to MCP-resolved tools; use `mcp_tool_reference` or `mcp_toolset_reference`
    /// for those.
    #[must_use]
    pub fn tool_reference(name: impl Into<String>) -> Self {
        Self::ToolReference(BetaToolChangeToolReference::new(name))
    }

    /// Creates a value whose `type` field is `mcp_toolset_reference`.
    ///
    /// Reference to every tool in the named MCP server's toolset.
    #[must_use]
    pub fn mcp_toolset_reference(server_name: impl Into<String>) -> Self {
        Self::McpToolsetReference(BetaToolChangeMcpToolsetReference::new(server_name))
    }

    /// Creates a value whose `type` field is `tool_definition`.
    ///
    /// A tool defined by value: `definition` is a `tools` entry (any kind `tools` accepts, an MCP toolset
    /// included). An `mcp_toolset` given here also requires the `mcp-client-2026-09-15` beta.
    #[must_use]
    pub fn tool_definition(definition: impl Into<BetaToolUnion>) -> Self {
        Self::ToolDefinition(BetaToolChangeToolDefinitionParam::new(definition))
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
            Self::ToolReference(_) => "tool_reference",
            Self::McpToolReference(_) => "mcp_tool_reference",
            Self::McpToolsetReference(_) => "mcp_toolset_reference",
            Self::ToolDefinition(_) => "tool_definition",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::ToolReference(value) => Some(value.name.as_str()),
            Self::McpToolReference(value) => Some(value.name.as_str()),
            Self::Unknown(value) => value.as_json()["name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `server_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn server_name(&self) -> Option<&str> {
        match self {
            Self::McpToolReference(value) => Some(value.server_name.as_str()),
            Self::McpToolsetReference(value) => Some(value.server_name.as_str()),
            Self::Unknown(value) => value.as_json()["server_name"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaToolChangeToolReference> for BetaRequestToolAdditionBlockTool {
    #[inline]
    fn from(value: BetaToolChangeToolReference) -> Self {
        Self::ToolReference(value)
    }
}

impl From<BetaToolChangeMcpToolReference> for BetaRequestToolAdditionBlockTool {
    #[inline]
    fn from(value: BetaToolChangeMcpToolReference) -> Self {
        Self::McpToolReference(value)
    }
}

impl From<BetaToolChangeMcpToolsetReference> for BetaRequestToolAdditionBlockTool {
    #[inline]
    fn from(value: BetaToolChangeMcpToolsetReference) -> Self {
        Self::McpToolsetReference(value)
    }
}

impl From<BetaToolChangeToolDefinitionParam> for BetaRequestToolAdditionBlockTool {
    #[inline]
    fn from(value: BetaToolChangeToolDefinitionParam) -> Self {
        Self::ToolDefinition(value)
    }
}

impl TryFrom<serde_json::Value> for BetaRequestToolAdditionBlockTool {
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
impl From<BetaResponseToolAdditionBlockTool> for BetaRequestToolAdditionBlockTool {
    #[inline]
    fn from(value: BetaResponseToolAdditionBlockTool) -> Self {
        match value {
            BetaResponseToolAdditionBlockTool::ToolReference(value) => {
                Self::ToolReference(value.into())
            }
            BetaResponseToolAdditionBlockTool::McpToolReference(value) => {
                Self::McpToolReference(value.into())
            }
            BetaResponseToolAdditionBlockTool::McpToolsetReference(value) => {
                Self::McpToolsetReference(value.into())
            }
            BetaResponseToolAdditionBlockTool::ToolDefinition(value) => {
                Self::ToolDefinition(value.into())
            }
            BetaResponseToolAdditionBlockTool::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// Mid-conversation directive to withdraw a tool.
///
/// `tool` references a tool (or MCP toolset) by name: one declared in the request's `tools` or defined
/// earlier in `messages`. It is no longer offered to the model from this point in the conversation onward.
///
/// On the wire: a JSON object with `"type": "tool_removal"`.
#[derive(Clone, Object)]
#[wire(request, tag = "tool_removal")]
#[non_exhaustive]
pub struct BetaRequestToolRemovalBlock {
    /// The `tool` field.
    pub tool: BetaRequestToolRemovalBlockTool,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    pub(crate) rest: Rest,
}

impl BetaRequestToolRemovalBlock {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tool: impl Into<BetaRequestToolRemovalBlockTool>) -> Self {
        Self {
            tool: tool.into(),
            cache_control: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaResponseToolRemovalBlock> for BetaRequestToolRemovalBlock {
    #[inline]
    fn from(value: BetaResponseToolRemovalBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            tool: value.tool.into(),
            cache_control: Nullable::Unset,
            rest: value
                .rest
                .convert(BetaResponseToolRemovalBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`BetaRequestToolRemovalBlock::tool`] field.
///
/// [`BetaRequestToolRemovalBlock::tool`]: field@crate::types::beta::messages::BetaRequestToolRemovalBlock::tool
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaRequestToolRemovalBlockTool {
    /// Reference to a single tool, by the name the model uses to call it: a tool declared in `tools`
    /// or defined by an earlier `tool_addition` block. Does not accept the composed `{server}_{name}`
    /// form the server assigns to MCP-resolved tools; use `mcp_tool_reference` or `mcp_toolset_reference`
    /// for those.
    ///
    /// `"type": "tool_reference"`
    #[wire("tool_reference")]
    ToolReference(BetaToolChangeToolReference),
    /// Reference to a single MCP tool by its server and remote name; the same `server_name`/`name` pair
    /// `mcp_tool_use` carries.
    ///
    /// `"type": "mcp_tool_reference"`
    #[wire("mcp_tool_reference")]
    McpToolReference(BetaToolChangeMcpToolReference),
    /// Reference to every tool in the named MCP server's toolset.
    ///
    /// `"type": "mcp_toolset_reference"`
    #[wire("mcp_toolset_reference")]
    McpToolsetReference(BetaToolChangeMcpToolsetReference),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaRequestToolRemovalBlockTool {
    /// Creates a value whose `type` field is `tool_reference`.
    ///
    /// Reference to a single tool, by the name the model uses to call it: a tool declared in `tools`
    /// or defined by an earlier `tool_addition` block. Does not accept the composed `{server}_{name}`
    /// form the server assigns to MCP-resolved tools; use `mcp_tool_reference` or `mcp_toolset_reference`
    /// for those.
    #[must_use]
    pub fn tool_reference(name: impl Into<String>) -> Self {
        Self::ToolReference(BetaToolChangeToolReference::new(name))
    }

    /// Creates a value whose `type` field is `mcp_toolset_reference`.
    ///
    /// Reference to every tool in the named MCP server's toolset.
    #[must_use]
    pub fn mcp_toolset_reference(server_name: impl Into<String>) -> Self {
        Self::McpToolsetReference(BetaToolChangeMcpToolsetReference::new(server_name))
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
            Self::ToolReference(_) => "tool_reference",
            Self::McpToolReference(_) => "mcp_tool_reference",
            Self::McpToolsetReference(_) => "mcp_toolset_reference",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::ToolReference(value) => Some(value.name.as_str()),
            Self::McpToolReference(value) => Some(value.name.as_str()),
            Self::Unknown(value) => value.as_json()["name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `server_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn server_name(&self) -> Option<&str> {
        match self {
            Self::McpToolReference(value) => Some(value.server_name.as_str()),
            Self::McpToolsetReference(value) => Some(value.server_name.as_str()),
            Self::Unknown(value) => value.as_json()["server_name"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaToolChangeToolReference> for BetaRequestToolRemovalBlockTool {
    #[inline]
    fn from(value: BetaToolChangeToolReference) -> Self {
        Self::ToolReference(value)
    }
}

impl From<BetaToolChangeMcpToolReference> for BetaRequestToolRemovalBlockTool {
    #[inline]
    fn from(value: BetaToolChangeMcpToolReference) -> Self {
        Self::McpToolReference(value)
    }
}

impl From<BetaToolChangeMcpToolsetReference> for BetaRequestToolRemovalBlockTool {
    #[inline]
    fn from(value: BetaToolChangeMcpToolsetReference) -> Self {
        Self::McpToolsetReference(value)
    }
}

impl TryFrom<serde_json::Value> for BetaRequestToolRemovalBlockTool {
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
impl From<BetaResponseToolRemovalBlockTool> for BetaRequestToolRemovalBlockTool {
    #[inline]
    fn from(value: BetaResponseToolRemovalBlockTool) -> Self {
        match value {
            BetaResponseToolRemovalBlockTool::ToolReference(value) => {
                Self::ToolReference(value.into())
            }
            BetaResponseToolRemovalBlockTool::McpToolReference(value) => {
                Self::McpToolReference(value.into())
            }
            BetaResponseToolRemovalBlockTool::McpToolsetReference(value) => {
                Self::McpToolsetReference(value.into())
            }
            BetaResponseToolRemovalBlockTool::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}
