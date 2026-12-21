// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// System prompt.
///
/// A system prompt is a way of providing context and instructions to Claude, such as specifying a particular
/// goal or role. See our [guide to system prompts](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices#give-claude-a-role).
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum MessageCountTokensSystem {
    /// A JSON string.
    Text(String),
    /// A JSON array.
    Blocks(Vec<BetaTextBlockParam>),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl MessageCountTokensSystem {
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

impl From<String> for MessageCountTokensSystem {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for MessageCountTokensSystem {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for MessageCountTokensSystem {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl TryFrom<Value> for MessageCountTokensSystem {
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

impl<T: Into<BetaTextBlockParam>, const N: usize> From<[T; N]> for MessageCountTokensSystem {
    fn from(values: [T; N]) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaTextBlockParam>> From<Vec<T>> for MessageCountTokensSystem {
    #[inline]
    fn from(values: Vec<T>) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaTextBlockParam>> FromIterator<T> for MessageCountTokensSystem {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

crate::optional::values!(MessageCountTokensSystem);

/// The element type of the `tools` parameter of [`MessageCountTokensParams`].
///
/// [`MessageCountTokensParams`]: crate::types::beta::messages::MessageCountTokensParams
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum MessageCountTokensTool {
    /// A JSON object with `"type": "custom"`.
    Custom(BetaTool),
    /// A JSON object with `"type": "bash_20241022"` and `"name": "bash"`.
    Bash20241022(BetaToolBash20241022),
    /// A JSON object with `"type": "bash_20250124"` and `"name": "bash"`.
    Bash20250124(BetaToolBash20250124),
    /// A JSON object with `"type": "code_execution_20250522"` and `"name": "code_execution"`.
    CodeExecution20250522(BetaCodeExecutionTool20250522),
    /// A JSON object with `"type": "code_execution_20250825"` and `"name": "code_execution"`.
    CodeExecution20250825(BetaCodeExecutionTool20250825),
    /// A `tools` entry for the code execution tool, version `code_execution_20260120`. It adds REPL state
    /// persistence to version `code_execution_20250825`.
    CodeExecution20260120(BetaCodeExecutionTool20260120),
    /// Code execution tool with REPL state persistence.
    CodeExecution20260521(BetaCodeExecutionTool20260521),
    /// The browser toolset: a single `tools[]` entry (carrying no `name`) that declares the browser
    /// tool family. The model is served the family's tool with any members disabled via `configs` removed
    /// from its schema.
    BrowserToolset20260801(BetaBrowserToolset20260801),
    /// A JSON object with `"type": "computer_20241022"` and `"name": "computer"`.
    Computer20241022(BetaToolComputerUse20241022),
    /// A JSON object with `"type": "memory_20250818"` and `"name": "memory"`.
    Memory20250818(BetaMemoryTool20250818),
    /// A JSON object with `"type": "computer_20250124"` and `"name": "computer"`.
    Computer20250124(BetaToolComputerUse20250124),
    /// A JSON object with `"type": "text_editor_20241022"` and `"name": "str_replace_editor"`.
    TextEditor20241022(BetaToolTextEditor20241022),
    /// A JSON object with `"type": "computer_20251124"` and `"name": "computer"`.
    Computer20251124(BetaToolComputerUse20251124),
    /// The computer toolset: a single `tools[]` entry (carrying no `name`) that declares the computer
    /// tool family. The model is served the family's tool with any members disabled via `configs` removed
    /// from its schema. Every member is enabled by default, zoom included. The single-tool options `display_number`
    /// and `enable_zoom` are not fields of a toolset entry — it carries only `type`, `configs`, and `cache_control`;
    /// zoom is controlled via `configs.zoom.enabled`.
    ComputerToolset20260801(BetaComputerToolset20260801),
    /// A JSON object with `"type": "text_editor_20250124"` and `"name": "str_replace_editor"`.
    TextEditor20250124(BetaToolTextEditor20250124),
    /// A JSON object with `"type": "text_editor_20250429"` and `"name": "str_replace_based_edit_tool"`.
    TextEditor20250429(BetaToolTextEditor20250429),
    /// A JSON object with `"type": "text_editor_20250728"` and `"name": "str_replace_based_edit_tool"`.
    TextEditor20250728(BetaToolTextEditor20250728),
    /// A JSON object with `"type": "web_search_20250305"` and `"name": "web_search"`.
    WebSearch20250305(BetaWebSearchTool20250305),
    /// A JSON object with `"type": "web_fetch_20250910"` and `"name": "web_fetch"`.
    WebFetch20250910(BetaWebFetchTool20250910),
    /// A JSON object with `"type": "web_search_20260209"` and `"name": "web_search"`.
    WebSearch20260209(BetaWebSearchTool20260209),
    /// A JSON object with `"type": "web_fetch_20260209"` and `"name": "web_fetch"`.
    WebFetch20260209(BetaWebFetchTool20260209),
    /// Web fetch tool with use_cache parameter for bypassing cached content.
    WebFetch20260309(BetaWebFetchTool20260309),
    /// A JSON object with `"type": "web_search_20260318"` and `"name": "web_search"`.
    WebSearch20260318(BetaWebSearchTool20260318),
    /// A JSON object with `"type": "web_fetch_20260318"` and `"name": "web_fetch"`.
    WebFetch20260318(BetaWebFetchTool20260318),
    /// A JSON object with `"type": "advisor_20260301"` and `"name": "advisor"`.
    Advisor20260301(BetaAdvisorTool20260301),
    /// A JSON object with `"name": "tool_search_tool_bm25"`.
    ToolSearchToolBm25_20251119(BetaToolSearchToolBm25_20251119),
    /// A JSON object with `"name": "tool_search_tool_regex"`.
    ToolSearchToolRegex20251119(BetaToolSearchToolRegex20251119),
    /// Configuration for a group of tools from an MCP server.
    McpToolset(BetaMcpToolset),
    /// The tool that the model calls when it has nothing to do until a running tool call has a result.
    Wait20261101(BetaWaitTool20261101),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl MessageCountTokensTool {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant, or `""` if it has none (for example, if the value is not
    /// a JSON object). For `Unknown`, returns the `type` field of the JSON.
    #[must_use]
    #[inline]
    pub fn kind(&self) -> &str {
        match self {
            Self::Custom(_) => "custom",
            Self::Bash20241022(_) => "bash_20241022",
            Self::Bash20250124(_) => "bash_20250124",
            Self::CodeExecution20250522(_) => "code_execution_20250522",
            Self::CodeExecution20250825(_) => "code_execution_20250825",
            Self::CodeExecution20260120(_) => "code_execution_20260120",
            Self::CodeExecution20260521(_) => "code_execution_20260521",
            Self::BrowserToolset20260801(_) => "browser_toolset_20260801",
            Self::Computer20241022(_) => "computer_20241022",
            Self::Memory20250818(_) => "memory_20250818",
            Self::Computer20250124(_) => "computer_20250124",
            Self::TextEditor20241022(_) => "text_editor_20241022",
            Self::Computer20251124(_) => "computer_20251124",
            Self::ComputerToolset20260801(_) => "computer_toolset_20260801",
            Self::TextEditor20250124(_) => "text_editor_20250124",
            Self::TextEditor20250429(_) => "text_editor_20250429",
            Self::TextEditor20250728(_) => "text_editor_20250728",
            Self::WebSearch20250305(_) => "web_search_20250305",
            Self::WebFetch20250910(_) => "web_fetch_20250910",
            Self::WebSearch20260209(_) => "web_search_20260209",
            Self::WebFetch20260209(_) => "web_fetch_20260209",
            Self::WebFetch20260309(_) => "web_fetch_20260309",
            Self::WebSearch20260318(_) => "web_search_20260318",
            Self::WebFetch20260318(_) => "web_fetch_20260318",
            Self::Advisor20260301(_) => "advisor_20260301",
            Self::ToolSearchToolBm25_20251119(value) => value.tool_type.as_str(),
            Self::ToolSearchToolRegex20251119(value) => value.tool_type.as_str(),
            Self::McpToolset(_) => "mcp_toolset",
            Self::Wait20261101(_) => "wait_20261101",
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
            Self::Custom(value) => Some(value.name.as_str()),
            Self::Bash20241022(_) => Some("bash"),
            Self::Bash20250124(_) => Some("bash"),
            Self::CodeExecution20250522(_) => Some("code_execution"),
            Self::CodeExecution20250825(_) => Some("code_execution"),
            Self::CodeExecution20260120(_) => Some("code_execution"),
            Self::CodeExecution20260521(_) => Some("code_execution"),
            Self::Computer20241022(_) => Some("computer"),
            Self::Memory20250818(_) => Some("memory"),
            Self::Computer20250124(_) => Some("computer"),
            Self::TextEditor20241022(_) => Some("str_replace_editor"),
            Self::Computer20251124(_) => Some("computer"),
            Self::TextEditor20250124(_) => Some("str_replace_editor"),
            Self::TextEditor20250429(_) => Some("str_replace_based_edit_tool"),
            Self::TextEditor20250728(_) => Some("str_replace_based_edit_tool"),
            Self::WebSearch20250305(_) => Some("web_search"),
            Self::WebFetch20250910(_) => Some("web_fetch"),
            Self::WebSearch20260209(_) => Some("web_search"),
            Self::WebFetch20260209(_) => Some("web_fetch"),
            Self::WebFetch20260309(_) => Some("web_fetch"),
            Self::WebSearch20260318(_) => Some("web_search"),
            Self::WebFetch20260318(_) => Some("web_fetch"),
            Self::Advisor20260301(_) => Some("advisor"),
            Self::ToolSearchToolBm25_20251119(_) => Some("tool_search_tool_bm25"),
            Self::ToolSearchToolRegex20251119(_) => Some("tool_search_tool_regex"),
            Self::Wait20261101(_) => Some("wait"),
            Self::Unknown(value) => value.as_json()["name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `allowed_callers` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn allowed_callers(&self) -> Option<Cow<'_, [BetaAllowedCaller]>> {
        match self {
            Self::Custom(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::Bash20241022(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::Bash20250124(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::CodeExecution20250522(value) => {
                value.allowed_callers.as_deref().map(Cow::Borrowed)
            }
            Self::CodeExecution20250825(value) => {
                value.allowed_callers.as_deref().map(Cow::Borrowed)
            }
            Self::CodeExecution20260120(value) => {
                value.allowed_callers.as_deref().map(Cow::Borrowed)
            }
            Self::CodeExecution20260521(value) => {
                value.allowed_callers.as_deref().map(Cow::Borrowed)
            }
            Self::Computer20241022(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::Memory20250818(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::Computer20250124(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::TextEditor20241022(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::Computer20251124(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::TextEditor20250124(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::TextEditor20250429(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::TextEditor20250728(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::WebSearch20250305(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::WebFetch20250910(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::WebSearch20260209(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::WebFetch20260209(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::WebFetch20260309(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::WebSearch20260318(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::WebFetch20260318(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::Advisor20260301(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
            Self::ToolSearchToolBm25_20251119(value) => {
                value.allowed_callers.as_deref().map(Cow::Borrowed)
            }
            Self::ToolSearchToolRegex20251119(value) => {
                value.allowed_callers.as_deref().map(Cow::Borrowed)
            }
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["allowed_callers"]).map(Cow::Owned)
            }
            _ => None,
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
            Self::Custom(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Bash20241022(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Bash20250124(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::CodeExecution20250522(value) => {
                value.cache_control.as_option().map(Cow::Borrowed)
            }
            Self::CodeExecution20250825(value) => {
                value.cache_control.as_option().map(Cow::Borrowed)
            }
            Self::CodeExecution20260120(value) => {
                value.cache_control.as_option().map(Cow::Borrowed)
            }
            Self::CodeExecution20260521(value) => {
                value.cache_control.as_option().map(Cow::Borrowed)
            }
            Self::BrowserToolset20260801(value) => {
                value.cache_control.as_option().map(Cow::Borrowed)
            }
            Self::Computer20241022(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Memory20250818(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Computer20250124(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::TextEditor20241022(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Computer20251124(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::ComputerToolset20260801(value) => {
                value.cache_control.as_option().map(Cow::Borrowed)
            }
            Self::TextEditor20250124(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::TextEditor20250429(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::TextEditor20250728(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::WebSearch20250305(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::WebFetch20250910(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::WebSearch20260209(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::WebFetch20260209(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::WebFetch20260309(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::WebSearch20260318(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::WebFetch20260318(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Advisor20260301(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::ToolSearchToolBm25_20251119(value) => {
                value.cache_control.as_option().map(Cow::Borrowed)
            }
            Self::ToolSearchToolRegex20251119(value) => {
                value.cache_control.as_option().map(Cow::Borrowed)
            }
            Self::McpToolset(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Wait20261101(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["cache_control"]).map(Cow::Owned)
            }
        }
    }

    /// Returns the variant's `defer_loading` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn defer_loading(&self) -> Option<bool> {
        match self {
            Self::Custom(value) => value.defer_loading,
            Self::Bash20241022(value) => value.defer_loading,
            Self::Bash20250124(value) => value.defer_loading,
            Self::CodeExecution20250522(value) => value.defer_loading,
            Self::CodeExecution20250825(value) => value.defer_loading,
            Self::CodeExecution20260120(value) => value.defer_loading,
            Self::CodeExecution20260521(value) => value.defer_loading,
            Self::Computer20241022(value) => value.defer_loading,
            Self::Memory20250818(value) => value.defer_loading,
            Self::Computer20250124(value) => value.defer_loading,
            Self::TextEditor20241022(value) => value.defer_loading,
            Self::Computer20251124(value) => value.defer_loading,
            Self::TextEditor20250124(value) => value.defer_loading,
            Self::TextEditor20250429(value) => value.defer_loading,
            Self::TextEditor20250728(value) => value.defer_loading,
            Self::WebSearch20250305(value) => value.defer_loading,
            Self::WebFetch20250910(value) => value.defer_loading,
            Self::WebSearch20260209(value) => value.defer_loading,
            Self::WebFetch20260209(value) => value.defer_loading,
            Self::WebFetch20260309(value) => value.defer_loading,
            Self::WebSearch20260318(value) => value.defer_loading,
            Self::WebFetch20260318(value) => value.defer_loading,
            Self::Advisor20260301(value) => value.defer_loading,
            Self::ToolSearchToolBm25_20251119(value) => value.defer_loading,
            Self::ToolSearchToolRegex20251119(value) => value.defer_loading,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["defer_loading"]),
            _ => None,
        }
    }

    /// Returns the variant's `input_examples` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn input_examples(&self) -> Option<Cow<'_, [Value]>> {
        match self {
            Self::Custom(value) => value.input_examples.as_deref().map(Cow::Borrowed),
            Self::Bash20241022(value) => value.input_examples.as_deref().map(Cow::Borrowed),
            Self::Bash20250124(value) => value.input_examples.as_deref().map(Cow::Borrowed),
            Self::Computer20241022(value) => value.input_examples.as_deref().map(Cow::Borrowed),
            Self::Memory20250818(value) => value.input_examples.as_deref().map(Cow::Borrowed),
            Self::Computer20250124(value) => value.input_examples.as_deref().map(Cow::Borrowed),
            Self::TextEditor20241022(value) => value.input_examples.as_deref().map(Cow::Borrowed),
            Self::Computer20251124(value) => value.input_examples.as_deref().map(Cow::Borrowed),
            Self::TextEditor20250124(value) => value.input_examples.as_deref().map(Cow::Borrowed),
            Self::TextEditor20250429(value) => value.input_examples.as_deref().map(Cow::Borrowed),
            Self::TextEditor20250728(value) => value.input_examples.as_deref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["input_examples"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `strict` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn strict(&self) -> Option<bool> {
        match self {
            Self::Custom(value) => value.strict,
            Self::Bash20241022(value) => value.strict,
            Self::Bash20250124(value) => value.strict,
            Self::CodeExecution20250522(value) => value.strict,
            Self::CodeExecution20250825(value) => value.strict,
            Self::CodeExecution20260120(value) => value.strict,
            Self::CodeExecution20260521(value) => value.strict,
            Self::Computer20241022(value) => value.strict,
            Self::Memory20250818(value) => value.strict,
            Self::Computer20250124(value) => value.strict,
            Self::TextEditor20241022(value) => value.strict,
            Self::Computer20251124(value) => value.strict,
            Self::TextEditor20250124(value) => value.strict,
            Self::TextEditor20250429(value) => value.strict,
            Self::TextEditor20250728(value) => value.strict,
            Self::WebSearch20250305(value) => value.strict,
            Self::WebFetch20250910(value) => value.strict,
            Self::WebSearch20260209(value) => value.strict,
            Self::WebFetch20260209(value) => value.strict,
            Self::WebFetch20260309(value) => value.strict,
            Self::WebSearch20260318(value) => value.strict,
            Self::WebFetch20260318(value) => value.strict,
            Self::Advisor20260301(value) => value.strict,
            Self::ToolSearchToolBm25_20251119(value) => value.strict,
            Self::ToolSearchToolRegex20251119(value) => value.strict,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["strict"]),
            _ => None,
        }
    }

    /// Returns the variant's `display_height_px` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn display_height_px(&self) -> Option<i64> {
        match self {
            Self::Computer20241022(value) => Some(value.display_height_px),
            Self::Computer20250124(value) => Some(value.display_height_px),
            Self::Computer20251124(value) => Some(value.display_height_px),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["display_height_px"]),
            _ => None,
        }
    }

    /// Returns the variant's `display_width_px` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn display_width_px(&self) -> Option<i64> {
        match self {
            Self::Computer20241022(value) => Some(value.display_width_px),
            Self::Computer20250124(value) => Some(value.display_width_px),
            Self::Computer20251124(value) => Some(value.display_width_px),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["display_width_px"]),
            _ => None,
        }
    }

    /// Returns the variant's `display_number` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn display_number(&self) -> Option<i64> {
        match self {
            Self::Computer20241022(value) => value.display_number.into_option(),
            Self::Computer20250124(value) => value.display_number.into_option(),
            Self::Computer20251124(value) => value.display_number.into_option(),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["display_number"]),
            _ => None,
        }
    }

    /// Returns the variant's `allowed_domains` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn allowed_domains(&self) -> Option<Cow<'_, [String]>> {
        match self {
            Self::WebSearch20250305(value) => value
                .allowed_domains
                .as_deref()
                .into_option()
                .map(Cow::Borrowed),
            Self::WebFetch20250910(value) => value
                .allowed_domains
                .as_deref()
                .into_option()
                .map(Cow::Borrowed),
            Self::WebSearch20260209(value) => value
                .allowed_domains
                .as_deref()
                .into_option()
                .map(Cow::Borrowed),
            Self::WebFetch20260209(value) => value
                .allowed_domains
                .as_deref()
                .into_option()
                .map(Cow::Borrowed),
            Self::WebFetch20260309(value) => value
                .allowed_domains
                .as_deref()
                .into_option()
                .map(Cow::Borrowed),
            Self::WebSearch20260318(value) => value
                .allowed_domains
                .as_deref()
                .into_option()
                .map(Cow::Borrowed),
            Self::WebFetch20260318(value) => value
                .allowed_domains
                .as_deref()
                .into_option()
                .map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["allowed_domains"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `blocked_domains` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn blocked_domains(&self) -> Option<Cow<'_, [String]>> {
        match self {
            Self::WebSearch20250305(value) => value
                .blocked_domains
                .as_deref()
                .into_option()
                .map(Cow::Borrowed),
            Self::WebFetch20250910(value) => value
                .blocked_domains
                .as_deref()
                .into_option()
                .map(Cow::Borrowed),
            Self::WebSearch20260209(value) => value
                .blocked_domains
                .as_deref()
                .into_option()
                .map(Cow::Borrowed),
            Self::WebFetch20260209(value) => value
                .blocked_domains
                .as_deref()
                .into_option()
                .map(Cow::Borrowed),
            Self::WebFetch20260309(value) => value
                .blocked_domains
                .as_deref()
                .into_option()
                .map(Cow::Borrowed),
            Self::WebSearch20260318(value) => value
                .blocked_domains
                .as_deref()
                .into_option()
                .map(Cow::Borrowed),
            Self::WebFetch20260318(value) => value
                .blocked_domains
                .as_deref()
                .into_option()
                .map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["blocked_domains"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `max_uses` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn max_uses(&self) -> Option<i64> {
        match self {
            Self::WebSearch20250305(value) => value.max_uses.into_option(),
            Self::WebFetch20250910(value) => value.max_uses.into_option(),
            Self::WebSearch20260209(value) => value.max_uses.into_option(),
            Self::WebFetch20260209(value) => value.max_uses.into_option(),
            Self::WebFetch20260309(value) => value.max_uses.into_option(),
            Self::WebSearch20260318(value) => value.max_uses.into_option(),
            Self::WebFetch20260318(value) => value.max_uses.into_option(),
            Self::Advisor20260301(value) => value.max_uses.into_option(),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["max_uses"]),
            _ => None,
        }
    }

    /// Returns the variant's `user_location` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn user_location(&self) -> Option<Cow<'_, BetaUserLocation>> {
        match self {
            Self::WebSearch20250305(value) => value.user_location.as_option().map(Cow::Borrowed),
            Self::WebSearch20260209(value) => value.user_location.as_option().map(Cow::Borrowed),
            Self::WebSearch20260318(value) => value.user_location.as_option().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["user_location"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `citations` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn citations(&self) -> Option<Cow<'_, BetaCitationsConfigParam>> {
        match self {
            Self::WebFetch20250910(value) => value.citations.as_option().map(Cow::Borrowed),
            Self::WebFetch20260209(value) => value.citations.as_option().map(Cow::Borrowed),
            Self::WebFetch20260309(value) => value.citations.as_option().map(Cow::Borrowed),
            Self::WebFetch20260318(value) => value.citations.as_option().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["citations"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `max_content_tokens` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn max_content_tokens(&self) -> Option<i64> {
        match self {
            Self::WebFetch20250910(value) => value.max_content_tokens.into_option(),
            Self::WebFetch20260209(value) => value.max_content_tokens.into_option(),
            Self::WebFetch20260309(value) => value.max_content_tokens.into_option(),
            Self::WebFetch20260318(value) => value.max_content_tokens.into_option(),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["max_content_tokens"])
            }
            _ => None,
        }
    }

    /// Returns the variant's `url_sources` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn url_sources(&self) -> Option<Cow<'_, BetaWebFetchUrlSources>> {
        match self {
            Self::WebFetch20250910(value) => value.url_sources.as_option().map(Cow::Borrowed),
            Self::WebFetch20260209(value) => value.url_sources.as_option().map(Cow::Borrowed),
            Self::WebFetch20260309(value) => value.url_sources.as_option().map(Cow::Borrowed),
            Self::WebFetch20260318(value) => value.url_sources.as_option().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["url_sources"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `use_cache` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn use_cache(&self) -> Option<bool> {
        match self {
            Self::WebFetch20260309(value) => value.use_cache,
            Self::WebFetch20260318(value) => value.use_cache,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["use_cache"]),
            _ => None,
        }
    }
}

impl From<BetaTool> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaTool) -> Self {
        Self::Custom(value)
    }
}

impl From<BetaToolBash20241022> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaToolBash20241022) -> Self {
        Self::Bash20241022(value)
    }
}

impl From<BetaToolBash20250124> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaToolBash20250124) -> Self {
        Self::Bash20250124(value)
    }
}

impl From<BetaCodeExecutionTool20250522> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaCodeExecutionTool20250522) -> Self {
        Self::CodeExecution20250522(value)
    }
}

impl From<BetaCodeExecutionTool20250825> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaCodeExecutionTool20250825) -> Self {
        Self::CodeExecution20250825(value)
    }
}

impl From<BetaCodeExecutionTool20260120> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaCodeExecutionTool20260120) -> Self {
        Self::CodeExecution20260120(value)
    }
}

impl From<BetaCodeExecutionTool20260521> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaCodeExecutionTool20260521) -> Self {
        Self::CodeExecution20260521(value)
    }
}

impl From<BetaBrowserToolset20260801> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaBrowserToolset20260801) -> Self {
        Self::BrowserToolset20260801(value)
    }
}

impl From<BetaToolComputerUse20241022> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaToolComputerUse20241022) -> Self {
        Self::Computer20241022(value)
    }
}

impl From<BetaMemoryTool20250818> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaMemoryTool20250818) -> Self {
        Self::Memory20250818(value)
    }
}

impl From<BetaToolComputerUse20250124> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaToolComputerUse20250124) -> Self {
        Self::Computer20250124(value)
    }
}

impl From<BetaToolTextEditor20241022> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaToolTextEditor20241022) -> Self {
        Self::TextEditor20241022(value)
    }
}

impl From<BetaToolComputerUse20251124> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaToolComputerUse20251124) -> Self {
        Self::Computer20251124(value)
    }
}

impl From<BetaComputerToolset20260801> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaComputerToolset20260801) -> Self {
        Self::ComputerToolset20260801(value)
    }
}

impl From<BetaToolTextEditor20250124> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaToolTextEditor20250124) -> Self {
        Self::TextEditor20250124(value)
    }
}

impl From<BetaToolTextEditor20250429> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaToolTextEditor20250429) -> Self {
        Self::TextEditor20250429(value)
    }
}

impl From<BetaToolTextEditor20250728> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaToolTextEditor20250728) -> Self {
        Self::TextEditor20250728(value)
    }
}

impl From<BetaWebSearchTool20250305> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaWebSearchTool20250305) -> Self {
        Self::WebSearch20250305(value)
    }
}

impl From<BetaWebFetchTool20250910> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaWebFetchTool20250910) -> Self {
        Self::WebFetch20250910(value)
    }
}

impl From<BetaWebSearchTool20260209> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaWebSearchTool20260209) -> Self {
        Self::WebSearch20260209(value)
    }
}

impl From<BetaWebFetchTool20260209> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaWebFetchTool20260209) -> Self {
        Self::WebFetch20260209(value)
    }
}

impl From<BetaWebFetchTool20260309> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaWebFetchTool20260309) -> Self {
        Self::WebFetch20260309(value)
    }
}

impl From<BetaWebSearchTool20260318> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaWebSearchTool20260318) -> Self {
        Self::WebSearch20260318(value)
    }
}

impl From<BetaWebFetchTool20260318> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaWebFetchTool20260318) -> Self {
        Self::WebFetch20260318(value)
    }
}

