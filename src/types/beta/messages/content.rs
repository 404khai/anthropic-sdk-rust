// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The element type of the [`BetaMessage::content`] field.
///
/// [`BetaMessage::content`]: field@crate::types::beta::messages::BetaMessage::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaContentBlock {
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaTextBlock),
    /// `"type": "thinking"`
    #[wire("thinking")]
    Thinking(BetaThinkingBlock),
    /// `"type": "redacted_thinking"`
    #[wire("redacted_thinking")]
    RedactedThinking(BetaRedactedThinkingBlock),
    /// `"type": "tool_use"`
    #[wire("tool_use")]
    ToolUse(BetaToolUseBlock),
    /// `"type": "server_tool_use"`
    #[wire("server_tool_use")]
    ServerToolUse(BetaServerToolUseBlock),
    /// `"type": "web_search_tool_result"`
    #[wire("web_search_tool_result")]
    WebSearchToolResult(BetaWebSearchToolResultBlock),
    /// `"type": "web_fetch_tool_result"`
    #[wire("web_fetch_tool_result")]
    WebFetchToolResult(BetaWebFetchToolResultBlock),
    /// `"type": "advisor_tool_result"`
    #[wire("advisor_tool_result")]
    AdvisorToolResult(BetaAdvisorToolResultBlock),
    /// `"type": "code_execution_tool_result"`
    #[wire("code_execution_tool_result")]
    CodeExecutionToolResult(BetaCodeExecutionToolResultBlock),
    /// `"type": "bash_code_execution_tool_result"`
    #[wire("bash_code_execution_tool_result")]
    BashCodeExecutionToolResult(BetaBashCodeExecutionToolResultBlock),
    /// `"type": "text_editor_code_execution_tool_result"`
    #[wire("text_editor_code_execution_tool_result")]
    TextEditorCodeExecutionToolResult(BetaTextEditorCodeExecutionToolResultBlock),
    /// `"type": "tool_search_tool_result"`
    #[wire("tool_search_tool_result")]
    ToolSearchToolResult(BetaToolSearchToolResultBlock),
    /// `"type": "mcp_tool_use"`
    #[wire("mcp_tool_use")]
    McpToolUse(BetaMcpToolUseBlock),
    /// `"type": "mcp_tool_result"`
    #[wire("mcp_tool_result")]
    McpToolResult(BetaMcpToolResultBlock),
    /// Response model for a file uploaded to the container.
    ///
    /// `"type": "container_upload"`
    #[wire("container_upload")]
    ContainerUpload(BetaContainerUploadBlock),
    /// A summary that stands in for the messages it summarizes.
    ///
    /// `"type": "compaction"`
    #[wire("compaction")]
    Compaction(BetaCompactionBlock),
    /// Marks the point in `content` where one model's output gives way to the next.
    ///
    /// `"type": "fallback"`
    #[wire("fallback")]
    Fallback(BetaFallbackBlock),
    /// The tool listing the server fetched from an MCP server while producing this response. Send the
    /// assistant message back unchanged, this block included, so later requests use this listing instead
    /// of asking the MCP server again.
    ///
    /// `"type": "mcp_tool_listing"`
    #[wire("mcp_tool_listing")]
    McpToolListing(BetaMcpToolListingBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaContentBlock {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Text(_) => "text",
            Self::Thinking(_) => "thinking",
            Self::RedactedThinking(_) => "redacted_thinking",
            Self::ToolUse(_) => "tool_use",
            Self::ServerToolUse(_) => "server_tool_use",
            Self::WebSearchToolResult(_) => "web_search_tool_result",
            Self::WebFetchToolResult(_) => "web_fetch_tool_result",
            Self::AdvisorToolResult(_) => "advisor_tool_result",
            Self::CodeExecutionToolResult(_) => "code_execution_tool_result",
            Self::BashCodeExecutionToolResult(_) => "bash_code_execution_tool_result",
            Self::TextEditorCodeExecutionToolResult(_) => "text_editor_code_execution_tool_result",
            Self::ToolSearchToolResult(_) => "tool_search_tool_result",
            Self::McpToolUse(_) => "mcp_tool_use",
            Self::McpToolResult(_) => "mcp_tool_result",
            Self::ContainerUpload(_) => "container_upload",
            Self::Compaction(_) => "compaction",
            Self::Fallback(_) => "fallback",
            Self::McpToolListing(_) => "mcp_tool_listing",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `signature` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn signature(&self) -> Option<&str> {
        match self {
            Self::Thinking(value) => Some(value.signature.as_str()),
            Self::Compaction(value) => value.signature.as_deref(),
            Self::Unknown(value) => value.as_json()["signature"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::ToolUse(value) => Some(value.id.as_str()),
            Self::ServerToolUse(value) => Some(value.id.as_str()),
            Self::McpToolUse(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `input` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn input(&self) -> Option<&Value> {
        match self {
            Self::ToolUse(value) => Some(&value.input),
            Self::ServerToolUse(value) => Some(&value.input),
            Self::McpToolUse(value) => Some(&value.input),
            Self::Unknown(value) => value.as_json().get("input"),
            _ => None,
        }
    }

    /// Returns the variant's `name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::ToolUse(value) => Some(value.name.as_str()),
            Self::McpToolUse(value) => Some(value.name.as_str()),
            Self::ServerToolUse(value) => Some(value.name.as_str()),
            Self::Unknown(value) => value.as_json()["name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `tool_use_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn tool_use_id(&self) -> Option<&str> {
        match self {
            Self::WebSearchToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::WebFetchToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::AdvisorToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::CodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::BashCodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::TextEditorCodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::ToolSearchToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::McpToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::Unknown(value) => value.as_json()["tool_use_id"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaTextBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaTextBlock) -> Self {
        Self::Text(value)
    }
}

impl From<BetaThinkingBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaThinkingBlock) -> Self {
        Self::Thinking(value)
    }
}

impl From<BetaRedactedThinkingBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaRedactedThinkingBlock) -> Self {
        Self::RedactedThinking(value)
    }
}

impl From<BetaToolUseBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaToolUseBlock) -> Self {
        Self::ToolUse(value)
    }
}

impl From<BetaServerToolUseBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaServerToolUseBlock) -> Self {
        Self::ServerToolUse(value)
    }
}

impl From<BetaWebSearchToolResultBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaWebSearchToolResultBlock) -> Self {
        Self::WebSearchToolResult(value)
    }
}

impl From<BetaWebFetchToolResultBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaWebFetchToolResultBlock) -> Self {
        Self::WebFetchToolResult(value)
    }
}

impl From<BetaAdvisorToolResultBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaAdvisorToolResultBlock) -> Self {
        Self::AdvisorToolResult(value)
    }
}

impl From<BetaCodeExecutionToolResultBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaCodeExecutionToolResultBlock) -> Self {
        Self::CodeExecutionToolResult(value)
    }
}

impl From<BetaBashCodeExecutionToolResultBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaBashCodeExecutionToolResultBlock) -> Self {
        Self::BashCodeExecutionToolResult(value)
    }
}

impl From<BetaTextEditorCodeExecutionToolResultBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionToolResultBlock) -> Self {
        Self::TextEditorCodeExecutionToolResult(value)
    }
}

impl From<BetaToolSearchToolResultBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaToolSearchToolResultBlock) -> Self {
        Self::ToolSearchToolResult(value)
    }
}

impl From<BetaMcpToolUseBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaMcpToolUseBlock) -> Self {
        Self::McpToolUse(value)
    }
}

impl From<BetaMcpToolResultBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaMcpToolResultBlock) -> Self {
        Self::McpToolResult(value)
    }
}

impl From<BetaContainerUploadBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaContainerUploadBlock) -> Self {
        Self::ContainerUpload(value)
    }
}

impl From<BetaCompactionBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaCompactionBlock) -> Self {
        Self::Compaction(value)
    }
}

impl From<BetaFallbackBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaFallbackBlock) -> Self {
        Self::Fallback(value)
    }
}

impl From<BetaMcpToolListingBlock> for BetaContentBlock {
    #[inline]
    fn from(value: BetaMcpToolListingBlock) -> Self {
        Self::McpToolListing(value)
    }
}

