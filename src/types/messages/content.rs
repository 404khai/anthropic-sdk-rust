// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The element type of the [`Message::content`] field.
///
/// [`Message::content`]: field@crate::types::messages::Message::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum ContentBlock {
    /// `"type": "text"`
    #[wire("text")]
    Text(TextBlock),
    /// `"type": "thinking"`
    #[wire("thinking")]
    Thinking(ThinkingBlock),
    /// `"type": "redacted_thinking"`
    #[wire("redacted_thinking")]
    RedactedThinking(RedactedThinkingBlock),
    /// `"type": "tool_use"`
    #[wire("tool_use")]
    ToolUse(ToolUseBlock),
    /// `"type": "server_tool_use"`
    #[wire("server_tool_use")]
    ServerToolUse(ServerToolUseBlock),
    /// `"type": "web_search_tool_result"`
    #[wire("web_search_tool_result")]
    WebSearchToolResult(WebSearchToolResultBlock),
    /// `"type": "web_fetch_tool_result"`
    #[wire("web_fetch_tool_result")]
    WebFetchToolResult(WebFetchToolResultBlock),
    /// `"type": "code_execution_tool_result"`
    #[wire("code_execution_tool_result")]
    CodeExecutionToolResult(CodeExecutionToolResultBlock),
    /// `"type": "bash_code_execution_tool_result"`
    #[wire("bash_code_execution_tool_result")]
    BashCodeExecutionToolResult(BashCodeExecutionToolResultBlock),
    /// `"type": "text_editor_code_execution_tool_result"`
    #[wire("text_editor_code_execution_tool_result")]
    TextEditorCodeExecutionToolResult(TextEditorCodeExecutionToolResultBlock),
    /// `"type": "tool_search_tool_result"`
    #[wire("tool_search_tool_result")]
    ToolSearchToolResult(ToolSearchToolResultBlock),
    /// Response model for a file uploaded to the container.
    ///
    /// `"type": "container_upload"`
    #[wire("container_upload")]
    ContainerUpload(ContainerUploadBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ContentBlock {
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
            Self::CodeExecutionToolResult(_) => "code_execution_tool_result",
            Self::BashCodeExecutionToolResult(_) => "bash_code_execution_tool_result",
            Self::TextEditorCodeExecutionToolResult(_) => "text_editor_code_execution_tool_result",
            Self::ToolSearchToolResult(_) => "tool_search_tool_result",
            Self::ContainerUpload(_) => "container_upload",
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
            Self::ToolUse(value) => Some(value.id.as_str()),
            Self::ServerToolUse(value) => Some(value.id.as_str()),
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
            Self::Unknown(value) => value.as_json().get("input"),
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
            Self::CodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::BashCodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::TextEditorCodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::ToolSearchToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::Unknown(value) => value.as_json()["tool_use_id"].as_str(),
            _ => None,
        }
    }
}

impl From<TextBlock> for ContentBlock {
    #[inline]
    fn from(value: TextBlock) -> Self {
        Self::Text(value)
    }
}

impl From<ThinkingBlock> for ContentBlock {
    #[inline]
    fn from(value: ThinkingBlock) -> Self {
        Self::Thinking(value)
    }
}

impl From<RedactedThinkingBlock> for ContentBlock {
    #[inline]
    fn from(value: RedactedThinkingBlock) -> Self {
        Self::RedactedThinking(value)
    }
}

impl From<ToolUseBlock> for ContentBlock {
    #[inline]
    fn from(value: ToolUseBlock) -> Self {
        Self::ToolUse(value)
    }
}

impl From<ServerToolUseBlock> for ContentBlock {
    #[inline]
    fn from(value: ServerToolUseBlock) -> Self {
        Self::ServerToolUse(value)
    }
}

impl From<WebSearchToolResultBlock> for ContentBlock {
    #[inline]
    fn from(value: WebSearchToolResultBlock) -> Self {
        Self::WebSearchToolResult(value)
    }
}

impl From<WebFetchToolResultBlock> for ContentBlock {
    #[inline]
    fn from(value: WebFetchToolResultBlock) -> Self {
        Self::WebFetchToolResult(value)
    }
}

impl From<CodeExecutionToolResultBlock> for ContentBlock {
    #[inline]
    fn from(value: CodeExecutionToolResultBlock) -> Self {
        Self::CodeExecutionToolResult(value)
    }
}

