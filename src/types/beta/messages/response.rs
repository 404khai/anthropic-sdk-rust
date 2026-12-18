// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// A custom tool definition, as sent.
///
/// On the wire: a JSON object with `"type": "custom"`.
#[derive(Clone, Object)]
#[wire(reply, optional_tag = "custom")]
#[non_exhaustive]
pub struct BetaResponseTool {
    /// [JSON schema](https://json-schema.org/draft/2020-12) for this tool's input.
    ///
    /// This defines the shape of the `input` that your tool accepts and that the model will produce.
    #[wire(lazy)]
    pub input_schema: BetaResponseToolInputSchema,
    /// Name of the tool.
    ///
    /// This is how the tool will be called by the model and in `tool_use` blocks.
    pub name: String,
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// Description of what this tool does.
    ///
    /// Tool descriptions should be as detailed as possible. The more information that the model has about
    /// what the tool is and how to use it, the better it will perform. You can use natural language descriptions
    /// to reinforce important aspects of the tool input JSON schema.
    pub description: Option<String>,
    /// Enable eager input streaming for this tool. When true, tool input parameters will be streamed
    /// incrementally as they are generated, and types will be inferred on-the-fly rather than buffering
    /// the full JSON output. When false, streaming is disabled for this tool even if the fine-grained-tool-streaming
    /// beta is active. When null (default), uses the default behavior based on beta headers.
    pub eager_input_streaming: Option<bool>,
    /// The `input_examples` field.
    pub input_examples: Option<Vec<Value>>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

/// An entry of a `compaction` block's `tool_changes`: a tool the compacted range made available, as a
/// reference to a `tools` entry or MCP toolset, or as the tool definition in effect at the end of the
/// range, by value. Send it back unchanged.
///
/// On the wire: a JSON object with `"type": "tool_addition"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_addition")]
#[non_exhaustive]
pub struct BetaResponseToolAdditionBlock {
    /// The tool made available: a reference to a `tools` entry or MCP toolset, or a `tool_definition`
    /// carrying the definition by value.
    #[wire(lazy)]
    pub tool: BetaResponseToolAdditionBlockTool,
    pub(crate) rest: Rest,
}

/// The tool made available: a reference to a `tools` entry or MCP toolset, or a `tool_definition` carrying
/// the definition by value.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaResponseToolAdditionBlockTool {
    /// Reference to a single tool, by the name the model uses to call it, as a `compaction` block's
    /// `tool_changes` entry reports it: a tool declared in `tools` or defined by an earlier `tool_addition`
    /// block. Send it back unchanged with the block.
    ///
    /// `"type": "tool_reference"`
    #[wire("tool_reference")]
    ToolReference(BetaResponseToolChangeToolReference),
    /// Reference to a single MCP tool, by its server and its name on that server, as a `compaction`
    /// block's `tool_changes` entry reports it. Send it back unchanged with the block.
    ///
    /// `"type": "mcp_tool_reference"`
    #[wire("mcp_tool_reference")]
    McpToolReference(BetaResponseToolChangeMcpToolReference),
    /// Reference to every tool in the named MCP server's toolset, as a `compaction` block's `tool_changes`
    /// entry reports it. Send it back unchanged with the block.
    ///
    /// `"type": "mcp_toolset_reference"`
    #[wire("mcp_toolset_reference")]
    McpToolsetReference(BetaResponseToolChangeMcpToolsetReference),
    /// A tool defined by value, as a `compaction` block's `tool_changes` entry reports it: `definition`
    /// is the tool's definition as it was sent, in the form of a `tools` entry, without `cache_control`.
    /// Send it back unchanged with the block.
    ///
    /// `"type": "tool_definition"`
    #[wire("tool_definition")]
    ToolDefinition(BetaToolChangeToolDefinition),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaResponseToolAdditionBlockTool {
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

impl From<BetaResponseToolChangeToolReference> for BetaResponseToolAdditionBlockTool {
    #[inline]
    fn from(value: BetaResponseToolChangeToolReference) -> Self {
        Self::ToolReference(value)
    }
}

impl From<BetaResponseToolChangeMcpToolReference> for BetaResponseToolAdditionBlockTool {
    #[inline]
    fn from(value: BetaResponseToolChangeMcpToolReference) -> Self {
        Self::McpToolReference(value)
    }
}

impl From<BetaResponseToolChangeMcpToolsetReference> for BetaResponseToolAdditionBlockTool {
    #[inline]
    fn from(value: BetaResponseToolChangeMcpToolsetReference) -> Self {
        Self::McpToolsetReference(value)
    }
}

impl From<BetaToolChangeToolDefinition> for BetaResponseToolAdditionBlockTool {
    #[inline]
    fn from(value: BetaToolChangeToolDefinition) -> Self {
        Self::ToolDefinition(value)
    }
}

/// Reference to a single MCP tool, by its server and its name on that server, as a `compaction` block's
/// `tool_changes` entry reports it. Send it back unchanged with the block.
///
/// On the wire: a JSON object with `"type": "mcp_tool_reference"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "mcp_tool_reference")]
#[non_exhaustive]
pub struct BetaResponseToolChangeMcpToolReference {
    /// The `name` field.
    pub name: String,
    /// The `server_name` field.
    pub server_name: String,
    pub(crate) rest: Rest,
}

/// Reference to every tool in the named MCP server's toolset, as a `compaction` block's `tool_changes`
/// entry reports it. Send it back unchanged with the block.
///
/// On the wire: a JSON object with `"type": "mcp_toolset_reference"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "mcp_toolset_reference")]
#[non_exhaustive]
pub struct BetaResponseToolChangeMcpToolsetReference {
    /// The `server_name` field.
    pub server_name: String,
    pub(crate) rest: Rest,
}

/// Reference to a single tool, by the name the model uses to call it, as a `compaction` block's `tool_changes`
/// entry reports it: a tool declared in `tools` or defined by an earlier `tool_addition` block. Send
/// it back unchanged with the block.
///
/// On the wire: a JSON object with `"type": "tool_reference"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_reference")]
#[non_exhaustive]
pub struct BetaResponseToolChangeToolReference {
    /// The `name` field.
    pub name: String,
    pub(crate) rest: Rest,
}

/// [JSON schema](https://json-schema.org/draft/2020-12) for this tool's input.
///
/// This defines the shape of the `input` that your tool accepts and that the model will produce.
///
/// On the wire: a JSON object with `"type": "object"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "object")]
#[non_exhaustive]
pub struct BetaResponseToolInputSchema {
    /// The `properties` field.
    pub properties: Option<Value>,
    /// The `required` field.
    pub required: Option<Vec<String>>,
    pub(crate) rest: Rest,
}

/// An entry of a `compaction` block's `tool_changes`: a tool of the request's `tools` (or an MCP tool
/// or toolset) that the compacted range withdrew. Send it back unchanged.
///
/// On the wire: a JSON object with `"type": "tool_removal"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_removal")]
#[non_exhaustive]
pub struct BetaResponseToolRemovalBlock {
    /// A reference to the withdrawn `tools` entry, MCP tool or MCP toolset.
    #[wire(lazy)]
    pub tool: BetaResponseToolRemovalBlockTool,
    pub(crate) rest: Rest,
}

/// A reference to the withdrawn `tools` entry, MCP tool or MCP toolset.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaResponseToolRemovalBlockTool {
    /// Reference to a single tool, by the name the model uses to call it, as a `compaction` block's
    /// `tool_changes` entry reports it: a tool declared in `tools` or defined by an earlier `tool_addition`
    /// block. Send it back unchanged with the block.
    ///
    /// `"type": "tool_reference"`
    #[wire("tool_reference")]
    ToolReference(BetaResponseToolChangeToolReference),
    /// Reference to a single MCP tool, by its server and its name on that server, as a `compaction`
    /// block's `tool_changes` entry reports it. Send it back unchanged with the block.
    ///
    /// `"type": "mcp_tool_reference"`
    #[wire("mcp_tool_reference")]
    McpToolReference(BetaResponseToolChangeMcpToolReference),
    /// Reference to every tool in the named MCP server's toolset, as a `compaction` block's `tool_changes`
    /// entry reports it. Send it back unchanged with the block.
    ///
    /// `"type": "mcp_toolset_reference"`
    #[wire("mcp_toolset_reference")]
    McpToolsetReference(BetaResponseToolChangeMcpToolsetReference),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaResponseToolRemovalBlockTool {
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

impl From<BetaResponseToolChangeToolReference> for BetaResponseToolRemovalBlockTool {
    #[inline]
    fn from(value: BetaResponseToolChangeToolReference) -> Self {
        Self::ToolReference(value)
    }
}

impl From<BetaResponseToolChangeMcpToolReference> for BetaResponseToolRemovalBlockTool {
    #[inline]
    fn from(value: BetaResponseToolChangeMcpToolReference) -> Self {
        Self::McpToolReference(value)
    }
}

impl From<BetaResponseToolChangeMcpToolsetReference> for BetaResponseToolRemovalBlockTool {
    #[inline]
    fn from(value: BetaResponseToolChangeMcpToolsetReference) -> Self {
        Self::McpToolsetReference(value)
    }
}

/// The type of the [`BetaToolChangeToolDefinition::definition`] field.
///
/// [`BetaToolChangeToolDefinition::definition`]: field@crate::types::beta::messages::BetaToolChangeToolDefinition::definition
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum BetaResponseToolUnion {
    /// A custom tool definition, as sent.
    Custom(BetaResponseTool),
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

impl BetaResponseToolUnion {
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

    /// Returns the variant's `defer_loading` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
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

    /// Returns the variant's `cache_control` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn cache_control(&self) -> Option<Cow<'_, BetaCacheControl>> {
        match self {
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

impl From<BetaResponseTool> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaResponseTool) -> Self {
        Self::Custom(value)
    }
}

impl From<BetaToolBash20241022> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaToolBash20241022) -> Self {
        Self::Bash20241022(value)
    }
}

impl From<BetaToolBash20250124> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaToolBash20250124) -> Self {
        Self::Bash20250124(value)
    }
}

