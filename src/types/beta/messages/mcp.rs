// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// A tool as an MCP server lists it: its name on that server, its description, and its input schema.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaMcpTool {
    /// The `input_schema` field.
    pub input_schema: Value,
    /// The `name` field.
    pub name: String,
    /// The `description` field.
    pub description: Option<String>,
    pub(crate) rest: Rest,
}

/// Configuration for a specific tool in an MCP toolset.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaMcpToolConfig {
    /// The `defer_loading` field.
    pub defer_loading: Option<bool>,
    /// The `enabled` field.
    pub enabled: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaMcpToolConfig {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`defer_loading`](field@Self::defer_loading).
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// Sets [`enabled`](field@Self::enabled).
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.enabled = value.into_option();
        self
    }
}

/// Default configuration for tools in an MCP toolset.
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaMcpToolDefaultConfig {
    /// The `defer_loading` field.
    pub defer_loading: Option<bool>,
    /// The `enabled` field.
    pub enabled: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaMcpToolDefaultConfig {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`defer_loading`](field@Self::defer_loading).
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// Sets [`enabled`](field@Self::enabled).
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.enabled = value.into_option();
        self
    }
}

crate::optional::values!(BetaMcpToolDefaultConfig);

/// The tool listing the server fetched from an MCP server while producing this response. Send the assistant
/// message back unchanged, this block included, so later requests use this listing instead of asking
/// the MCP server again.
///
/// On the wire: a JSON object with `"type": "mcp_tool_listing"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "mcp_tool_listing")]
#[non_exhaustive]
pub struct BetaMcpToolListingBlock {
    /// The `mcp_server_name` field.
    pub mcp_server_name: String,
    /// The `tools` field.
    #[wire(lazy)]
    pub tools: Vec<BetaMcpTool>,
    pub(crate) rest: Rest,
}

/// The tool listing an MCP server returned while an earlier response was produced, as that response
/// carried it. Send the assistant message back unchanged, this block included, and the server uses this
/// listing for the matching `mcp_toolset` instead of asking the MCP server again.
///
/// On the wire: a JSON object with `"type": "mcp_tool_listing"`.
#[derive(Clone, Object)]
#[wire(request, tag = "mcp_tool_listing")]
#[non_exhaustive]
pub struct BetaMcpToolListingBlockParam {
    /// The name of the MCP server this listing came from, as `mcp_servers` declares it.
    pub mcp_server_name: String,
    /// The server's tools, exactly as the response listed them.
    pub tools: Vec<BetaMcpToolParam>,
    pub(crate) rest: Rest,
}

impl BetaMcpToolListingBlockParam {
    /// Appends to [`tools`](field@Self::tools).
    #[must_use]
    pub fn add_tool(mut self, value: impl Into<BetaMcpToolParam>) -> Self {
        self.tools.push(value.into());
        self
    }
}