impl From<BashCodeExecutionToolResultBlock> for ContentBlock {
    #[inline]
    fn from(value: BashCodeExecutionToolResultBlock) -> Self {
        Self::BashCodeExecutionToolResult(value)
    }
}

impl From<TextEditorCodeExecutionToolResultBlock> for ContentBlock {
    #[inline]
    fn from(value: TextEditorCodeExecutionToolResultBlock) -> Self {
        Self::TextEditorCodeExecutionToolResult(value)
    }
}

impl From<ToolSearchToolResultBlock> for ContentBlock {
    #[inline]
    fn from(value: ToolSearchToolResultBlock) -> Self {
        Self::ToolSearchToolResult(value)
    }
}

impl From<ContainerUploadBlock> for ContentBlock {
    #[inline]
    fn from(value: ContainerUploadBlock) -> Self {
        Self::ContainerUpload(value)
    }
}

/// The element type carried by the [`MessageContentParam::Blocks`] variant.
///
/// [`MessageContentParam::Blocks`]: variant@crate::types::messages::MessageContentParam::Blocks
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum ContentBlockParam {
    /// `"type": "text"`
    #[wire("text")]
    Text(TextBlockParam),
    /// `"type": "image"`
    #[wire("image")]
    Image(ImageBlockParam),
    /// `"type": "document"`
    #[wire("document")]
    Document(DocumentBlockParam),
    /// `"type": "search_result"`
    #[wire("search_result")]
    SearchResult(SearchResultBlockParam),
    /// `"type": "thinking"`
    #[wire("thinking")]
    Thinking(ThinkingBlockParam),
    /// `"type": "redacted_thinking"`
    #[wire("redacted_thinking")]
    RedactedThinking(RedactedThinkingBlockParam),
    /// `"type": "tool_use"`
    #[wire("tool_use")]
    ToolUse(ToolUseBlockParam),
    /// `"type": "tool_result"`
    #[wire("tool_result")]
    ToolResult(ToolResultBlockParam),
    /// `"type": "server_tool_use"`
    #[wire("server_tool_use")]
    ServerToolUse(ServerToolUseBlockParam),
    /// `"type": "web_search_tool_result"`
    #[wire("web_search_tool_result")]
    WebSearchToolResult(WebSearchToolResultBlockParam),
    /// `"type": "web_fetch_tool_result"`
    #[wire("web_fetch_tool_result")]
    WebFetchToolResult(WebFetchToolResultBlockParam),
    /// `"type": "code_execution_tool_result"`
    #[wire("code_execution_tool_result")]
    CodeExecutionToolResult(CodeExecutionToolResultBlockParam),
    /// `"type": "bash_code_execution_tool_result"`
    #[wire("bash_code_execution_tool_result")]
    BashCodeExecutionToolResult(BashCodeExecutionToolResultBlockParam),
    /// `"type": "text_editor_code_execution_tool_result"`
    #[wire("text_editor_code_execution_tool_result")]
    TextEditorCodeExecutionToolResult(TextEditorCodeExecutionToolResultBlockParam),
    /// `"type": "tool_search_tool_result"`
    #[wire("tool_search_tool_result")]
    ToolSearchToolResult(ToolSearchToolResultBlockParam),
    /// A content block that represents a file to be uploaded to the container Files uploaded via this
    /// block will be available in the container's input directory.
    ///
    /// `"type": "container_upload"`
    #[wire("container_upload")]
    ContainerUpload(ContainerUploadBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ContentBlockParam {
    /// Creates a value whose `type` field is `text`.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(TextBlockParam::new(text))
    }

    /// Creates a value whose `type` field is `image`.
    #[must_use]
    pub fn image(source: impl Into<ImageBlockParamSource>) -> Self {
        Self::Image(ImageBlockParam::new(source))
    }

    /// Creates a value whose `type` field is `document`.
    #[must_use]
    pub fn document(source: impl Into<DocumentBlockParamSource>) -> Self {
        Self::Document(DocumentBlockParam::new(source))
    }

    /// Creates a value whose `type` field is `redacted_thinking`.
    #[must_use]
    pub fn redacted_thinking(data: impl Into<String>) -> Self {
        Self::RedactedThinking(RedactedThinkingBlockParam::new(data))
    }

    /// Creates a value whose `type` field is `tool_result`.
    #[must_use]
    pub fn tool_result(
        tool_use_id: impl Into<String>,
        content: impl crate::IntoOption<ToolResultBlockParamContent>,
    ) -> Self {
        Self::ToolResult(ToolResultBlockParam::new(tool_use_id).content(content))
    }

    /// Creates a value whose `type` field is `server_tool_use`.
    #[must_use]
    pub fn server_tool_use(
        id: impl Into<String>,
        input: Value,
        name: impl Into<ServerToolUseBlockParamName>,
    ) -> Self {
        Self::ServerToolUse(
            ServerToolUseBlockParam::builder()
                .id(id)
                .input(input)
                .name(name)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `web_search_tool_result`.
    #[must_use]
    pub fn web_search_tool_result(
        content: impl Into<WebSearchToolResultBlockParamContent>,
        tool_use_id: impl Into<String>,
    ) -> Self {
        Self::WebSearchToolResult(
            WebSearchToolResultBlockParam::builder()
                .content(content)
                .tool_use_id(tool_use_id)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `web_fetch_tool_result`.
    #[must_use]
    pub fn web_fetch_tool_result(
        content: impl Into<WebFetchToolResultBlockParamContent>,
        tool_use_id: impl Into<String>,
    ) -> Self {
        Self::WebFetchToolResult(
            WebFetchToolResultBlockParam::builder()
                .content(content)
                .tool_use_id(tool_use_id)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `code_execution_tool_result`.
    #[must_use]
    pub fn code_execution_tool_result(
        content: impl Into<CodeExecutionToolResultBlockParamContent>,
        tool_use_id: impl Into<String>,
    ) -> Self {
        Self::CodeExecutionToolResult(
            CodeExecutionToolResultBlockParam::builder()
                .content(content)
                .tool_use_id(tool_use_id)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `bash_code_execution_tool_result`.
    #[must_use]
    pub fn bash_code_execution_tool_result(
        content: impl Into<BashCodeExecutionToolResultBlockParamContent>,
        tool_use_id: impl Into<String>,
    ) -> Self {
        Self::BashCodeExecutionToolResult(
            BashCodeExecutionToolResultBlockParam::builder()
                .content(content)
                .tool_use_id(tool_use_id)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `text_editor_code_execution_tool_result`.
    #[must_use]
    pub fn text_editor_code_execution_tool_result(
        content: impl Into<TextEditorCodeExecutionToolResultBlockParamContent>,
        tool_use_id: impl Into<String>,
    ) -> Self {
        Self::TextEditorCodeExecutionToolResult(
            TextEditorCodeExecutionToolResultBlockParam::builder()
                .content(content)
                .tool_use_id(tool_use_id)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `tool_search_tool_result`.
    #[must_use]
    pub fn tool_search_tool_result(
        content: impl Into<ToolSearchToolResultBlockParamContent>,
        tool_use_id: impl Into<String>,
    ) -> Self {
        Self::ToolSearchToolResult(
            ToolSearchToolResultBlockParam::builder()
                .content(content)
                .tool_use_id(tool_use_id)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `container_upload`.
    ///
    /// A content block that represents a file to be uploaded to the container Files uploaded via this
    /// block will be available in the container's input directory.
    #[must_use]
    pub fn container_upload(file_id: impl Into<String>) -> Self {
        Self::ContainerUpload(ContainerUploadBlockParam::new(file_id))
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
            Self::Document(_) => "document",
            Self::SearchResult(_) => "search_result",
            Self::Thinking(_) => "thinking",
            Self::RedactedThinking(_) => "redacted_thinking",
            Self::ToolUse(_) => "tool_use",
            Self::ToolResult(_) => "tool_result",
            Self::ServerToolUse(_) => "server_tool_use",
            Self::WebSearchToolResult(_) => "web_search_tool_result",
            Self::WebFetchToolResult(_) => "web_fetch_tool_result",
            Self::CodeExecutionToolResult(_) => "code_execution_tool_result",
            Self::BashCodeExecutionToolResult(_) => "bash_code_execution_tool_result",
            Self::TextEditorCodeExecutionToolResult(_) => "text_editor_code_execution_tool_result",
            Self::ToolSearchToolResult(_) => "tool_search_tool_result",
            Self::ContainerUpload(_) => "container_upload",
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
    pub fn cache_control(&self) -> Option<Cow<'_, CacheControl>> {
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
            Self::ContainerUpload(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["cache_control"]).map(Cow::Owned)
            }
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
    pub fn citations(&self) -> Option<Cow<'_, CitationsConfigParam>> {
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

    /// Returns the variant's `id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::ToolUse(value) => Some(value.id.as_str()),
            Self::ServerToolUse(value) => Some(value.id.as_str()),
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
            Self::Unknown(value) => value.as_json().get("input"),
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
            Self::CodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::BashCodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::TextEditorCodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::ToolSearchToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::Unknown(value) => value.as_json()["tool_use_id"].as_str(),
            _ => None,
        }
    }
}

impl From<String> for ContentBlockParam {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value.into())
    }
}

impl From<&str> for ContentBlockParam {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for ContentBlockParam {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl From<TextBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: TextBlockParam) -> Self {
        Self::Text(value)
    }
}

impl From<ImageBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: ImageBlockParam) -> Self {
        Self::Image(value)
    }
}

impl From<DocumentBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: DocumentBlockParam) -> Self {
        Self::Document(value)
    }
}

impl From<SearchResultBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: SearchResultBlockParam) -> Self {
        Self::SearchResult(value)
    }
}

impl From<ThinkingBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: ThinkingBlockParam) -> Self {
        Self::Thinking(value)
    }
}

impl From<RedactedThinkingBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: RedactedThinkingBlockParam) -> Self {
        Self::RedactedThinking(value)
    }
}

impl From<ToolUseBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: ToolUseBlockParam) -> Self {
        Self::ToolUse(value)
    }
}