/// The element type carried by the [`BetaMessageContentParam::Blocks`] variant.
///
/// [`BetaMessageContentParam::Blocks`]: variant@crate::types::beta::messages::BetaMessageContentParam::Blocks
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaContentBlockParam {
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaTextBlockParam),
    /// `"type": "image"`
    #[wire("image")]
    Image(BetaImageBlockParam),
    /// `"type": "document"`
    #[wire("document")]
    Document(BetaRequestDocumentBlock),
    /// `"type": "search_result"`
    #[wire("search_result")]
    SearchResult(BetaSearchResultBlockParam),
    /// `"type": "thinking"`
    #[wire("thinking")]
    Thinking(BetaThinkingBlockParam),
    /// `"type": "redacted_thinking"`
    #[wire("redacted_thinking")]
    RedactedThinking(BetaRedactedThinkingBlockParam),
    /// `"type": "tool_use"`
    #[wire("tool_use")]
    ToolUse(BetaToolUseBlockParam),
    /// `"type": "tool_result"`
    #[wire("tool_result")]
    ToolResult(BetaToolResultBlockParam),
    /// `"type": "server_tool_use"`
    #[wire("server_tool_use")]
    ServerToolUse(BetaServerToolUseBlockParam),
    /// `"type": "web_search_tool_result"`
    #[wire("web_search_tool_result")]
    WebSearchToolResult(BetaWebSearchToolResultBlockParam),
    /// `"type": "web_fetch_tool_result"`
    #[wire("web_fetch_tool_result")]
    WebFetchToolResult(BetaWebFetchToolResultBlockParam),
    /// `"type": "advisor_tool_result"`
    #[wire("advisor_tool_result")]
    AdvisorToolResult(BetaAdvisorToolResultBlockParam),
    /// `"type": "code_execution_tool_result"`
    #[wire("code_execution_tool_result")]
    CodeExecutionToolResult(BetaCodeExecutionToolResultBlockParam),
    /// `"type": "bash_code_execution_tool_result"`
    #[wire("bash_code_execution_tool_result")]
    BashCodeExecutionToolResult(BetaBashCodeExecutionToolResultBlockParam),
    /// `"type": "text_editor_code_execution_tool_result"`
    #[wire("text_editor_code_execution_tool_result")]
    TextEditorCodeExecutionToolResult(BetaTextEditorCodeExecutionToolResultBlockParam),
    /// `"type": "tool_search_tool_result"`
    #[wire("tool_search_tool_result")]
    ToolSearchToolResult(BetaToolSearchToolResultBlockParam),
    /// `"type": "mcp_tool_use"`
    #[wire("mcp_tool_use")]
    McpToolUse(BetaMcpToolUseBlockParam),
    /// `"type": "mcp_tool_result"`
    #[wire("mcp_tool_result")]
    McpToolResult(BetaRequestMcpToolResultBlockParam),
    /// A content block that represents a file to be uploaded to the container Files uploaded via this
    /// block will be available in the container's input directory.
    ///
    /// `"type": "container_upload"`
    #[wire("container_upload")]
    ContainerUpload(BetaContainerUploadBlockParam),
    /// A compaction block containing summary of previous context.
    ///
    /// `"type": "compaction"`
    #[wire("compaction")]
    Compaction(BetaCompactionBlockParam),
    /// Mid-conversation directive to make a tool available.
    ///
    /// `"type": "tool_addition"`
    #[wire("tool_addition")]
    ToolAddition(BetaRequestToolAdditionBlock),
    /// Mid-conversation directive to withdraw a tool.
    ///
    /// `"type": "tool_removal"`
    #[wire("tool_removal")]
    ToolRemoval(BetaRequestToolRemovalBlock),
    /// The tool listing an MCP server returned while an earlier response was produced, as that response
    /// carried it. Send the assistant message back unchanged, this block included, and the server uses
    /// this listing for the matching `mcp_toolset` instead of asking the MCP server again.
    ///
    /// `"type": "mcp_tool_listing"`
    #[wire("mcp_tool_listing")]
    McpToolListing(BetaMcpToolListingBlockParam),
    /// A `fallback` block echoed back from a prior response.
    ///
    /// `"type": "fallback"`
    #[wire("fallback")]
    Fallback(BetaFallbackBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaContentBlockParam {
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

    /// Creates a value whose `type` field is `redacted_thinking`.
    #[must_use]
    pub fn redacted_thinking(data: impl Into<String>) -> Self {
        Self::RedactedThinking(BetaRedactedThinkingBlockParam::new(data))
    }

    /// Creates a value whose `type` field is `tool_result`.
    #[must_use]
    pub fn tool_result(
        tool_use_id: impl Into<String>,
        content: impl crate::IntoOption<BetaToolResultBlockParamContent>,
    ) -> Self {
        Self::ToolResult(BetaToolResultBlockParam::new(tool_use_id).content(content))
    }

    /// Creates a value whose `type` field is `server_tool_use`.
    #[must_use]
    pub fn server_tool_use(
        id: impl Into<String>,
        input: Value,
        name: impl Into<BetaServerToolUseBlockParamName>,
    ) -> Self {
        Self::ServerToolUse(
            BetaServerToolUseBlockParam::builder()
                .id(id)
                .input(input)
                .name(name)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `web_search_tool_result`.
    #[must_use]
    pub fn web_search_tool_result(
        content: impl Into<BetaWebSearchToolResultBlockParamContent>,
        tool_use_id: impl Into<String>,
    ) -> Self {
        Self::WebSearchToolResult(
            BetaWebSearchToolResultBlockParam::builder()
                .content(content)
                .tool_use_id(tool_use_id)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `web_fetch_tool_result`.
    #[must_use]
    pub fn web_fetch_tool_result(
        content: impl Into<BetaWebFetchToolResultBlockParamContent>,
        tool_use_id: impl Into<String>,
    ) -> Self {
        Self::WebFetchToolResult(
            BetaWebFetchToolResultBlockParam::builder()
                .content(content)
                .tool_use_id(tool_use_id)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `advisor_tool_result`.
    #[must_use]
    pub fn advisor_tool_result(
        content: impl Into<BetaAdvisorToolResultBlockParamContent>,
        tool_use_id: impl Into<String>,
    ) -> Self {
        Self::AdvisorToolResult(
            BetaAdvisorToolResultBlockParam::builder()
                .content(content)
                .tool_use_id(tool_use_id)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `code_execution_tool_result`.
    #[must_use]
    pub fn code_execution_tool_result(
        content: impl Into<BetaCodeExecutionToolResultBlockParamContent>,
        tool_use_id: impl Into<String>,
    ) -> Self {
        Self::CodeExecutionToolResult(
            BetaCodeExecutionToolResultBlockParam::builder()
                .content(content)
                .tool_use_id(tool_use_id)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `bash_code_execution_tool_result`.
    #[must_use]
    pub fn bash_code_execution_tool_result(
        content: impl Into<BetaBashCodeExecutionToolResultBlockParamContent>,
        tool_use_id: impl Into<String>,
    ) -> Self {
        Self::BashCodeExecutionToolResult(
            BetaBashCodeExecutionToolResultBlockParam::builder()
                .content(content)
                .tool_use_id(tool_use_id)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `text_editor_code_execution_tool_result`.
    #[must_use]
    pub fn text_editor_code_execution_tool_result(
        content: impl Into<BetaTextEditorCodeExecutionToolResultBlockParamContent>,
        tool_use_id: impl Into<String>,
    ) -> Self {
        Self::TextEditorCodeExecutionToolResult(
            BetaTextEditorCodeExecutionToolResultBlockParam::builder()
                .content(content)
                .tool_use_id(tool_use_id)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `tool_search_tool_result`.
    #[must_use]
    pub fn tool_search_tool_result(
        content: impl Into<BetaToolSearchToolResultBlockParamContent>,
        tool_use_id: impl Into<String>,
    ) -> Self {
        Self::ToolSearchToolResult(
            BetaToolSearchToolResultBlockParam::builder()
                .content(content)
                .tool_use_id(tool_use_id)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `mcp_tool_result`.
    #[must_use]
    pub fn mcp_tool_result(
        tool_use_id: impl Into<String>,
        content: impl crate::IntoOption<BetaRequestMcpToolResultBlockParamContent>,
    ) -> Self {
        Self::McpToolResult(BetaRequestMcpToolResultBlockParam::new(tool_use_id).content(content))
    }

    /// Creates a value whose `type` field is `container_upload`.
    ///
    /// A content block that represents a file to be uploaded to the container Files uploaded via this
    /// block will be available in the container's input directory.
    #[must_use]
    pub fn container_upload(file_id: impl Into<String>) -> Self {
        Self::ContainerUpload(BetaContainerUploadBlockParam::new(file_id))
    }

    /// Creates a value whose `type` field is `compaction`.
    ///
    /// A compaction block containing summary of previous context.
    #[must_use]
    #[inline]
    pub fn compaction() -> Self {
        Self::Compaction(BetaCompactionBlockParam::new())
    }

    /// Creates a value whose `type` field is `tool_addition`.
    ///
    /// Mid-conversation directive to make a tool available.
    #[must_use]
    pub fn tool_addition(tool: impl Into<BetaRequestToolAdditionBlockTool>) -> Self {
        Self::ToolAddition(BetaRequestToolAdditionBlock::new(tool))
    }

    /// Creates a value whose `type` field is `tool_removal`.
    ///
    /// Mid-conversation directive to withdraw a tool.
    #[must_use]
    pub fn tool_removal(tool: impl Into<BetaRequestToolRemovalBlockTool>) -> Self {
        Self::ToolRemoval(BetaRequestToolRemovalBlock::new(tool))
    }

    /// Creates a value whose `type` field is `mcp_tool_listing`.
    ///
    /// The tool listing an MCP server returned while an earlier response was produced, as that response
    /// carried it. Send the assistant message back unchanged, this block included, and the server uses
    /// this listing for the matching `mcp_toolset` instead of asking the MCP server again.
    #[must_use]
    pub fn mcp_tool_listing(
        mcp_server_name: impl Into<String>,
        tools: impl IntoIterator<Item = BetaMcpToolParam>,
    ) -> Self {
        Self::McpToolListing(
            BetaMcpToolListingBlockParam::builder()
                .mcp_server_name(mcp_server_name)
                .tools(tools)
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
            Self::Text(_) => "text",
            Self::Image(_) => "image",
            Self::Document(_) => "document",
            Self::SearchResult(_) => "search_result",
            Self::Thinking(_) => "thinking",
            Self::RedactedThinking(_) => "redacted_thinking",
            Self::ToolUse(_) => "tool_use",
            Self::ToolResult(_) => "tool_result",
            Self::ServerToolUse(_) => "server_tool_use",
            Self::WebSearchToolResult(_) => "web_search_tool_result",
            Self::WebFetchToolResult(_) => "web_fetch_tool_result",
            Self::AdvisorToolResult(_) => "advisor_tool_result",
            Self::CodeExecutionToolResult(_) => "code_execution_tool_result",
            Self::BashCodeExecutionToolResult(_) => "bash_code_execution_tool_result",
            Self::TextEditorCodeExecutionToolResult(_) => "text_editor_code_execution_tool_result",
            Self::ToolSearchToolResult(_) => "tool_search_tool_result",
            Self::McpToolUse(_) => "mcp_tool_use",
            Self::McpToolResult(_) => "mcp_tool_result",
            Self::ContainerUpload(_) => "container_upload",
            Self::Compaction(_) => "compaction",
            Self::ToolAddition(_) => "tool_addition",
            Self::ToolRemoval(_) => "tool_removal",
            Self::McpToolListing(_) => "mcp_tool_listing",
            Self::Fallback(_) => "fallback",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `cache_control` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn cache_control(&self) -> Option<Cow<'_, BetaCacheControl>> {
        match self {
            Self::Text(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Image(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Document(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::SearchResult(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::ToolUse(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::ToolResult(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::ServerToolUse(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::WebSearchToolResult(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::WebFetchToolResult(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::AdvisorToolResult(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::CodeExecutionToolResult(value) => {
                value.cache_control.as_option().map(Cow::Borrowed)
            }
            Self::BashCodeExecutionToolResult(value) => {
                value.cache_control.as_option().map(Cow::Borrowed)
            }
            Self::TextEditorCodeExecutionToolResult(value) => {
                value.cache_control.as_option().map(Cow::Borrowed)
            }
            Self::ToolSearchToolResult(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::McpToolUse(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::McpToolResult(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::ContainerUpload(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Compaction(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::ToolAddition(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::ToolRemoval(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["cache_control"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `citations` field, or `None` if there is none or the field has a different type.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn citations(&self) -> Option<Cow<'_, BetaCitationsConfigParam>> {
        match self {
            Self::Document(value) => value.citations.as_option().map(Cow::Borrowed),
            Self::SearchResult(value) => value.citations.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["citations"]).map(Cow::Owned)
            }
            _ => None,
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
            Self::Document(value) => value.title.as_deref().into_option(),
            Self::SearchResult(value) => Some(value.title.as_str()),
            Self::Unknown(value) => value.as_json()["title"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `signature` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn signature(&self) -> Option<&str> {
        match self {
            Self::Thinking(value) => Some(value.signature.as_str()),
            Self::Compaction(value) => value.signature.as_deref().into_option(),
            Self::Unknown(value) => value.as_json()["signature"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::ToolUse(value) => Some(value.id.as_str()),
            Self::ServerToolUse(value) => Some(value.id.as_str()),
            Self::McpToolUse(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `input` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn input(&self) -> Option<&Value> {
        match self {
            Self::ToolUse(value) => Some(&value.input),
            Self::ServerToolUse(value) => Some(&value.input),
            Self::McpToolUse(value) => Some(&value.input),
            Self::Unknown(value) => value.as_json().get("input"),
            _ => None,
        }
    }

    /// Returns the variant's `name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::ToolUse(value) => Some(value.name.as_str()),
            Self::McpToolUse(value) => Some(value.name.as_str()),
            Self::ServerToolUse(value) => Some(value.name.as_str()),
            Self::Unknown(value) => value.as_json()["name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `toolset_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn toolset_name(&self) -> Option<&str> {
        match self {
            Self::ToolUse(value) => value.toolset_name.as_deref().into_option(),
            Self::ToolResult(value) => value.toolset_name.as_deref().into_option(),
            Self::Unknown(value) => value.as_json()["toolset_name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `tool_use_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn tool_use_id(&self) -> Option<&str> {
        match self {
            Self::ToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::WebSearchToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::WebFetchToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::AdvisorToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::CodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::BashCodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::TextEditorCodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::ToolSearchToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::McpToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::Unknown(value) => value.as_json()["tool_use_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `is_error` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn is_error(&self) -> Option<bool> {
        match self {
            Self::ToolResult(value) => value.is_error,
            Self::McpToolResult(value) => value.is_error,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["is_error"]),
            _ => None,
        }
    }
}

impl From<String> for BetaContentBlockParam {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value.into())
    }
}

impl From<&str> for BetaContentBlockParam {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for BetaContentBlockParam {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl From<BetaTextBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaTextBlockParam) -> Self {
        Self::Text(value)
    }
}

impl From<BetaImageBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaImageBlockParam) -> Self {
        Self::Image(value)
    }
}

impl From<BetaRequestDocumentBlock> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaRequestDocumentBlock) -> Self {
        Self::Document(value)
    }
}

impl From<BetaSearchResultBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaSearchResultBlockParam) -> Self {
        Self::SearchResult(value)
    }
}

impl From<BetaThinkingBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaThinkingBlockParam) -> Self {
        Self::Thinking(value)
    }
}

impl From<BetaRedactedThinkingBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaRedactedThinkingBlockParam) -> Self {
        Self::RedactedThinking(value)
    }
}

impl From<BetaToolUseBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaToolUseBlockParam) -> Self {
        Self::ToolUse(value)
    }
}

impl From<BetaToolResultBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaToolResultBlockParam) -> Self {
        Self::ToolResult(value)
    }
}

impl From<BetaServerToolUseBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaServerToolUseBlockParam) -> Self {
        Self::ServerToolUse(value)
    }
}

impl From<BetaWebSearchToolResultBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaWebSearchToolResultBlockParam) -> Self {
        Self::WebSearchToolResult(value)
    }
}

impl From<BetaWebFetchToolResultBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaWebFetchToolResultBlockParam) -> Self {
        Self::WebFetchToolResult(value)
    }
}

impl From<BetaAdvisorToolResultBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaAdvisorToolResultBlockParam) -> Self {
        Self::AdvisorToolResult(value)
    }
}

impl From<BetaCodeExecutionToolResultBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaCodeExecutionToolResultBlockParam) -> Self {
        Self::CodeExecutionToolResult(value)
    }
}

impl From<BetaBashCodeExecutionToolResultBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaBashCodeExecutionToolResultBlockParam) -> Self {
        Self::BashCodeExecutionToolResult(value)
    }
}

impl From<BetaTextEditorCodeExecutionToolResultBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionToolResultBlockParam) -> Self {
        Self::TextEditorCodeExecutionToolResult(value)
    }
}

impl From<BetaToolSearchToolResultBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaToolSearchToolResultBlockParam) -> Self {
        Self::ToolSearchToolResult(value)
    }
}

impl From<BetaMcpToolUseBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaMcpToolUseBlockParam) -> Self {
        Self::McpToolUse(value)
    }
}

impl From<BetaRequestMcpToolResultBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaRequestMcpToolResultBlockParam) -> Self {
        Self::McpToolResult(value)
    }
}

impl From<BetaContainerUploadBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaContainerUploadBlockParam) -> Self {
        Self::ContainerUpload(value)
    }
}

impl From<BetaCompactionBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaCompactionBlockParam) -> Self {
        Self::Compaction(value)
    }
}

impl From<BetaRequestToolAdditionBlock> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaRequestToolAdditionBlock) -> Self {
        Self::ToolAddition(value)
    }
}

impl From<BetaRequestToolRemovalBlock> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaRequestToolRemovalBlock) -> Self {
        Self::ToolRemoval(value)
    }
}

impl From<BetaMcpToolListingBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaMcpToolListingBlockParam) -> Self {
        Self::McpToolListing(value)
    }
}