impl From<BetaAdvisorTool20260301> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaAdvisorTool20260301) -> Self {
        Self::Advisor20260301(value)
    }
}

impl From<BetaToolSearchToolBm25_20251119> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaToolSearchToolBm25_20251119) -> Self {
        Self::ToolSearchToolBm25_20251119(value)
    }
}

impl From<BetaToolSearchToolRegex20251119> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaToolSearchToolRegex20251119) -> Self {
        Self::ToolSearchToolRegex20251119(value)
    }
}

impl From<BetaMcpToolset> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaMcpToolset) -> Self {
        Self::McpToolset(value)
    }
}

impl From<BetaWaitTool20261101> for MessageCountTokensTool {
    #[inline]
    fn from(value: BetaWaitTool20261101) -> Self {
        Self::Wait20261101(value)
    }
}

impl TryFrom<Value> for MessageCountTokensTool {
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

/// Parameters for [`Messages::count_tokens`](crate::resources::beta::messages::Messages::count_tokens).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct MessageCountTokensParams {
    /// Input messages.
    ///
    /// Our models are trained to operate on alternating `user` and `assistant` conversational turns.
    /// When creating a new `Message`, you specify the prior conversational turns with the `messages`
    /// parameter, and the model then generates the next `Message` in the conversation. Consecutive `user`
    /// or `assistant` turns in your request will be combined into a single turn.
    ///
    /// Each input message must be an object with a `role` and `content`. You can specify a single `user`-role
    /// message, or you can include multiple `user` and `assistant` messages.
    ///
    /// If the final message uses the `assistant` role, the response content will continue immediately
    /// from the content in that message. This can be used to constrain part of the model's response.
    /// This is called prefill. On models that don't support prefill, creating a message that ends with
    /// a partial `assistant` response returns a 400 error. See [Prefill not supported](https://platform.claude.com/docs/en/api/errors#prefill-not-supported).
    ///
    /// Example with a single `user` message:
    ///
    /// ```json
    /// [{"role": "user", "content": "Hello, Claude"}]
    /// ```
    ///
    /// Example with multiple conversational turns:
    ///
    /// ```json
    /// [
    ///   {"role": "user", "content": "Hello there."},
    ///   {"role": "assistant", "content": "Hi, I'm Claude. How can I help you?"},
    ///   {"role": "user", "content": "Can you explain LLMs in plain English?"},
    /// ]
    /// ```
    ///
    /// Example with a partially-filled response from Claude, for models that support prefill:
    ///
    /// ```json
    /// [
    ///   {"role": "user", "content": "What's the Greek name for Sun? (A) Sol (B) Helios (C) Sun"},
    ///   {"role": "assistant", "content": "The best answer is ("},
    /// ]
    /// ```
    ///
    /// Each input message `content` may be either a single `string` or an array of content blocks, where
    /// each block has a specific `type`. Using a `string` for `content` is shorthand for an array of
    /// one content block of type `"text"`. The following input messages are equivalent:
    ///
    /// ```json
    /// {"role": "user", "content": "Hello, Claude"}
    /// ```
    ///
    /// ```json
    /// {"role": "user", "content": [{"type": "text", "text": "Hello, Claude"}]}
    /// ```
    ///
    /// See [input examples](https://platform.claude.com/docs/en/build-with-claude/working-with-messages).
    ///
    /// Note that if you want to include a [system prompt](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices#give-claude-a-role),
    /// you can use the top-level `system` parameter.
    ///
    /// There is a limit of 100,000 messages in a single request.
    pub messages: Vec<BetaMessageParam>,
    /// The model that will complete your prompt.
    ///
    /// See [models](https://docs.anthropic.com/en/docs/models-overview) for additional details and options.
    pub model: Model,
    /// Declares which organization is billed when this body is sent to `/v1/messages`. Accepted here
    /// so that you can count the tokens of the exact body you will send, and otherwise ignored: counting
    /// tokens bills nobody, so no user profile is required.
    pub billing_policy: Nullable<BetaBillingPolicy>,
    /// Top-level cache control automatically applies a cache_control marker to the last cacheable block
    /// in the request.
    pub cache_control: Nullable<BetaCacheControl>,
    /// Compaction configuration.
    ///
    /// When set on `POST /v1/messages`, the request is a compaction request: the conversation in `messages`
    /// is summarized and the response holds only the resulting `compaction` block (`stop_reason` `"compaction"`),
    /// which later requests send first in `messages` in place of the messages it summarizes. `POST /v1/messages/count_tokens`
    /// accepts this parameter and ignores it: the count it returns is for the conversation in `messages`
    /// as sent. Cannot be combined with `context_management`.
    pub compaction: Nullable<BetaCompactionConfig>,
    /// Context management configuration.
    ///
    /// This allows you to control how Claude manages context across multiple requests, such as whether
    /// to clear function results or not.
    pub context_management: Nullable<BetaContextManagementConfig>,
    /// MCP servers to be utilized in this request
    pub mcp_servers: Option<Vec<BetaRequestMcpServerUrlDefinition>>,
    /// Configuration options for the model's output, such as the output format.
    pub output_config: Option<BetaOutputConfig>,
    /// A schema to specify Claude's output format in responses. `output_config.format` replaces this
    /// parameter. See [structured outputs](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)
    #[deprecated(
        note = "Use `output_config.format` instead. This parameter will be removed in a future release."
    )]
    pub output_format: Nullable<BetaJsonOutputFormat>,
    /// Accepted here so that you can count the request that continues a paused turn. The request must
    /// match the paused request in the fields that this endpoint accepts. The block that the token stands
    /// for is counted. Counting does not use the token up.
    pub resumption: Nullable<BetaResumptionParam>,
    /// The inference speed mode for this request. `"fast"` enables high output-tokens-per-second inference.
    ///
    /// Some models require the `fast-mode-2026-02-01` beta header when `speed` is `"fast"`. See [fast
    /// mode](https://platform.claude.com/docs/en/build-with-claude/fast-mode) for which models.
    pub speed: Nullable<BetaSpeed>,
    /// System prompt.
    ///
    /// A system prompt is a way of providing context and instructions to Claude, such as specifying
    /// a particular goal or role. See our [guide to system prompts](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices#give-claude-a-role).
    pub system: Option<MessageCountTokensSystem>,
    /// Configuration for Claude's thinking.
    ///
    /// With `{"type": "adaptive"}`, Claude decides when and how much to think. With `{"type": "enabled"}`
    /// (manual extended thinking), you set a `budget_tokens` of at least 1,024. Thinking tokens count
    /// toward your `max_tokens` limit.
    ///
    /// Which `type` values are accepted, and what happens when you omit `thinking`, depend on the model.
    /// See [thinking](https://platform.claude.com/docs/en/build-with-claude/thinking#configuring-thinking)
    /// for each model's behavior.
    pub thinking: Option<BetaThinkingConfigParam>,
    /// How the model should use the provided tools. The model can use a specific tool, any available
    /// tool, decide by itself, or not use tools at all.
    pub tool_choice: Option<BetaToolChoice>,
    /// Definitions of tools that the model may use.
    ///
    /// If you include `tools` in your API request, the model may return `tool_use` content blocks that
    /// represent the model's use of those tools. You can then run those tools using the tool input generated
    /// by the model and then optionally return results back to the model using `tool_result` content blocks.
    ///
    /// There are two types of tools: **client tools** and **server tools**. The behavior described below
    /// applies to client tools. For [server tools](https://platform.claude.com/docs/en/agents-and-tools/tool-use/server-tools),
    /// see their individual documentation as each has its own behavior (e.g., the [web search tool](https://platform.claude.com/docs/en/agents-and-tools/tool-use/web-search-tool)).
    ///
    /// Each tool definition includes:
    ///
    /// * `name`: Name of the tool.
    /// * `description`: Optional, but strongly-recommended description of the tool.
    /// * `input_schema`: [JSON schema](https://json-schema.org/draft/2020-12) for the tool `input` shape that the model will produce in `tool_use` output content blocks.
    ///
    /// For example, if you defined `tools` as:
    ///
    /// ```json
    /// [
    ///   {
    ///     "name": "get_stock_price",
    ///     "description": "Get the current stock price for a given ticker symbol.",
    ///     "input_schema": {
    ///       "type": "object",
    ///       "properties": {
    ///         "ticker": {
    ///           "type": "string",
    ///           "description": "The stock ticker symbol, e.g. AAPL for Apple Inc."
    ///         }
    ///       },
    ///       "required": ["ticker"]
    ///     }
    ///   }
    /// ]
    /// ```
    ///
    /// And then asked the model "What's the S&P 500 at today?", the model might produce `tool_use` content
    /// blocks in the response like this:
    ///
    /// ```json
    /// [
    ///   {
    ///     "type": "tool_use",
    ///     "id": "toolu_01D7FLrfh4GYq7yT1ULFeyMV",
    ///     "name": "get_stock_price",
    ///     "input": { "ticker": "^GSPC" }
    ///   }
    /// ]
    /// ```
    ///
    /// You might then run your `get_stock_price` tool with `{"ticker": "^GSPC"}` as an input, and return
    /// the following back to the model in a subsequent `user` message:
    ///
    /// ```json
    /// [
    ///   {
    ///     "type": "tool_result",
    ///     "tool_use_id": "toolu_01D7FLrfh4GYq7yT1ULFeyMV",
    ///     "content": "259.75 USD"
    ///   }
    /// ]
    /// ```
    ///
    /// Tools can be used for workflows that include running client-side tools and functions, or more
    /// generally whenever you want the model to produce a particular JSON structure of output.
    ///
    /// See our [guide](https://platform.claude.com/docs/en/agents-and-tools/tool-use/overview) for more details.
    pub tools: Option<Vec<MessageCountTokensTool>>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    /// The user profile ID to attribute this request to. Use when acting on behalf of a party other
    /// than your organization.
    ///
    /// Sent in the `anthropic-user-profile-id` header.
    #[wire(beside)]
    pub user_profile_id: Option<String>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    #[wire(beside)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl MessageCountTokensParams {
    /// Input messages.
    ///
    /// See the [`messages`](field@Self::messages) field for details.
    #[must_use]
    pub fn messages(mut self, value: impl IntoIterator<Item = BetaMessageParam>) -> Self {
        self.messages = value.into_iter().collect();
        self.rest.reset(Self::SHAPE, "messages");
        self
    }

    /// The model that will complete your prompt.
    ///
    /// See the [`model`](field@Self::model) field for details.
    #[must_use]
    pub fn model(mut self, value: impl Into<Model>) -> Self {
        self.model = value.into();
        self.rest.reset(Self::SHAPE, "model");
        self
    }

    /// Declares which organization is billed when this body is sent to `/v1/messages`. Accepted here
    /// so that you can count the tokens of the exact body you will send, and otherwise ignored: counting
    /// tokens bills nobody, so no user profile is required.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn billing_policy(mut self, value: impl crate::IntoNullable<BetaBillingPolicy>) -> Self {
        self.billing_policy = value.into();
        self
    }

    /// Top-level cache control automatically applies a cache_control marker to the last cacheable block
    /// in the request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// Compaction configuration.
    ///
    /// See the [`compaction`](field@Self::compaction) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn compaction(mut self, value: impl crate::IntoNullable<BetaCompactionConfig>) -> Self {
        self.compaction = value.into();
        self
    }

    /// Context management configuration.
    ///
    /// See the [`context_management`](field@Self::context_management) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn context_management(
        mut self,
        value: impl crate::IntoNullable<BetaContextManagementConfig>,
    ) -> Self {
        self.context_management = value.into();
        self
    }

    /// MCP servers to be utilized in this request
    #[must_use]
    pub fn mcp_servers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaRequestMcpServerUrlDefinition>>,
    ) -> Self {
        self.mcp_servers = value.into_option();
        self
    }

    /// Configuration options for the model's output, such as the output format.
    #[must_use]
    pub fn output_config(mut self, value: impl crate::IntoOption<BetaOutputConfig>) -> Self {
        self.output_config = value.into_option();
        self
    }

    /// A schema to specify Claude's output format in responses. `output_config.format` replaces this
    /// parameter. See [structured outputs](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[deprecated(
        note = "Use `output_config.format` instead. This parameter will be removed in a future release."
    )]
    #[must_use]
    pub fn output_format(mut self, value: impl crate::IntoNullable<BetaJsonOutputFormat>) -> Self {
        self.output_format = value.into();
        self
    }

    /// Accepted here so that you can count the request that continues a paused turn. The request must
    /// match the paused request in the fields that this endpoint accepts. The block that the token stands
    /// for is counted. Counting does not use the token up.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn resumption(mut self, value: impl crate::IntoNullable<BetaResumptionParam>) -> Self {
        self.resumption = value.into();
        self
    }

    /// The inference speed mode for this request. `"fast"` enables high output-tokens-per-second inference.
    ///
    /// See the [`speed`](field@Self::speed) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn speed(mut self, value: impl crate::IntoNullable<BetaSpeed>) -> Self {
        self.speed = value.into();
        self
    }

    /// System prompt.
    ///
    /// See the [`system`](field@Self::system) field for details.
    #[must_use]
    pub fn system(mut self, value: impl crate::IntoOption<MessageCountTokensSystem>) -> Self {
        self.system = value.into_option();
        self
    }

    /// Configuration for Claude's thinking.
    ///
    /// See the [`thinking`](field@Self::thinking) field for details.
    #[must_use]
    pub fn thinking(mut self, value: impl crate::IntoOption<BetaThinkingConfigParam>) -> Self {
        self.thinking = value.into_option();
        self
    }

    /// How the model should use the provided tools. The model can use a specific tool, any available
    /// tool, decide by itself, or not use tools at all.
    #[must_use]
    pub fn tool_choice(mut self, value: impl crate::IntoOption<BetaToolChoice>) -> Self {
        self.tool_choice = value.into_option();
        self
    }

    /// Definitions of tools that the model may use.
    ///
    /// See the [`tools`](field@Self::tools) field for details.
    #[must_use]
    pub fn tools(mut self, value: impl crate::IntoOption<Vec<MessageCountTokensTool>>) -> Self {
        self.tools = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// The user profile ID to attribute this request to. Use when acting on behalf of a party other
    /// than your organization.
    #[must_use]
    pub fn user_profile_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.user_profile_id = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`messages`](field@Self::messages).
    #[must_use]
    pub fn add_message(mut self, value: impl Into<BetaMessageParam>) -> Self {
        self.messages.push(value.into());
        self
    }

    /// Appends to [`mcp_servers`](field@Self::mcp_servers).
    #[must_use]
    pub fn add_mcp_server(mut self, value: impl Into<BetaRequestMcpServerUrlDefinition>) -> Self {
        self.mcp_servers.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`tools`](field@Self::tools).
    #[must_use]
    pub fn add_tool(mut self, value: impl Into<MessageCountTokensTool>) -> Self {
        self.tools.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`MessageCountTokensParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `messages`
/// - `model`
#[must_use]
pub struct MessageCountTokensParamsBuilder<_S>(MessageCountTokensParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum messages {}

    #[derive(Debug)]
    pub enum model {}

    impl MessageCountTokensParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](MessageCountTokensParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> MessageCountTokensParamsBuilder<(Unset<messages>, Unset<model>)> {
            let blank = Self {
                messages: Wire::empty(),
                model: Wire::empty(),
                billing_policy: Wire::empty(),
                cache_control: Wire::empty(),
                compaction: Wire::empty(),
                context_management: Wire::empty(),
                mcp_servers: Wire::empty(),
                output_config: Wire::empty(),
                output_format: Wire::empty(),
                resumption: Wire::empty(),
                speed: Wire::empty(),
                system: Wire::empty(),
                thinking: Wire::empty(),
                tool_choice: Wire::empty(),
                tools: Wire::empty(),
                betas: Wire::empty(),
                user_profile_id: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            MessageCountTokensParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> MessageCountTokensParamsBuilder<(_S1, _S2)> {
    /// Input messages.
    #[inline]
    pub fn messages(
        mut self,
        value: impl IntoIterator<Item = BetaMessageParam>,
    ) -> MessageCountTokensParamsBuilder<(Set, _S2)> {
        self.0 = self.0.messages(value);
        MessageCountTokensParamsBuilder(self.0, PhantomData)
    }

    /// The model that will complete your prompt.
    #[inline]
    pub fn model(mut self, value: impl Into<Model>) -> MessageCountTokensParamsBuilder<(_S1, Set)> {
        self.0 = self.0.model(value);
        MessageCountTokensParamsBuilder(self.0, PhantomData)
    }

    /// Appends to [`messages`](field@MessageCountTokensParams::messages).
    #[inline]
    pub fn add_message(
        mut self,
        value: impl Into<BetaMessageParam>,
    ) -> MessageCountTokensParamsBuilder<(Set, _S2)> {
        self.0 = self.0.add_message(value);
        MessageCountTokensParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> MessageCountTokensParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> MessageCountTokensParamsBuilder<_S> {
    /// Declares which organization is billed when this body is sent to `/v1/messages`. Accepted here
    /// so that you can count the tokens of the exact body you will send, and otherwise ignored: counting
    /// tokens bills nobody, so no user profile is required.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn billing_policy(mut self, value: impl crate::IntoNullable<BetaBillingPolicy>) -> Self {
        self.0 = self.0.billing_policy(value);
        self
    }

    /// Top-level cache control automatically applies a cache_control marker to the last cacheable block
    /// in the request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// Compaction configuration.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn compaction(mut self, value: impl crate::IntoNullable<BetaCompactionConfig>) -> Self {
        self.0 = self.0.compaction(value);
        self
    }

    /// Context management configuration.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn context_management(
        mut self,
        value: impl crate::IntoNullable<BetaContextManagementConfig>,
    ) -> Self {
        self.0 = self.0.context_management(value);
        self
    }

    /// MCP servers to be utilized in this request
    #[inline]
    pub fn mcp_servers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaRequestMcpServerUrlDefinition>>,
    ) -> Self {
        self.0 = self.0.mcp_servers(value);
        self
    }

    /// Configuration options for the model's output, such as the output format.
    #[inline]
    pub fn output_config(mut self, value: impl crate::IntoOption<BetaOutputConfig>) -> Self {
        self.0 = self.0.output_config(value);
        self
    }

    /// A schema to specify Claude's output format in responses. `output_config.format` replaces this
    /// parameter. See [structured outputs](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[deprecated(
        note = "Use `output_config.format` instead. This parameter will be removed in a future release."
    )]
    #[inline]
    pub fn output_format(mut self, value: impl crate::IntoNullable<BetaJsonOutputFormat>) -> Self {
        self.0 = self.0.output_format(value);
        self
    }

    /// Accepted here so that you can count the request that continues a paused turn. The request must
    /// match the paused request in the fields that this endpoint accepts. The block that the token stands
    /// for is counted. Counting does not use the token up.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn resumption(mut self, value: impl crate::IntoNullable<BetaResumptionParam>) -> Self {
        self.0 = self.0.resumption(value);
        self
    }

    /// The inference speed mode for this request. `"fast"` enables high output-tokens-per-second inference.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn speed(mut self, value: impl crate::IntoNullable<BetaSpeed>) -> Self {
        self.0 = self.0.speed(value);
        self
    }

    /// System prompt.
    #[inline]
    pub fn system(mut self, value: impl crate::IntoOption<MessageCountTokensSystem>) -> Self {
        self.0 = self.0.system(value);
        self
    }

    /// Configuration for Claude's thinking.
    #[inline]
    pub fn thinking(mut self, value: impl crate::IntoOption<BetaThinkingConfigParam>) -> Self {
        self.0 = self.0.thinking(value);
        self
    }

    /// How the model should use the provided tools. The model can use a specific tool, any available
    /// tool, decide by itself, or not use tools at all.
    #[inline]
    pub fn tool_choice(mut self, value: impl crate::IntoOption<BetaToolChoice>) -> Self {
        self.0 = self.0.tool_choice(value);
        self
    }

    /// Definitions of tools that the model may use.
    #[inline]
    pub fn tools(mut self, value: impl crate::IntoOption<Vec<MessageCountTokensTool>>) -> Self {
        self.0 = self.0.tools(value);
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// The user profile ID to attribute this request to. Use when acting on behalf of a party other
    /// than your organization.
    #[inline]
    pub fn user_profile_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.user_profile_id(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Appends to [`mcp_servers`](field@MessageCountTokensParams::mcp_servers).
    #[inline]
    pub fn add_mcp_server(mut self, value: impl Into<BetaRequestMcpServerUrlDefinition>) -> Self {
        self.0 = self.0.add_mcp_server(value);
        self
    }

    /// Appends to [`tools`](field@MessageCountTokensParams::tools).
    #[inline]
    pub fn add_tool(mut self, value: impl Into<MessageCountTokensTool>) -> Self {
        self.0 = self.0.add_tool(value);
        self
    }

    /// Appends to [`betas`](field@MessageCountTokensParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`MessageCountTokensParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for MessageCountTokensParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for MessageCountTokensParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MessageCountTokensParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl MessageCreateParams {
    #[inline]
    pub(crate) fn to_request(&self, stream: bool) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.messages.create", "/v1/messages")
                    .reply(crate::telemetry::Reply::Message)
            },
            http::Method::POST,
            "/v1/messages",
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-user-profile-id", &self.user_profile_id)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .json_streaming(self, "stream", stream)
        .deprecations(self)
    }
}

impl MessageCountTokensParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.messages.count_tokens",
                    "/v1/messages/count_tokens",
                )
            },
            http::Method::POST,
            "/v1/messages/count_tokens",
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-user-profile-id", &self.user_profile_id)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .json(self)
    }
}
