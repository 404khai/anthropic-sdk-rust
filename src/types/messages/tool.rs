// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`ToolUnion::Custom`] and [`MessageCountTokensTool::Custom`] variants.
///
/// On the wire: a JSON object with `"type": "custom"`.
///
/// [`ToolUnion::Custom`]: variant@crate::types::messages::ToolUnion::Custom
/// [`MessageCountTokensTool::Custom`]: variant@crate::types::messages::MessageCountTokensTool::Custom
#[derive(Clone, Object)]
#[wire(request, optional_tag = "custom")]
#[non_exhaustive]
pub struct Tool {
    /// [JSON schema](https://json-schema.org/draft/2020-12) for this tool's input.
    ///
    /// This defines the shape of the `input` that your tool accepts and that the model will produce.
    pub input_schema: ToolInputSchema,
    /// Name of the tool.
    ///
    /// This is how the tool will be called by the model and in `tool_use` blocks.
    pub name: String,
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<AllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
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
    pub eager_input_streaming: Nullable<bool>,
    /// The `input_examples` field.
    pub input_examples: Option<Vec<Value>>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl Tool {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>, input_schema: impl Into<ToolInputSchema>) -> Self {
        Self {
            name: name.into(),
            input_schema: input_schema.into(),
            allowed_callers: None,
            cache_control: Nullable::Unset,
            defer_loading: None,
            description: None,
            eager_input_streaming: Nullable::Unset,
            input_examples: None,
            strict: None,
            rest: Rest::NONE,
        }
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

    /// Description of what this tool does.
    ///
    /// See the [`description`](field@Self::description) field for details.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.description = value.into_option();
        self
    }

    /// Enable eager input streaming for this tool. When true, tool input parameters will be streamed
    /// incrementally as they are generated, and types will be inferred on-the-fly rather than buffering
    /// the full JSON output. When false, streaming is disabled for this tool even if the fine-grained-tool-streaming
    /// beta is active. When null (default), uses the default behavior based on beta headers.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn eager_input_streaming(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.eager_input_streaming = value.into();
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

/// A builder for [`Tool`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `name`
/// - `input_schema`
#[must_use]
pub struct ToolBuilder<_S>(Tool, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum name {}

    #[derive(Debug)]
    pub enum input_schema {}

    impl Tool {
        /// Creates a builder that sets each field by name.
        /// [`build`](ToolBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> ToolBuilder<(Unset<name>, Unset<input_schema>)> {
            let blank = Self {
                input_schema: Wire::empty(),
                name: Wire::empty(),
                allowed_callers: Wire::empty(),
                cache_control: Wire::empty(),
                defer_loading: Wire::empty(),
                description: Wire::empty(),
                eager_input_streaming: Wire::empty(),
                input_examples: Wire::empty(),
                strict: Wire::empty(),
                rest: Rest::NONE,
            };
            ToolBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> ToolBuilder<(_S1, _S2)> {
    /// [JSON schema](https://json-schema.org/draft/2020-12) for this tool's input.
    #[inline]
    pub fn input_schema(mut self, value: impl Into<ToolInputSchema>) -> ToolBuilder<(_S1, Set)> {
        self.0.input_schema = value.into();
        ToolBuilder(self.0, PhantomData)
    }

    /// Name of the tool.
    #[inline]
    pub fn name(mut self, value: impl Into<String>) -> ToolBuilder<(Set, _S2)> {
        self.0.name = value.into();
        ToolBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> Tool
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> ToolBuilder<_S> {
    /// Sets [`allowed_callers`](field@Tool::allowed_callers).
    #[inline]
    pub fn allowed_callers(mut self, value: impl crate::IntoOption<Vec<AllowedCaller>>) -> Self {
        self.0 = self.0.allowed_callers(value);
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[inline]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.0 = self.0.defer_loading(value);
        self
    }

    /// Description of what this tool does.
    #[inline]
    pub fn description(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.description(value);
        self
    }

    /// Enable eager input streaming for this tool. When true, tool input parameters will be streamed
    /// incrementally as they are generated, and types will be inferred on-the-fly rather than buffering
    /// the full JSON output. When false, streaming is disabled for this tool even if the fine-grained-tool-streaming
    /// beta is active. When null (default), uses the default behavior based on beta headers.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn eager_input_streaming(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.0 = self.0.eager_input_streaming(value);
        self
    }

    /// Sets [`input_examples`](field@Tool::input_examples).
    #[inline]
    pub fn input_examples(mut self, value: impl crate::IntoOption<Vec<Value>>) -> Self {
        self.0 = self.0.input_examples(value);
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[inline]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.0 = self.0.strict(value);
        self
    }

    /// Sets a field by its JSON name, as [`Tool::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for ToolBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ToolBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ToolBuilder").field(&self.0).finish()
    }
}

/// [JSON schema](https://json-schema.org/draft/2020-12) for this tool's input.
///
/// This defines the shape of the `input` that your tool accepts and that the model will produce.
///
/// On the wire: a JSON object with `"type": "object"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "object")]
#[non_exhaustive]
pub struct ToolInputSchema {
    /// The `properties` field.
    pub properties: Nullable<Value>,
    /// The `required` field.
    pub required: Nullable<Vec<String>>,
    pub(crate) rest: Rest,
}

impl ToolInputSchema {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`properties`](field@Self::properties).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn properties(mut self, value: impl crate::IntoNullable<Value>) -> Self {
        self.properties = value.into();
        self
    }

    /// Sets [`required`](field@Self::required).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn required(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.required = value.into();
        self
    }

    /// Accepts any JSON as the schema and keeps all of its keys. Nothing is checked: a field that
    /// does not fit reads as empty, and is sent as given until it is set. A missing `type` is sent as
    /// `object`. JSON that is not an object becomes the value of `type`: `5` is sent as `{"type": 5}`.
    #[inline]
    #[must_use]
    pub fn from_raw(schema: Value) -> Self {
        let mut keys = match schema {
            Value::Object(keys) => keys,
            other => serde_json::Map::from_iter([("type".to_owned(), other)]),
        };
        keys.entry("type").or_insert_with(|| "object".into());
        crate::wire::from_value(keys.into())
    }
}

impl TryFrom<Value> for ToolInputSchema {
    type Error = crate::error::ParseJsonError;