/// A builder for [`BetaMcpToolListingBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `mcp_server_name`
/// - `tools`
#[must_use]
pub struct BetaMcpToolListingBlockParamBuilder<_S>(
    BetaMcpToolListingBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum mcp_server_name {}

    #[derive(Debug)]
    pub enum tools {}

    impl BetaMcpToolListingBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaMcpToolListingBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaMcpToolListingBlockParamBuilder<(Unset<mcp_server_name>, Unset<tools>)> {
            let blank = Self {
                mcp_server_name: Wire::empty(),
                tools: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaMcpToolListingBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaMcpToolListingBlockParamBuilder<(_S1, _S2)> {
    /// The name of the MCP server this listing came from, as `mcp_servers` declares it.
    #[inline]
    pub fn mcp_server_name(
        mut self,
        value: impl Into<String>,
    ) -> BetaMcpToolListingBlockParamBuilder<(Set, _S2)> {
        self.0.mcp_server_name = value.into();
        BetaMcpToolListingBlockParamBuilder(self.0, PhantomData)
    }

    /// The server's tools, exactly as the response listed them.
    #[inline]
    pub fn tools(
        mut self,
        value: impl IntoIterator<Item = BetaMcpToolParam>,
    ) -> BetaMcpToolListingBlockParamBuilder<(_S1, Set)> {
        self.0.tools = value.into_iter().collect();
        BetaMcpToolListingBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaMcpToolListingBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaMcpToolListingBlockParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaMcpToolListingBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaMcpToolListingBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaMcpToolListingBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaMcpToolListingBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaMcpToolListingBlock> for BetaMcpToolListingBlockParam {
    #[inline]
    fn from(value: BetaMcpToolListingBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            mcp_server_name: value.mcp_server_name,
            tools: value.tools.into_iter().map(Into::into).collect(),
            rest: value
                .rest
                .convert(BetaMcpToolListingBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// A tool as an MCP server lists it: its name on that server, its description, and its input schema.
#[derive(Clone, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaMcpToolParam {
    /// The tool's input schema as the MCP server lists it, verbatim.
    pub input_schema: Value,
    /// The tool's name as the MCP server lists it (not prefixed with the server name).
    pub name: String,
    /// The tool's description as the MCP server lists it.
    pub description: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaMcpToolParam {
    /// The tool's description as the MCP server lists it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }
}

/// A builder for [`BetaMcpToolParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `input_schema`
/// - `name`
#[must_use]
pub struct BetaMcpToolParamBuilder<_S>(BetaMcpToolParam, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum input_schema {}

    #[derive(Debug)]
    pub enum name {}

    impl BetaMcpToolParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaMcpToolParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaMcpToolParamBuilder<(Unset<input_schema>, Unset<name>)> {
            let blank = Self {
                input_schema: Wire::empty(),
                name: Wire::empty(),
                description: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaMcpToolParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaMcpToolParamBuilder<(_S1, _S2)> {
    /// The tool's input schema as the MCP server lists it, verbatim.
    #[inline]
    pub fn input_schema(mut self, value: impl Into<Value>) -> BetaMcpToolParamBuilder<(Set, _S2)> {
        self.0.input_schema = value.into();
        BetaMcpToolParamBuilder(self.0, PhantomData)
    }

    /// The tool's name as the MCP server lists it (not prefixed with the server name).
    #[inline]
    pub fn name(mut self, value: impl Into<String>) -> BetaMcpToolParamBuilder<(_S1, Set)> {
        self.0.name = value.into();
        BetaMcpToolParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaMcpToolParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaMcpToolParamBuilder<_S> {
    /// The tool's description as the MCP server lists it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.description(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaMcpToolParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaMcpToolParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaMcpToolParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaMcpToolParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaMcpTool> for BetaMcpToolParam {
    #[inline]
    fn from(value: BetaMcpTool) -> Self {
        crate::wire::promote_unknown_fields(Self {
            input_schema: value.input_schema,
            name: value.name,
            description: Nullable::some_or_unset(value.description),
            rest: value.rest.convert(BetaMcpTool::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`BetaContentBlock::McpToolResult`] and [`BetaContentBlockStartEventContentBlock::McpToolResult`] variants.
///
/// On the wire: a JSON object with `"type": "mcp_tool_result"`.
///
/// [`BetaContentBlock::McpToolResult`]: variant@crate::types::beta::messages::BetaContentBlock::McpToolResult
/// [`BetaContentBlockStartEventContentBlock::McpToolResult`]: variant@crate::types::beta::messages::BetaContentBlockStartEventContentBlock::McpToolResult
#[derive(Clone, Object)]
#[wire(reply, tag = "mcp_tool_result")]
#[non_exhaustive]
pub struct BetaMcpToolResultBlock {
    /// The `content` field.
    #[wire(lazy)]
    pub content: BetaMcpToolResultBlockContent,
    /// The `is_error` field.
    #[wire(default = "false")]
    pub is_error: bool,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaMcpToolResultBlock::content`] field.
///
/// [`BetaMcpToolResultBlock::content`]: field@crate::types::beta::messages::BetaMcpToolResultBlock::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum BetaMcpToolResultBlockContent {
    /// A JSON string.
    Text(String),
    /// A JSON array.
    Blocks(Vec<BetaMcpToolResultContent>),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl From<String> for BetaMcpToolResultBlockContent {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for BetaMcpToolResultBlockContent {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for BetaMcpToolResultBlockContent {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl From<Vec<BetaMcpToolResultContent>> for BetaMcpToolResultBlockContent {
    #[inline]
    fn from(value: Vec<BetaMcpToolResultContent>) -> Self {
        Self::Blocks(value)
    }
}

/// The element type carried by the [`BetaMcpToolResultBlockContent::Blocks`] variant.
///
/// [`BetaMcpToolResultBlockContent::Blocks`]: variant@crate::types::beta::messages::BetaMcpToolResultBlockContent::Blocks
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaMcpToolResultContent {
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaTextBlock),
    /// An image that an MCP tool returned. A `text` block takes the place of an image that is left out.
    ///
    /// `"type": "image"`
    #[wire("image")]
    Image(BetaMcpToolResultImageBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaMcpToolResultContent {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Text(_) => "text",
            Self::Image(_) => "image",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaTextBlock> for BetaMcpToolResultContent {
    #[inline]
    fn from(value: BetaTextBlock) -> Self {
        Self::Text(value)
    }
}

impl From<BetaMcpToolResultImageBlock> for BetaMcpToolResultContent {
    #[inline]
    fn from(value: BetaMcpToolResultImageBlock) -> Self {
        Self::Image(value)
    }
}

/// The element type carried by the [`BetaRequestMcpToolResultBlockParamContent::Blocks`] variant.
///
/// [`BetaRequestMcpToolResultBlockParamContent::Blocks`]: variant@crate::types::beta::messages::BetaRequestMcpToolResultBlockParamContent::Blocks
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaMcpToolResultContentParam {
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaTextBlockParam),
    /// An image from an MCP tool's result, sent back from an earlier response.
    ///
    /// `"type": "image"`
    #[wire("image")]
    Image(BetaMcpToolResultImageBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaMcpToolResultContentParam {
    /// Creates a value whose `type` field is `text`.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(BetaTextBlockParam::new(text))
    }

    /// Creates a value whose `type` field is `image`.
    ///
    /// An image from an MCP tool's result, sent back from an earlier response.
    #[must_use]
    pub fn image(source: impl Into<BetaMcpToolResultImageBlockParamSource>) -> Self {
        Self::Image(BetaMcpToolResultImageBlockParam::new(source))
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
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
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<String> for BetaMcpToolResultContentParam {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value.into())
    }
}

impl From<&str> for BetaMcpToolResultContentParam {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for BetaMcpToolResultContentParam {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl From<BetaTextBlockParam> for BetaMcpToolResultContentParam {
    #[inline]
    fn from(value: BetaTextBlockParam) -> Self {
        Self::Text(value)
    }
}

impl From<BetaMcpToolResultImageBlockParam> for BetaMcpToolResultContentParam {
    #[inline]
    fn from(value: BetaMcpToolResultImageBlockParam) -> Self {
        Self::Image(value)
    }
}

impl TryFrom<Value> for BetaMcpToolResultContentParam {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<BetaMcpToolResultContent> for BetaMcpToolResultContentParam {
    #[inline]
    fn from(value: BetaMcpToolResultContent) -> Self {
        match value {
            BetaMcpToolResultContent::Text(value) => Self::Text(value.into()),
            BetaMcpToolResultContent::Image(value) => Self::Image(value.into()),
            BetaMcpToolResultContent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// An image that an MCP tool returned. A `text` block takes the place of an image that is left out.
///
/// On the wire: a JSON object with `"type": "image"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "image")]
#[non_exhaustive]
pub struct BetaMcpToolResultImageBlock {
    /// The image's media type and base64 data.
    #[wire(lazy)]
    pub source: BetaMcpToolResultImageBlockSource,
    pub(crate) rest: Rest,
}

/// The image's media type and base64 data.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaMcpToolResultImageBlockSource {
    /// `"type": "base64"`
    #[wire("base64")]
    Base64(BetaBase64ImageSource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaMcpToolResultImageBlockSource {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Base64(_) => "base64",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaBase64ImageSource> for BetaMcpToolResultImageBlockSource {
    #[inline]
    fn from(value: BetaBase64ImageSource) -> Self {
        Self::Base64(value)
    }
}

/// An image from an MCP tool's result, sent back from an earlier response.
///
/// On the wire: a JSON object with `"type": "image"`.
#[derive(Clone, Object)]
#[wire(request, tag = "image")]
#[non_exhaustive]
pub struct BetaMcpToolResultImageBlockParam {
    /// The image's media type and base64 data.
    pub source: BetaMcpToolResultImageBlockParamSource,
    /// Configures the transformations the server applies to this image before the model observes it.
    pub transformations: Nullable<BetaImageTransformationsParam>,
    pub(crate) rest: Rest,
}

impl BetaMcpToolResultImageBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(source: impl Into<BetaMcpToolResultImageBlockParamSource>) -> Self {
        Self {
            source: source.into(),
            transformations: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Configures the transformations the server applies to this image before the model observes it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn transformations(
        mut self,
        value: impl crate::IntoNullable<BetaImageTransformationsParam>,
    ) -> Self {
        self.transformations = value.into();
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaMcpToolResultImageBlock> for BetaMcpToolResultImageBlockParam {
    #[inline]
    fn from(value: BetaMcpToolResultImageBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            source: value.source.into(),
            transformations: Nullable::Unset,
            rest: value
                .rest
                .convert(BetaMcpToolResultImageBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The image's media type and base64 data.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaMcpToolResultImageBlockParamSource {
    /// `"type": "base64"`
    #[wire("base64")]
    Base64(BetaBase64ImageSource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaMcpToolResultImageBlockParamSource {
    /// Creates a value whose `type` field is `base64`.
    #[must_use]
    pub fn base64(
        data: impl Into<String>,
        media_type: impl Into<BetaBase64ImageSourceMediaType>,
    ) -> Self {
        Self::Base64(
            BetaBase64ImageSource::builder()
                .data(data)
                .media_type(media_type)
                .build(),
        )
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Base64(_) => "base64",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaBase64ImageSource> for BetaMcpToolResultImageBlockParamSource {
    #[inline]
    fn from(value: BetaBase64ImageSource) -> Self {
        Self::Base64(value)
    }
}

impl TryFrom<Value> for BetaMcpToolResultImageBlockParamSource {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<BetaMcpToolResultImageBlockSource> for BetaMcpToolResultImageBlockParamSource {
    #[inline]
    fn from(value: BetaMcpToolResultImageBlockSource) -> Self {
        match value {
            BetaMcpToolResultImageBlockSource::Base64(value) => Self::Base64(value),
            BetaMcpToolResultImageBlockSource::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// Carried by the [`BetaContentBlock::McpToolUse`] and [`BetaContentBlockStartEventContentBlock::McpToolUse`] variants.
///
/// On the wire: a JSON object with `"type": "mcp_tool_use"`.
///
/// [`BetaContentBlock::McpToolUse`]: variant@crate::types::beta::messages::BetaContentBlock::McpToolUse
/// [`BetaContentBlockStartEventContentBlock::McpToolUse`]: variant@crate::types::beta::messages::BetaContentBlockStartEventContentBlock::McpToolUse
#[derive(Clone, Object)]
#[wire(reply, tag = "mcp_tool_use")]
#[non_exhaustive]
pub struct BetaMcpToolUseBlock {
    /// The `id` field.
    pub id: String,
    /// The `input` field.
    pub input: Value,
    /// The name of the MCP tool
    pub name: String,
    /// The name of the MCP server
    pub server_name: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaContentBlockParam::McpToolUse`] variant.
///
/// On the wire: a JSON object with `"type": "mcp_tool_use"`.
///
/// [`BetaContentBlockParam::McpToolUse`]: variant@crate::types::beta::messages::BetaContentBlockParam::McpToolUse
#[derive(Clone, Object)]
#[wire(request, tag = "mcp_tool_use")]
#[non_exhaustive]
pub struct BetaMcpToolUseBlockParam {
    /// The `id` field.
    pub id: String,
    /// The `input` field.
    pub input: Value,
    /// The `name` field.
    pub name: String,
    /// The name of the MCP server
    pub server_name: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    pub(crate) rest: Rest,
}

impl BetaMcpToolUseBlockParam {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }
}

/// A builder for [`BetaMcpToolUseBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `id`
/// - `input`
/// - `name`
/// - `server_name`
#[must_use]
pub struct BetaMcpToolUseBlockParamBuilder<_S>(BetaMcpToolUseBlockParam, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum id {}

    #[derive(Debug)]
    pub enum input {}

    #[derive(Debug)]
    pub enum name {}

    #[derive(Debug)]
    pub enum server_name {}

    impl BetaMcpToolUseBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaMcpToolUseBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaMcpToolUseBlockParamBuilder<(
            Unset<id>,
            Unset<input>,
            Unset<name>,
            Unset<server_name>,
        )> {
            let blank = Self {
                id: Wire::empty(),
                input: Wire::empty(),
                name: Wire::empty(),
                server_name: Wire::empty(),
                cache_control: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaMcpToolUseBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4> BetaMcpToolUseBlockParamBuilder<(_S1, _S2, _S3, _S4)> {
    /// Sets [`id`](field@BetaMcpToolUseBlockParam::id).
    #[inline]
    pub fn id(
        mut self,
        value: impl Into<String>,
    ) -> BetaMcpToolUseBlockParamBuilder<(Set, _S2, _S3, _S4)> {
        self.0.id = value.into();
        BetaMcpToolUseBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`input`](field@BetaMcpToolUseBlockParam::input).
    #[inline]
    pub fn input(
        mut self,
        value: impl Into<Value>,
    ) -> BetaMcpToolUseBlockParamBuilder<(_S1, Set, _S3, _S4)> {
        self.0.input = value.into();
        BetaMcpToolUseBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`name`](field@BetaMcpToolUseBlockParam::name).
    #[inline]
    pub fn name(
        mut self,
        value: impl Into<String>,
    ) -> BetaMcpToolUseBlockParamBuilder<(_S1, _S2, Set, _S4)> {
        self.0.name = value.into();
        BetaMcpToolUseBlockParamBuilder(self.0, PhantomData)
    }

    /// The name of the MCP server
    #[inline]
    pub fn server_name(
        mut self,
        value: impl Into<String>,
    ) -> BetaMcpToolUseBlockParamBuilder<(_S1, _S2, _S3, Set)> {
        self.0.server_name = value.into();
        BetaMcpToolUseBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaMcpToolUseBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
    {
        self.0
    }
}

impl<_S> BetaMcpToolUseBlockParamBuilder<_S> {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaMcpToolUseBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaMcpToolUseBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaMcpToolUseBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaMcpToolUseBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaMcpToolUseBlock> for BetaMcpToolUseBlockParam {
    #[inline]
    fn from(value: BetaMcpToolUseBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            id: value.id,
            input: value.input,
            name: value.name,
            server_name: value.server_name,
            cache_control: Nullable::Unset,
            rest: value.rest.convert(BetaMcpToolUseBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// Configuration for a group of tools from an MCP server.
///
/// Allows configuring enabled status and defer_loading for all tools from an MCP server, with optional
/// per-tool overrides.
///
/// On the wire: a JSON object with `"type": "mcp_toolset"`.
#[derive(Clone, Object)]
#[wire(both, tag = "mcp_toolset")]
#[non_exhaustive]
pub struct BetaMcpToolset {
    /// Name of the MCP server to configure tools for
    pub mcp_server_name: String,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// Configuration overrides for specific tools, keyed by tool name
    #[wire(lazy)]
    pub configs: Nullable<BTreeMap<String, BetaMcpToolConfig>>,
    /// Default configuration applied to all tools from this server
    #[wire(lazy)]
    pub default_config: Option<BetaMcpToolDefaultConfig>,
    /// The server's tool listing, pinned: when present, the server is not asked for its tools before
    /// sampling and exactly these entries, with `default_config` and `configs` applied, are the toolset's
    /// tools. Copy it from the `mcp_tool_listing` block of an earlier response.
    #[wire(lazy)]
    pub tools: Nullable<Vec<BetaMcpToolParam>>,
    pub(crate) rest: Rest,
}

impl BetaMcpToolset {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(mcp_server_name: impl Into<String>) -> Self {
        Self {
            mcp_server_name: mcp_server_name.into(),
            cache_control: Nullable::Unset,
            configs: Nullable::Unset,
            default_config: None,
            tools: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Appends to [`tools`](field@Self::tools).
    #[must_use]
    pub fn add_tool(mut self, value: impl Into<BetaMcpToolParam>) -> Self {
        self.tools.get_or_insert_default().push(value.into());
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

    /// Configuration overrides for specific tools, keyed by tool name
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn configs(
        mut self,
        value: impl crate::IntoNullable<BTreeMap<String, BetaMcpToolConfig>>,
    ) -> Self {
        self.configs = value.into();
        self
    }

    /// Default configuration applied to all tools from this server
    #[must_use]
    pub fn default_config(
        mut self,
        value: impl crate::IntoOption<BetaMcpToolDefaultConfig>,
    ) -> Self {
        self.default_config = value.into_option();
        self
    }

    /// The server's tool listing, pinned: when present, the server is not asked for its tools before
    /// sampling and exactly these entries, with `default_config` and `configs` applied, are the toolset's
    /// tools. Copy it from the `mcp_tool_listing` block of an earlier response.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn tools(mut self, value: impl crate::IntoNullable<Vec<BetaMcpToolParam>>) -> Self {
        self.tools = value.into();
        self
    }
}
