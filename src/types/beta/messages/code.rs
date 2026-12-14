// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The element type of the [`BetaCodeExecutionResultBlock::content`] and [`BetaEncryptedCodeExecutionResultBlock::content`] fields.
///
/// On the wire: a JSON object with `"type": "code_execution_output"`.
///
/// [`BetaCodeExecutionResultBlock::content`]: field@crate::types::beta::messages::BetaCodeExecutionResultBlock::content
/// [`BetaEncryptedCodeExecutionResultBlock::content`]: field@crate::types::beta::messages::BetaEncryptedCodeExecutionResultBlock::content
#[derive(Clone, Object)]
#[wire(reply, tag = "code_execution_output")]
#[non_exhaustive]
pub struct BetaCodeExecutionOutputBlock {
    /// The `file_id` field.
    pub file_id: String,
    pub(crate) rest: Rest,
}

/// The element type of the [`BetaCodeExecutionResultBlockParam::content`] and [`BetaEncryptedCodeExecutionResultBlockParam::content`] fields.
///
/// On the wire: a JSON object with `"type": "code_execution_output"`.
///
/// [`BetaCodeExecutionResultBlockParam::content`]: field@crate::types::beta::messages::BetaCodeExecutionResultBlockParam::content
/// [`BetaEncryptedCodeExecutionResultBlockParam::content`]: field@crate::types::beta::messages::BetaEncryptedCodeExecutionResultBlockParam::content
#[derive(Clone, Object)]
#[wire(request, tag = "code_execution_output")]
#[non_exhaustive]
pub struct BetaCodeExecutionOutputBlockParam {
    /// The `file_id` field.
    pub file_id: String,
    pub(crate) rest: Rest,
}

impl BetaCodeExecutionOutputBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaCodeExecutionOutputBlock> for BetaCodeExecutionOutputBlockParam {
    #[inline]
    fn from(value: BetaCodeExecutionOutputBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            file_id: value.file_id,
            rest: value
                .rest
                .convert(BetaCodeExecutionOutputBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`BetaCodeExecutionToolResultBlockContent::Result`] variant.
///
/// On the wire: a JSON object with `"type": "code_execution_result"`.
///
/// [`BetaCodeExecutionToolResultBlockContent::Result`]: variant@crate::types::beta::messages::BetaCodeExecutionToolResultBlockContent::Result
#[derive(Clone, Object)]
#[wire(reply, tag = "code_execution_result")]
#[non_exhaustive]
pub struct BetaCodeExecutionResultBlock {
    /// The `content` field.
    #[wire(lazy)]
    pub content: Vec<BetaCodeExecutionOutputBlock>,
    /// The `return_code` field.
    pub return_code: i64,
    /// The `stderr` field.
    pub stderr: String,
    /// The `stdout` field.
    pub stdout: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaCodeExecutionToolResultBlockParamContent::Result`] variant.
///
/// On the wire: a JSON object with `"type": "code_execution_result"`.
///
/// [`BetaCodeExecutionToolResultBlockParamContent::Result`]: variant@crate::types::beta::messages::BetaCodeExecutionToolResultBlockParamContent::Result
#[derive(Clone, Object)]
#[wire(request, tag = "code_execution_result")]
#[non_exhaustive]
pub struct BetaCodeExecutionResultBlockParam {
    /// The `content` field.
    pub content: Vec<BetaCodeExecutionOutputBlockParam>,
    /// The `return_code` field.
    pub return_code: i64,
    /// The `stderr` field.
    pub stderr: String,
    /// The `stdout` field.
    pub stdout: String,
    pub(crate) rest: Rest,
}

impl BetaCodeExecutionResultBlockParam {
    /// Appends to [`content`](field@Self::content).
    #[must_use]
    pub fn add_content(mut self, value: impl Into<BetaCodeExecutionOutputBlockParam>) -> Self {
        self.content.push(value.into());
        self
    }
}

/// A builder for [`BetaCodeExecutionResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `return_code`
/// - `stderr`
/// - `stdout`
#[must_use]
pub struct BetaCodeExecutionResultBlockParamBuilder<_S>(
    BetaCodeExecutionResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum return_code {}

    #[derive(Debug)]
    pub enum stderr {}

    #[derive(Debug)]
    pub enum stdout {}

    impl BetaCodeExecutionResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaCodeExecutionResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaCodeExecutionResultBlockParamBuilder<(
            Unset<content>,
            Unset<return_code>,
            Unset<stderr>,
            Unset<stdout>,
        )> {
            let blank = Self {
                content: Wire::empty(),
                return_code: Wire::empty(),
                stderr: Wire::empty(),
                stdout: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaCodeExecutionResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4> BetaCodeExecutionResultBlockParamBuilder<(_S1, _S2, _S3, _S4)> {
    /// Sets [`content`](field@BetaCodeExecutionResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl IntoIterator<Item = BetaCodeExecutionOutputBlockParam>,
    ) -> BetaCodeExecutionResultBlockParamBuilder<(Set, _S2, _S3, _S4)> {
        self.0.content = value.into_iter().collect();
        BetaCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`return_code`](field@BetaCodeExecutionResultBlockParam::return_code).
    #[inline]
    pub fn return_code(
        mut self,
        value: i64,
    ) -> BetaCodeExecutionResultBlockParamBuilder<(_S1, Set, _S3, _S4)> {
        self.0.return_code = value;
        BetaCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`stderr`](field@BetaCodeExecutionResultBlockParam::stderr).
    #[inline]
    pub fn stderr(
        mut self,
        value: impl Into<String>,
    ) -> BetaCodeExecutionResultBlockParamBuilder<(_S1, _S2, Set, _S4)> {
        self.0.stderr = value.into();
        BetaCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`stdout`](field@BetaCodeExecutionResultBlockParam::stdout).
    #[inline]
    pub fn stdout(
        mut self,
        value: impl Into<String>,
    ) -> BetaCodeExecutionResultBlockParamBuilder<(_S1, _S2, _S3, Set)> {
        self.0.stdout = value.into();
        BetaCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaCodeExecutionResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
    {
        self.0
    }
}

impl<_S> BetaCodeExecutionResultBlockParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaCodeExecutionResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaCodeExecutionResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaCodeExecutionResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaCodeExecutionResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaCodeExecutionResultBlock> for BetaCodeExecutionResultBlockParam {
    #[inline]
    fn from(value: BetaCodeExecutionResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content.into_iter().map(Into::into).collect(),
            return_code: value.return_code,
            stderr: value.stderr,
            stdout: value.stdout,
            rest: value
                .rest
                .convert(BetaCodeExecutionResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`BetaToolUnion::CodeExecution20250522`], [`MessageCountTokensTool::CodeExecution20250522`],
/// and [`BetaResponseToolUnion::CodeExecution20250522`] variants.
///
/// On the wire: a JSON object with `"type": "code_execution_20250522"` and `"name": "code_execution"`.
///
/// [`BetaToolUnion::CodeExecution20250522`]: variant@crate::types::beta::messages::BetaToolUnion::CodeExecution20250522
/// [`BetaResponseToolUnion::CodeExecution20250522`]: variant@crate::types::beta::messages::BetaResponseToolUnion::CodeExecution20250522
/// [`MessageCountTokensTool::CodeExecution20250522`]: variant@crate::types::beta::messages::MessageCountTokensTool::CodeExecution20250522
#[derive(Clone, Default, Object)]
#[wire(both, tag = "code_execution_20250522", constant("name" = "code_execution"))]
#[non_exhaustive]
pub struct BetaCodeExecutionTool20250522 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaCodeExecutionTool20250522 {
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

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Returns the `name` field. It is normally `code_execution`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Carried by the [`BetaToolUnion::CodeExecution20250825`], [`MessageCountTokensTool::CodeExecution20250825`],
/// and [`BetaResponseToolUnion::CodeExecution20250825`] variants.
///
/// On the wire: a JSON object with `"type": "code_execution_20250825"` and `"name": "code_execution"`.
///
/// [`BetaToolUnion::CodeExecution20250825`]: variant@crate::types::beta::messages::BetaToolUnion::CodeExecution20250825
/// [`BetaResponseToolUnion::CodeExecution20250825`]: variant@crate::types::beta::messages::BetaResponseToolUnion::CodeExecution20250825
/// [`MessageCountTokensTool::CodeExecution20250825`]: variant@crate::types::beta::messages::MessageCountTokensTool::CodeExecution20250825
#[derive(Clone, Default, Object)]
#[wire(both, tag = "code_execution_20250825", constant("name" = "code_execution"))]
#[non_exhaustive]
pub struct BetaCodeExecutionTool20250825 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaCodeExecutionTool20250825 {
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

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Returns the `name` field. It is normally `code_execution`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// A `tools` entry for the code execution tool, version `code_execution_20260120`. It adds REPL state
/// persistence to version `code_execution_20250825`.
///
/// REPL state persistence applies with programmatic tool calling. With it, the Python interpreter state,
/// such as variable bindings, persists across requests that reuse the container.
///
/// See the [code execution tool guide](https://platform.claude.com/docs/en/agents-and-tools/tool-use/code-execution-tool#tool-versions)
/// to learn what each tool version adds.
///
/// On the wire: a JSON object with `"type": "code_execution_20260120"` and `"name": "code_execution"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "code_execution_20260120", constant("name" = "code_execution"))]
#[non_exhaustive]
pub struct BetaCodeExecutionTool20260120 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaCodeExecutionTool20260120 {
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

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Returns the `name` field. It is normally `code_execution`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Code execution tool with REPL state persistence.
///
/// On the wire: a JSON object with `"type": "code_execution_20260521"` and `"name": "code_execution"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "code_execution_20260521", constant("name" = "code_execution"))]
#[non_exhaustive]
pub struct BetaCodeExecutionTool20260521 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaCodeExecutionTool20260521 {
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

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Returns the `name` field. It is normally `code_execution`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Carried by the [`BetaContentBlock::CodeExecutionToolResult`] and [`BetaContentBlockStartEventContentBlock::CodeExecutionToolResult`] variants.
///
/// On the wire: a JSON object with `"type": "code_execution_tool_result"`.
///
/// [`BetaContentBlock::CodeExecutionToolResult`]: variant@crate::types::beta::messages::BetaContentBlock::CodeExecutionToolResult
/// [`BetaContentBlockStartEventContentBlock::CodeExecutionToolResult`]: variant@crate::types::beta::messages::BetaContentBlockStartEventContentBlock::CodeExecutionToolResult
#[derive(Clone, Object)]
#[wire(reply, tag = "code_execution_tool_result")]
#[non_exhaustive]
pub struct BetaCodeExecutionToolResultBlock {
    /// The `content` field.
    #[wire(lazy)]
    pub content: BetaCodeExecutionToolResultBlockContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaCodeExecutionToolResultBlock::content`] field.
///
/// [`BetaCodeExecutionToolResultBlock::content`]: field@crate::types::beta::messages::BetaCodeExecutionToolResultBlock::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum BetaCodeExecutionToolResultBlockContent {
    /// A JSON object with `"type": "code_execution_tool_result_error"`.
    Error(BetaCodeExecutionToolResultErrorObject),
    /// A JSON object with `"type": "code_execution_result"`.
    Result(BetaCodeExecutionResultBlock),
    /// The output and exit code of Python code that Claude ran with the code execution tool, with standard
    /// output in encrypted form.
    EncryptedCodeExecutionResult(BetaEncryptedCodeExecutionResultBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaCodeExecutionToolResultBlockContent {
    /// Returns the `type` of the variant, or `""` if it has none (for example, if the value is not
    /// a JSON object). For `Unknown`, returns the `type` field of the JSON.
    #[must_use]
    #[inline]
    pub fn kind(&self) -> &str {
        match self {
            Self::Error(_) => "code_execution_tool_result_error",
            Self::Result(_) => "code_execution_result",
            Self::EncryptedCodeExecutionResult(_) => "encrypted_code_execution_result",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `content` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    #[must_use]
    #[inline]
    pub fn content(&self) -> Option<Cow<'_, [BetaCodeExecutionOutputBlock]>> {
        match self {
            Self::Result(value) => Some(Cow::Borrowed(&value.content)),
            Self::EncryptedCodeExecutionResult(value) => Some(Cow::Borrowed(&value.content)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["content"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `return_code` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn return_code(&self) -> Option<i64> {
        match self {
            Self::Result(value) => Some(value.return_code),
            Self::EncryptedCodeExecutionResult(value) => Some(value.return_code),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["return_code"]),
            _ => None,
        }
    }

    /// Returns the variant's `stderr` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn stderr(&self) -> Option<&str> {
        match self {
            Self::Result(value) => Some(value.stderr.as_str()),
            Self::EncryptedCodeExecutionResult(value) => Some(value.stderr.as_str()),
            Self::Unknown(value) => value.as_json()["stderr"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaCodeExecutionToolResultErrorObject> for BetaCodeExecutionToolResultBlockContent {
    #[inline]
    fn from(value: BetaCodeExecutionToolResultErrorObject) -> Self {
        Self::Error(value)
    }
}

impl From<BetaCodeExecutionResultBlock> for BetaCodeExecutionToolResultBlockContent {
    #[inline]
    fn from(value: BetaCodeExecutionResultBlock) -> Self {
        Self::Result(value)
    }
}

impl From<BetaEncryptedCodeExecutionResultBlock> for BetaCodeExecutionToolResultBlockContent {
    #[inline]
    fn from(value: BetaEncryptedCodeExecutionResultBlock) -> Self {
        Self::EncryptedCodeExecutionResult(value)
    }
}

/// Carried by the [`BetaContentBlockParam::CodeExecutionToolResult`] variant.
///
/// On the wire: a JSON object with `"type": "code_execution_tool_result"`.
///
/// [`BetaContentBlockParam::CodeExecutionToolResult`]: variant@crate::types::beta::messages::BetaContentBlockParam::CodeExecutionToolResult
#[derive(Clone, Object)]
#[wire(request, tag = "code_execution_tool_result")]
#[non_exhaustive]
pub struct BetaCodeExecutionToolResultBlockParam {
    /// The `content` field.
    pub content: BetaCodeExecutionToolResultBlockParamContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    pub(crate) rest: Rest,
}

impl BetaCodeExecutionToolResultBlockParam {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }
}

/// A builder for [`BetaCodeExecutionToolResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `tool_use_id`
#[must_use]
pub struct BetaCodeExecutionToolResultBlockParamBuilder<_S>(
    BetaCodeExecutionToolResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum tool_use_id {}

    impl BetaCodeExecutionToolResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaCodeExecutionToolResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaCodeExecutionToolResultBlockParamBuilder<(Unset<content>, Unset<tool_use_id>)>
        {
            let blank = Self {
                content: Wire::empty(),
                tool_use_id: Wire::empty(),
                cache_control: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaCodeExecutionToolResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaCodeExecutionToolResultBlockParamBuilder<(_S1, _S2)> {
    /// Sets [`content`](field@BetaCodeExecutionToolResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl Into<BetaCodeExecutionToolResultBlockParamContent>,
    ) -> BetaCodeExecutionToolResultBlockParamBuilder<(Set, _S2)> {
        self.0.content = value.into();
        BetaCodeExecutionToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`tool_use_id`](field@BetaCodeExecutionToolResultBlockParam::tool_use_id).
    #[inline]
    pub fn tool_use_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaCodeExecutionToolResultBlockParamBuilder<(_S1, Set)> {
        self.0.tool_use_id = value.into();
        BetaCodeExecutionToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaCodeExecutionToolResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaCodeExecutionToolResultBlockParamBuilder<_S> {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaCodeExecutionToolResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaCodeExecutionToolResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaCodeExecutionToolResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaCodeExecutionToolResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaCodeExecutionToolResultBlock> for BetaCodeExecutionToolResultBlockParam {
    #[inline]
    fn from(value: BetaCodeExecutionToolResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content.into(),
            tool_use_id: value.tool_use_id,
            cache_control: Nullable::Unset,
            rest: value
                .rest
                .convert(BetaCodeExecutionToolResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`BetaCodeExecutionToolResultBlockParam::content`] field.
///
/// [`BetaCodeExecutionToolResultBlockParam::content`]: field@crate::types::beta::messages::BetaCodeExecutionToolResultBlockParam::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaCodeExecutionToolResultBlockParamContent {
    /// A JSON object with `"type": "code_execution_tool_result_error"`.
    Error(BetaCodeExecutionToolResultErrorParam),
    /// A JSON object with `"type": "code_execution_result"`.
    Result(BetaCodeExecutionResultBlockParam),
    /// The output and exit code of Python code that Claude ran with the code execution tool, with standard
    /// output in encrypted form, sent back in a later request.
    EncryptedCodeExecutionResult(BetaEncryptedCodeExecutionResultBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaCodeExecutionToolResultBlockParamContent {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant, or `""` if it has none (for example, if the value is not
    /// a JSON object). For `Unknown`, returns the `type` field of the JSON.
    #[must_use]
    #[inline]
    pub fn kind(&self) -> &str {
        match self {
            Self::Error(_) => "code_execution_tool_result_error",
            Self::Result(_) => "code_execution_result",
            Self::EncryptedCodeExecutionResult(_) => "encrypted_code_execution_result",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `content` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    #[must_use]
    #[inline]
    pub fn content(&self) -> Option<Cow<'_, [BetaCodeExecutionOutputBlockParam]>> {
        match self {
            Self::Result(value) => Some(Cow::Borrowed(&value.content)),
            Self::EncryptedCodeExecutionResult(value) => Some(Cow::Borrowed(&value.content)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["content"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `return_code` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn return_code(&self) -> Option<i64> {
        match self {
            Self::Result(value) => Some(value.return_code),
            Self::EncryptedCodeExecutionResult(value) => Some(value.return_code),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["return_code"]),
            _ => None,
        }
    }

    /// Returns the variant's `stderr` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn stderr(&self) -> Option<&str> {
        match self {
            Self::Result(value) => Some(value.stderr.as_str()),
            Self::EncryptedCodeExecutionResult(value) => Some(value.stderr.as_str()),
            Self::Unknown(value) => value.as_json()["stderr"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaCodeExecutionToolResultErrorParam> for BetaCodeExecutionToolResultBlockParamContent {
    #[inline]
    fn from(value: BetaCodeExecutionToolResultErrorParam) -> Self {
        Self::Error(value)
    }
}

impl From<BetaCodeExecutionResultBlockParam> for BetaCodeExecutionToolResultBlockParamContent {
    #[inline]
    fn from(value: BetaCodeExecutionResultBlockParam) -> Self {
        Self::Result(value)
    }
}

impl From<BetaEncryptedCodeExecutionResultBlockParam>
    for BetaCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: BetaEncryptedCodeExecutionResultBlockParam) -> Self {
        Self::EncryptedCodeExecutionResult(value)
    }
}

impl TryFrom<serde_json::Value> for BetaCodeExecutionToolResultBlockParamContent {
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
impl From<BetaCodeExecutionToolResultBlockContent>
    for BetaCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: BetaCodeExecutionToolResultBlockContent) -> Self {
        match value {
            BetaCodeExecutionToolResultBlockContent::Error(value) => Self::Error(value.into()),
            BetaCodeExecutionToolResultBlockContent::Result(value) => Self::Result(value.into()),
            BetaCodeExecutionToolResultBlockContent::EncryptedCodeExecutionResult(value) => {
                Self::EncryptedCodeExecutionResult(value.into())
            }
            BetaCodeExecutionToolResultBlockContent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// The type of the [`BetaCodeExecutionToolResultErrorObject::error_code`] and [`BetaCodeExecutionToolResultErrorParam::error_code`] fields.
///
/// [`BetaCodeExecutionToolResultErrorParam::error_code`]: field@crate::types::beta::messages::BetaCodeExecutionToolResultErrorParam::error_code
/// [`BetaCodeExecutionToolResultErrorObject::error_code`]: field@crate::types::beta::messages::BetaCodeExecutionToolResultErrorObject::error_code
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaCodeExecutionToolResultErrorCode {
    /// Wire value: `invalid_tool_input`.
    InvalidToolInput,
    /// Wire value: `unavailable`.
    Unavailable,
    /// Wire value: `too_many_requests`.
    TooManyRequests,
    /// Wire value: `execution_time_exceeded`.
    ExecutionTimeExceeded,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaCodeExecutionToolResultErrorCode {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::InvalidToolInput => "invalid_tool_input",
            Self::Unavailable => "unavailable",
            Self::TooManyRequests => "too_many_requests",
            Self::ExecutionTimeExceeded => "execution_time_exceeded",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "invalid_tool_input",
            "unavailable",
            "too_many_requests",
            "execution_time_exceeded",
        ]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "invalid_tool_input" => Some(Self::InvalidToolInput),
            "unavailable" => Some(Self::Unavailable),
            "too_many_requests" => Some(Self::TooManyRequests),
            "execution_time_exceeded" => Some(Self::ExecutionTimeExceeded),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaCodeExecutionToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaCodeExecutionToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaCodeExecutionToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaCodeExecutionToolResultErrorCode {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaCodeExecutionToolResultErrorCode {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaCodeExecutionToolResultErrorCode {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaCodeExecutionToolResultBlockContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "code_execution_tool_result_error"`.
///
/// [`BetaCodeExecutionToolResultBlockContent::Error`]: variant@crate::types::beta::messages::BetaCodeExecutionToolResultBlockContent::Error
#[derive(Clone, Object)]
#[wire(reply, tag = "code_execution_tool_result_error")]
#[non_exhaustive]
pub struct BetaCodeExecutionToolResultErrorObject {
    /// The `error_code` field.
    pub error_code: BetaCodeExecutionToolResultErrorCode,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaCodeExecutionToolResultBlockParamContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "code_execution_tool_result_error"`.
///
/// [`BetaCodeExecutionToolResultBlockParamContent::Error`]: variant@crate::types::beta::messages::BetaCodeExecutionToolResultBlockParamContent::Error
#[derive(Clone, Object)]
#[wire(request, tag = "code_execution_tool_result_error")]
#[non_exhaustive]
pub struct BetaCodeExecutionToolResultErrorParam {
    /// The `error_code` field.
    pub error_code: BetaCodeExecutionToolResultErrorCode,
    pub(crate) rest: Rest,
}

impl BetaCodeExecutionToolResultErrorParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(error_code: impl Into<BetaCodeExecutionToolResultErrorCode>) -> Self {
        Self {
            error_code: error_code.into(),
            rest: Rest::NONE,
        }
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaCodeExecutionToolResultErrorObject> for BetaCodeExecutionToolResultErrorParam {
    #[inline]
    fn from(value: BetaCodeExecutionToolResultErrorObject) -> Self {
        crate::wire::promote_unknown_fields(Self {
            error_code: value.error_code,
            rest: value
                .rest
                .convert(BetaCodeExecutionToolResultErrorObject::SHAPE, Self::SHAPE),
        })
    }
}
