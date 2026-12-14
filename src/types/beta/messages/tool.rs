// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaToolUnion::Custom`] and [`MessageCountTokensTool::Custom`] variants.
///
/// On the wire: a JSON object with `"type": "custom"`.
///
/// [`BetaToolUnion::Custom`]: variant@crate::types::beta::messages::BetaToolUnion::Custom
/// [`MessageCountTokensTool::Custom`]: variant@crate::types::beta::messages::MessageCountTokensTool::Custom
#[derive(Clone, Object)]
#[wire(request, optional_tag = "custom")]
#[non_exhaustive]
pub struct BetaTool {
    /// [JSON schema](https://json-schema.org/draft/2020-12) for this tool's input.
    ///
    /// This defines the shape of the `input` that your tool accepts and that the model will produce.
    pub input_schema: BetaToolInputSchema,
    /// Name of the tool.
    ///
    /// This is how the tool will be called by the model and in `tool_use` blocks.
    pub name: String,
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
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

impl BetaTool {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>, input_schema: impl Into<BetaToolInputSchema>) -> Self {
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
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.allowed_callers = value.into_option();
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

/// A builder for [`BetaTool`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `name`
/// - `input_schema`
#[must_use]
pub struct BetaToolBuilder<_S>(BetaTool, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum name {}

    #[derive(Debug)]
    pub enum input_schema {}

    impl BetaTool {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaToolBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaToolBuilder<(Unset<name>, Unset<input_schema>)> {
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
            BetaToolBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaToolBuilder<(_S1, _S2)> {
    /// [JSON schema](https://json-schema.org/draft/2020-12) for this tool's input.
    #[inline]
    pub fn input_schema(
        mut self,
        value: impl Into<BetaToolInputSchema>,
    ) -> BetaToolBuilder<(_S1, Set)> {
        self.0.input_schema = value.into();
        BetaToolBuilder(self.0, PhantomData)
    }

    /// Name of the tool.
    #[inline]
    pub fn name(mut self, value: impl Into<String>) -> BetaToolBuilder<(Set, _S2)> {
        self.0.name = value.into();
        BetaToolBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaTool
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaToolBuilder<_S> {
    /// Sets [`allowed_callers`](field@BetaTool::allowed_callers).
    #[inline]
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.0 = self.0.allowed_callers(value);
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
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

    /// Sets [`input_examples`](field@BetaTool::input_examples).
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

    /// Sets a field by its JSON name, as [`BetaTool::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaToolBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaToolBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaToolBuilder").field(&self.0).finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaResponseTool> for BetaTool {
    #[inline]
    fn from(value: BetaResponseTool) -> Self {
        crate::wire::promote_unknown_fields(Self {
            input_schema: value.input_schema.into(),
            name: value.name,
            allowed_callers: value.allowed_callers,
            cache_control: Nullable::Unset,
            defer_loading: value.defer_loading,
            description: value.description,
            eager_input_streaming: Nullable::some_or_unset(value.eager_input_streaming),
            input_examples: value.input_examples,
            strict: value.strict,
            rest: value.rest.convert(BetaResponseTool::SHAPE, Self::SHAPE),
        })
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
pub struct BetaToolInputSchema {
    /// The `properties` field.
    pub properties: Nullable<Value>,
    /// The `required` field.
    pub required: Nullable<Vec<String>>,
    pub(crate) rest: Rest,
}

impl BetaToolInputSchema {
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

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaResponseToolInputSchema> for BetaToolInputSchema {
    #[inline]
    fn from(value: BetaResponseToolInputSchema) -> Self {
        crate::wire::promote_unknown_fields(Self {
            properties: Nullable::some_or_unset(value.properties),
            required: Nullable::some_or_unset(value.required),
            rest: value
                .rest
                .convert(BetaResponseToolInputSchema::SHAPE, Self::SHAPE),
        })
    }
}

impl TryFrom<Value> for BetaToolInputSchema {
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

/// Carried by the [`BetaToolUnion::Bash20241022`], [`MessageCountTokensTool::Bash20241022`], and [`BetaResponseToolUnion::Bash20241022`] variants.
///
/// On the wire: a JSON object with `"type": "bash_20241022"` and `"name": "bash"`.
///
/// [`BetaToolUnion::Bash20241022`]: variant@crate::types::beta::messages::BetaToolUnion::Bash20241022
/// [`BetaResponseToolUnion::Bash20241022`]: variant@crate::types::beta::messages::BetaResponseToolUnion::Bash20241022
/// [`MessageCountTokensTool::Bash20241022`]: variant@crate::types::beta::messages::MessageCountTokensTool::Bash20241022
#[derive(Clone, Default, Object)]
#[wire(both, tag = "bash_20241022", constant("name" = "bash"))]
#[non_exhaustive]
pub struct BetaToolBash20241022 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// The `input_examples` field.
    pub input_examples: Option<Vec<Value>>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaToolBash20241022 {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.allowed_callers = value.into_option();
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

    /// Returns the `name` field. It is normally `bash`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Carried by the [`BetaToolUnion::Bash20250124`], [`MessageCountTokensTool::Bash20250124`], and [`BetaResponseToolUnion::Bash20250124`] variants.
///
/// On the wire: a JSON object with `"type": "bash_20250124"` and `"name": "bash"`.
///
/// [`BetaToolUnion::Bash20250124`]: variant@crate::types::beta::messages::BetaToolUnion::Bash20250124
/// [`BetaResponseToolUnion::Bash20250124`]: variant@crate::types::beta::messages::BetaResponseToolUnion::Bash20250124
/// [`MessageCountTokensTool::Bash20250124`]: variant@crate::types::beta::messages::MessageCountTokensTool::Bash20250124
#[derive(Clone, Default, Object)]
#[wire(both, tag = "bash_20250124", constant("name" = "bash"))]
#[non_exhaustive]
pub struct BetaToolBash20250124 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// The `input_examples` field.
    pub input_examples: Option<Vec<Value>>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaToolBash20250124 {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaAllowedCaller>>,
    ) -> Self {
        self.allowed_callers = value.into_option();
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

    /// Returns the `name` field. It is normally `bash`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// The element type of the [`BetaToolSearchToolSearchResultBlock::tool_references`] field.
///
/// On the wire: a JSON object with `"type": "tool_reference"`.
///
/// [`BetaToolSearchToolSearchResultBlock::tool_references`]: field@crate::types::beta::messages::BetaToolSearchToolSearchResultBlock::tool_references
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_reference")]
#[non_exhaustive]
pub struct BetaToolReferenceBlock {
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
pub struct BetaToolReferenceBlockParam {
    /// The `tool_name` field.
    pub tool_name: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    pub(crate) rest: Rest,
}

impl BetaToolReferenceBlockParam {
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
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaToolReferenceBlock> for BetaToolReferenceBlockParam {
    #[inline]
    fn from(value: BetaToolReferenceBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            tool_name: value.tool_name,
            cache_control: Nullable::Unset,
            rest: value
                .rest
                .convert(BetaToolReferenceBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`BetaClearToolUses20250919EditKeep::ToolUses`] variant.
///
/// On the wire: a JSON object with `"type": "tool_uses"`.
///
/// [`BetaClearToolUses20250919EditKeep::ToolUses`]: variant@crate::types::beta::messages::BetaClearToolUses20250919EditKeep::ToolUses
#[derive(Clone, Object)]
#[wire(request, tag = "tool_uses")]
#[non_exhaustive]
pub struct BetaToolUsesKeep {
    /// The `value` field.
    pub value: i64,
    pub(crate) rest: Rest,
}

impl BetaToolUsesKeep {
    /// Creates a value from its required fields.
    #[must_use]
    #[inline]
    pub fn new(value: i64) -> Self {
        Self {
            value,
            rest: Rest::NONE,
        }
    }
}

/// Carried by the [`BetaClearToolUses20250919EditTrigger::ToolUses`] variant.
///
/// On the wire: a JSON object with `"type": "tool_uses"`.
///
/// [`BetaClearToolUses20250919EditTrigger::ToolUses`]: variant@crate::types::beta::messages::BetaClearToolUses20250919EditTrigger::ToolUses
#[derive(Clone, Object)]
#[wire(request, tag = "tool_uses")]
#[non_exhaustive]
pub struct BetaToolUsesTrigger {
    /// The `value` field.
    pub value: i64,
    pub(crate) rest: Rest,
}

impl BetaToolUsesTrigger {
    /// Creates a value from its required fields.
    #[must_use]
    #[inline]
    pub fn new(value: i64) -> Self {
        Self {
            value,
            rest: Rest::NONE,
        }
    }
}
