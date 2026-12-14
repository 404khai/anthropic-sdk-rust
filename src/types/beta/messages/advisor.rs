// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Token usage for an advisor sub-inference iteration.
///
/// On the wire: a JSON object with `"type": "advisor_message"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "advisor_message")]
#[non_exhaustive]
pub struct BetaAdvisorMessageIterationUsage {
    /// Breakdown of cached tokens by TTL
    #[wire(required, lazy)]
    pub cache_creation: Option<BetaCacheCreation>,
    /// The number of input tokens used to create the cache entry.
    #[wire(default = "0")]
    pub cache_creation_input_tokens: i64,
    /// The number of input tokens read from the cache.
    #[wire(default = "0")]
    pub cache_read_input_tokens: i64,
    /// The number of input tokens which were used.
    pub input_tokens: i64,
    /// The model that will complete your prompt.
    ///
    /// See [models](https://docs.anthropic.com/en/docs/models-overview) for additional details and options.
    pub model: Model,
    /// The number of output tokens which were used.
    pub output_tokens: i64,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaAdvisorToolResultBlockContent::RedactedResult`] variant.
///
/// On the wire: a JSON object with `"type": "advisor_redacted_result"`.
///
/// [`BetaAdvisorToolResultBlockContent::RedactedResult`]: variant@crate::types::beta::messages::BetaAdvisorToolResultBlockContent::RedactedResult
#[derive(Clone, Object)]
#[wire(reply, tag = "advisor_redacted_result")]
#[non_exhaustive]
pub struct BetaAdvisorRedactedResultBlock {
    /// Opaque blob containing the advisor's output. Round-trip verbatim; do not inspect or modify.
    pub encrypted_content: String,
    /// The advisor sub-inference's stop reason (same values as the top-level message `stop_reason`).
    #[wire(required)]
    pub stop_reason: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaAdvisorToolResultBlockParamContent::RedactedResult`] variant.
