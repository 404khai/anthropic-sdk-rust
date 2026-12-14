// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Cow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{OtherValue, UnknownValue, UnknownVariant},
    wire::{Rest, Wire},
};

/// Params and responses of `client.messages().batches()`.
///
/// - [`create`](crate::resources::messages::batches::Batches::create) takes [`BatchCreateParams`](crate::types::messages::batches::BatchCreateParams) and returns [`MessageBatch`](crate::types::messages::batches::MessageBatch).
/// - [`retrieve`](crate::resources::messages::batches::Batches::retrieve) takes [`BatchRetrieveParams`](crate::types::messages::batches::BatchRetrieveParams) and returns [`MessageBatch`](crate::types::messages::batches::MessageBatch).
/// - [`list`](crate::resources::messages::batches::Batches::list) takes [`BatchListParams`](crate::types::messages::batches::BatchListParams) and returns pages of [`MessageBatch`](crate::types::messages::batches::MessageBatch).
/// - [`delete`](crate::resources::messages::batches::Batches::delete) takes [`BatchDeleteParams`](crate::types::messages::batches::BatchDeleteParams) and returns [`DeletedMessageBatch`](crate::types::messages::batches::DeletedMessageBatch).
/// - [`cancel`](crate::resources::messages::batches::Batches::cancel) takes [`BatchCancelParams`](crate::types::messages::batches::BatchCancelParams) and returns [`MessageBatch`](crate::types::messages::batches::MessageBatch).
/// - [`results`](crate::resources::messages::batches::Batches::results) takes [`BatchResultsParams`](crate::types::messages::batches::BatchResultsParams) and returns a stream of [`MessageBatchIndividualResponse`](crate::types::messages::batches::MessageBatchIndividualResponse).
pub mod batches;

mod base64;
mod bash;
mod browser;
mod browser_form;
mod browser_left;
mod browser_read;
mod browser_scroll;
mod browser_state;
mod browser_tool;
mod browser_toolset;
mod cache;
mod citation;
mod code;
mod compaction;
mod computer;
mod container;
mod content;
mod document;
mod encrypted;
mod image;
mod message;
mod message_count;
mod message_create;
mod model;
mod refusal;
mod search;
mod server;
mod skill;
mod stop;
mod system;
mod text;
mod thinking;
mod thread;
mod tool;
mod tool_choice;
mod tool_result;
mod tool_search;
mod tool_text;
mod tool_union;
mod tool_use;
mod usage;
mod web_fetch;
mod web_search;

pub use base64::*;
pub use bash::*;
pub use browser::*;
pub use browser_form::*;
pub use browser_left::*;
pub use browser_read::*;
pub use browser_scroll::*;
pub use browser_state::*;
pub use browser_tool::*;
pub use browser_toolset::*;
pub use cache::*;
pub use citation::*;
pub use code::*;
pub use compaction::*;
pub use computer::*;
pub use container::*;
pub use content::*;
pub use document::*;
pub use encrypted::*;
pub use image::*;
pub use message::*;
pub use message_count::*;
pub use message_create::*;
pub use model::*;
pub use refusal::*;
pub use search::*;
pub use server::*;
pub use skill::*;
pub use stop::*;
pub use system::*;
pub use text::*;
pub use thinking::*;
pub use thread::*;
pub use tool::*;
pub use tool_choice::*;
pub use tool_result::*;
pub use tool_search::*;
pub use tool_text::*;
pub use tool_union::*;
pub use tool_use::*;
pub use usage::*;
pub use web_fetch::*;
pub use web_search::*;