impl From<ToolResultBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: ToolResultBlockParam) -> Self {
        Self::ToolResult(value)
    }
}

impl From<ServerToolUseBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: ServerToolUseBlockParam) -> Self {
        Self::ServerToolUse(value)
    }
}

impl From<WebSearchToolResultBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: WebSearchToolResultBlockParam) -> Self {
        Self::WebSearchToolResult(value)
    }
}

impl From<WebFetchToolResultBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: WebFetchToolResultBlockParam) -> Self {
        Self::WebFetchToolResult(value)
    }
}

impl From<CodeExecutionToolResultBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: CodeExecutionToolResultBlockParam) -> Self {
        Self::CodeExecutionToolResult(value)
    }
}

impl From<BashCodeExecutionToolResultBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: BashCodeExecutionToolResultBlockParam) -> Self {
        Self::BashCodeExecutionToolResult(value)
    }
}

impl From<TextEditorCodeExecutionToolResultBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: TextEditorCodeExecutionToolResultBlockParam) -> Self {
        Self::TextEditorCodeExecutionToolResult(value)
    }
}

impl From<ToolSearchToolResultBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: ToolSearchToolResultBlockParam) -> Self {
        Self::ToolSearchToolResult(value)
    }
}

impl From<ContainerUploadBlockParam> for ContentBlockParam {
    #[inline]
    fn from(value: ContainerUploadBlockParam) -> Self {
        Self::ContainerUpload(value)
    }
}

