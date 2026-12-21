// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Cow, collections::BTreeMap, marker::PhantomData};

use serde_json::{Map, Value};
use wire_derive::{Object, StringEnum, Union};

use crate::{
    Nullable, Timestamp, Unvalidated,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant, beta::AnthropicBeta, messages::Model},
    wire::{Rest, Wire},
};

/// Params and responses of `client.beta().messages().batches()`.
///
/// - [`create`](crate::resources::beta::messages::batches::Batches::create) takes [`BatchCreateParams`](crate::types::beta::messages::batches::BatchCreateParams) and returns [`BetaMessageBatch`](crate::types::beta::messages::batches::BetaMessageBatch).
/// - [`retrieve`](crate::resources::beta::messages::batches::Batches::retrieve) takes [`BatchRetrieveParams`](crate::types::beta::messages::batches::BatchRetrieveParams) and returns [`BetaMessageBatch`](crate::types::beta::messages::batches::BetaMessageBatch).
/// - [`list`](crate::resources::beta::messages::batches::Batches::list) takes [`BatchListParams`](crate::types::beta::messages::batches::BatchListParams) and returns pages of [`BetaMessageBatch`](crate::types::beta::messages::batches::BetaMessageBatch).
/// - [`delete`](crate::resources::beta::messages::batches::Batches::delete) takes [`BatchDeleteParams`](crate::types::beta::messages::batches::BatchDeleteParams) and returns [`BetaDeletedMessageBatch`](crate::types::beta::messages::batches::BetaDeletedMessageBatch).
/// - [`cancel`](crate::resources::beta::messages::batches::Batches::cancel) takes [`BatchCancelParams`](crate::types::beta::messages::batches::BatchCancelParams) and returns [`BetaMessageBatch`](crate::types::beta::messages::batches::BetaMessageBatch).
/// - [`results`](crate::resources::beta::messages::batches::Batches::results) takes [`BatchResultsParams`](crate::types::beta::messages::batches::BatchResultsParams) and returns a stream of [`BetaMessageBatchIndividualResponse`](crate::types::beta::messages::batches::BetaMessageBatchIndividualResponse).
pub mod batches;

mod advisor;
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
mod clear;
mod code;
mod compaction;
mod computer;
mod container;
mod content;
mod context;
mod encrypted;
mod fallback;
mod image;
mod incomplete;
mod iteration;
mod mcp;
mod memory;
mod message;
mod message_count;
mod message_create;
mod refusal;
mod request;
mod response;
mod resumption;
mod search;
mod server;
mod skill;
mod stop;
mod system;
mod text;
mod thinking;
mod tool;
mod tool_change;
mod tool_choice;
mod tool_computer;
mod tool_result;
mod tool_search;
mod tool_text;
mod tool_union;
mod tool_use;
mod usage;
mod web_fetch;
mod web_search;

pub use advisor::*;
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
pub use clear::*;
pub use code::*;
pub use compaction::*;
pub use computer::*;
pub use container::*;
pub use content::*;
pub use context::*;
pub use encrypted::*;
pub use fallback::*;
pub use image::*;
pub use incomplete::*;
pub use iteration::*;
pub use mcp::*;
pub use memory::*;
pub use message::*;
pub use message_count::*;
pub use message_create::*;
pub use refusal::*;
pub use request::*;
pub use response::*;
pub use resumption::*;
pub use search::*;
pub use server::*;
pub use skill::*;
pub use stop::*;
pub use system::*;
pub use text::*;
pub use thinking::*;
pub use tool::*;
pub use tool_change::*;
pub use tool_choice::*;
pub use tool_computer::*;
pub use tool_result::*;
pub use tool_search::*;
pub use tool_text::*;
pub use tool_union::*;
pub use tool_use::*;
pub use usage::*;
pub use web_fetch::*;
pub use web_search::*;

/// Carried by the [`BetaClearThinking20251015EditKeep::AllThinkingTurns`] variant.
///
/// On the wire: a JSON object with `"type": "all"`.
///
/// [`BetaClearThinking20251015EditKeep::AllThinkingTurns`]: variant@crate::types::beta::messages::BetaClearThinking20251015EditKeep::AllThinkingTurns
#[derive(Clone, Default, Object)]
#[wire(request, tag = "all")]
#[non_exhaustive]
pub struct BetaAllThinkingTurns {
    pub(crate) rest: Rest,
}