impl From<BetaFallbackBlockParam> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaFallbackBlockParam) -> Self {
        Self::Fallback(value)
    }
}

impl TryFrom<Value> for BetaContentBlockParam {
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
impl From<BetaContentBlock> for BetaContentBlockParam {
    #[inline]
    fn from(value: BetaContentBlock) -> Self {
        match value {
            BetaContentBlock::Text(value) => Self::Text(value.into()),
            BetaContentBlock::Thinking(value) => Self::Thinking(value.into()),
            BetaContentBlock::RedactedThinking(value) => Self::RedactedThinking(value.into()),
            BetaContentBlock::ToolUse(value) => Self::ToolUse(value.into()),
            BetaContentBlock::ServerToolUse(value) => Self::ServerToolUse(value.into()),
            BetaContentBlock::WebSearchToolResult(value) => Self::WebSearchToolResult(value.into()),
            BetaContentBlock::WebFetchToolResult(value) => Self::WebFetchToolResult(value.into()),
            BetaContentBlock::AdvisorToolResult(value) => Self::AdvisorToolResult(value.into()),
            BetaContentBlock::CodeExecutionToolResult(value) => {
                Self::CodeExecutionToolResult(value.into())
            }
            BetaContentBlock::BashCodeExecutionToolResult(value) => {
                Self::BashCodeExecutionToolResult(value.into())
            }
            BetaContentBlock::TextEditorCodeExecutionToolResult(value) => {
                Self::TextEditorCodeExecutionToolResult(value.into())
            }
            BetaContentBlock::ToolSearchToolResult(value) => {
                Self::ToolSearchToolResult(value.into())
            }
            BetaContentBlock::McpToolUse(value) => Self::McpToolUse(value.into()),
            BetaContentBlock::McpToolResult(value) => Self::McpToolResult(value.into()),
            BetaContentBlock::ContainerUpload(value) => Self::ContainerUpload(value.into()),
            BetaContentBlock::Compaction(value) => Self::Compaction(value.into()),
            BetaContentBlock::Fallback(value) => Self::Fallback(value.into()),
            BetaContentBlock::McpToolListing(value) => Self::McpToolListing(value.into()),
            BetaContentBlock::Unknown(value) => crate::wire::from_value(value.as_json().clone()),
        }
    }
}

/// Carried by the [`BetaRequestDocumentBlockSource::Content`] variant.
///
/// On the wire: a JSON object with `"type": "content"`.
///
/// [`BetaRequestDocumentBlockSource::Content`]: variant@crate::types::beta::messages::BetaRequestDocumentBlockSource::Content
#[derive(Clone, Object)]
#[wire(request, tag = "content")]
#[non_exhaustive]
pub struct BetaContentBlockSource {
    /// The `content` field.
    pub content: BetaContentBlockSourceContentUnion,
    pub(crate) rest: Rest,
}

impl BetaContentBlockSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(content: impl Into<BetaContentBlockSourceContentUnion>) -> Self {
        Self {
            content: content.into(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`content`](field@Self::content). If the field is a string, even an empty one, it
    /// becomes the first item.
    #[must_use]
    pub fn add_block(mut self, value: impl Into<BetaContentBlockSourceContent>) -> Self {
        self.content.push(value);
        self
    }
}

/// The type of the [`BetaContentBlockSource::content`] field.
///
/// [`BetaContentBlockSource::content`]: field@crate::types::beta::messages::BetaContentBlockSource::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaContentBlockSourceContentUnion {
    /// A JSON string.
    Text(String),
    /// A JSON array.
    Blocks(Vec<BetaContentBlockSourceContent>),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaContentBlockSourceContentUnion {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Appends an item. If `self` is a string, even an empty one, it becomes the first item.
    pub fn push(&mut self, value: impl Into<BetaContentBlockSourceContent>) {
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

impl From<String> for BetaContentBlockSourceContentUnion {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for BetaContentBlockSourceContentUnion {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for BetaContentBlockSourceContentUnion {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl TryFrom<Value> for BetaContentBlockSourceContentUnion {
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

impl<T: Into<BetaContentBlockSourceContent>, const N: usize> From<[T; N]>
    for BetaContentBlockSourceContentUnion
{
    fn from(values: [T; N]) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaContentBlockSourceContent>> From<Vec<T>> for BetaContentBlockSourceContentUnion {
    #[inline]
    fn from(values: Vec<T>) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaContentBlockSourceContent>> FromIterator<T>
    for BetaContentBlockSourceContentUnion
{
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

/// The element type carried by the [`BetaContentBlockSourceContentUnion::Blocks`] variant.
///
/// [`BetaContentBlockSourceContentUnion::Blocks`]: variant@crate::types::beta::messages::BetaContentBlockSourceContentUnion::Blocks
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaContentBlockSourceContent {
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaTextBlockParam),
    /// `"type": "image"`
    #[wire("image")]
    Image(BetaImageBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaContentBlockSourceContent {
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

    /// Returns the variant's `cache_control` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn cache_control(&self) -> Option<Cow<'_, BetaCacheControl>> {
        match self {
            Self::Text(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Image(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["cache_control"]).map(Cow::Owned)
            }
        }
    }
}

impl From<String> for BetaContentBlockSourceContent {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value.into())
    }
}

impl From<&str> for BetaContentBlockSourceContent {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for BetaContentBlockSourceContent {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl From<BetaTextBlockParam> for BetaContentBlockSourceContent {
    #[inline]
    fn from(value: BetaTextBlockParam) -> Self {
        Self::Text(value)
    }
}

impl From<BetaImageBlockParam> for BetaContentBlockSourceContent {
    #[inline]
    fn from(value: BetaImageBlockParam) -> Self {
        Self::Image(value)
    }
}

impl TryFrom<Value> for BetaContentBlockSourceContent {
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

/// The type of the [`BetaContentBlockDeltaEvent::delta`] field.
///
/// [`BetaContentBlockDeltaEvent::delta`]: field@crate::types::beta::messages::BetaContentBlockDeltaEvent::delta
#[doc(alias = "BetaRawContentBlockDelta")]
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaContentBlockDelta {
    /// `"type": "text_delta"`
    #[doc(alias = "text_delta")]
    #[wire("text_delta")]
    Text(BetaTextDelta),
    /// `"type": "input_json_delta"`
    #[doc(alias = "input_json_delta")]
    #[wire("input_json_delta")]
    InputJson(BetaInputJsonDelta),
    /// `"type": "citations_delta"`
    #[doc(alias = "citations_delta")]
    #[wire("citations_delta")]
    Citations(BetaCitationsDelta),
    /// `"type": "thinking_delta"`
    #[doc(alias = "thinking_delta")]
    #[wire("thinking_delta")]
    Thinking(BetaThinkingDelta),
    /// `"type": "signature_delta"`
    #[doc(alias = "signature_delta")]
    #[wire("signature_delta")]
    Signature(BetaSignatureDelta),
    /// `"type": "compaction_delta"`
    #[doc(alias = "compaction_delta")]
    #[wire("compaction_delta")]
    Compaction(BetaCompactionContentBlockDelta),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaContentBlockDelta {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Text(_) => "text_delta",
            Self::InputJson(_) => "input_json_delta",
            Self::Citations(_) => "citations_delta",
            Self::Thinking(_) => "thinking_delta",
            Self::Signature(_) => "signature_delta",
            Self::Compaction(_) => "compaction_delta",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaTextDelta> for BetaContentBlockDelta {
    #[inline]
    fn from(value: BetaTextDelta) -> Self {
        Self::Text(value)
    }
}

impl From<BetaInputJsonDelta> for BetaContentBlockDelta {
    #[inline]
    fn from(value: BetaInputJsonDelta) -> Self {
        Self::InputJson(value)
    }
}

impl From<BetaCitationsDelta> for BetaContentBlockDelta {
    #[inline]
    fn from(value: BetaCitationsDelta) -> Self {
        Self::Citations(value)
    }
}

impl From<BetaThinkingDelta> for BetaContentBlockDelta {
    #[inline]
    fn from(value: BetaThinkingDelta) -> Self {
        Self::Thinking(value)
    }
}

impl From<BetaSignatureDelta> for BetaContentBlockDelta {
    #[inline]
    fn from(value: BetaSignatureDelta) -> Self {
        Self::Signature(value)
    }
}

impl From<BetaCompactionContentBlockDelta> for BetaContentBlockDelta {
    #[inline]
    fn from(value: BetaCompactionContentBlockDelta) -> Self {
        Self::Compaction(value)
    }
}

/// Carried by the [`BetaMessageStreamEvent::ContentBlockDelta`] variant.
///
/// On the wire: a JSON object with `"type": "content_block_delta"`.
///
/// [`BetaMessageStreamEvent::ContentBlockDelta`]: variant@crate::types::beta::messages::BetaMessageStreamEvent::ContentBlockDelta
#[doc(alias = "BetaRawContentBlockDeltaEvent")]
#[derive(Clone, Object)]
#[wire(reply, tag = "content_block_delta")]
#[non_exhaustive]
pub struct BetaContentBlockDeltaEvent {
    /// The `delta` field.
    #[wire(lazy)]
    pub delta: BetaContentBlockDelta,
    /// The `index` field.
    pub index: i64,
    /// `true` when the response that returned the token already showed this output.
    pub replayed: Option<bool>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaMessageStreamEvent::ContentBlockStart`] variant.
///
/// On the wire: a JSON object with `"type": "content_block_start"`.
///
/// [`BetaMessageStreamEvent::ContentBlockStart`]: variant@crate::types::beta::messages::BetaMessageStreamEvent::ContentBlockStart
#[doc(alias = "BetaRawContentBlockStartEvent")]
#[derive(Clone, Object)]
#[wire(reply, tag = "content_block_start")]
#[non_exhaustive]
pub struct BetaContentBlockStartEvent {
    /// The `content_block` field.
    #[wire(lazy)]
    pub content_block: BetaContentBlockStartEventContentBlock,
    /// The `index` field.
    pub index: i64,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaContentBlockStartEvent::content_block`] field.
///
/// [`BetaContentBlockStartEvent::content_block`]: field@crate::types::beta::messages::BetaContentBlockStartEvent::content_block
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaContentBlockStartEventContentBlock {
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaTextBlock),
    /// `"type": "thinking"`
    #[wire("thinking")]
    Thinking(BetaThinkingBlock),
    /// `"type": "redacted_thinking"`
    #[wire("redacted_thinking")]
    RedactedThinking(BetaRedactedThinkingBlock),
    /// `"type": "tool_use"`
    #[wire("tool_use")]
    ToolUse(BetaToolUseBlock),
    /// `"type": "server_tool_use"`
    #[wire("server_tool_use")]
    ServerToolUse(BetaServerToolUseBlock),
    /// `"type": "web_search_tool_result"`
    #[wire("web_search_tool_result")]
    WebSearchToolResult(BetaWebSearchToolResultBlock),
    /// `"type": "web_fetch_tool_result"`
    #[wire("web_fetch_tool_result")]
    WebFetchToolResult(BetaWebFetchToolResultBlock),
    /// `"type": "advisor_tool_result"`
    #[wire("advisor_tool_result")]
    AdvisorToolResult(BetaAdvisorToolResultBlock),
    /// `"type": "code_execution_tool_result"`
    #[wire("code_execution_tool_result")]
    CodeExecutionToolResult(BetaCodeExecutionToolResultBlock),
    /// `"type": "bash_code_execution_tool_result"`
    #[wire("bash_code_execution_tool_result")]
    BashCodeExecutionToolResult(BetaBashCodeExecutionToolResultBlock),
    /// `"type": "text_editor_code_execution_tool_result"`
    #[wire("text_editor_code_execution_tool_result")]
    TextEditorCodeExecutionToolResult(BetaTextEditorCodeExecutionToolResultBlock),
    /// `"type": "tool_search_tool_result"`
    #[wire("tool_search_tool_result")]
    ToolSearchToolResult(BetaToolSearchToolResultBlock),
    /// `"type": "mcp_tool_use"`
    #[wire("mcp_tool_use")]
    McpToolUse(BetaMcpToolUseBlock),
    /// `"type": "mcp_tool_result"`
    #[wire("mcp_tool_result")]
    McpToolResult(BetaMcpToolResultBlock),
    /// Response model for a file uploaded to the container.
    ///
    /// `"type": "container_upload"`
    #[wire("container_upload")]
    ContainerUpload(BetaContainerUploadBlock),
    /// A summary that stands in for the messages it summarizes.
    ///
    /// `"type": "compaction"`
    #[wire("compaction")]
    Compaction(BetaCompactionBlock),
    /// Marks the point in `content` where one model's output gives way to the next.
    ///
    /// `"type": "fallback"`
    #[wire("fallback")]
    Fallback(BetaFallbackBlock),
    /// The tool listing the server fetched from an MCP server while producing this response. Send the
    /// assistant message back unchanged, this block included, so later requests use this listing instead
    /// of asking the MCP server again.
    ///
    /// `"type": "mcp_tool_listing"`
    #[wire("mcp_tool_listing")]
    McpToolListing(BetaMcpToolListingBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaContentBlockStartEventContentBlock {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Text(_) => "text",
            Self::Thinking(_) => "thinking",
            Self::RedactedThinking(_) => "redacted_thinking",
            Self::ToolUse(_) => "tool_use",
            Self::ServerToolUse(_) => "server_tool_use",
            Self::WebSearchToolResult(_) => "web_search_tool_result",
            Self::WebFetchToolResult(_) => "web_fetch_tool_result",
            Self::AdvisorToolResult(_) => "advisor_tool_result",
            Self::CodeExecutionToolResult(_) => "code_execution_tool_result",
            Self::BashCodeExecutionToolResult(_) => "bash_code_execution_tool_result",
            Self::TextEditorCodeExecutionToolResult(_) => "text_editor_code_execution_tool_result",
            Self::ToolSearchToolResult(_) => "tool_search_tool_result",
            Self::McpToolUse(_) => "mcp_tool_use",
            Self::McpToolResult(_) => "mcp_tool_result",
            Self::ContainerUpload(_) => "container_upload",
            Self::Compaction(_) => "compaction",
            Self::Fallback(_) => "fallback",
            Self::McpToolListing(_) => "mcp_tool_listing",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `signature` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn signature(&self) -> Option<&str> {
        match self {
            Self::Thinking(value) => Some(value.signature.as_str()),
            Self::Compaction(value) => value.signature.as_deref(),
            Self::Unknown(value) => value.as_json()["signature"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::ToolUse(value) => Some(value.id.as_str()),
            Self::ServerToolUse(value) => Some(value.id.as_str()),
            Self::McpToolUse(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `input` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn input(&self) -> Option<&Value> {
        match self {
            Self::ToolUse(value) => Some(&value.input),
            Self::ServerToolUse(value) => Some(&value.input),
            Self::McpToolUse(value) => Some(&value.input),
            Self::Unknown(value) => value.as_json().get("input"),
            _ => None,
        }
    }

    /// Returns the variant's `name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::ToolUse(value) => Some(value.name.as_str()),
            Self::McpToolUse(value) => Some(value.name.as_str()),
            Self::ServerToolUse(value) => Some(value.name.as_str()),
            Self::Unknown(value) => value.as_json()["name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `tool_use_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn tool_use_id(&self) -> Option<&str> {
        match self {
            Self::WebSearchToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::WebFetchToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::AdvisorToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::CodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::BashCodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::TextEditorCodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::ToolSearchToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::McpToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::Unknown(value) => value.as_json()["tool_use_id"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaTextBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaTextBlock) -> Self {
        Self::Text(value)
    }
}

impl From<BetaThinkingBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaThinkingBlock) -> Self {
        Self::Thinking(value)
    }
}

impl From<BetaRedactedThinkingBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaRedactedThinkingBlock) -> Self {
        Self::RedactedThinking(value)
    }
}

impl From<BetaToolUseBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaToolUseBlock) -> Self {
        Self::ToolUse(value)
    }
}

impl From<BetaServerToolUseBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaServerToolUseBlock) -> Self {
        Self::ServerToolUse(value)
    }
}

impl From<BetaWebSearchToolResultBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaWebSearchToolResultBlock) -> Self {
        Self::WebSearchToolResult(value)
    }
}

impl From<BetaWebFetchToolResultBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaWebFetchToolResultBlock) -> Self {
        Self::WebFetchToolResult(value)
    }
}

impl From<BetaAdvisorToolResultBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaAdvisorToolResultBlock) -> Self {
        Self::AdvisorToolResult(value)
    }
}

impl From<BetaCodeExecutionToolResultBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaCodeExecutionToolResultBlock) -> Self {
        Self::CodeExecutionToolResult(value)
    }
}

impl From<BetaBashCodeExecutionToolResultBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaBashCodeExecutionToolResultBlock) -> Self {
        Self::BashCodeExecutionToolResult(value)
    }
}

impl From<BetaTextEditorCodeExecutionToolResultBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaTextEditorCodeExecutionToolResultBlock) -> Self {
        Self::TextEditorCodeExecutionToolResult(value)
    }
}

impl From<BetaToolSearchToolResultBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaToolSearchToolResultBlock) -> Self {
        Self::ToolSearchToolResult(value)
    }
}

