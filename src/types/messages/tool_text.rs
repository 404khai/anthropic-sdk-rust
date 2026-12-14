// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`ToolUnion::TextEditor20250124`] and [`MessageCountTokensTool::TextEditor20250124`] variants.
///
/// On the wire: a JSON object with `"type": "text_editor_20250124"` and `"name": "str_replace_editor"`.
///
/// [`ToolUnion::TextEditor20250124`]: variant@crate::types::messages::ToolUnion::TextEditor20250124
/// [`MessageCountTokensTool::TextEditor20250124`]: variant@crate::types::messages::MessageCountTokensTool::TextEditor20250124
#[derive(Clone, Default, Object)]
#[wire(request, tag = "text_editor_20250124", constant("name" = "str_replace_editor"))]
#[non_exhaustive]
pub struct ToolTextEditor20250124 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<AllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// The `input_examples` field.
    pub input_examples: Option<Vec<Value>>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl ToolTextEditor20250124 {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(mut self, value: impl crate::IntoOption<Vec<AllowedCaller>>) -> Self {
        self.allowed_callers = value.into_option();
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

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// Sets [`input_examples`](field@Self::input_examples).
    #[must_use]
    pub fn input_examples(mut self, value: impl crate::IntoOption<Vec<Value>>) -> Self {
        self.input_examples = value.into_option();
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }
}

/// Carried by the [`ToolUnion::TextEditor20250429`] and [`MessageCountTokensTool::TextEditor20250429`] variants.
///
/// On the wire: a JSON object with `"type": "text_editor_20250429"` and `"name": "str_replace_based_edit_tool"`.
///
/// [`ToolUnion::TextEditor20250429`]: variant@crate::types::messages::ToolUnion::TextEditor20250429
/// [`MessageCountTokensTool::TextEditor20250429`]: variant@crate::types::messages::MessageCountTokensTool::TextEditor20250429
#[derive(Clone, Default, Object)]
#[wire(request, tag = "text_editor_20250429", constant("name" = "str_replace_based_edit_tool"))]
#[non_exhaustive]
pub struct ToolTextEditor20250429 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<AllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// The `input_examples` field.
    pub input_examples: Option<Vec<Value>>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl ToolTextEditor20250429 {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(mut self, value: impl crate::IntoOption<Vec<AllowedCaller>>) -> Self {
        self.allowed_callers = value.into_option();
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

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// Sets [`input_examples`](field@Self::input_examples).
    #[must_use]
    pub fn input_examples(mut self, value: impl crate::IntoOption<Vec<Value>>) -> Self {
        self.input_examples = value.into_option();
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }
}

/// Carried by the [`ToolUnion::TextEditor20250728`] and [`MessageCountTokensTool::TextEditor20250728`] variants.
///
/// On the wire: a JSON object with `"type": "text_editor_20250728"` and `"name": "str_replace_based_edit_tool"`.
///
/// [`ToolUnion::TextEditor20250728`]: variant@crate::types::messages::ToolUnion::TextEditor20250728
/// [`MessageCountTokensTool::TextEditor20250728`]: variant@crate::types::messages::MessageCountTokensTool::TextEditor20250728
#[derive(Clone, Default, Object)]
#[wire(request, tag = "text_editor_20250728", constant("name" = "str_replace_based_edit_tool"))]
#[non_exhaustive]
pub struct ToolTextEditor20250728 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<AllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// The `input_examples` field.
    pub input_examples: Option<Vec<Value>>,
    /// Maximum number of characters to display when viewing a file. If not specified, defaults to displaying
    /// the full file.
    pub max_characters: Nullable<i64>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl ToolTextEditor20250728 {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(mut self, value: impl crate::IntoOption<Vec<AllowedCaller>>) -> Self {
        self.allowed_callers = value.into_option();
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

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// Sets [`input_examples`](field@Self::input_examples).
    #[must_use]
    pub fn input_examples(mut self, value: impl crate::IntoOption<Vec<Value>>) -> Self {
        self.input_examples = value.into_option();
        self
    }

    /// Maximum number of characters to display when viewing a file. If not specified, defaults to displaying
    /// the full file.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_characters(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_characters = value.into();
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }
}
