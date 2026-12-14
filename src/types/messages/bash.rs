// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The element type of the [`BashCodeExecutionResultBlock::content`] field.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_output"`.
///
/// [`BashCodeExecutionResultBlock::content`]: field@crate::types::messages::BashCodeExecutionResultBlock::content
#[derive(Clone, Object)]
#[wire(reply, tag = "bash_code_execution_output")]
#[non_exhaustive]
pub struct BashCodeExecutionOutputBlock {
    /// The `file_id` field.
    pub file_id: String,
    pub(crate) rest: Rest,
}

/// The element type of the [`BashCodeExecutionResultBlockParam::content`] field.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_output"`.
///
/// [`BashCodeExecutionResultBlockParam::content`]: field@crate::types::messages::BashCodeExecutionResultBlockParam::content
#[derive(Clone, Object)]
#[wire(request, tag = "bash_code_execution_output")]
#[non_exhaustive]
pub struct BashCodeExecutionOutputBlockParam {
    /// The `file_id` field.
    pub file_id: String,
    pub(crate) rest: Rest,
}

impl BashCodeExecutionOutputBlockParam {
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
impl From<BashCodeExecutionOutputBlock> for BashCodeExecutionOutputBlockParam {
    #[inline]
    fn from(value: BashCodeExecutionOutputBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            file_id: value.file_id,
            rest: value
                .rest
                .convert(BashCodeExecutionOutputBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`BashCodeExecutionToolResultBlockContent::Result`] variant.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_result"`.
///
/// [`BashCodeExecutionToolResultBlockContent::Result`]: variant@crate::types::messages::BashCodeExecutionToolResultBlockContent::Result
#[derive(Clone, Object)]
#[wire(reply, tag = "bash_code_execution_result")]
#[non_exhaustive]
pub struct BashCodeExecutionResultBlock {
    /// The `content` field.
    #[wire(lazy)]
    pub content: Vec<BashCodeExecutionOutputBlock>,
    /// The `return_code` field.
    pub return_code: i64,
    /// The `stderr` field.
    pub stderr: String,
    /// The `stdout` field.
    pub stdout: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BashCodeExecutionToolResultBlockParamContent::Result`] variant.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_result"`.
///
/// [`BashCodeExecutionToolResultBlockParamContent::Result`]: variant@crate::types::messages::BashCodeExecutionToolResultBlockParamContent::Result
#[derive(Clone, Object)]
#[wire(request, tag = "bash_code_execution_result")]
#[non_exhaustive]
pub struct BashCodeExecutionResultBlockParam {
    /// The `content` field.
    pub content: Vec<BashCodeExecutionOutputBlockParam>,
    /// The `return_code` field.
    pub return_code: i64,
    /// The `stderr` field.
    pub stderr: String,
    /// The `stdout` field.
    pub stdout: String,
    pub(crate) rest: Rest,
}

impl BashCodeExecutionResultBlockParam {
    /// Appends to [`content`](field@Self::content).
    #[must_use]
    pub fn add_content(mut self, value: impl Into<BashCodeExecutionOutputBlockParam>) -> Self {
        self.content.push(value.into());
        self
    }
}

/// A builder for [`BashCodeExecutionResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `return_code`
/// - `stderr`
/// - `stdout`
#[must_use]
pub struct BashCodeExecutionResultBlockParamBuilder<_S>(
    BashCodeExecutionResultBlockParam,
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

    impl BashCodeExecutionResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BashCodeExecutionResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BashCodeExecutionResultBlockParamBuilder<(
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
            BashCodeExecutionResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4> BashCodeExecutionResultBlockParamBuilder<(_S1, _S2, _S3, _S4)> {
    /// Sets [`content`](field@BashCodeExecutionResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl IntoIterator<Item = BashCodeExecutionOutputBlockParam>,
    ) -> BashCodeExecutionResultBlockParamBuilder<(Set, _S2, _S3, _S4)> {
        self.0.content = value.into_iter().collect();
        BashCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`return_code`](field@BashCodeExecutionResultBlockParam::return_code).
    #[inline]
    pub fn return_code(
        mut self,
        value: i64,
    ) -> BashCodeExecutionResultBlockParamBuilder<(_S1, Set, _S3, _S4)> {
        self.0.return_code = value;
        BashCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`stderr`](field@BashCodeExecutionResultBlockParam::stderr).
    #[inline]
    pub fn stderr(
        mut self,
        value: impl Into<String>,
    ) -> BashCodeExecutionResultBlockParamBuilder<(_S1, _S2, Set, _S4)> {
        self.0.stderr = value.into();
        BashCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`stdout`](field@BashCodeExecutionResultBlockParam::stdout).
    #[inline]
    pub fn stdout(
        mut self,
        value: impl Into<String>,
    ) -> BashCodeExecutionResultBlockParamBuilder<(_S1, _S2, _S3, Set)> {
        self.0.stdout = value.into();
        BashCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BashCodeExecutionResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
    {
        self.0
    }
}

impl<_S> BashCodeExecutionResultBlockParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`BashCodeExecutionResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BashCodeExecutionResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BashCodeExecutionResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BashCodeExecutionResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BashCodeExecutionResultBlock> for BashCodeExecutionResultBlockParam {
    #[inline]
    fn from(value: BashCodeExecutionResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content.into_iter().map(Into::into).collect(),
            return_code: value.return_code,
            stderr: value.stderr,
            stdout: value.stdout,
            rest: value
                .rest
                .convert(BashCodeExecutionResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`ContentBlock::BashCodeExecutionToolResult`] and [`ContentBlockStartEventContentBlock::BashCodeExecutionToolResult`] variants.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_tool_result"`.
///
/// [`ContentBlock::BashCodeExecutionToolResult`]: variant@crate::types::messages::ContentBlock::BashCodeExecutionToolResult
/// [`ContentBlockStartEventContentBlock::BashCodeExecutionToolResult`]: variant@crate::types::messages::ContentBlockStartEventContentBlock::BashCodeExecutionToolResult
#[derive(Clone, Object)]
#[wire(reply, tag = "bash_code_execution_tool_result")]
#[non_exhaustive]
pub struct BashCodeExecutionToolResultBlock {
    /// The `content` field.
    #[wire(lazy)]
    pub content: BashCodeExecutionToolResultBlockContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    pub(crate) rest: Rest,
}

/// The type of the [`BashCodeExecutionToolResultBlock::content`] field.
///
/// [`BashCodeExecutionToolResultBlock::content`]: field@crate::types::messages::BashCodeExecutionToolResultBlock::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum BashCodeExecutionToolResultBlockContent {
    /// A JSON object with `"type": "bash_code_execution_tool_result_error"`.
    Error(BashCodeExecutionToolResultErrorObject),
    /// A JSON object with `"type": "bash_code_execution_result"`.
    Result(BashCodeExecutionResultBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BashCodeExecutionToolResultBlockContent {
    /// Returns the `type` of the variant, or `""` if it has none (for example, if the value is not
    /// a JSON object). For `Unknown`, returns the `type` field of the JSON.
    #[must_use]
    #[inline]
    pub fn kind(&self) -> &str {
        match self {
            Self::Error(_) => "bash_code_execution_tool_result_error",
            Self::Result(_) => "bash_code_execution_result",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BashCodeExecutionToolResultErrorObject> for BashCodeExecutionToolResultBlockContent {
    #[inline]
    fn from(value: BashCodeExecutionToolResultErrorObject) -> Self {
        Self::Error(value)
    }
}

impl From<BashCodeExecutionResultBlock> for BashCodeExecutionToolResultBlockContent {
    #[inline]
    fn from(value: BashCodeExecutionResultBlock) -> Self {
        Self::Result(value)
    }
}

/// Carried by the [`ContentBlockParam::BashCodeExecutionToolResult`] variant.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_tool_result"`.
///
/// [`ContentBlockParam::BashCodeExecutionToolResult`]: variant@crate::types::messages::ContentBlockParam::BashCodeExecutionToolResult
#[derive(Clone, Object)]
#[wire(request, tag = "bash_code_execution_tool_result")]
#[non_exhaustive]
pub struct BashCodeExecutionToolResultBlockParam {
    /// The `content` field.
    pub content: BashCodeExecutionToolResultBlockParamContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    pub(crate) rest: Rest,
}

impl BashCodeExecutionToolResultBlockParam {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }
}

/// A builder for [`BashCodeExecutionToolResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `tool_use_id`
#[must_use]
pub struct BashCodeExecutionToolResultBlockParamBuilder<_S>(
    BashCodeExecutionToolResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum tool_use_id {}

    impl BashCodeExecutionToolResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BashCodeExecutionToolResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BashCodeExecutionToolResultBlockParamBuilder<(Unset<content>, Unset<tool_use_id>)>
        {
            let blank = Self {
                content: Wire::empty(),
                tool_use_id: Wire::empty(),
                cache_control: Wire::empty(),
                rest: Rest::NONE,
            };
            BashCodeExecutionToolResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BashCodeExecutionToolResultBlockParamBuilder<(_S1, _S2)> {
    /// Sets [`content`](field@BashCodeExecutionToolResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl Into<BashCodeExecutionToolResultBlockParamContent>,
    ) -> BashCodeExecutionToolResultBlockParamBuilder<(Set, _S2)> {
        self.0.content = value.into();
        BashCodeExecutionToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`tool_use_id`](field@BashCodeExecutionToolResultBlockParam::tool_use_id).
    #[inline]
    pub fn tool_use_id(
        mut self,
        value: impl Into<String>,
    ) -> BashCodeExecutionToolResultBlockParamBuilder<(_S1, Set)> {
        self.0.tool_use_id = value.into();
        BashCodeExecutionToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BashCodeExecutionToolResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BashCodeExecutionToolResultBlockParamBuilder<_S> {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// Sets a field by its JSON name, as [`BashCodeExecutionToolResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BashCodeExecutionToolResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BashCodeExecutionToolResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BashCodeExecutionToolResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BashCodeExecutionToolResultBlock> for BashCodeExecutionToolResultBlockParam {
    #[inline]
    fn from(value: BashCodeExecutionToolResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content.into(),
            tool_use_id: value.tool_use_id,
            cache_control: Nullable::Unset,
            rest: value
                .rest
                .convert(BashCodeExecutionToolResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`BashCodeExecutionToolResultBlockParam::content`] field.
///
/// [`BashCodeExecutionToolResultBlockParam::content`]: field@crate::types::messages::BashCodeExecutionToolResultBlockParam::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BashCodeExecutionToolResultBlockParamContent {
    /// A JSON object with `"type": "bash_code_execution_tool_result_error"`.
    Error(BashCodeExecutionToolResultErrorParam),
    /// A JSON object with `"type": "bash_code_execution_result"`.
    Result(BashCodeExecutionResultBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BashCodeExecutionToolResultBlockParamContent {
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
            Self::Error(_) => "bash_code_execution_tool_result_error",
            Self::Result(_) => "bash_code_execution_result",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BashCodeExecutionToolResultErrorParam> for BashCodeExecutionToolResultBlockParamContent {
    #[inline]
    fn from(value: BashCodeExecutionToolResultErrorParam) -> Self {
        Self::Error(value)
    }
}

impl From<BashCodeExecutionResultBlockParam> for BashCodeExecutionToolResultBlockParamContent {
    #[inline]
    fn from(value: BashCodeExecutionResultBlockParam) -> Self {
        Self::Result(value)
    }
}

impl TryFrom<serde_json::Value> for BashCodeExecutionToolResultBlockParamContent {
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
impl From<BashCodeExecutionToolResultBlockContent>
    for BashCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: BashCodeExecutionToolResultBlockContent) -> Self {
        match value {
            BashCodeExecutionToolResultBlockContent::Error(value) => Self::Error(value.into()),
            BashCodeExecutionToolResultBlockContent::Result(value) => Self::Result(value.into()),
            BashCodeExecutionToolResultBlockContent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// The type of the [`BashCodeExecutionToolResultErrorObject::error_code`] and [`BashCodeExecutionToolResultErrorParam::error_code`] fields.
///
/// [`BashCodeExecutionToolResultErrorParam::error_code`]: field@crate::types::messages::BashCodeExecutionToolResultErrorParam::error_code
/// [`BashCodeExecutionToolResultErrorObject::error_code`]: field@crate::types::messages::BashCodeExecutionToolResultErrorObject::error_code
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BashCodeExecutionToolResultErrorCode {
    /// Wire value: `invalid_tool_input`.
    InvalidToolInput,
    /// Wire value: `unavailable`.
    Unavailable,
    /// Wire value: `too_many_requests`.
    TooManyRequests,
    /// Wire value: `execution_time_exceeded`.
    ExecutionTimeExceeded,
    /// Wire value: `output_file_too_large`.
    OutputFileTooLarge,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BashCodeExecutionToolResultErrorCode {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::InvalidToolInput => "invalid_tool_input",
            Self::Unavailable => "unavailable",
            Self::TooManyRequests => "too_many_requests",
            Self::ExecutionTimeExceeded => "execution_time_exceeded",
            Self::OutputFileTooLarge => "output_file_too_large",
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
            "output_file_too_large",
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
            "output_file_too_large" => Some(Self::OutputFileTooLarge),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BashCodeExecutionToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BashCodeExecutionToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BashCodeExecutionToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BashCodeExecutionToolResultErrorCode {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BashCodeExecutionToolResultErrorCode {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BashCodeExecutionToolResultErrorCode {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BashCodeExecutionToolResultBlockContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_tool_result_error"`.
///
/// [`BashCodeExecutionToolResultBlockContent::Error`]: variant@crate::types::messages::BashCodeExecutionToolResultBlockContent::Error
#[derive(Clone, Object)]
#[wire(reply, tag = "bash_code_execution_tool_result_error")]
#[non_exhaustive]
pub struct BashCodeExecutionToolResultErrorObject {
    /// The `error_code` field.
    pub error_code: BashCodeExecutionToolResultErrorCode,
    pub(crate) rest: Rest,
}

/// Carried by the [`BashCodeExecutionToolResultBlockParamContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_tool_result_error"`.
///
/// [`BashCodeExecutionToolResultBlockParamContent::Error`]: variant@crate::types::messages::BashCodeExecutionToolResultBlockParamContent::Error
#[derive(Clone, Object)]
#[wire(request, tag = "bash_code_execution_tool_result_error")]
#[non_exhaustive]
pub struct BashCodeExecutionToolResultErrorParam {
    /// The `error_code` field.
    pub error_code: BashCodeExecutionToolResultErrorCode,
    pub(crate) rest: Rest,
}

impl BashCodeExecutionToolResultErrorParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(error_code: impl Into<BashCodeExecutionToolResultErrorCode>) -> Self {
        Self {
            error_code: error_code.into(),
            rest: Rest::NONE,
        }
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BashCodeExecutionToolResultErrorObject> for BashCodeExecutionToolResultErrorParam {
    #[inline]
    fn from(value: BashCodeExecutionToolResultErrorObject) -> Self {
        crate::wire::promote_unknown_fields(Self {
            error_code: value.error_code,
            rest: value
                .rest
                .convert(BashCodeExecutionToolResultErrorObject::SHAPE, Self::SHAPE),
        })
    }
}