/// Specifies who can invoke a tool.
///
/// Values: direct: The model can call this tool directly. code_execution_20250825: The tool can be called
/// from the code execution environment (v1). code_execution_20260120: The tool can be called from the
/// code execution environment (v2 with persistence). code_execution_20260521: The tool can be called
/// from the code execution environment (v2 with persistence).
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum AllowedCaller {
    /// Wire value: `direct`.
    Direct,
    /// Wire value: `code_execution_20250825`.
    CodeExecution20250825,
    /// Wire value: `code_execution_20260120`.
    CodeExecution20260120,
    /// Wire value: `code_execution_20260521`.
    CodeExecution20260521,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl AllowedCaller {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Direct => "direct",
            Self::CodeExecution20250825 => "code_execution_20250825",
            Self::CodeExecution20260120 => "code_execution_20260120",
            Self::CodeExecution20260521 => "code_execution_20260521",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "direct",
            "code_execution_20250825",
            "code_execution_20260120",
            "code_execution_20260521",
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
            "direct" => Some(Self::Direct),
            "code_execution_20250825" => Some(Self::CodeExecution20250825),
            "code_execution_20260120" => Some(Self::CodeExecution20260120),
            "code_execution_20260521" => Some(Self::CodeExecution20260521),
            _ => None,
        }
    }
}

impl TryFrom<&str> for AllowedCaller {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for AllowedCaller {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for AllowedCaller {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for AllowedCaller {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for AllowedCaller {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for AllowedCaller {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`MessageParam::Assistant`] variant.
///
/// On the wire: a JSON object with `"role": "assistant"`.
///
/// [`MessageParam::Assistant`]: variant@crate::types::messages::MessageParam::Assistant
#[derive(Clone, Object)]
#[wire(request, constant("role" = "assistant"))]
#[non_exhaustive]
pub struct AssistantMessageParam {
    /// The `content` field.
    pub content: MessageContentParam,
    pub(crate) rest: Rest,
}

impl AssistantMessageParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(content: impl Into<MessageContentParam>) -> Self {
        Self {
            content: content.into(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`content`](field@Self::content). If the field is a string, even an empty one, it
    /// becomes the first item.
    #[must_use]
    pub fn add_block(mut self, value: impl Into<ContentBlockParam>) -> Self {
        self.content.push(value);
        self
    }
}

/// Copies only the fields that both types have.
///
/// Keeps every block. The API rejects some blocks in a request: empty text, unfinished thinking or
/// tool calls, and the thinking and tool calls before a `fallback` block.
impl From<Message> for AssistantMessageParam {
    #[inline]
    fn from(value: Message) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: MessageContentParam::Blocks(
                value.content.into_iter().map(Into::into).collect(),
            ),
            rest: value.rest.convert_known(Message::SHAPE, Self::SHAPE),
        })
    }
}

/// The tools available after a message exceed a limit on their number or their size.
///
/// On the wire: a JSON object with `"error_code": "available_tools_limit_exceeded"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "available_tools_limit_exceeded"))]
#[non_exhaustive]
pub struct AvailableToolsLimitExceededErrorDetails {
    pub(crate) rest: Rest,
}

impl AvailableToolsLimitExceededErrorDetails {
    /// Returns the `error_code` field. It is normally `available_tools_limit_exceeded`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Request-level diagnostics: why the prompt cache could not fully reuse the prefix of the request named
/// by `diagnostics.previous_message_id`.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct Diagnostics {
    /// Explains why the prompt cache could not fully reuse the prefix from the request identified by
    /// `diagnostics.previous_message_id`. `null` means diagnosis is still pending — the response was
    /// serialized before the background comparison completed.
    #[wire(required, lazy)]
    pub cache_miss_reason: Option<CacheMissReason>,
    pub(crate) rest: Rest,
}

/// Request-level diagnostics. Currently carries the previous response id for prompt-cache divergence reporting.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct DiagnosticsParam {
    /// The `id` (`msg_...`) from this client's previous /v1/messages response. The server compares that
    /// request's prompt fingerprint against this one and returns `diagnostics.cache_miss_reason` when
    /// the prompt-cache prefix could not be reused. Pass `null` on the first turn to opt in without
    /// a prior message to compare.
    pub previous_message_id: Nullable<String>,
    pub(crate) rest: Rest,
}

impl DiagnosticsParam {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The `id` (`msg_...`) from this client's previous /v1/messages response. The server compares that
    /// request's prompt fingerprint against this one and returns `diagnostics.cache_miss_reason` when
    /// the prompt-cache prefix could not be reused. Pass `null` on the first turn to opt in without
    /// a prior message to compare.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn previous_message_id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.previous_message_id = value.into();
        self
    }
}

impl<T: Into<DiagnosticsParam>> From<T> for Nullable<DiagnosticsParam> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Tool invocation directly from the model.
///
/// On the wire: a JSON object with `"type": "direct"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "direct")]
#[non_exhaustive]
pub struct DirectCaller {
    pub(crate) rest: Rest,
}

impl DirectCaller {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// All possible effort levels.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum EffortLevel {
    /// Wire value: `low`.
    Low,
    /// Wire value: `medium`.
    Medium,
    /// Wire value: `high`.
    High,
    /// Wire value: `xhigh`.
    XHigh,
    /// Wire value: `max`.
    Max,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl EffortLevel {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::XHigh => "xhigh",
            Self::Max => "max",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["low", "medium", "high", "xhigh", "max"]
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
            "low" => Some(Self::Low),
            "medium" => Some(Self::Medium),
            "high" => Some(Self::High),
            "xhigh" => Some(Self::XHigh),
            "max" => Some(Self::Max),
            _ => None,
        }
    }
}