impl From<BetaCodeExecutionTool20250522> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaCodeExecutionTool20250522) -> Self {
        Self::CodeExecution20250522(value)
    }
}

impl From<BetaCodeExecutionTool20250825> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaCodeExecutionTool20250825) -> Self {
        Self::CodeExecution20250825(value)
    }
}

impl From<BetaCodeExecutionTool20260120> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaCodeExecutionTool20260120) -> Self {
        Self::CodeExecution20260120(value)
    }
}

impl From<BetaCodeExecutionTool20260521> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaCodeExecutionTool20260521) -> Self {
        Self::CodeExecution20260521(value)
    }
}

impl From<BetaBrowserToolset20260801> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaBrowserToolset20260801) -> Self {
        Self::BrowserToolset20260801(value)
    }
}

impl From<BetaToolComputerUse20241022> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaToolComputerUse20241022) -> Self {
        Self::Computer20241022(value)
    }
}

impl From<BetaMemoryTool20250818> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaMemoryTool20250818) -> Self {
        Self::Memory20250818(value)
    }
}

impl From<BetaToolComputerUse20250124> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaToolComputerUse20250124) -> Self {
        Self::Computer20250124(value)
    }
}

impl From<BetaToolTextEditor20241022> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaToolTextEditor20241022) -> Self {
        Self::TextEditor20241022(value)
    }
}