    /// Fails unless the JSON is an object whose keys fit the fields of this type. It does not
    /// check that the schema is valid, and keeps other keys. A missing `type` is sent as `object`,
    /// and another `type` fails. To accept any JSON, use [`from_raw`](Self::from_raw).
    fn try_from(mut schema: Value) -> Result<Self, crate::error::ParseJsonError> {
        if let Some(keys) = schema.as_object_mut() {
            keys.entry("type").or_insert_with(|| "object".into());
        }
        crate::wire::try_from_value(&schema)
    }
}

/// Carried by the [`ToolUnion::Bash20250124`] and [`MessageCountTokensTool::Bash20250124`] variants.
///
/// On the wire: a JSON object with `"type": "bash_20250124"` and `"name": "bash"`.
///
/// [`ToolUnion::Bash20250124`]: variant@crate::types::messages::ToolUnion::Bash20250124
/// [`MessageCountTokensTool::Bash20250124`]: variant@crate::types::messages::MessageCountTokensTool::Bash20250124
#[derive(Clone, Default, Object)]
#[wire(request, tag = "bash_20250124", constant("name" = "bash"))]
#[non_exhaustive]
pub struct ToolBash20250124 {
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

impl ToolBash20250124 {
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

/// A tool made available in `messages` takes a name that an available tool of another kind, or of another
/// MCP server, already holds.
///
/// On the wire: a JSON object with `"error_code": "tool_name_conflict"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "tool_name_conflict"))]
#[non_exhaustive]
pub struct ToolNameConflictErrorDetails {
    pub(crate) rest: Rest,
}

impl ToolNameConflictErrorDetails {
    /// Returns the `error_code` field. It is normally `tool_name_conflict`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The element type of the [`ToolSearchToolSearchResultBlock::tool_references`] field.
///
/// On the wire: a JSON object with `"type": "tool_reference"`.
///
/// [`ToolSearchToolSearchResultBlock::tool_references`]: field@crate::types::messages::ToolSearchToolSearchResultBlock::tool_references
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_reference")]
#[non_exhaustive]
pub struct ToolReferenceBlock {
    /// The `tool_name` field.
    pub tool_name: String,
    pub(crate) rest: Rest,
}

/// Tool reference block that can be included in tool_result content.
///
/// On the wire: a JSON object with `"type": "tool_reference"`.
#[derive(Clone, Object)]
#[wire(request, tag = "tool_reference")]
#[non_exhaustive]
pub struct ToolReferenceBlockParam {
    /// The `tool_name` field.
    pub tool_name: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    pub(crate) rest: Rest,
}

impl ToolReferenceBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tool_name: impl Into<String>) -> Self {
        Self {
            tool_name: tool_name.into(),
            cache_control: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<ToolReferenceBlock> for ToolReferenceBlockParam {
    #[inline]
    fn from(value: ToolReferenceBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            tool_name: value.tool_name,
            cache_control: Nullable::Unset,
            rest: value.rest.convert(ToolReferenceBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// A tool change or MCP tool listing references a tool or MCP server that is not defined at that position
/// in the conversation.
///
/// On the wire: a JSON object with `"error_code": "tool_reference_unresolved"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "tool_reference_unresolved"))]
#[non_exhaustive]
pub struct ToolReferenceUnresolvedErrorDetails {
    pub(crate) rest: Rest,
}

impl ToolReferenceUnresolvedErrorDetails {
    /// Returns the `error_code` field. It is normally `tool_reference_unresolved`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}