impl TryFrom<&str> for EffortLevel {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for EffortLevel {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for EffortLevel {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for EffortLevel {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for EffortLevel {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for EffortLevel {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<EffortLevel>> From<T> for Nullable<EffortLevel> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Carried by the [`DocumentBlockParamSource::File`] variant.
///
/// On the wire: a JSON object with `"type": "file"`.
///
/// [`DocumentBlockParamSource::File`]: variant@crate::types::messages::DocumentBlockParamSource::File
#[derive(Clone, Object)]
#[wire(request, tag = "file")]
#[non_exhaustive]
pub struct FileDocumentSource {
    /// The `file_id` field.
    pub file_id: String,
    pub(crate) rest: Rest,
}

impl FileDocumentSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// Carried by the [`ImageBlockParamSource::File`] variant.
///
/// On the wire: a JSON object with `"type": "file"`.
///
/// [`ImageBlockParamSource::File`]: variant@crate::types::messages::ImageBlockParamSource::File
#[derive(Clone, Object)]
#[wire(request, tag = "file")]
#[non_exhaustive]
pub struct FileImageSource {
    /// The `file_id` field.
    pub file_id: String,
    pub(crate) rest: Rest,
}

impl FileImageSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// Carried by the [`ContentBlockDelta::InputJson`] variant.
///
/// On the wire: a JSON object with `"type": "input_json_delta"`.
///
/// [`ContentBlockDelta::InputJson`]: variant@crate::types::messages::ContentBlockDelta::InputJson
#[derive(Clone, Object)]
#[wire(reply, tag = "input_json_delta")]
#[non_exhaustive]
pub struct InputJsonDelta {
    /// The `partial_json` field.
    pub partial_json: String,
    pub(crate) rest: Rest,
}

/// The type of the [`OutputConfig::format`] field.
///
/// On the wire: a JSON object with `"type": "json_schema"`.
///
/// [`OutputConfig::format`]: field@crate::types::messages::OutputConfig::format
#[derive(Clone, Object)]
#[wire(request, tag = "json_schema")]
#[non_exhaustive]
pub struct JsonOutputFormat {
    /// The JSON schema of the format
    pub schema: Value,
    pub(crate) rest: Rest,
}

impl JsonOutputFormat {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(schema: impl Into<Value>) -> Self {
        Self {
            schema: schema.into(),
            rest: Rest::NONE,
        }
    }
}

impl<T: Into<JsonOutputFormat>> From<T> for Nullable<JsonOutputFormat> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// One or more images or documents in the request could not be downloaded from their URLs, and trying
/// again is not expected to help. Fix the URL of each block in `paths`, send its content another way,
/// or remove it, then retry.
///
/// On the wire: a JSON object with `"error_code": "media_download_failed"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "media_download_failed"))]
#[non_exhaustive]
pub struct MediaDownloadFailedErrorDetails {
    /// The position of every image or document block you sent that failed with this code, in the order
    /// you sent them, nested blocks included, such as `messages.0.content.1`, or `messages.0.content.1.content.0`
    /// for a block in a `tool_result` block.
    pub paths: Vec<String>,
    pub(crate) rest: Rest,
}

impl MediaDownloadFailedErrorDetails {
    /// Returns the `error_code` field. It is normally `media_download_failed`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The content of one or more images or documents in the request is corrupt, is not the kind of file
/// that the block takes, or cannot be rendered. Replace or remove each block in `paths`, then retry.
/// Token counting stops at the first PDF that fails, and then lists only that block.
///
/// On the wire: a JSON object with `"error_code": "media_processing_failed"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "media_processing_failed"))]
#[non_exhaustive]
pub struct MediaProcessingFailedErrorDetails {
    /// The position of every image or document block you sent that failed with this code, in the order
    /// you sent them, nested blocks included, such as `messages.0.content.1`, or `messages.0.content.1.content.0`
    /// for a block in a `tool_result` block.
    pub paths: Vec<String>,
    pub(crate) rest: Rest,
}

impl MediaProcessingFailedErrorDetails {
    /// Returns the `error_code` field. It is normally `media_processing_failed`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Carried by the [`ToolUnion::Memory20250818`] and [`MessageCountTokensTool::Memory20250818`] variants.
///
/// On the wire: a JSON object with `"type": "memory_20250818"` and `"name": "memory"`.
///
/// [`ToolUnion::Memory20250818`]: variant@crate::types::messages::ToolUnion::Memory20250818
/// [`MessageCountTokensTool::Memory20250818`]: variant@crate::types::messages::MessageCountTokensTool::Memory20250818
#[derive(Clone, Default, Object)]
#[wire(request, tag = "memory_20250818", constant("name" = "memory"))]
#[non_exhaustive]
pub struct MemoryTool20250818 {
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

impl MemoryTool20250818 {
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

/// The `metadata` parameter of [`MessageCreateParams`].
///
/// Also the type of the [`BatchCreateRequestParams::metadata`] field.
///
/// [`MessageCreateParams`]: crate::types::messages::MessageCreateParams
/// [`BatchCreateRequestParams::metadata`]: field@crate::types::messages::batches::BatchCreateRequestParams::metadata
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct Metadata {
    /// An external identifier for the user who is associated with the request.
    ///
    /// This should be a uuid, hash value, or other opaque identifier. Anthropic may use this id to help
    /// detect abuse. Do not include any identifying information such as name, email address, or phone number.
    pub user_id: Nullable<String>,
    pub(crate) rest: Rest,
}

impl Metadata {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// An external identifier for the user who is associated with the request.
    ///
    /// See the [`user_id`](field@Self::user_id) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn user_id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.user_id = value.into();
        self
    }
}

crate::optional::values!(Metadata);

/// The `output_config` parameter of [`MessageCreateParams`] and [`MessageCountTokensParams`].
///
/// Also the type of the [`BatchCreateRequestParams::output_config`] field.
///
/// [`MessageCreateParams`]: crate::types::messages::MessageCreateParams
/// [`MessageCountTokensParams`]: crate::types::messages::MessageCountTokensParams
/// [`BatchCreateRequestParams::output_config`]: field@crate::types::messages::batches::BatchCreateRequestParams::output_config
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct OutputConfig {
    /// How much effort the model should put into its response. Higher effort levels may result in more
    /// thorough analysis but take longer.
    ///
    /// Valid values are `low`, `medium`, `high`, `xhigh`, or `max`.
    pub effort: Nullable<EffortLevel>,
    /// A schema to specify Claude's output format in responses. See [structured outputs](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)
    pub format: Nullable<JsonOutputFormat>,
    pub(crate) rest: Rest,
}

impl OutputConfig {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// How much effort the model should put into its response. Higher effort levels may result in more
    /// thorough analysis but take longer.
    ///
    /// See the [`effort`](field@Self::effort) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn effort(mut self, value: impl crate::IntoNullable<EffortLevel>) -> Self {
        self.effort = value.into();
        self
    }