impl TryFrom<serde_json::Value> for ContentBlockParam {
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
impl From<ContentBlock> for ContentBlockParam {
    #[inline]
    fn from(value: ContentBlock) -> Self {
        match value {
            ContentBlock::Text(value) => Self::Text(value.into()),
            ContentBlock::Thinking(value) => Self::Thinking(value.into()),
            ContentBlock::RedactedThinking(value) => Self::RedactedThinking(value.into()),
            ContentBlock::ToolUse(value) => Self::ToolUse(value.into()),
            ContentBlock::ServerToolUse(value) => Self::ServerToolUse(value.into()),
            ContentBlock::WebSearchToolResult(value) => Self::WebSearchToolResult(value.into()),
            ContentBlock::WebFetchToolResult(value) => Self::WebFetchToolResult(value.into()),
            ContentBlock::CodeExecutionToolResult(value) => {
                Self::CodeExecutionToolResult(value.into())
            }
            ContentBlock::BashCodeExecutionToolResult(value) => {
                Self::BashCodeExecutionToolResult(value.into())
            }
            ContentBlock::TextEditorCodeExecutionToolResult(value) => {
                Self::TextEditorCodeExecutionToolResult(value.into())
            }
            ContentBlock::ToolSearchToolResult(value) => Self::ToolSearchToolResult(value.into()),
            ContentBlock::ContainerUpload(value) => Self::ContainerUpload(value.into()),
            ContentBlock::Unknown(value) => crate::wire::from_value(value.as_json().clone()),
        }
    }
}

/// Carried by the [`DocumentBlockParamSource::Content`] variant.
///
/// On the wire: a JSON object with `"type": "content"`.
///
/// [`DocumentBlockParamSource::Content`]: variant@crate::types::messages::DocumentBlockParamSource::Content
#[derive(Clone, Object)]
#[wire(request, tag = "content")]
#[non_exhaustive]
pub struct ContentBlockSource {
    /// The `content` field.
    pub content: ContentBlockSourceContentUnion,
    pub(crate) rest: Rest,
}

impl ContentBlockSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(content: impl Into<ContentBlockSourceContentUnion>) -> Self {
        Self {
            content: content.into(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`content`](field@Self::content). If the field is a string, even an empty one, it
    /// becomes the first item.
    #[must_use]
    pub fn add_block(mut self, value: impl Into<ContentBlockSourceContent>) -> Self {
        self.content.push(value);
        self
    }
}

/// The type of the [`ContentBlockSource::content`] field.
///
/// [`ContentBlockSource::content`]: field@crate::types::messages::ContentBlockSource::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum ContentBlockSourceContentUnion {
    /// A JSON string.
    Text(String),
    /// A JSON array.
    Blocks(Vec<ContentBlockSourceContent>),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ContentBlockSourceContentUnion {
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
    pub fn push(&mut self, value: impl Into<ContentBlockSourceContent>) {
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

impl From<String> for ContentBlockSourceContentUnion {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for ContentBlockSourceContentUnion {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for ContentBlockSourceContentUnion {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl TryFrom<serde_json::Value> for ContentBlockSourceContentUnion {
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

impl<T: Into<ContentBlockSourceContent>, const N: usize> From<[T; N]>
    for ContentBlockSourceContentUnion
{
    fn from(values: [T; N]) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<ContentBlockSourceContent>> From<Vec<T>> for ContentBlockSourceContentUnion {
    #[inline]
    fn from(values: Vec<T>) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<ContentBlockSourceContent>> FromIterator<T> for ContentBlockSourceContentUnion {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

/// The element type carried by the [`ContentBlockSourceContentUnion::Blocks`] variant.
///
/// [`ContentBlockSourceContentUnion::Blocks`]: variant@crate::types::messages::ContentBlockSourceContentUnion::Blocks
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum ContentBlockSourceContent {
    /// `"type": "text"`
    #[wire("text")]
    Text(TextBlockParam),
    /// `"type": "image"`
    #[wire("image")]
    Image(ImageBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ContentBlockSourceContent {
    /// Creates a value whose `type` field is `text`.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(TextBlockParam::new(text))
    }

    /// Creates a value whose `type` field is `image`.
    #[must_use]
    pub fn image(source: impl Into<ImageBlockParamSource>) -> Self {
        Self::Image(ImageBlockParam::new(source))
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
    pub fn cache_control(&self) -> Option<Cow<'_, CacheControl>> {
        match self {
            Self::Text(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Image(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["cache_control"]).map(Cow::Owned)
            }
        }
    }
}

impl From<String> for ContentBlockSourceContent {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value.into())
    }
}

impl From<&str> for ContentBlockSourceContent {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for ContentBlockSourceContent {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl From<TextBlockParam> for ContentBlockSourceContent {
    #[inline]
    fn from(value: TextBlockParam) -> Self {
        Self::Text(value)
    }
}

impl From<ImageBlockParam> for ContentBlockSourceContent {
    #[inline]
    fn from(value: ImageBlockParam) -> Self {
        Self::Image(value)
    }
}

impl TryFrom<serde_json::Value> for ContentBlockSourceContent {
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

/// The type of the [`ContentBlockDeltaEvent::delta`] field.
///
/// [`ContentBlockDeltaEvent::delta`]: field@crate::types::messages::ContentBlockDeltaEvent::delta
#[doc(alias = "RawContentBlockDelta")]
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum ContentBlockDelta {
    /// `"type": "text_delta"`
    #[doc(alias = "text_delta")]
    #[wire("text_delta")]
    Text(TextDelta),
    /// `"type": "input_json_delta"`
    #[doc(alias = "input_json_delta")]
    #[wire("input_json_delta")]
    InputJson(InputJsonDelta),
    /// `"type": "citations_delta"`
    #[doc(alias = "citations_delta")]
    #[wire("citations_delta")]
    Citations(CitationsDelta),
    /// `"type": "thinking_delta"`
    #[doc(alias = "thinking_delta")]
    #[wire("thinking_delta")]
    Thinking(ThinkingDelta),
    /// `"type": "signature_delta"`
    #[doc(alias = "signature_delta")]
    #[wire("signature_delta")]
    Signature(SignatureDelta),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ContentBlockDelta {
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
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<TextDelta> for ContentBlockDelta {
    #[inline]
    fn from(value: TextDelta) -> Self {
        Self::Text(value)
    }
}

impl From<InputJsonDelta> for ContentBlockDelta {
    #[inline]
    fn from(value: InputJsonDelta) -> Self {
        Self::InputJson(value)
    }
}

impl From<CitationsDelta> for ContentBlockDelta {
    #[inline]
    fn from(value: CitationsDelta) -> Self {
        Self::Citations(value)
    }
}

impl From<ThinkingDelta> for ContentBlockDelta {
    #[inline]
    fn from(value: ThinkingDelta) -> Self {
        Self::Thinking(value)
    }
}

impl From<SignatureDelta> for ContentBlockDelta {
    #[inline]
    fn from(value: SignatureDelta) -> Self {
        Self::Signature(value)
    }
}

/// Carried by the [`MessageStreamEvent::ContentBlockDelta`] variant.
///
/// On the wire: a JSON object with `"type": "content_block_delta"`.
///
/// [`MessageStreamEvent::ContentBlockDelta`]: variant@crate::types::messages::MessageStreamEvent::ContentBlockDelta
#[doc(alias = "RawContentBlockDeltaEvent")]
#[derive(Clone, Object)]
#[wire(reply, tag = "content_block_delta")]
#[non_exhaustive]
pub struct ContentBlockDeltaEvent {
    /// The `delta` field.
    #[wire(lazy)]
    pub delta: ContentBlockDelta,
    /// The `index` field.
    pub index: i64,
    pub(crate) rest: Rest,
}

/// Carried by the [`MessageStreamEvent::ContentBlockStart`] variant.
///
/// On the wire: a JSON object with `"type": "content_block_start"`.
///
/// [`MessageStreamEvent::ContentBlockStart`]: variant@crate::types::messages::MessageStreamEvent::ContentBlockStart
#[doc(alias = "RawContentBlockStartEvent")]
#[derive(Clone, Object)]
#[wire(reply, tag = "content_block_start")]
#[non_exhaustive]
pub struct ContentBlockStartEvent {
    /// The `content_block` field.
    #[wire(lazy)]
    pub content_block: ContentBlockStartEventContentBlock,
    /// The `index` field.
    pub index: i64,
    pub(crate) rest: Rest,
}

/// The type of the [`ContentBlockStartEvent::content_block`] field.
///
/// [`ContentBlockStartEvent::content_block`]: field@crate::types::messages::ContentBlockStartEvent::content_block
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum ContentBlockStartEventContentBlock {
    /// `"type": "text"`
    #[wire("text")]
    Text(TextBlock),
    /// `"type": "thinking"`
    #[wire("thinking")]
    Thinking(ThinkingBlock),
    /// `"type": "redacted_thinking"`
    #[wire("redacted_thinking")]
    RedactedThinking(RedactedThinkingBlock),
    /// `"type": "tool_use"`
    #[wire("tool_use")]
    ToolUse(ToolUseBlock),
    /// `"type": "server_tool_use"`
    #[wire("server_tool_use")]
    ServerToolUse(ServerToolUseBlock),
    /// `"type": "web_search_tool_result"`
    #[wire("web_search_tool_result")]
    WebSearchToolResult(WebSearchToolResultBlock),
    /// `"type": "web_fetch_tool_result"`
    #[wire("web_fetch_tool_result")]
    WebFetchToolResult(WebFetchToolResultBlock),
    /// `"type": "code_execution_tool_result"`
    #[wire("code_execution_tool_result")]
    CodeExecutionToolResult(CodeExecutionToolResultBlock),
    /// `"type": "bash_code_execution_tool_result"`
    #[wire("bash_code_execution_tool_result")]
    BashCodeExecutionToolResult(BashCodeExecutionToolResultBlock),
    /// `"type": "text_editor_code_execution_tool_result"`
    #[wire("text_editor_code_execution_tool_result")]
    TextEditorCodeExecutionToolResult(TextEditorCodeExecutionToolResultBlock),
    /// `"type": "tool_search_tool_result"`
    #[wire("tool_search_tool_result")]
    ToolSearchToolResult(ToolSearchToolResultBlock),
    /// Response model for a file uploaded to the container.
    ///
    /// `"type": "container_upload"`
    #[wire("container_upload")]
    ContainerUpload(ContainerUploadBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ContentBlockStartEventContentBlock {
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
            Self::CodeExecutionToolResult(_) => "code_execution_tool_result",
            Self::BashCodeExecutionToolResult(_) => "bash_code_execution_tool_result",
            Self::TextEditorCodeExecutionToolResult(_) => "text_editor_code_execution_tool_result",
            Self::ToolSearchToolResult(_) => "tool_search_tool_result",
            Self::ContainerUpload(_) => "container_upload",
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
            Self::ToolUse(value) => Some(value.id.as_str()),
            Self::ServerToolUse(value) => Some(value.id.as_str()),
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
            Self::Unknown(value) => value.as_json().get("input"),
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
            Self::CodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::BashCodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::TextEditorCodeExecutionToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::ToolSearchToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::Unknown(value) => value.as_json()["tool_use_id"].as_str(),
            _ => None,
        }
    }
}

impl From<TextBlock> for ContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: TextBlock) -> Self {
        Self::Text(value)
    }
}

impl From<ThinkingBlock> for ContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: ThinkingBlock) -> Self {
        Self::Thinking(value)
    }
}

impl From<RedactedThinkingBlock> for ContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: RedactedThinkingBlock) -> Self {
        Self::RedactedThinking(value)
    }
}

impl From<ToolUseBlock> for ContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: ToolUseBlock) -> Self {
        Self::ToolUse(value)
    }
}

impl From<ServerToolUseBlock> for ContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: ServerToolUseBlock) -> Self {
        Self::ServerToolUse(value)
    }
}

impl From<WebSearchToolResultBlock> for ContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: WebSearchToolResultBlock) -> Self {
        Self::WebSearchToolResult(value)
    }
}

impl From<WebFetchToolResultBlock> for ContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: WebFetchToolResultBlock) -> Self {
        Self::WebFetchToolResult(value)
    }
}

impl From<CodeExecutionToolResultBlock> for ContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: CodeExecutionToolResultBlock) -> Self {
        Self::CodeExecutionToolResult(value)
    }
}