///
/// On the wire: a JSON object with `"type": "advisor_redacted_result"`.
///
/// [`BetaAdvisorToolResultBlockParamContent::RedactedResult`]: variant@crate::types::beta::messages::BetaAdvisorToolResultBlockParamContent::RedactedResult
#[derive(Clone, Object)]
#[wire(request, tag = "advisor_redacted_result")]
#[non_exhaustive]
pub struct BetaAdvisorRedactedResultBlockParam {
    /// Opaque blob produced by a prior response; must be round-tripped verbatim.
    pub encrypted_content: String,
    /// The `stop_reason` field.
    pub stop_reason: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaAdvisorRedactedResultBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(encrypted_content: impl Into<String>) -> Self {
        Self {
            encrypted_content: encrypted_content.into(),
            stop_reason: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Sets [`stop_reason`](field@Self::stop_reason).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn stop_reason(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.stop_reason = value.into();
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaAdvisorRedactedResultBlock> for BetaAdvisorRedactedResultBlockParam {
    #[inline]
    fn from(value: BetaAdvisorRedactedResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            encrypted_content: value.encrypted_content,
            stop_reason: Nullable::some_or_unset(value.stop_reason),
            rest: value
                .rest
                .convert(BetaAdvisorRedactedResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`BetaAdvisorToolResultBlockContent::Result`] variant.
///
/// On the wire: a JSON object with `"type": "advisor_result"`.
///
/// [`BetaAdvisorToolResultBlockContent::Result`]: variant@crate::types::beta::messages::BetaAdvisorToolResultBlockContent::Result
#[derive(Clone, Object)]
#[wire(reply, tag = "advisor_result")]
#[non_exhaustive]
pub struct BetaAdvisorResultBlock {
    /// The advisor sub-inference's stop reason (same values as the top-level message `stop_reason`).
    /// `max_tokens` indicates the advisor's output was truncated at the tool's `max_tokens` value or
    /// the advisor model's policy cap.
    #[wire(required)]
    pub stop_reason: Option<String>,
    /// The `text` field.
    pub text: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaAdvisorToolResultBlockParamContent::Result`] variant.
///
/// On the wire: a JSON object with `"type": "advisor_result"`.
///
/// [`BetaAdvisorToolResultBlockParamContent::Result`]: variant@crate::types::beta::messages::BetaAdvisorToolResultBlockParamContent::Result
#[derive(Clone, Object)]
#[wire(request, tag = "advisor_result")]
#[non_exhaustive]
pub struct BetaAdvisorResultBlockParam {
    /// The `text` field.
    pub text: String,
    /// The `stop_reason` field.
    pub stop_reason: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaAdvisorResultBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            stop_reason: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Sets [`stop_reason`](field@Self::stop_reason).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn stop_reason(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.stop_reason = value.into();
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaAdvisorResultBlock> for BetaAdvisorResultBlockParam {
    #[inline]
    fn from(value: BetaAdvisorResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            text: value.text,
            stop_reason: Nullable::some_or_unset(value.stop_reason),
            rest: value
                .rest
                .convert(BetaAdvisorResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`BetaToolUnion::Advisor20260301`], [`MessageCountTokensTool::Advisor20260301`], and
/// [`BetaResponseToolUnion::Advisor20260301`] variants.
///
/// On the wire: a JSON object with `"type": "advisor_20260301"` and `"name": "advisor"`.
///
/// [`BetaToolUnion::Advisor20260301`]: variant@crate::types::beta::messages::BetaToolUnion::Advisor20260301
/// [`BetaResponseToolUnion::Advisor20260301`]: variant@crate::types::beta::messages::BetaResponseToolUnion::Advisor20260301
/// [`MessageCountTokensTool::Advisor20260301`]: variant@crate::types::beta::messages::MessageCountTokensTool::Advisor20260301
#[derive(Clone, Object)]
#[wire(both, tag = "advisor_20260301", constant("name" = "advisor"))]
#[non_exhaustive]
pub struct BetaAdvisorTool20260301 {
    /// The model that will complete your prompt.
    ///
    /// See [models](https://docs.anthropic.com/en/docs/models-overview) for additional details and options.
    pub model: Model,
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<BetaAllowedCaller>>,
    /// Create a cache control breakpoint at this content block.
    #[wire(lazy)]
    pub cache_control: Nullable<BetaCacheControl>,
    /// Caching for the advisor's own prompt. When set, each advisor call writes a cache entry at the
    /// given TTL so subsequent calls in the same conversation read the stable prefix. When omitted,
    /// the advisor prompt is not cached.
    #[wire(lazy)]
    pub caching: Nullable<BetaAdvisorTool20260301Caching>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// Bounds the advisor's total output (thinking \+ text) per call. When the advisor hits this cap,
    /// the returned advisor_result or advisor_redacted_result block carries stop_reason='max_tokens',
    /// and a truncation note is appended to the advice text the worker model sees (inside the encrypted
    /// blob in redacted mode). When set, the API also passes the advisor its remaining-token budget,
    /// so the advisor shapes its output toward the cap. When omitted, the advisor model's default output
    /// cap applies and the API doesn't pass a budget.
    pub max_tokens: Nullable<i64>,
    /// Maximum number of times the tool can be used in the API request.
    pub max_uses: Nullable<i64>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaAdvisorTool20260301 {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(model: impl Into<Model>) -> Self {
        Self {
            model: model.into(),
            allowed_callers: None,
            cache_control: Nullable::Unset,
            caching: Nullable::Unset,
            defer_loading: None,
            max_tokens: Nullable::Unset,
            max_uses: Nullable::Unset,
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

    /// Caching for the advisor's own prompt. When set, each advisor call writes a cache entry at the
    /// given TTL so subsequent calls in the same conversation read the stable prefix. When omitted,
    /// the advisor prompt is not cached.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn caching(
        mut self,
        value: impl crate::IntoNullable<BetaAdvisorTool20260301Caching>,
    ) -> Self {
        self.caching = value.into();
        self
    }

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// Bounds the advisor's total output (thinking \+ text) per call. When the advisor hits this cap,
    /// the returned advisor_result or advisor_redacted_result block carries stop_reason='max_tokens',
    /// and a truncation note is appended to the advice text the worker model sees (inside the encrypted
    /// blob in redacted mode). When set, the API also passes the advisor its remaining-token budget,
    /// so the advisor shapes its output toward the cap. When omitted, the advisor model's default output
    /// cap applies and the API doesn't pass a budget.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_tokens(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_tokens = value.into();
        self
    }

    /// Maximum number of times the tool can be used in the API request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_uses(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_uses = value.into();
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Returns the `name` field. It is normally `advisor`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Caching for the advisor's own prompt. When set, each advisor call writes a cache entry at the given
/// TTL so subsequent calls in the same conversation read the stable prefix. When omitted, the advisor
/// prompt is not cached.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaAdvisorTool20260301Caching {
    /// `"type": "ephemeral"`
    #[wire("ephemeral")]
    Ephemeral(BetaCacheControlEphemeral),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaAdvisorTool20260301Caching {
    /// Creates a value whose `type` field is `ephemeral`.
    #[must_use]
    #[inline]
    pub fn ephemeral() -> Self {
        Self::Ephemeral(BetaCacheControlEphemeral::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Ephemeral(_) => "ephemeral",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaCacheControlEphemeral> for BetaAdvisorTool20260301Caching {
    #[inline]
    fn from(value: BetaCacheControlEphemeral) -> Self {
        Self::Ephemeral(value)
    }
}

impl TryFrom<serde_json::Value> for BetaAdvisorTool20260301Caching {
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

impl<T: Into<BetaAdvisorTool20260301Caching>> From<T> for Nullable<BetaAdvisorTool20260301Caching> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Carried by the [`BetaContentBlock::AdvisorToolResult`] and [`BetaContentBlockStartEventContentBlock::AdvisorToolResult`] variants.
///
/// On the wire: a JSON object with `"type": "advisor_tool_result"`.
///
/// [`BetaContentBlock::AdvisorToolResult`]: variant@crate::types::beta::messages::BetaContentBlock::AdvisorToolResult
/// [`BetaContentBlockStartEventContentBlock::AdvisorToolResult`]: variant@crate::types::beta::messages::BetaContentBlockStartEventContentBlock::AdvisorToolResult
#[derive(Clone, Object)]
#[wire(reply, tag = "advisor_tool_result")]
#[non_exhaustive]
pub struct BetaAdvisorToolResultBlock {
    /// The `content` field.
    #[wire(lazy)]
    pub content: BetaAdvisorToolResultBlockContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaAdvisorToolResultBlock::content`] field.
///
/// [`BetaAdvisorToolResultBlock::content`]: field@crate::types::beta::messages::BetaAdvisorToolResultBlock::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum BetaAdvisorToolResultBlockContent {
    /// A JSON object with `"type": "advisor_tool_result_error"`.
    Error(BetaAdvisorToolResultErrorObject),
    /// A JSON object with `"type": "advisor_result"`.
    Result(BetaAdvisorResultBlock),
    /// A JSON object with `"type": "advisor_redacted_result"`.
    RedactedResult(BetaAdvisorRedactedResultBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaAdvisorToolResultBlockContent {
    /// Returns the `type` of the variant, or `""` if it has none (for example, if the value is not
    /// a JSON object). For `Unknown`, returns the `type` field of the JSON.
    #[must_use]
    #[inline]
    pub fn kind(&self) -> &str {
        match self {
            Self::Error(_) => "advisor_tool_result_error",
            Self::Result(_) => "advisor_result",
            Self::RedactedResult(_) => "advisor_redacted_result",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `stop_reason` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn stop_reason(&self) -> Option<&str> {
        match self {
            Self::Result(value) => value.stop_reason.as_deref(),
            Self::RedactedResult(value) => value.stop_reason.as_deref(),
            Self::Unknown(value) => value.as_json()["stop_reason"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaAdvisorToolResultErrorObject> for BetaAdvisorToolResultBlockContent {
    #[inline]
    fn from(value: BetaAdvisorToolResultErrorObject) -> Self {
        Self::Error(value)
    }
}

impl From<BetaAdvisorResultBlock> for BetaAdvisorToolResultBlockContent {
    #[inline]
    fn from(value: BetaAdvisorResultBlock) -> Self {
        Self::Result(value)
    }
}

impl From<BetaAdvisorRedactedResultBlock> for BetaAdvisorToolResultBlockContent {
    #[inline]
    fn from(value: BetaAdvisorRedactedResultBlock) -> Self {
        Self::RedactedResult(value)
    }
}

/// Carried by the [`BetaContentBlockParam::AdvisorToolResult`] variant.
///
/// On the wire: a JSON object with `"type": "advisor_tool_result"`.
///
/// [`BetaContentBlockParam::AdvisorToolResult`]: variant@crate::types::beta::messages::BetaContentBlockParam::AdvisorToolResult
#[derive(Clone, Object)]
#[wire(request, tag = "advisor_tool_result")]
#[non_exhaustive]
pub struct BetaAdvisorToolResultBlockParam {
    /// The `content` field.
    pub content: BetaAdvisorToolResultBlockParamContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    pub(crate) rest: Rest,
}

impl BetaAdvisorToolResultBlockParam {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }
}

/// A builder for [`BetaAdvisorToolResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `tool_use_id`
#[must_use]
pub struct BetaAdvisorToolResultBlockParamBuilder<_S>(
    BetaAdvisorToolResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum tool_use_id {}

    impl BetaAdvisorToolResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaAdvisorToolResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaAdvisorToolResultBlockParamBuilder<(Unset<content>, Unset<tool_use_id>)> {
            let blank = Self {
                content: Wire::empty(),
                tool_use_id: Wire::empty(),
                cache_control: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaAdvisorToolResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaAdvisorToolResultBlockParamBuilder<(_S1, _S2)> {
    /// Sets [`content`](field@BetaAdvisorToolResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl Into<BetaAdvisorToolResultBlockParamContent>,
    ) -> BetaAdvisorToolResultBlockParamBuilder<(Set, _S2)> {
        self.0.content = value.into();
        BetaAdvisorToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`tool_use_id`](field@BetaAdvisorToolResultBlockParam::tool_use_id).
    #[inline]
    pub fn tool_use_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaAdvisorToolResultBlockParamBuilder<(_S1, Set)> {
        self.0.tool_use_id = value.into();
        BetaAdvisorToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaAdvisorToolResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaAdvisorToolResultBlockParamBuilder<_S> {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaAdvisorToolResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaAdvisorToolResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaAdvisorToolResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaAdvisorToolResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaAdvisorToolResultBlock> for BetaAdvisorToolResultBlockParam {
    #[inline]
    fn from(value: BetaAdvisorToolResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content.into(),
            tool_use_id: value.tool_use_id,
            cache_control: Nullable::Unset,
            rest: value
                .rest
                .convert(BetaAdvisorToolResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`BetaAdvisorToolResultBlockParam::content`] field.
///
/// [`BetaAdvisorToolResultBlockParam::content`]: field@crate::types::beta::messages::BetaAdvisorToolResultBlockParam::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaAdvisorToolResultBlockParamContent {
    /// A JSON object with `"type": "advisor_tool_result_error"`.
    Error(BetaAdvisorToolResultErrorParam),
    /// A JSON object with `"type": "advisor_result"`.
    Result(BetaAdvisorResultBlockParam),
    /// A JSON object with `"type": "advisor_redacted_result"`.
    RedactedResult(BetaAdvisorRedactedResultBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaAdvisorToolResultBlockParamContent {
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
            Self::Error(_) => "advisor_tool_result_error",
            Self::Result(_) => "advisor_result",
            Self::RedactedResult(_) => "advisor_redacted_result",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `stop_reason` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn stop_reason(&self) -> Option<&str> {
        match self {
            Self::Result(value) => value.stop_reason.as_deref().into_option(),
            Self::RedactedResult(value) => value.stop_reason.as_deref().into_option(),
            Self::Unknown(value) => value.as_json()["stop_reason"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaAdvisorToolResultErrorParam> for BetaAdvisorToolResultBlockParamContent {
    #[inline]
    fn from(value: BetaAdvisorToolResultErrorParam) -> Self {
        Self::Error(value)
    }
}

impl From<BetaAdvisorResultBlockParam> for BetaAdvisorToolResultBlockParamContent {
    #[inline]
    fn from(value: BetaAdvisorResultBlockParam) -> Self {
        Self::Result(value)
    }
}

impl From<BetaAdvisorRedactedResultBlockParam> for BetaAdvisorToolResultBlockParamContent {
    #[inline]
    fn from(value: BetaAdvisorRedactedResultBlockParam) -> Self {
        Self::RedactedResult(value)
    }
}

impl TryFrom<serde_json::Value> for BetaAdvisorToolResultBlockParamContent {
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
impl From<BetaAdvisorToolResultBlockContent> for BetaAdvisorToolResultBlockParamContent {
    #[inline]
    fn from(value: BetaAdvisorToolResultBlockContent) -> Self {
        match value {
            BetaAdvisorToolResultBlockContent::Error(value) => Self::Error(value.into()),
            BetaAdvisorToolResultBlockContent::Result(value) => Self::Result(value.into()),
            BetaAdvisorToolResultBlockContent::RedactedResult(value) => {
                Self::RedactedResult(value.into())
            }
            BetaAdvisorToolResultBlockContent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// The type of the [`BetaAdvisorToolResultErrorObject::error_code`] and [`BetaAdvisorToolResultErrorParam::error_code`] fields.
///
/// [`BetaAdvisorToolResultErrorParam::error_code`]: field@crate::types::beta::messages::BetaAdvisorToolResultErrorParam::error_code
/// [`BetaAdvisorToolResultErrorObject::error_code`]: field@crate::types::beta::messages::BetaAdvisorToolResultErrorObject::error_code
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaAdvisorToolResultErrorCode {
    /// Wire value: `max_uses_exceeded`.
    MaxUsesExceeded,
    /// Wire value: `prompt_too_long`.
    PromptTooLong,
    /// Wire value: `too_many_requests`.
    TooManyRequests,
    /// Wire value: `overloaded`.
    Overloaded,
    /// Wire value: `unavailable`.
    Unavailable,
    /// Wire value: `execution_time_exceeded`.
    ExecutionTimeExceeded,
    /// Wire value: `model_not_found`.
    ModelNotFound,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaAdvisorToolResultErrorCode {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::MaxUsesExceeded => "max_uses_exceeded",
            Self::PromptTooLong => "prompt_too_long",
            Self::TooManyRequests => "too_many_requests",
            Self::Overloaded => "overloaded",
            Self::Unavailable => "unavailable",
            Self::ExecutionTimeExceeded => "execution_time_exceeded",
            Self::ModelNotFound => "model_not_found",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "max_uses_exceeded",
            "prompt_too_long",
            "too_many_requests",
            "overloaded",
            "unavailable",
            "execution_time_exceeded",
            "model_not_found",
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
            "max_uses_exceeded" => Some(Self::MaxUsesExceeded),
            "prompt_too_long" => Some(Self::PromptTooLong),
            "too_many_requests" => Some(Self::TooManyRequests),
            "overloaded" => Some(Self::Overloaded),
            "unavailable" => Some(Self::Unavailable),
            "execution_time_exceeded" => Some(Self::ExecutionTimeExceeded),
            "model_not_found" => Some(Self::ModelNotFound),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaAdvisorToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaAdvisorToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaAdvisorToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaAdvisorToolResultErrorCode {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaAdvisorToolResultErrorCode {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaAdvisorToolResultErrorCode {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaAdvisorToolResultBlockContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "advisor_tool_result_error"`.
///
/// [`BetaAdvisorToolResultBlockContent::Error`]: variant@crate::types::beta::messages::BetaAdvisorToolResultBlockContent::Error
#[derive(Clone, Object)]
#[wire(reply, tag = "advisor_tool_result_error")]
#[non_exhaustive]
pub struct BetaAdvisorToolResultErrorObject {
    /// The `error_code` field.
    pub error_code: BetaAdvisorToolResultErrorCode,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaAdvisorToolResultBlockParamContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "advisor_tool_result_error"`.
///
/// [`BetaAdvisorToolResultBlockParamContent::Error`]: variant@crate::types::beta::messages::BetaAdvisorToolResultBlockParamContent::Error
#[derive(Clone, Object)]
#[wire(request, tag = "advisor_tool_result_error")]
#[non_exhaustive]
pub struct BetaAdvisorToolResultErrorParam {
    /// The `error_code` field.
    pub error_code: BetaAdvisorToolResultErrorCode,
    pub(crate) rest: Rest,
}

impl BetaAdvisorToolResultErrorParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(error_code: impl Into<BetaAdvisorToolResultErrorCode>) -> Self {
        Self {
            error_code: error_code.into(),
            rest: Rest::NONE,
        }
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaAdvisorToolResultErrorObject> for BetaAdvisorToolResultErrorParam {
    #[inline]
    fn from(value: BetaAdvisorToolResultErrorObject) -> Self {
        crate::wire::promote_unknown_fields(Self {
            error_code: value.error_code,
            rest: value
                .rest
                .convert(BetaAdvisorToolResultErrorObject::SHAPE, Self::SHAPE),
        })
    }
}
