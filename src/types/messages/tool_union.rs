// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The element type of the `tools` parameter of [`MessageCreateParams`].
///
/// Also the element type of the [`BatchCreateRequestParams::tools`] field.
///
/// [`MessageCreateParams`]: crate::types::messages::MessageCreateParams
/// [`BatchCreateRequestParams::tools`]: field@crate::types::messages::batches::BatchCreateRequestParams::tools
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum ToolUnion {
    /// A JSON object with `"type": "custom"`.
    Custom(Tool),
    /// A JSON object with `"type": "bash_20250124"` and `"name": "bash"`.
    Bash20250124(ToolBash20250124),
    /// A JSON object with `"type": "code_execution_20250522"` and `"name": "code_execution"`.
    CodeExecution20250522(CodeExecutionTool20250522),
    /// A JSON object with `"type": "code_execution_20250825"` and `"name": "code_execution"`.
    CodeExecution20250825(CodeExecutionTool20250825),
    /// A `tools` entry for the code execution tool, version `code_execution_20260120`. It adds REPL state
    /// persistence to version `code_execution_20250825`.
    CodeExecution20260120(CodeExecutionTool20260120),
    /// Code execution tool with REPL state persistence.
    CodeExecution20260521(CodeExecutionTool20260521),
    /// The browser toolset: a single `tools[]` entry (carrying no `name`) that declares the browser
    /// tool family. The model is served the family's tool with any members disabled via `configs` removed
    /// from its schema.
    BrowserToolset20260801(BrowserToolset20260801),
    /// A JSON object with `"type": "memory_20250818"` and `"name": "memory"`.
    Memory20250818(MemoryTool20250818),
    /// The computer toolset: a single `tools[]` entry (carrying no `name`) that declares the computer
    /// tool family. The model is served the family's tool with any members disabled via `configs` removed
    /// from its schema. Every member is enabled by default, zoom included. The single-tool options `display_number`
    /// and `enable_zoom` are not fields of a toolset entry — it carries only `type`, `configs`, and `cache_control`;
    /// zoom is controlled via `configs.zoom.enabled`.
    ComputerToolset20260801(ComputerToolset20260801),
    /// A JSON object with `"type": "text_editor_20250124"` and `"name": "str_replace_editor"`.
    TextEditor20250124(ToolTextEditor20250124),
    /// A JSON object with `"type": "text_editor_20250429"` and `"name": "str_replace_based_edit_tool"`.
    TextEditor20250429(ToolTextEditor20250429),
    /// A JSON object with `"type": "text_editor_20250728"` and `"name": "str_replace_based_edit_tool"`.
    TextEditor20250728(ToolTextEditor20250728),
    /// A JSON object with `"type": "web_search_20250305"` and `"name": "web_search"`.
    WebSearch20250305(WebSearchTool20250305),
    /// A JSON object with `"type": "web_fetch_20250910"` and `"name": "web_fetch"`.
    WebFetch20250910(WebFetchTool20250910),
    /// A JSON object with `"type": "web_search_20260209"` and `"name": "web_search"`.
    WebSearch20260209(WebSearchTool20260209),
    /// A JSON object with `"type": "web_fetch_20260209"` and `"name": "web_fetch"`.
    WebFetch20260209(WebFetchTool20260209),
    /// Web fetch tool with use_cache parameter for bypassing cached content.
    WebFetch20260309(WebFetchTool20260309),
    /// A JSON object with `"type": "web_search_20260318"` and `"name": "web_search"`.
    WebSearch20260318(WebSearchTool20260318),
    /// A JSON object with `"type": "web_fetch_20260318"` and `"name": "web_fetch"`.
    WebFetch20260318(WebFetchTool20260318),
    /// A JSON object with `"name": "tool_search_tool_bm25"`.
    ToolSearchToolBm25_20251119(ToolSearchToolBm25_20251119),
    /// A JSON object with `"name": "tool_search_tool_regex"`.
    ToolSearchToolRegex20251119(ToolSearchToolRegex20251119),
    /// The tool that the model calls when it has nothing to do until a running tool call has a result.
    Wait20261101(WaitTool20261101),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ToolUnion {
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
            Self::Bash20250124(_) => "bash_20250124",
            Self::CodeExecution20250522(_) => "code_execution_20250522",
            Self::CodeExecution20250825(_) => "code_execution_20250825",
            Self::CodeExecution20260120(_) => "code_execution_20260120",
            Self::CodeExecution20260521(_) => "code_execution_20260521",
            Self::BrowserToolset20260801(_) => "browser_toolset_20260801",
            Self::Memory20250818(_) => "memory_20250818",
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
            Self::ToolSearchToolBm25_20251119(value) => value.tool_type.as_str(),
            Self::ToolSearchToolRegex20251119(value) => value.tool_type.as_str(),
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
            Self::Bash20250124(_) => Some("bash"),
            Self::CodeExecution20250522(_) => Some("code_execution"),
            Self::CodeExecution20250825(_) => Some("code_execution"),
            Self::CodeExecution20260120(_) => Some("code_execution"),
            Self::CodeExecution20260521(_) => Some("code_execution"),
            Self::Memory20250818(_) => Some("memory"),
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
    pub fn allowed_callers(&self) -> Option<Cow<'_, [AllowedCaller]>> {
        match self {
            Self::Custom(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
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
            Self::Memory20250818(value) => value.allowed_callers.as_deref().map(Cow::Borrowed),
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
    pub fn cache_control(&self) -> Option<Cow<'_, CacheControl>> {
        match self {
            Self::Custom(value) => value.cache_control.as_option().map(Cow::Borrowed),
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
            Self::Memory20250818(value) => value.cache_control.as_option().map(Cow::Borrowed),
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
            Self::ToolSearchToolBm25_20251119(value) => {
                value.cache_control.as_option().map(Cow::Borrowed)
            }
            Self::ToolSearchToolRegex20251119(value) => {
                value.cache_control.as_option().map(Cow::Borrowed)
            }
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
            Self::Bash20250124(value) => value.defer_loading,
            Self::CodeExecution20250522(value) => value.defer_loading,
            Self::CodeExecution20250825(value) => value.defer_loading,
            Self::CodeExecution20260120(value) => value.defer_loading,
            Self::CodeExecution20260521(value) => value.defer_loading,
            Self::Memory20250818(value) => value.defer_loading,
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
            Self::Bash20250124(value) => value.input_examples.as_deref().map(Cow::Borrowed),
            Self::Memory20250818(value) => value.input_examples.as_deref().map(Cow::Borrowed),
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
            Self::Bash20250124(value) => value.strict,
            Self::CodeExecution20250522(value) => value.strict,
            Self::CodeExecution20250825(value) => value.strict,
            Self::CodeExecution20260120(value) => value.strict,
            Self::CodeExecution20260521(value) => value.strict,
            Self::Memory20250818(value) => value.strict,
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
            Self::ToolSearchToolBm25_20251119(value) => value.strict,
            Self::ToolSearchToolRegex20251119(value) => value.strict,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["strict"]),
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
    pub fn user_location(&self) -> Option<Cow<'_, UserLocation>> {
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
    pub fn citations(&self) -> Option<Cow<'_, CitationsConfigParam>> {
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
    pub fn url_sources(&self) -> Option<Cow<'_, WebFetchUrlSources>> {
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

impl From<Tool> for ToolUnion {
    #[inline]
    fn from(value: Tool) -> Self {
        Self::Custom(value)
    }
}

impl From<ToolBash20250124> for ToolUnion {
    #[inline]
    fn from(value: ToolBash20250124) -> Self {
        Self::Bash20250124(value)
    }
}

impl From<CodeExecutionTool20250522> for ToolUnion {
    #[inline]
    fn from(value: CodeExecutionTool20250522) -> Self {
        Self::CodeExecution20250522(value)
    }
}

impl From<CodeExecutionTool20250825> for ToolUnion {
    #[inline]
    fn from(value: CodeExecutionTool20250825) -> Self {
        Self::CodeExecution20250825(value)
    }
}

impl From<CodeExecutionTool20260120> for ToolUnion {
    #[inline]
    fn from(value: CodeExecutionTool20260120) -> Self {
        Self::CodeExecution20260120(value)
    }
}

impl From<CodeExecutionTool20260521> for ToolUnion {
    #[inline]
    fn from(value: CodeExecutionTool20260521) -> Self {
        Self::CodeExecution20260521(value)
    }
}

impl From<BrowserToolset20260801> for ToolUnion {
    #[inline]
    fn from(value: BrowserToolset20260801) -> Self {
        Self::BrowserToolset20260801(value)
    }
}

impl From<MemoryTool20250818> for ToolUnion {
    #[inline]
    fn from(value: MemoryTool20250818) -> Self {
        Self::Memory20250818(value)
    }
}

impl From<ComputerToolset20260801> for ToolUnion {
    #[inline]
    fn from(value: ComputerToolset20260801) -> Self {
        Self::ComputerToolset20260801(value)
    }
}

impl From<ToolTextEditor20250124> for ToolUnion {
    #[inline]
    fn from(value: ToolTextEditor20250124) -> Self {
        Self::TextEditor20250124(value)
    }
}

impl From<ToolTextEditor20250429> for ToolUnion {
    #[inline]
    fn from(value: ToolTextEditor20250429) -> Self {
        Self::TextEditor20250429(value)
    }
}

impl From<ToolTextEditor20250728> for ToolUnion {
    #[inline]
    fn from(value: ToolTextEditor20250728) -> Self {
        Self::TextEditor20250728(value)
    }
}

impl From<WebSearchTool20250305> for ToolUnion {
    #[inline]
    fn from(value: WebSearchTool20250305) -> Self {
        Self::WebSearch20250305(value)
    }
}

impl From<WebFetchTool20250910> for ToolUnion {
    #[inline]
    fn from(value: WebFetchTool20250910) -> Self {
        Self::WebFetch20250910(value)
    }
}

impl From<WebSearchTool20260209> for ToolUnion {
    #[inline]
    fn from(value: WebSearchTool20260209) -> Self {
        Self::WebSearch20260209(value)
    }
}

impl From<WebFetchTool20260209> for ToolUnion {
    #[inline]
    fn from(value: WebFetchTool20260209) -> Self {
        Self::WebFetch20260209(value)
    }
}

impl From<WebFetchTool20260309> for ToolUnion {
    #[inline]
    fn from(value: WebFetchTool20260309) -> Self {
        Self::WebFetch20260309(value)
    }
}

impl From<WebSearchTool20260318> for ToolUnion {
    #[inline]
    fn from(value: WebSearchTool20260318) -> Self {
        Self::WebSearch20260318(value)
    }
}

impl From<WebFetchTool20260318> for ToolUnion {
    #[inline]
    fn from(value: WebFetchTool20260318) -> Self {
        Self::WebFetch20260318(value)
    }
}

impl From<ToolSearchToolBm25_20251119> for ToolUnion {
    #[inline]
    fn from(value: ToolSearchToolBm25_20251119) -> Self {
        Self::ToolSearchToolBm25_20251119(value)
    }
}

impl From<ToolSearchToolRegex20251119> for ToolUnion {
    #[inline]
    fn from(value: ToolSearchToolRegex20251119) -> Self {
        Self::ToolSearchToolRegex20251119(value)
    }
}

impl From<WaitTool20261101> for ToolUnion {
    #[inline]
    fn from(value: WaitTool20261101) -> Self {
        Self::Wait20261101(value)
    }
}

impl TryFrom<Value> for ToolUnion {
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