impl From<BashCodeExecutionToolResultBlock> for ContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: BashCodeExecutionToolResultBlock) -> Self {
        Self::BashCodeExecutionToolResult(value)
    }
}

impl From<TextEditorCodeExecutionToolResultBlock> for ContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: TextEditorCodeExecutionToolResultBlock) -> Self {
        Self::TextEditorCodeExecutionToolResult(value)
    }
}

impl From<ToolSearchToolResultBlock> for ContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: ToolSearchToolResultBlock) -> Self {
        Self::ToolSearchToolResult(value)
    }
}

impl From<ContainerUploadBlock> for ContentBlockStartEventContentBlock {
    #[inline]
    fn from(value: ContainerUploadBlock) -> Self {
        Self::ContainerUpload(value)
    }
}

/// Carried by the [`MessageStreamEvent::ContentBlockStop`] variant.
///
/// On the wire: a JSON object with `"type": "content_block_stop"`.
///
/// [`MessageStreamEvent::ContentBlockStop`]: variant@crate::types::messages::MessageStreamEvent::ContentBlockStop
#[doc(alias = "RawContentBlockStopEvent")]
#[derive(Clone, Object)]
#[wire(reply, tag = "content_block_stop")]
#[non_exhaustive]
pub struct ContentBlockStopEvent {
    /// The `index` field.
    pub index: i64,
    pub(crate) rest: Rest,
}