    /// A schema to specify Claude's output format in responses. See [structured outputs](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn format(mut self, value: impl crate::IntoNullable<JsonOutputFormat>) -> Self {
        self.format = value.into();
        self
    }
}

crate::optional::values!(OutputConfig);

/// The type of the [`Usage::output_tokens_details`] and [`MessageDeltaUsage::output_tokens_details`] fields.
///
/// [`Usage::output_tokens_details`]: field@crate::types::messages::Usage::output_tokens_details
/// [`MessageDeltaUsage::output_tokens_details`]: field@crate::types::messages::MessageDeltaUsage::output_tokens_details
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct OutputTokensDetails {
    /// Number of output tokens the model generated as internal reasoning, including the thinking-block
    /// delimiter tokens.
    ///
    /// Reflects the raw reasoning the model produced, not the (possibly shorter) summarized thinking
    /// text returned in the response body. It may differ from the model's exact generation count by a
    /// small number of tokens. Always ≤ `output_tokens`; `output_tokens - thinking_tokens` approximates
    /// the non-reasoning output.
    #[wire(default = "0")]
    pub thinking_tokens: i64,
    pub(crate) rest: Rest,
}

/// Carried by the [`DocumentBlockParamSource::Text`] and [`DocumentBlockSource::Text`] variants.
///
/// On the wire: a JSON object with `"type": "text"` and `"media_type": "text/plain"`.
///
/// [`DocumentBlockParamSource::Text`]: variant@crate::types::messages::DocumentBlockParamSource::Text
/// [`DocumentBlockSource::Text`]: variant@crate::types::messages::DocumentBlockSource::Text
#[derive(Clone, Object)]
#[wire(both, tag = "text", constant("media_type" = "text/plain"))]
#[non_exhaustive]
pub struct PlainTextSource {
    /// The `data` field.
    pub data: String,
    pub(crate) rest: Rest,
}

impl PlainTextSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(data: impl Into<String>) -> Self {
        Self {
            data: data.into(),
            rest: Rest::NONE,
        }
    }