impl From<BetaMcpToolUseBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaMcpToolUseBlock) -> Self {
        Self::McpToolUse(value)
    }
}

impl From<BetaMcpToolResultBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaMcpToolResultBlock) -> Self {
        Self::McpToolResult(value)
    }
}

impl From<BetaContainerUploadBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaContainerUploadBlock) -> Self {
        Self::ContainerUpload(value)
    }
}

impl From<BetaCompactionBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaCompactionBlock) -> Self {
        Self::Compaction(value)
    }
}

impl From<BetaFallbackBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaFallbackBlock) -> Self {
        Self::Fallback(value)
    }
}

impl From<BetaMcpToolListingBlock> for BetaContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BetaMcpToolListingBlock) -> Self {
        Self::McpToolListing(value)
    }
}

/// Carried by the [`BetaMessageStreamEvent::ContentBlockStop`] variant.
///
/// On the wire: a JSON object with `"type": "content_block_stop"`.
///
/// [`BetaMessageStreamEvent::ContentBlockStop`]: variant@crate::types::beta::messages::BetaMessageStreamEvent::ContentBlockStop
#[doc(alias = "BetaRawContentBlockStopEvent")]
#[derive(Clone, Object)]
#[wire(reply, tag = "content_block_stop")]
#[non_exhaustive]
pub struct BetaContentBlockStopEvent {
    /// The `index` field.
    pub index: i64,
    /// `true` when the block is left out of `content`, because the response stopped or a fallback model
    /// took over before the block was complete. A `fallback` block that follows has the same `index`.
    /// Do not run an incomplete `tool_use` block, or parse the input of an incomplete `tool_use`, `server_tool_use`
    /// or `mcp_tool_use` block. `false` when the block is in `content`.
    pub incomplete: Option<bool>,
    pub(crate) rest: Rest,
}