impl BetaAllThinkingTurns {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Specifies who can invoke a tool.
///
/// Values: direct: The model can call this tool directly. code_execution_20250825: The tool can be called
/// from the code execution environment (v1). code_execution_20260120: The tool can be called from the
/// code execution environment (v2 with persistence). code_execution_20260521: The tool can be called
/// from the code execution environment (v2 with persistence).
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAllowedCaller {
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

impl BetaAllowedCaller {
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

impl TryFrom<&str> for BetaAllowedCaller {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAllowedCaller {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAllowedCaller {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAllowedCaller {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAllowedCaller {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAllowedCaller {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaMessageParam::Assistant`] variant.
///
/// On the wire: a JSON object with `"role": "assistant"`.
///
/// [`BetaMessageParam::Assistant`]: variant@crate::types::beta::messages::BetaMessageParam::Assistant
#[derive(Clone, Object)]
#[wire(request, constant("role" = "assistant"))]
#[non_exhaustive]
pub struct BetaAssistantMessageParam {
    /// The `content` field.
    pub content: BetaMessageContentParam,
    pub(crate) rest: Rest,
}

impl BetaAssistantMessageParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(content: impl Into<BetaMessageContentParam>) -> Self {
        Self {
            content: content.into(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`content`](field@Self::content). If the field is a string, even an empty one, it
    /// becomes the first item.
    #[must_use]
    pub fn add_block(mut self, value: impl Into<BetaContentBlockParam>) -> Self {
        self.content.push(value);
        self
    }
}

/// Copies only the fields that both types have.
///
/// Keeps every block. The API rejects some blocks in a request: empty text, unfinished thinking or
/// tool calls, and the thinking and tool calls before a `fallback` block.
impl From<BetaMessage> for BetaAssistantMessageParam {
    #[inline]
    fn from(value: BetaMessage) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: BetaMessageContentParam::Blocks(
                value.content.into_iter().map(Into::into).collect(),
            ),
            rest: value.rest.convert_known(BetaMessage::SHAPE, Self::SHAPE),
        })
    }
}

/// Who is billed for a request.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaBillTo {
    /// Wire value: `self`.
    Self_,
    /// Wire value: `user_profile`.
    UserProfile,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaBillTo {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Self_ => "self",
            Self::UserProfile => "user_profile",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["self", "user_profile"]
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
            "self" => Some(Self::Self_),
            "user_profile" => Some(Self::UserProfile),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaBillTo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaBillTo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaBillTo {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaBillTo {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaBillTo {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaBillTo {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaBillTo);

/// Declares which organization is billed for the request.
///
/// On the wire: a JSON object with `"type": "billing_policy"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "billing_policy")]
#[non_exhaustive]
pub struct BetaBillingPolicy {
    /// Who is billed. `self`, the default, bills your organization, as if `billing_policy` were omitted.
    /// `user_profile` bills the customer behind the user profile the request names; if that customer
    /// has not linked an Anthropic organization to the profile, or has not allowed your organization
    /// to bill it, the request is rejected rather than billed to you.
    pub bill_to: Option<BetaBillTo>,
    pub(crate) rest: Rest,
}

impl BetaBillingPolicy {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Who is billed. `self`, the default, bills your organization, as if `billing_policy` were omitted.
    /// `user_profile` bills the customer behind the user profile the request names; if that customer
    /// has not linked an Anthropic organization to the profile, or has not allowed your organization
    /// to bill it, the request is rejected rather than billed to you.
    #[must_use]
    pub fn bill_to(mut self, value: impl crate::IntoOption<BetaBillTo>) -> Self {
        self.bill_to = value.into_option();
        self
    }
}

impl<T: Into<BetaBillingPolicy>> From<T> for Nullable<BetaBillingPolicy> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Automatically compact older context when reaching the configured trigger threshold.
///
/// On the wire: a JSON object with `"type": "compact_20260112"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "compact_20260112")]
#[non_exhaustive]
pub struct BetaCompact20260112Edit {
    /// Additional instructions for summarization.
    pub instructions: Nullable<String>,
    /// Whether to pause after compaction and return the compaction block to the user.
    pub pause_after_compaction: Option<bool>,
    /// When to trigger compaction. Defaults to 150000 input tokens.
    pub trigger: Nullable<BetaInputTokensTrigger>,
    pub(crate) rest: Rest,
}

impl BetaCompact20260112Edit {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Additional instructions for summarization.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn instructions(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.instructions = value.into();
        self
    }

    /// Whether to pause after compaction and return the compaction block to the user.
    #[must_use]
    pub fn pause_after_compaction(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.pause_after_compaction = value.into_option();
        self
    }

    /// When to trigger compaction. Defaults to 150000 input tokens.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn trigger(mut self, value: impl crate::IntoNullable<BetaInputTokensTrigger>) -> Self {
        self.trigger = value.into();
        self
    }
}

/// The type of the [`BetaMessageTokensCount::context_management`] field.
///
/// [`BetaMessageTokensCount::context_management`]: field@crate::types::beta::messages::BetaMessageTokensCount::context_management
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaCountTokensContextManagementResponse {
    /// The original token count before context management was applied
    pub original_input_tokens: i64,
    pub(crate) rest: Rest,
}

/// Request-level diagnostics: why the prompt cache could not fully reuse the prefix of the request named
/// by `diagnostics.previous_message_id`.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaDiagnostics {
    /// Explains why the prompt cache could not fully reuse the prefix from the request identified by
    /// `diagnostics.previous_message_id`. `null` means diagnosis is still pending — the response was
    /// serialized before the background comparison completed.
    #[wire(required, lazy)]
    pub cache_miss_reason: Option<BetaCacheMissReason>,
    pub(crate) rest: Rest,
}

/// Request-level diagnostics. Currently carries the previous response id for prompt-cache divergence reporting.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaDiagnosticsParam {
    /// The `id` (`msg_...`) from this client's previous /v1/messages response. The server compares that
    /// request's prompt fingerprint against this one and returns `diagnostics.cache_miss_reason` when
    /// the prompt-cache prefix could not be reused. Pass `null` on the first turn to opt in without
    /// a prior message to compare.
    pub previous_message_id: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaDiagnosticsParam {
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

impl<T: Into<BetaDiagnosticsParam>> From<T> for Nullable<BetaDiagnosticsParam> {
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
pub struct BetaDirectCaller {
    pub(crate) rest: Rest,
}

impl BetaDirectCaller {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The type of the [`BetaWebFetchBlock::content`] field.
///
/// On the wire: a JSON object with `"type": "document"`.
///
/// [`BetaWebFetchBlock::content`]: field@crate::types::beta::messages::BetaWebFetchBlock::content
#[derive(Clone, Object)]
#[wire(reply, tag = "document")]
#[non_exhaustive]
pub struct BetaDocumentBlock {
    /// Citation configuration for the document
    #[wire(required, lazy)]
    pub citations: Option<BetaCitationConfig>,
    /// The `source` field.
    #[wire(lazy)]
    pub source: BetaDocumentBlockSource,
    /// The title of the document
    #[wire(required)]
    pub title: Option<String>,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaDocumentBlock::source`] field.
///
/// [`BetaDocumentBlock::source`]: field@crate::types::beta::messages::BetaDocumentBlock::source
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaDocumentBlockSource {
    /// `"type": "base64"`
    #[wire("base64")]
    Base64(BetaBase64PdfSource),
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaPlainTextSource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaDocumentBlockSource {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Base64(_) => "base64",
            Self::Text(_) => "text",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `data` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn data(&self) -> Option<&str> {
        match self {
            Self::Base64(value) => Some(value.data.as_str()),
            Self::Text(value) => Some(value.data.as_str()),
            Self::Unknown(value) => value.as_json()["data"].as_str(),
        }
    }
}

impl From<BetaBase64PdfSource> for BetaDocumentBlockSource {
    #[inline]
    fn from(value: BetaBase64PdfSource) -> Self {
        Self::Base64(value)
    }
}

impl From<BetaPlainTextSource> for BetaDocumentBlockSource {
    #[inline]
    fn from(value: BetaPlainTextSource) -> Self {
        Self::Text(value)
    }
}

/// All possible effort levels.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaEffortLevel {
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

impl BetaEffortLevel {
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

impl TryFrom<&str> for BetaEffortLevel {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaEffortLevel {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaEffortLevel {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaEffortLevel {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaEffortLevel {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaEffortLevel {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<BetaEffortLevel>> From<T> for Nullable<BetaEffortLevel> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The model reached a natural stopping point.
///
/// On the wire: a JSON object with `"type": "end_turn"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "end_turn")]
#[non_exhaustive]
pub struct BetaEndTurnStopDetails {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaRequestDocumentBlockSource::File`] variant.
///
/// On the wire: a JSON object with `"type": "file"`.
///
/// [`BetaRequestDocumentBlockSource::File`]: variant@crate::types::beta::messages::BetaRequestDocumentBlockSource::File
#[derive(Clone, Object)]
#[wire(request, tag = "file")]
#[non_exhaustive]
pub struct BetaFileDocumentSource {
    /// The `file_id` field.
    pub file_id: String,
    pub(crate) rest: Rest,
}

impl BetaFileDocumentSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// Carried by the [`BetaImageBlockParamSource::File`] variant.
///
/// On the wire: a JSON object with `"type": "file"`.
///
/// [`BetaImageBlockParamSource::File`]: variant@crate::types::beta::messages::BetaImageBlockParamSource::File
#[derive(Clone, Object)]
#[wire(request, tag = "file")]
#[non_exhaustive]
pub struct BetaFileImageSource {
    /// The `file_id` field.
    pub file_id: String,
    pub(crate) rest: Rest,
}

impl BetaFileImageSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// Carried by the [`BetaContentBlockDelta::InputJson`] variant.
///
/// On the wire: a JSON object with `"type": "input_json_delta"`.
///
/// [`BetaContentBlockDelta::InputJson`]: variant@crate::types::beta::messages::BetaContentBlockDelta::InputJson
#[derive(Clone, Object)]
#[wire(reply, tag = "input_json_delta")]
#[non_exhaustive]
pub struct BetaInputJsonDelta {
    /// The `partial_json` field.
    pub partial_json: String,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaClearToolUses20250919Edit::clear_at_least`] field.
///
/// On the wire: a JSON object with `"type": "input_tokens"`.
///
/// [`BetaClearToolUses20250919Edit::clear_at_least`]: field@crate::types::beta::messages::BetaClearToolUses20250919Edit::clear_at_least
#[derive(Clone, Object)]
#[wire(request, tag = "input_tokens")]
#[non_exhaustive]
pub struct BetaInputTokensClearAtLeast {
    /// The `value` field.
    pub value: i64,
    pub(crate) rest: Rest,
}

impl BetaInputTokensClearAtLeast {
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

impl<T: Into<BetaInputTokensClearAtLeast>> From<T> for Nullable<BetaInputTokensClearAtLeast> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Carried by the [`BetaClearToolUses20250919EditTrigger::InputTokens`] variant.
///
/// Also the type of the [`BetaCompact20260112Edit::trigger`] field.
///
/// On the wire: a JSON object with `"type": "input_tokens"`.
///
/// [`BetaClearToolUses20250919EditTrigger::InputTokens`]: variant@crate::types::beta::messages::BetaClearToolUses20250919EditTrigger::InputTokens
/// [`BetaCompact20260112Edit::trigger`]: field@crate::types::beta::messages::BetaCompact20260112Edit::trigger
#[derive(Clone, Object)]
#[wire(request, tag = "input_tokens")]
#[non_exhaustive]
pub struct BetaInputTokensTrigger {
    /// The `value` field.
    pub value: i64,
    pub(crate) rest: Rest,
}

impl BetaInputTokensTrigger {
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

impl<T: Into<BetaInputTokensTrigger>> From<T> for Nullable<BetaInputTokensTrigger> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// One entry of `input_transformations`: either a change the API made to the request's input before showing
/// it to the model, or a block that failed a binding check and was still shown to the model unchanged.
/// The `type` field says which.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaInputTransformation {
    /// `"type": "thinking_dropped"`
    #[wire("thinking_dropped")]
    ThinkingDropped(BetaThinkingDroppedInputTransformation),
    /// `"type": "thinking_mismatch_allowed"`
    #[wire("thinking_mismatch_allowed")]
    ThinkingMismatchAllowed(BetaThinkingMismatchAllowedInputTransformation),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaInputTransformation {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::ThinkingDropped(_) => "thinking_dropped",
            Self::ThinkingMismatchAllowed(_) => "thinking_mismatch_allowed",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `path` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn path(&self) -> Option<&str> {
        match self {
            Self::ThinkingDropped(value) => Some(value.path.as_str()),
            Self::ThinkingMismatchAllowed(value) => Some(value.path.as_str()),
            Self::Unknown(value) => value.as_json()["path"].as_str(),
        }
    }
}

impl From<BetaThinkingDroppedInputTransformation> for BetaInputTransformation {
    #[inline]
    fn from(value: BetaThinkingDroppedInputTransformation) -> Self {
        Self::ThinkingDropped(value)
    }
}

impl From<BetaThinkingMismatchAllowedInputTransformation> for BetaInputTransformation {
    #[inline]
    fn from(value: BetaThinkingMismatchAllowedInputTransformation) -> Self {
        Self::ThinkingMismatchAllowed(value)
    }
}

/// The `output_format` parameter of [`MessageCreateParams`] and [`MessageCountTokensParams`].
///
/// Also the type of the [`BetaOutputConfig::format`] and [`BatchCreateRequestParams::output_format`] fields.
///
/// On the wire: a JSON object with `"type": "json_schema"`.
///
/// [`MessageCreateParams`]: crate::types::beta::messages::MessageCreateParams
/// [`MessageCountTokensParams`]: crate::types::beta::messages::MessageCountTokensParams
/// [`BetaOutputConfig::format`]: field@crate::types::beta::messages::BetaOutputConfig::format
/// [`BatchCreateRequestParams::output_format`]: field@crate::types::beta::messages::batches::BatchCreateRequestParams::output_format
#[derive(Clone, Object)]
#[wire(request, tag = "json_schema")]
#[non_exhaustive]
pub struct BetaJsonOutputFormat {
    /// The JSON schema of the format
    pub schema: Value,
    pub(crate) rest: Rest,
}

impl BetaJsonOutputFormat {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(schema: impl Into<Value>) -> Self {
        Self {
            schema: schema.into(),
            rest: Rest::NONE,
        }
    }
}

impl<T: Into<BetaJsonOutputFormat>> From<T> for Nullable<BetaJsonOutputFormat> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The response reached `max_tokens`.
///
/// On the wire: a JSON object with `"type": "max_tokens"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "max_tokens")]
#[non_exhaustive]
pub struct BetaMaxTokensStopDetails {
    /// Whether this stop has a token.
    #[wire(lazy)]
    pub resumption: BetaStopDetailsResumption,
    pub(crate) rest: Rest,
}

/// The `metadata` parameter of [`MessageCreateParams`].
///
/// Also the type of the [`BatchCreateRequestParams::metadata`] field.
///
/// [`MessageCreateParams`]: crate::types::beta::messages::MessageCreateParams
/// [`BatchCreateRequestParams::metadata`]: field@crate::types::beta::messages::batches::BatchCreateRequestParams::metadata
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaMetadata {
    /// An external identifier for the user who is associated with the request.
    ///
    /// This should be a uuid, hash value, or other opaque identifier. Anthropic may use this id to help
    /// detect abuse. Do not include any identifying information such as name, email address, or phone number.
    pub user_id: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaMetadata {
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

crate::optional::values!(BetaMetadata);

/// The turn filled the model's context window.
///
/// On the wire: a JSON object with `"type": "model_context_window_exceeded"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "model_context_window_exceeded")]
#[non_exhaustive]
pub struct BetaModelContextWindowExceededStopDetails {
    pub(crate) rest: Rest,
}

/// The `output_config` parameter of [`MessageCreateParams`] and [`MessageCountTokensParams`].
///
/// Also the type of the [`BetaFallbackParam::output_config`] and [`BatchCreateRequestParams::output_config`] fields.
///
/// [`MessageCreateParams`]: crate::types::beta::messages::MessageCreateParams
/// [`MessageCountTokensParams`]: crate::types::beta::messages::MessageCountTokensParams
/// [`BetaFallbackParam::output_config`]: field@crate::types::beta::messages::BetaFallbackParam::output_config
/// [`BatchCreateRequestParams::output_config`]: field@crate::types::beta::messages::batches::BatchCreateRequestParams::output_config
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaOutputConfig {
    /// How much effort the model should put into its response. Higher effort levels may result in more
    /// thorough analysis but take longer.
    ///
    /// Valid values are `low`, `medium`, `high`, `xhigh`, or `max`.
    pub effort: Nullable<BetaEffortLevel>,
    /// A schema to specify Claude's output format in responses. See [structured outputs](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)
    pub format: Nullable<BetaJsonOutputFormat>,
    /// Configuration for token budget tracking across contexts.
    pub task_budget: Nullable<BetaTokenTaskBudget>,
    pub(crate) rest: Rest,
}

impl BetaOutputConfig {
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
    pub fn effort(mut self, value: impl crate::IntoNullable<BetaEffortLevel>) -> Self {
        self.effort = value.into();
        self
    }

    /// A schema to specify Claude's output format in responses. See [structured outputs](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn format(mut self, value: impl crate::IntoNullable<BetaJsonOutputFormat>) -> Self {
        self.format = value.into();
        self
    }

    /// Configuration for token budget tracking across contexts.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn task_budget(mut self, value: impl crate::IntoNullable<BetaTokenTaskBudget>) -> Self {
        self.task_budget = value.into();
        self
    }
}

impl<T: Into<BetaOutputConfig>> From<T> for Nullable<BetaOutputConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

crate::optional::values!(BetaOutputConfig);

/// The type of the [`BetaUsage::output_tokens_details`] and [`BetaMessageDeltaUsage::output_tokens_details`] fields.
///
/// [`BetaUsage::output_tokens_details`]: field@crate::types::beta::messages::BetaUsage::output_tokens_details
/// [`BetaMessageDeltaUsage::output_tokens_details`]: field@crate::types::beta::messages::BetaMessageDeltaUsage::output_tokens_details
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaOutputTokensDetails {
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

/// The server paused the turn. The caller continues it by sending the request again with the response's
/// content at the end of `messages` in an `assistant` message. That request also sends the token, or
/// disables `resumption`.
///
/// On the wire: a JSON object with `"type": "pause_turn"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "pause_turn")]
#[non_exhaustive]
pub struct BetaPauseStopDetails {
    /// Whether this stop has a token.
    #[wire(lazy)]
    pub resumption: BetaStopDetailsResumption,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaRequestDocumentBlockSource::Text`] and [`BetaDocumentBlockSource::Text`] variants.
///
/// On the wire: a JSON object with `"type": "text"` and `"media_type": "text/plain"`.
///
/// [`BetaRequestDocumentBlockSource::Text`]: variant@crate::types::beta::messages::BetaRequestDocumentBlockSource::Text
/// [`BetaDocumentBlockSource::Text`]: variant@crate::types::beta::messages::BetaDocumentBlockSource::Text
#[derive(Clone, Object)]
#[wire(both, tag = "text", constant("media_type" = "text/plain"))]
#[non_exhaustive]
pub struct BetaPlainTextSource {
    /// The `data` field.
    pub data: String,
    pub(crate) rest: Rest,
}

impl BetaPlainTextSource {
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

/// Carried by the [`BetaContentBlock::RedactedThinking`] and [`BetaContentBlockStartEventContentBlock::RedactedThinking`] variants.
///
/// On the wire: a JSON object with `"type": "redacted_thinking"`.
///
/// [`BetaContentBlock::RedactedThinking`]: variant@crate::types::beta::messages::BetaContentBlock::RedactedThinking
/// [`BetaContentBlockStartEventContentBlock::RedactedThinking`]: variant@crate::types::beta::messages::BetaContentBlockStartEventContentBlock::RedactedThinking
#[derive(Clone, Object)]
#[wire(reply, tag = "redacted_thinking")]
#[non_exhaustive]
pub struct BetaRedactedThinkingBlock {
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

/// Carried by the [`BetaContentBlockParam::RedactedThinking`] variant.
///
/// On the wire: a JSON object with `"type": "redacted_thinking"`.
///
/// [`BetaContentBlockParam::RedactedThinking`]: variant@crate::types::beta::messages::BetaContentBlockParam::RedactedThinking
#[derive(Clone, Object)]
#[wire(request, tag = "redacted_thinking")]
#[non_exhaustive]
pub struct BetaRedactedThinkingBlockParam {
    /// The `data` value of this redacted thinking block, exactly as returned by the API in a previous
    /// response. Opaque and encrypted; pass it back unchanged.
    pub data: String,
    pub(crate) rest: Rest,
}

impl BetaRedactedThinkingBlockParam {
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
impl From<BetaRedactedThinkingBlock> for BetaRedactedThinkingBlockParam {
    #[inline]
    fn from(value: BetaRedactedThinkingBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            data: value.data,
            rest: value
                .rest
                .convert(BetaRedactedThinkingBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The model's output didn't match your schema.
///
/// On the wire: a JSON object with `"type": "schema_enforcement_failed"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "schema_enforcement_failed")]
#[non_exhaustive]
pub struct BetaSchemaEnforcementFailedStopDetails {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaContentBlockDelta::Signature`] variant.
///
/// On the wire: a JSON object with `"type": "signature_delta"`.
///
/// [`BetaContentBlockDelta::Signature`]: variant@crate::types::beta::messages::BetaContentBlockDelta::Signature
#[derive(Clone, Object)]
#[wire(reply, tag = "signature_delta")]
#[non_exhaustive]
pub struct BetaSignatureDelta {
    /// The `signature` for this thinking block: an opaque value used to verify that the block was generated
    /// by Claude when it is passed back to the API. Delivered in a `signature_delta` event just before
    /// the block's `content_block_stop` event.
    pub signature: String,
    pub(crate) rest: Rest,
}

/// The `speed` parameter of [`MessageCreateParams`] and [`MessageCountTokensParams`].
///
/// Also the type of the [`BetaUsage::speed`], [`BetaFallbackParam::speed`], and 3 other `speed` fields.
///
/// [`MessageCreateParams`]: crate::types::beta::messages::MessageCreateParams
/// [`MessageCountTokensParams`]: crate::types::beta::messages::MessageCountTokensParams
/// [`BetaFallbackParam::speed`]: field@crate::types::beta::messages::BetaFallbackParam::speed
/// [`BetaUsage::speed`]: field@crate::types::beta::messages::BetaUsage::speed
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaSpeed {
    /// Wire value: `standard`.
    Standard,
    /// Wire value: `fast`.
    Fast,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaSpeed {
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

impl TryFrom<&str> for BetaSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaSpeed {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaSpeed {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaSpeed {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<BetaSpeed>> From<T> for Nullable<BetaSpeed> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Compact the whole conversation and return a signed `compaction` block, alone, that a later request
/// sends back first in `messages`, in place of the messages it summarizes. There is no trigger and no
/// pause flag: sending the parameter compacts, and nothing is sampled after the block.
///
/// The summarization prompt is the server's own unless `instructions` are given, which then replace
/// it for this request; a value that is empty or only whitespace counts as absent.
///
/// On the wire: a JSON object with `"type": "summarize"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "summarize")]
#[non_exhaustive]
pub struct BetaSummarizeCompaction {
    /// Replaces the server's default summarization prompt for this request. An empty or whitespace-only
    /// value counts as absent.
    pub instructions: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaSummarizeCompaction {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces the server's default summarization prompt for this request. An empty or whitespace-only
    /// value counts as absent.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn instructions(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.instructions = value.into();
        self
    }
}

/// Resume from the response named by `previous_message_id`.
///
/// On the wire: a JSON object with `"type": "continue"`.
#[derive(Clone, Object)]
#[wire(request, tag = "continue")]
#[non_exhaustive]
pub struct BetaThreadContinueParams {
    /// The `id` of the previous response in this Thread.
    pub previous_message_id: String,
    pub(crate) rest: Rest,
}

impl BetaThreadContinueParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(previous_message_id: impl Into<String>) -> Self {
        Self {
            previous_message_id: previous_message_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// Start holding conversation state under this response's `id`.
///
/// On the wire: a JSON object with `"type": "create"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "create")]
#[non_exhaustive]
pub struct BetaThreadCreateParams {
    pub(crate) rest: Rest,
}

impl BetaThreadCreateParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// User-configurable total token budget across contexts.
///
/// On the wire: a JSON object with `"type": "tokens"`.
#[derive(Clone, Object)]
#[wire(request, tag = "tokens")]
#[non_exhaustive]
pub struct BetaTokenTaskBudget {
    /// Total token budget across all contexts in the session.
    pub total: i64,
    /// Remaining tokens in the budget. Use this to track usage across contexts when implementing compaction
    /// client-side. Defaults to total if not provided.
    pub remaining: Nullable<i64>,
    pub(crate) rest: Rest,
}

impl BetaTokenTaskBudget {
    /// Creates a value from its required fields.
    #[must_use]
    #[inline]
    pub fn new(total: i64) -> Self {
        Self {
            total,
            remaining: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Remaining tokens in the budget. Use this to track usage across contexts when implementing compaction
    /// client-side. Defaults to total if not provided.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn remaining(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.remaining = value.into();
        self
    }
}

impl<T: Into<BetaTokenTaskBudget>> From<T> for Nullable<BetaTokenTaskBudget> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Mirrors the API's `BetaResponseToolUseBlockUnion` schema. No params or response type in this version
/// of the SDK holds this type.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum BetaToolsetToolUseBlock {
    /// A JSON object.
    BrowserToolUse(BetaBrowserToolUseBlock),
    /// A JSON object.
    ComputerToolUse(BetaComputerToolUseBlock),
    /// A JSON object with `"type": "tool_use"`.
    ToolUse(BetaToolUseBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl From<BetaBrowserToolUseBlock> for BetaToolsetToolUseBlock {
    #[inline]
    fn from(value: BetaBrowserToolUseBlock) -> Self {
        Self::BrowserToolUse(value)
    }
}

impl From<BetaComputerToolUseBlock> for BetaToolsetToolUseBlock {
    #[inline]
    fn from(value: BetaComputerToolUseBlock) -> Self {
        Self::ComputerToolUse(value)
    }
}

impl From<BetaToolUseBlock> for BetaToolsetToolUseBlock {
    #[inline]
    fn from(value: BetaToolUseBlock) -> Self {
        Self::ToolUse(value)
    }
}

/// Carried by the [`BetaImageBlockParamSource::Url`] variant.
///
/// On the wire: a JSON object with `"type": "url"`.
///
/// [`BetaImageBlockParamSource::Url`]: variant@crate::types::beta::messages::BetaImageBlockParamSource::Url
#[derive(Clone, Object)]
#[wire(request, tag = "url")]
#[non_exhaustive]
pub struct BetaUrlImageSource {
    /// The `url` field.
    pub url: String,
    pub(crate) rest: Rest,
}

impl BetaUrlImageSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            rest: Rest::NONE,
        }
    }
}

/// Carried by the [`BetaRequestDocumentBlockSource::Url`] variant.
///
/// On the wire: a JSON object with `"type": "url"`.
///
/// [`BetaRequestDocumentBlockSource::Url`]: variant@crate::types::beta::messages::BetaRequestDocumentBlockSource::Url
#[derive(Clone, Object)]
#[wire(request, tag = "url")]
#[non_exhaustive]
pub struct BetaUrlPdfSource {
    /// The `url` field.
    pub url: String,
    pub(crate) rest: Rest,
}

impl BetaUrlPdfSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            rest: Rest::NONE,
        }
    }
}

/// The type of the [`BetaWebSearchTool20250305::user_location`], [`BetaWebSearchTool20260209::user_location`],
/// and [`BetaWebSearchTool20260318::user_location`] fields.
///
/// On the wire: a JSON object with `"type": "approximate"`.
///
/// [`BetaWebSearchTool20250305::user_location`]: field@crate::types::beta::messages::BetaWebSearchTool20250305::user_location
/// [`BetaWebSearchTool20260209::user_location`]: field@crate::types::beta::messages::BetaWebSearchTool20260209::user_location
/// [`BetaWebSearchTool20260318::user_location`]: field@crate::types::beta::messages::BetaWebSearchTool20260318::user_location
#[derive(Clone, Default, Object)]
#[wire(both, tag = "approximate")]
#[non_exhaustive]
pub struct BetaUserLocation {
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

impl BetaUserLocation {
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

impl<T: Into<BetaUserLocation>> From<T> for Nullable<BetaUserLocation> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Carried by the [`BetaMessageParam::User`] variant.
///
/// On the wire: a JSON object with `"role": "user"`.
///
/// [`BetaMessageParam::User`]: variant@crate::types::beta::messages::BetaMessageParam::User
#[derive(Clone, Object)]
#[wire(request, constant("role" = "user"))]
#[non_exhaustive]
pub struct BetaUserMessageParam {
    /// The `content` field.
    pub content: BetaMessageContentParam,
    pub(crate) rest: Rest,
}

impl BetaUserMessageParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(content: impl Into<BetaMessageContentParam>) -> Self {
        Self {
            content: content.into(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`content`](field@Self::content). If the field is a string, even an empty one, it
    /// becomes the first item.
    #[must_use]
    pub fn add_block(mut self, value: impl Into<BetaContentBlockParam>) -> Self {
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
#[wire(both, tag = "wait_20261101", constant("name" = "wait"))]
#[non_exhaustive]
pub struct BetaWaitTool20261101 {
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// The longest that one wait may last, in seconds. The model is told this limit. The API does not
    /// enforce it, so your code must end the wait.
    pub max_wait_seconds: Option<i64>,
    pub(crate) rest: Rest,
}

impl BetaWaitTool20261101 {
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
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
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

    /// Returns the `name` field. It is normally `wait`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}