    /// Returns the `media_type` field. It is normally `text/plain`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn media_type(&self) -> &str {
        self.rest.constant(Self::SHAPE, "media_type")
    }
}

/// Carried by the [`ContentBlock::RedactedThinking`] and [`ContentBlockStartEventContentBlock::RedactedThinking`] variants.
///
/// On the wire: a JSON object with `"type": "redacted_thinking"`.
///
/// [`ContentBlock::RedactedThinking`]: variant@crate::types::messages::ContentBlock::RedactedThinking
/// [`ContentBlockStartEventContentBlock::RedactedThinking`]: variant@crate::types::messages::ContentBlockStartEventContentBlock::RedactedThinking
#[derive(Clone, Object)]
#[wire(reply, tag = "redacted_thinking")]
#[non_exhaustive]
pub struct RedactedThinkingBlock {
    /// The contents of this redacted thinking block, returned when portions of the model's thinking
    /// were safety-redacted. This field is opaque and encrypted, with no readable content.
    ///
    /// Pass `redacted_thinking` blocks back to the API unchanged when continuing a multi-turn conversation.
    ///
    /// See [extended thinking](https://platform.claude.com/docs/en/build-with-claude/extended-thinking#redacted-thinking-blocks)
    /// for details.
    pub data: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`ContentBlockParam::RedactedThinking`] variant.
///
/// On the wire: a JSON object with `"type": "redacted_thinking"`.
///
/// [`ContentBlockParam::RedactedThinking`]: variant@crate::types::messages::ContentBlockParam::RedactedThinking
#[derive(Clone, Object)]
#[wire(request, tag = "redacted_thinking")]
#[non_exhaustive]
pub struct RedactedThinkingBlockParam {
    /// The `data` value of this redacted thinking block, exactly as returned by the API in a previous
    /// response. Opaque and encrypted; pass it back unchanged.
    pub data: String,
    pub(crate) rest: Rest,
}

impl RedactedThinkingBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(data: impl Into<String>) -> Self {
        Self {
            data: data.into(),
            rest: Rest::NONE,
        }
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<RedactedThinkingBlock> for RedactedThinkingBlockParam {
    #[inline]
    fn from(value: RedactedThinkingBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            data: value.data,
            rest: value
                .rest
                .convert(RedactedThinkingBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`ContentBlockDelta::Signature`] variant.
///
/// On the wire: a JSON object with `"type": "signature_delta"`.
///
/// [`ContentBlockDelta::Signature`]: variant@crate::types::messages::ContentBlockDelta::Signature
#[derive(Clone, Object)]
#[wire(reply, tag = "signature_delta")]
#[non_exhaustive]
pub struct SignatureDelta {
    /// The `signature` for this thinking block: an opaque value used to verify that the block was generated
    /// by Claude when it is passed back to the API. Delivered in a `signature_delta` event just before
    /// the block's `content_block_stop` event.
    pub signature: String,
    pub(crate) rest: Rest,
}

/// The `speed` parameter of [`MessageCreateParams`] and [`MessageCountTokensParams`].
///
/// Also the type of the [`Usage::speed`] and [`BatchCreateRequestParams::speed`] fields.
///
/// [`MessageCreateParams`]: crate::types::messages::MessageCreateParams
/// [`MessageCountTokensParams`]: crate::types::messages::MessageCountTokensParams
/// [`Usage::speed`]: field@crate::types::messages::Usage::speed
/// [`BatchCreateRequestParams::speed`]: field@crate::types::messages::batches::BatchCreateRequestParams::speed
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum Speed {
    /// Wire value: `standard`.
    Standard,
    /// Wire value: `fast`.
    Fast,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl Speed {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Standard => "standard",
            Self::Fast => "fast",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["standard", "fast"]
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
            "standard" => Some(Self::Standard),
            "fast" => Some(Self::Fast),
            _ => None,
        }
    }
}

impl TryFrom<&str> for Speed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for Speed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for Speed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for Speed {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for Speed {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for Speed {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<Speed>> From<T> for Nullable<Speed> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Mirrors the API's `ResponseToolUseBlockUnion` schema. No params or response type in this version of
/// the SDK holds this type.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum ToolsetToolUseBlock {
    /// A JSON object.
    BrowserToolUse(BrowserToolUseBlock),
    /// A JSON object.
    ComputerToolUse(ComputerToolUseBlock),
    /// A JSON object with `"type": "tool_use"`.
    ToolUse(ToolUseBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl From<BrowserToolUseBlock> for ToolsetToolUseBlock {
    #[inline]
    fn from(value: BrowserToolUseBlock) -> Self {
        Self::BrowserToolUse(value)
    }
}

impl From<ComputerToolUseBlock> for ToolsetToolUseBlock {
    #[inline]
    fn from(value: ComputerToolUseBlock) -> Self {
        Self::ComputerToolUse(value)
    }
}

impl From<ToolUseBlock> for ToolsetToolUseBlock {
    #[inline]
    fn from(value: ToolUseBlock) -> Self {
        Self::ToolUse(value)
    }
}

/// Carried by the [`ImageBlockParamSource::Url`] variant.
///
/// On the wire: a JSON object with `"type": "url"`.
///
/// [`ImageBlockParamSource::Url`]: variant@crate::types::messages::ImageBlockParamSource::Url
#[derive(Clone, Object)]
#[wire(request, tag = "url")]
#[non_exhaustive]
pub struct UrlImageSource {
    /// The `url` field.
    pub url: String,
    pub(crate) rest: Rest,
}

impl UrlImageSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            rest: Rest::NONE,
        }
    }
}

/// Carried by the [`DocumentBlockParamSource::Url`] variant.
///
/// On the wire: a JSON object with `"type": "url"`.
///
/// [`DocumentBlockParamSource::Url`]: variant@crate::types::messages::DocumentBlockParamSource::Url
#[derive(Clone, Object)]
#[wire(request, tag = "url")]
#[non_exhaustive]
pub struct UrlPdfSource {
    /// The `url` field.
    pub url: String,
    pub(crate) rest: Rest,
}

impl UrlPdfSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            rest: Rest::NONE,
        }
    }
}

/// The type of the [`WebSearchTool20250305::user_location`], [`WebSearchTool20260209::user_location`],
/// and [`WebSearchTool20260318::user_location`] fields.
///
/// On the wire: a JSON object with `"type": "approximate"`.
///
/// [`WebSearchTool20250305::user_location`]: field@crate::types::messages::WebSearchTool20250305::user_location
/// [`WebSearchTool20260209::user_location`]: field@crate::types::messages::WebSearchTool20260209::user_location
/// [`WebSearchTool20260318::user_location`]: field@crate::types::messages::WebSearchTool20260318::user_location
#[derive(Clone, Default, Object)]
#[wire(request, tag = "approximate")]
#[non_exhaustive]
pub struct UserLocation {
    /// The city of the user.
    pub city: Nullable<String>,
    /// The two letter [ISO country code](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) of the user.
    pub country: Nullable<String>,
    /// The region of the user.
    pub region: Nullable<String>,
    /// The [IANA timezone](https://nodatime.org/TimeZones) of the user.
    pub timezone: Nullable<String>,
    pub(crate) rest: Rest,
}

impl UserLocation {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The city of the user.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn city(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.city = value.into();
        self
    }