impl From<BetaToolComputerUse20251124> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaToolComputerUse20251124) -> Self {
        Self::Computer20251124(value)
    }
}

impl From<BetaComputerToolset20260801> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaComputerToolset20260801) -> Self {
        Self::ComputerToolset20260801(value)
    }
}

impl From<BetaToolTextEditor20250124> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaToolTextEditor20250124) -> Self {
        Self::TextEditor20250124(value)
    }
}

impl From<BetaToolTextEditor20250429> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaToolTextEditor20250429) -> Self {
        Self::TextEditor20250429(value)
    }
}

impl From<BetaToolTextEditor20250728> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaToolTextEditor20250728) -> Self {
        Self::TextEditor20250728(value)
    }
}

impl From<BetaWebSearchTool20250305> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaWebSearchTool20250305) -> Self {
        Self::WebSearch20250305(value)
    }
}

impl From<BetaWebFetchTool20250910> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaWebFetchTool20250910) -> Self {
        Self::WebFetch20250910(value)
    }
}

impl From<BetaWebSearchTool20260209> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaWebSearchTool20260209) -> Self {
        Self::WebSearch20260209(value)
    }
}

impl From<BetaWebFetchTool20260209> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaWebFetchTool20260209) -> Self {
        Self::WebFetch20260209(value)
    }
}

impl From<BetaWebFetchTool20260309> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaWebFetchTool20260309) -> Self {
        Self::WebFetch20260309(value)
    }
}

impl From<BetaWebSearchTool20260318> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaWebSearchTool20260318) -> Self {
        Self::WebSearch20260318(value)
    }
}

impl From<BetaWebFetchTool20260318> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaWebFetchTool20260318) -> Self {
        Self::WebFetch20260318(value)
    }
}

impl From<BetaAdvisorTool20260301> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaAdvisorTool20260301) -> Self {
        Self::Advisor20260301(value)
    }
}

impl From<BetaToolSearchToolBm25_20251119> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaToolSearchToolBm25_20251119) -> Self {
        Self::ToolSearchToolBm25_20251119(value)
    }
}

impl From<BetaToolSearchToolRegex20251119> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaToolSearchToolRegex20251119) -> Self {
        Self::ToolSearchToolRegex20251119(value)
    }
}

impl From<BetaMcpToolset> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaMcpToolset) -> Self {
        Self::McpToolset(value)
    }
}

impl From<BetaWaitTool20261101> for BetaResponseToolUnion {
    #[inline]
    fn from(value: BetaWaitTool20261101) -> Self {
        Self::Wait20261101(value)
    }
}
