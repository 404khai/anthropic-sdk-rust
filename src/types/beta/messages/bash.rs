// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The element type of the [`BetaBashCodeExecutionResultBlock::content`] field.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_output"`.
///
/// [`BetaBashCodeExecutionResultBlock::content`]: field@crate::types::beta::messages::BetaBashCodeExecutionResultBlock::content
#[derive(Clone, Object)]
#[wire(reply, tag = "bash_code_execution_output")]
#[non_exhaustive]
pub struct BetaBashCodeExecutionOutputBlock {
    /// The `file_id` field.
    pub file_id: String,
    pub(crate) rest: Rest,
}

/// The element type of the [`BetaBashCodeExecutionResultBlockParam::content`] field.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_output"`.
///
/// [`BetaBashCodeExecutionResultBlockParam::content`]: field@crate::types::beta::messages::BetaBashCodeExecutionResultBlockParam::content
#[derive(Clone, Object)]
#[wire(request, tag = "bash_code_execution_output")]
#[non_exhaustive]
pub struct BetaBashCodeExecutionOutputBlockParam {
    /// The `file_id` field.
    pub file_id: String,
    pub(crate) rest: Rest,
}

impl BetaBashCodeExecutionOutputBlockParam {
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
impl From<BetaBashCodeExecutionOutputBlock> for BetaBashCodeExecutionOutputBlockParam {
    #[inline]
    fn from(value: BetaBashCodeExecutionOutputBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            file_id: value.file_id,
            rest: value
                .rest
                .convert(BetaBashCodeExecutionOutputBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`BetaBashCodeExecutionToolResultBlockContent::Result`] variant.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_result"`.
///
/// [`BetaBashCodeExecutionToolResultBlockContent::Result`]: variant@crate::types::beta::messages::BetaBashCodeExecutionToolResultBlockContent::Result
#[derive(Clone, Object)]
#[wire(reply, tag = "bash_code_execution_result")]
#[non_exhaustive]
pub struct BetaBashCodeExecutionResultBlock {
    /// The `content` field.
    #[wire(lazy)]
    pub content: Vec<BetaBashCodeExecutionOutputBlock>,
    /// The `return_code` field.
    pub return_code: i64,
    /// The `stderr` field.
    pub stderr: String,
    /// The `stdout` field.
    pub stdout: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBashCodeExecutionToolResultBlockParamContent::Result`] variant.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_result"`.
///
/// [`BetaBashCodeExecutionToolResultBlockParamContent::Result`]: variant@crate::types::beta::messages::BetaBashCodeExecutionToolResultBlockParamContent::Result
#[derive(Clone, Object)]
#[wire(request, tag = "bash_code_execution_result")]
#[non_exhaustive]
pub struct BetaBashCodeExecutionResultBlockParam {
    /// The `content` field.
    pub content: Vec<BetaBashCodeExecutionOutputBlockParam>,
    /// The `return_code` field.
    pub return_code: i64,
    /// The `stderr` field.
    pub stderr: String,
    /// The `stdout` field.
    pub stdout: String,
    pub(crate) rest: Rest,
}

impl BetaBashCodeExecutionResultBlockParam {
    /// Appends to [`content`](field@Self::content).
    #[must_use]
    pub fn add_content(mut self, value: impl Into<BetaBashCodeExecutionOutputBlockParam>) -> Self {
        self.content.push(value.into());
        self
    }
}

/// A builder for [`BetaBashCodeExecutionResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `return_code`
/// - `stderr`
/// - `stdout`
#[must_use]
pub struct BetaBashCodeExecutionResultBlockParamBuilder<_S>(
    BetaBashCodeExecutionResultBlockParam,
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

    impl BetaBashCodeExecutionResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaBashCodeExecutionResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaBashCodeExecutionResultBlockParamBuilder<(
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
            BetaBashCodeExecutionResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4> BetaBashCodeExecutionResultBlockParamBuilder<(_S1, _S2, _S3, _S4)> {
    /// Sets [`content`](field@BetaBashCodeExecutionResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl IntoIterator<Item = BetaBashCodeExecutionOutputBlockParam>,
    ) -> BetaBashCodeExecutionResultBlockParamBuilder<(Set, _S2, _S3, _S4)> {
        self.0.content = value.into_iter().collect();
        BetaBashCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`return_code`](field@BetaBashCodeExecutionResultBlockParam::return_code).
    #[inline]
    pub fn return_code(
        mut self,
        value: i64,
    ) -> BetaBashCodeExecutionResultBlockParamBuilder<(_S1, Set, _S3, _S4)> {
        self.0.return_code = value;
        BetaBashCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`stderr`](field@BetaBashCodeExecutionResultBlockParam::stderr).
    #[inline]
    pub fn stderr(
        mut self,
        value: impl Into<String>,
    ) -> BetaBashCodeExecutionResultBlockParamBuilder<(_S1, _S2, Set, _S4)> {
        self.0.stderr = value.into();
        BetaBashCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`stdout`](field@BetaBashCodeExecutionResultBlockParam::stdout).
    #[inline]
    pub fn stdout(
        mut self,
        value: impl Into<String>,
    ) -> BetaBashCodeExecutionResultBlockParamBuilder<(_S1, _S2, _S3, Set)> {
        self.0.stdout = value.into();
        BetaBashCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaBashCodeExecutionResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
    {
        self.0
    }
}

impl<_S> BetaBashCodeExecutionResultBlockParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaBashCodeExecutionResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaBashCodeExecutionResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaBashCodeExecutionResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaBashCodeExecutionResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaBashCodeExecutionResultBlock> for BetaBashCodeExecutionResultBlockParam {
    #[inline]
    fn from(value: BetaBashCodeExecutionResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content.into_iter().map(Into::into).collect(),
            return_code: value.return_code,
            stderr: value.stderr,
            stdout: value.stdout,
            rest: value
                .rest
                .convert(BetaBashCodeExecutionResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`BetaContentBlock::BashCodeExecutionToolResult`] and [`BetaContentBlockStartEventContentBlock::BashCodeExecutionToolResult`] variants.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_tool_result"`.
///
/// [`BetaContentBlock::BashCodeExecutionToolResult`]: variant@crate::types::beta::messages::BetaContentBlock::BashCodeExecutionToolResult
/// [`BetaContentBlockStartEventContentBlock::BashCodeExecutionToolResult`]: variant@crate::types::beta::messages::BetaContentBlockStartEventContentBlock::BashCodeExecutionToolResult
#[derive(Clone, Object)]
#[wire(reply, tag = "bash_code_execution_tool_result")]
#[non_exhaustive]
pub struct BetaBashCodeExecutionToolResultBlock {
    /// The `content` field.
    #[wire(lazy)]
    pub content: BetaBashCodeExecutionToolResultBlockContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaBashCodeExecutionToolResultBlock::content`] field.
///
/// [`BetaBashCodeExecutionToolResultBlock::content`]: field@crate::types::beta::messages::BetaBashCodeExecutionToolResultBlock::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum BetaBashCodeExecutionToolResultBlockContent {
    /// A JSON object with `"type": "bash_code_execution_tool_result_error"`.
    Error(BetaBashCodeExecutionToolResultErrorObject),
    /// A JSON object with `"type": "bash_code_execution_result"`.
    Result(BetaBashCodeExecutionResultBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaBashCodeExecutionToolResultBlockContent {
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

impl From<BetaBashCodeExecutionToolResultErrorObject>
    for BetaBashCodeExecutionToolResultBlockContent
{
    #[inline]
    fn from(value: BetaBashCodeExecutionToolResultErrorObject) -> Self {
        Self::Error(value)
    }
}

impl From<BetaBashCodeExecutionResultBlock> for BetaBashCodeExecutionToolResultBlockContent {
    #[inline]
    fn from(value: BetaBashCodeExecutionResultBlock) -> Self {
        Self::Result(value)
    }
}

/// Carried by the [`BetaContentBlockParam::BashCodeExecutionToolResult`] variant.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_tool_result"`.
///
/// [`BetaContentBlockParam::BashCodeExecutionToolResult`]: variant@crate::types::beta::messages::BetaContentBlockParam::BashCodeExecutionToolResult
#[derive(Clone, Object)]
#[wire(request, tag = "bash_code_execution_tool_result")]
#[non_exhaustive]
pub struct BetaBashCodeExecutionToolResultBlockParam {
    /// The `content` field.
    pub content: BetaBashCodeExecutionToolResultBlockParamContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    pub(crate) rest: Rest,
}

impl BetaBashCodeExecutionToolResultBlockParam {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }
}

/// A builder for [`BetaBashCodeExecutionToolResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `tool_use_id`
#[must_use]
pub struct BetaBashCodeExecutionToolResultBlockParamBuilder<_S>(
    BetaBashCodeExecutionToolResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum tool_use_id {}

    impl BetaBashCodeExecutionToolResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaBashCodeExecutionToolResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaBashCodeExecutionToolResultBlockParamBuilder<(Unset<content>, Unset<tool_use_id>)>
        {
            let blank = Self {
                content: Wire::empty(),
                tool_use_id: Wire::empty(),
                cache_control: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaBashCodeExecutionToolResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaBashCodeExecutionToolResultBlockParamBuilder<(_S1, _S2)> {
    /// Sets [`content`](field@BetaBashCodeExecutionToolResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl Into<BetaBashCodeExecutionToolResultBlockParamContent>,
    ) -> BetaBashCodeExecutionToolResultBlockParamBuilder<(Set, _S2)> {
        self.0.content = value.into();
        BetaBashCodeExecutionToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`tool_use_id`](field@BetaBashCodeExecutionToolResultBlockParam::tool_use_id).
    #[inline]
    pub fn tool_use_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaBashCodeExecutionToolResultBlockParamBuilder<(_S1, Set)> {
        self.0.tool_use_id = value.into();
        BetaBashCodeExecutionToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaBashCodeExecutionToolResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaBashCodeExecutionToolResultBlockParamBuilder<_S> {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaBashCodeExecutionToolResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaBashCodeExecutionToolResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaBashCodeExecutionToolResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaBashCodeExecutionToolResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaBashCodeExecutionToolResultBlock> for BetaBashCodeExecutionToolResultBlockParam {
    #[inline]
    fn from(value: BetaBashCodeExecutionToolResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content.into(),
            tool_use_id: value.tool_use_id,
            cache_control: Nullable::Unset,
            rest: value
                .rest
                .convert(BetaBashCodeExecutionToolResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`BetaBashCodeExecutionToolResultBlockParam::content`] field.
///
/// [`BetaBashCodeExecutionToolResultBlockParam::content`]: field@crate::types::beta::messages::BetaBashCodeExecutionToolResultBlockParam::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaBashCodeExecutionToolResultBlockParamContent {
    /// A JSON object with `"type": "bash_code_execution_tool_result_error"`.
    Error(BetaBashCodeExecutionToolResultErrorParam),
    /// A JSON object with `"type": "bash_code_execution_result"`.
    Result(BetaBashCodeExecutionResultBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaBashCodeExecutionToolResultBlockParamContent {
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

impl From<BetaBashCodeExecutionToolResultErrorParam>
    for BetaBashCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: BetaBashCodeExecutionToolResultErrorParam) -> Self {
        Self::Error(value)
    }
}

impl From<BetaBashCodeExecutionResultBlockParam>
    for BetaBashCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: BetaBashCodeExecutionResultBlockParam) -> Self {
        Self::Result(value)
    }
}

impl TryFrom<serde_json::Value> for BetaBashCodeExecutionToolResultBlockParamContent {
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
impl From<BetaBashCodeExecutionToolResultBlockContent>
    for BetaBashCodeExecutionToolResultBlockParamContent
{
    #[inline]
    fn from(value: BetaBashCodeExecutionToolResultBlockContent) -> Self {
        match value {
            BetaBashCodeExecutionToolResultBlockContent::Error(value) => Self::Error(value.into()),
            BetaBashCodeExecutionToolResultBlockContent::Result(value) => {
                Self::Result(value.into())
            }
            BetaBashCodeExecutionToolResultBlockContent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// The type of the [`BetaBashCodeExecutionToolResultErrorObject::error_code`] and [`BetaBashCodeExecutionToolResultErrorParam::error_code`] fields.
///
/// [`BetaBashCodeExecutionToolResultErrorParam::error_code`]: field@crate::types::beta::messages::BetaBashCodeExecutionToolResultErrorParam::error_code
/// [`BetaBashCodeExecutionToolResultErrorObject::error_code`]: field@crate::types::beta::messages::BetaBashCodeExecutionToolResultErrorObject::error_code
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaBashCodeExecutionToolResultErrorCode {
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

impl BetaBashCodeExecutionToolResultErrorCode {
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

impl TryFrom<&str> for BetaBashCodeExecutionToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaBashCodeExecutionToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaBashCodeExecutionToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaBashCodeExecutionToolResultErrorCode {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaBashCodeExecutionToolResultErrorCode {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaBashCodeExecutionToolResultErrorCode {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaBashCodeExecutionToolResultBlockContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_tool_result_error"`.
///
/// [`BetaBashCodeExecutionToolResultBlockContent::Error`]: variant@crate::types::beta::messages::BetaBashCodeExecutionToolResultBlockContent::Error
#[derive(Clone, Object)]
#[wire(reply, tag = "bash_code_execution_tool_result_error")]
#[non_exhaustive]
pub struct BetaBashCodeExecutionToolResultErrorObject {
    /// The `error_code` field.
    pub error_code: BetaBashCodeExecutionToolResultErrorCode,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaBashCodeExecutionToolResultBlockParamContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "bash_code_execution_tool_result_error"`.
///
/// [`BetaBashCodeExecutionToolResultBlockParamContent::Error`]: variant@crate::types::beta::messages::BetaBashCodeExecutionToolResultBlockParamContent::Error
#[derive(Clone, Object)]
#[wire(request, tag = "bash_code_execution_tool_result_error")]
#[non_exhaustive]
pub struct BetaBashCodeExecutionToolResultErrorParam {
    /// The `error_code` field.
    pub error_code: BetaBashCodeExecutionToolResultErrorCode,
    pub(crate) rest: Rest,
}

impl BetaBashCodeExecutionToolResultErrorParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(error_code: impl Into<BetaBashCodeExecutionToolResultErrorCode>) -> Self {
        Self {
            error_code: error_code.into(),
            rest: Rest::NONE,
        }
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaBashCodeExecutionToolResultErrorObject>
    for BetaBashCodeExecutionToolResultErrorParam
{
    #[inline]
    fn from(value: BetaBashCodeExecutionToolResultErrorObject) -> Self {
        crate::wire::promote_unknown_fields(Self {
            error_code: value.error_code,
            rest: value.rest.convert(
                BetaBashCodeExecutionToolResultErrorObject::SHAPE,
                Self::SHAPE,
            ),
        })
    }
}