    /// The two letter [ISO country code](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) of the user.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn country(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.country = value.into();
        self
    }

    /// The region of the user.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn region(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.region = value.into();
        self
    }

    /// The [IANA timezone](https://nodatime.org/TimeZones) of the user.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn timezone(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.timezone = value.into();
        self
    }
}

impl<T: Into<UserLocation>> From<T> for Nullable<UserLocation> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Carried by the [`MessageParam::User`] variant.
///
/// On the wire: a JSON object with `"role": "user"`.
///
/// [`MessageParam::User`]: variant@crate::types::messages::MessageParam::User
#[derive(Clone, Object)]
#[wire(request, constant("role" = "user"))]
#[non_exhaustive]
pub struct UserMessageParam {
    /// The `content` field.
    pub content: MessageContentParam,
    pub(crate) rest: Rest,
}

impl UserMessageParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(content: impl Into<MessageContentParam>) -> Self {
        Self {
            content: content.into(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`content`](field@Self::content). If the field is a string, even an empty one, it
    /// becomes the first item.
    #[must_use]
    pub fn add_block(mut self, value: impl Into<ContentBlockParam>) -> Self {
        self.content.push(value);
        self
    }
}

/// The tool that the model calls when it has nothing to do until a running tool call has a result.
///
/// Declare it from the first request of a conversation, so that `tools` does not change midway. A request
/// must declare it once `messages` holds a `tool_result` whose `status` is `running`, or a later result
/// for the same call.
///
/// The API does not wait. After a `wait` call, send your next request when a result is ready, or when
/// any `timeout_seconds` in the `wait` call's input or your `max_wait_seconds` has passed. In that request,
/// answer the `wait` call with a `tool_result` of its own, and send each ready result as a `tool_result`
/// with the `tool_use_id` of the call that it belongs to.
///
/// On the wire: a JSON object with `"type": "wait_20261101"` and `"name": "wait"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "wait_20261101", constant("name" = "wait"))]
#[non_exhaustive]
pub struct WaitTool20261101 {
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// The longest that one wait may last, in seconds. The model is told this limit. The API does not
    /// enforce it, so your code must end the wait.
    pub max_wait_seconds: Option<i64>,
    pub(crate) rest: Rest,
}

impl WaitTool20261101 {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// The longest that one wait may last, in seconds. The model is told this limit. The API does not
    /// enforce it, so your code must end the wait.
    #[must_use]
    pub fn max_wait_seconds(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.max_wait_seconds = value.into_option();
        self
    }
}
