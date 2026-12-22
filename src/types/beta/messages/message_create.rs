// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Container identifier for reuse across requests.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum MessageCreateContainer {
    /// Container parameters with skills to be loaded.
    Container(BetaContainerParams),
    /// A JSON string.
    String(String),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl MessageCreateContainer {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }
}

impl From<String> for MessageCreateContainer {
    #[inline]
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for MessageCreateContainer {
    #[inline]
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}

impl From<&String> for MessageCreateContainer {
    #[inline]
    fn from(value: &String) -> Self {
        Self::String(value.into())
    }
}

impl From<BetaContainerParams> for MessageCreateContainer {
    #[inline]
    fn from(value: BetaContainerParams) -> Self {
        Self::Container(value)
    }
}

impl TryFrom<Value> for MessageCreateContainer {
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

impl<T: Into<MessageCreateContainer>> From<T> for Nullable<MessageCreateContainer> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The `fallback_credit_token` from a prior refusal's `stop_details`.
///
/// When a preceding request was refused and returned a `fallback_credit_token`, pass that code here
/// on the retry to have the retry's cache-creation tokens for the prefix that was warm on the refused
/// model billed at the cache-read rate. Must be redeemed by the same organization and workspace, with
/// the same request body (optionally extended by one appended `assistant` message whose content is the
/// partial text — with any trailing whitespace stripped from the final text block — and paired server-tool
/// blocks streamed before the refusal; the appended-assistant form is not available for requests with
/// `output_format` set or forced `tool_choice`), on an eligible fallback model, on the same platform,
/// and within 5 minutes of the refusal; a mismatch is a 400\. A token minted mid-server-tool-loop whose
/// partial content was continuable may only be redeemed with the appended-assistant form — if an exact-body
/// retry is rejected with a 400 saying the token must be redeemed by continuing the partial response,
/// retry with the appended-assistant form instead.
///
/// When the appended-assistant form is used on a model that otherwise disallows assistant-turn prefill,
/// this token also authorizes that one prefill.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum MessageCreateFallbackCreditToken {
    /// A JSON string.
    String(String),
    /// Object form of `fallback_credit_token`: the token plus a redemption mode.
    FallbackCreditToken(BetaFallbackCreditTokenParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl MessageCreateFallbackCreditToken {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }
}

impl From<String> for MessageCreateFallbackCreditToken {
    #[inline]
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for MessageCreateFallbackCreditToken {
    #[inline]
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}

impl From<&String> for MessageCreateFallbackCreditToken {
    #[inline]
    fn from(value: &String) -> Self {
        Self::String(value.into())
    }
}

impl From<BetaFallbackCreditTokenParam> for MessageCreateFallbackCreditToken {
    #[inline]
    fn from(value: BetaFallbackCreditTokenParam) -> Self {
        Self::FallbackCreditToken(value)
    }
}

impl TryFrom<Value> for MessageCreateFallbackCreditToken {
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

impl<T: Into<MessageCreateFallbackCreditToken>> From<T>
    for Nullable<MessageCreateFallbackCreditToken>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Determines whether to use priority capacity (if available) or standard capacity for this request.
///
/// Anthropic offers different levels of service for your API requests. See [service-tiers](https://platform.claude.com/docs/en/api/service-tiers)
/// for details.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum MessageCreateServiceTier {
    /// Wire value: `auto`.
    Auto,
    /// Wire value: `standard_only`.
    StandardOnly,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl MessageCreateServiceTier {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => "auto",
            Self::StandardOnly => "standard_only",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["auto", "standard_only"]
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
            "auto" => Some(Self::Auto),
            "standard_only" => Some(Self::StandardOnly),
            _ => None,
        }
    }
}

impl TryFrom<&str> for MessageCreateServiceTier {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for MessageCreateServiceTier {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for MessageCreateServiceTier {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for MessageCreateServiceTier {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for MessageCreateServiceTier {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for MessageCreateServiceTier {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(MessageCreateServiceTier);

/// System prompt.
///
/// A system prompt is a way of providing context and instructions to Claude, such as specifying a particular
/// goal or role. See our [guide to system prompts](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices#give-claude-a-role).
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum MessageCreateSystem {
    /// A JSON string.
    Text(String),
    /// A JSON array.
    Blocks(Vec<BetaTextBlockParam>),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl MessageCreateSystem {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Appends an item. If `self` is a string, even an empty one, it becomes the first item.
    pub fn push(&mut self, value: impl Into<BetaTextBlockParam>) {
        let value = value.into();
        match self {
            Self::Blocks(list) => list.push(value),
            Self::Text(text) => {
                *self = Self::Blocks(vec![std::mem::take(text).into(), value]);
            }
            Self::Unknown(kind) => kind.push(&value),
        }
    }
}

impl From<String> for MessageCreateSystem {
    #[inline]
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for MessageCreateSystem {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<&String> for MessageCreateSystem {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Text(value.into())
    }
}

impl TryFrom<Value> for MessageCreateSystem {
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

impl<T: Into<BetaTextBlockParam>, const N: usize> From<[T; N]> for MessageCreateSystem {
    fn from(values: [T; N]) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaTextBlockParam>> From<Vec<T>> for MessageCreateSystem {
    #[inline]
    fn from(values: Vec<T>) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaTextBlockParam>> FromIterator<T> for MessageCreateSystem {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        Self::Blocks(values.into_iter().map(Into::into).collect())
    }
}

crate::optional::values!(MessageCreateSystem);

/// Parameters for [`Messages::create`](crate::resources::beta::messages::Messages::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. A `stream` key is ignored: the method you call decides
/// whether the response is streamed. Unknown keys in deserialized JSON are kept and sent with the request.
#[derive(Clone, Object)]
#[wire(request, ignore = "stream")]
#[non_exhaustive]
pub struct MessageCreateParams {
    /// The model that will complete your prompt.
    ///
    /// See [models](https://docs.anthropic.com/en/docs/models-overview) for additional details and options.
    pub model: Model,
    /// Input messages.
    ///
    /// Our models are trained to operate on alternating `user` and `assistant` conversational turns.
    /// When creating a new `Message`, you specify the prior conversational turns with the `messages`
    /// parameter, and the model then generates the next `Message` in the conversation. Consecutive `user`
    /// or `assistant` turns in your request will be combined into a single turn.
    ///
    /// Each input message must be an object with a `role` and `content`. You can specify a single `user`-role
    /// message, or you can include multiple `user` and `assistant` messages.
    ///
    /// If the final message uses the `assistant` role, the response content will continue immediately
    /// from the content in that message. This can be used to constrain part of the model's response.
    /// This is called prefill. On models that don't support prefill, creating a message that ends with
    /// a partial `assistant` response returns a 400 error. See [Prefill not supported](https://platform.claude.com/docs/en/api/errors#prefill-not-supported).
    ///
    /// Example with a single `user` message:
    ///
    /// ```json
    /// [{"role": "user", "content": "Hello, Claude"}]
    /// ```
    ///
    /// Example with multiple conversational turns:
    ///
    /// ```json
    /// [
    ///   {"role": "user", "content": "Hello there."},
    ///   {"role": "assistant", "content": "Hi, I'm Claude. How can I help you?"},
    ///   {"role": "user", "content": "Can you explain LLMs in plain English?"},
    /// ]
    /// ```
    ///
    /// Example with a partially-filled response from Claude, for models that support prefill:
    ///
    /// ```json
    /// [
    ///   {"role": "user", "content": "What's the Greek name for Sun? (A) Sol (B) Helios (C) Sun"},
    ///   {"role": "assistant", "content": "The best answer is ("},
    /// ]
    /// ```
    ///
    /// Each input message `content` may be either a single `string` or an array of content blocks, where
    /// each block has a specific `type`. Using a `string` for `content` is shorthand for an array of
    /// one content block of type `"text"`. The following input messages are equivalent:
    ///
    /// ```json
    /// {"role": "user", "content": "Hello, Claude"}
    /// ```
    ///
    /// ```json
    /// {"role": "user", "content": [{"type": "text", "text": "Hello, Claude"}]}
    /// ```
    ///
    /// See [input examples](https://platform.claude.com/docs/en/build-with-claude/working-with-messages).
    ///
    /// Note that if you want to include a [system prompt](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices#give-claude-a-role),
    /// you can use the top-level `system` parameter.
    ///
    /// There is a limit of 100,000 messages in a single request.
    pub messages: Vec<BetaMessageParam>,
    /// The maximum number of tokens to generate before stopping.
    ///
    /// Note that our models may stop _before_ reaching this maximum. The limit applies to each call
    /// to the requested model. A request that uses server tools can call the model more than once, so
    /// `usage.output_tokens` can exceed `max_tokens`.
    ///
    /// Set to `0` to populate the [prompt cache](https://platform.claude.com/docs/en/build-with-claude/prompt-caching#pre-warming-the-cache)
    /// without generating a response.
    ///
    /// Different models have different maximum values for this parameter. See [models](https://platform.claude.com/docs/en/about-claude/models/overview)
    /// for details.
    pub max_tokens: i64,
    /// Declares which organization is billed for this request. `{"type": "billing_policy", "bill_to": "user_profile"}`
    /// bills the customer behind the user profile named in the `anthropic-user-profile-id` header, instead
    /// of your organization. If that customer has not linked an Anthropic organization to the profile,
    /// or has not allowed your organization to bill it, the request is rejected rather than billed to
    /// you. Omit the field, or send `"bill_to": "self"` (the default), to be billed as usual.
    ///
    /// Message Batches does not currently support billing the customer behind a user profile. In a batch,
    /// omit the field or send `"bill_to": "self"`. A request in a batch that sets `"bill_to": "user_profile"`
    /// gets an `errored` result with an `invalid_request_error`, nobody is billed for it, and the batch's
    /// other requests run as usual.
    pub billing_policy: Nullable<BetaBillingPolicy>,
    /// Top-level cache control automatically applies a cache_control marker to the last cacheable block
    /// in the request.
    pub cache_control: Nullable<BetaCacheControl>,
    /// Compaction configuration.
    ///
    /// When set on `POST /v1/messages`, the request is a compaction request: the conversation in `messages`
    /// is summarized and the response holds only the resulting `compaction` block (`stop_reason` `"compaction"`),
    /// which later requests send first in `messages` in place of the messages it summarizes. `POST /v1/messages/count_tokens`
    /// accepts this parameter and ignores it: the count it returns is for the conversation in `messages`
    /// as sent. Cannot be combined with `context_management`.
    pub compaction: Nullable<BetaCompactionConfig>,
    /// Container identifier for reuse across requests.
    pub container: Nullable<MessageCreateContainer>,
    /// Context management configuration.
    ///
    /// This allows you to control how Claude manages context across multiple requests, such as whether
    /// to clear function results or not.
    pub context_management: Nullable<BetaContextManagementConfig>,
    /// Request-level diagnostics. Supply `previous_message_id` to have the response include `diagnostics.cache_miss_reason`
    /// explaining any prompt-cache divergence from that prior request.
    pub diagnostics: Nullable<BetaDiagnosticsParam>,
    /// The `fallback_credit_token` from a prior refusal's `stop_details`.
    ///
    /// When a preceding request was refused and returned a `fallback_credit_token`, pass that code here
    /// on the retry to have the retry's cache-creation tokens for the prefix that was warm on the refused
    /// model billed at the cache-read rate. Must be redeemed by the same organization and workspace,
    /// with the same request body (optionally extended by one appended `assistant` message whose content
    /// is the partial text — with any trailing whitespace stripped from the final text block — and paired
    /// server-tool blocks streamed before the refusal; the appended-assistant form is not available for
    /// requests with `output_format` set or forced `tool_choice`), on an eligible fallback model, on
    /// the same platform, and within 5 minutes of the refusal; a mismatch is a 400\. A token minted mid-server-tool-loop
    /// whose partial content was continuable may only be redeemed with the appended-assistant form —
    /// if an exact-body retry is rejected with a 400 saying the token must be redeemed by continuing
    /// the partial response, retry with the appended-assistant form instead.
    ///
    /// When the appended-assistant form is used on a model that otherwise disallows assistant-turn prefill,
    /// this token also authorizes that one prefill.
    #[wire(secret)]
    pub fallback_credit_token: Nullable<MessageCreateFallbackCreditToken>,
    /// Opt-in server-side retry on one or more substitute models when the requested model declines for
    /// policy reasons. Tried in order: if the first entry also declines, the second is tried, and so
    /// on. Some models don't support fallbacks; on those models, a list of fallback models returns a
    /// 400 error. See [Server-side fallback](https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback#server-side-fallback).
    /// The string "default" requests the requested model's server-defined default fallback configuration.
    /// On a model that doesn't support fallbacks, the request runs on the requested model alone, so
    /// a declined request stays declined.
    pub fallbacks: Nullable<BetaFallbacksParam>,
    /// Specifies the geographic region for inference processing. If not specified, the workspace's `default_inference_geo`
    /// is used.
    pub inference_geo: Nullable<String>,
    /// MCP servers to be utilized in this request
    pub mcp_servers: Option<Vec<BetaRequestMcpServerUrlDefinition>>,
    /// An object describing metadata about the request.
    pub metadata: Option<BetaMetadata>,
    /// Configuration options for the model's output, such as the output format.
    pub output_config: Option<BetaOutputConfig>,
    /// A schema to specify Claude's output format in responses. `output_config.format` replaces this
    /// parameter. See [structured outputs](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)
    #[deprecated(
        note = "Use `output_config.format` instead. This parameter will be removed in a future release."
    )]
    pub output_format: Nullable<BetaJsonOutputFormat>,
    /// With `{"type": "enabled"}`, a response that stops at `max_tokens`, the server timeout, `pause_turn`
    /// or a refusal leaves any incomplete block out of `content`, and `stop_details.resumption` says
    /// whether a token continues the turn. After a refusal, the token is for another model. `{"type": "disabled"}`,
    /// the default, returns no token.
    pub resumption: Nullable<BetaResumptionParam>,
    /// How many minutes the server works on the request: an integer from 15 to 60\. The default is 60\.
    /// The value is an upper bound and is not precise. A request that is still running at the timeout
    /// ends in a `timeout_error`. With `resumption` enabled, it ends with `stop_reason: "server_timeout"`
    /// instead, unless it has no new output or the server cannot stop it cleanly. A client that enables
    /// `resumption` can set its own timeout to the same value.
    pub server_timeout_minutes: Nullable<i64>,
    /// Determines whether to use priority capacity (if available) or standard capacity for this request.
    ///
    /// Anthropic offers different levels of service for your API requests. See [service-tiers](https://platform.claude.com/docs/en/api/service-tiers)
    /// for details.
    pub service_tier: Option<MessageCreateServiceTier>,
    /// The inference speed mode for this request. `"fast"` enables high output-tokens-per-second inference.
    ///
    /// Some models require the `fast-mode-2026-02-01` beta header when `speed` is `"fast"`. See [fast
    /// mode](https://platform.claude.com/docs/en/build-with-claude/fast-mode) for which models.
    pub speed: Nullable<BetaSpeed>,
    /// Custom text sequences that will cause the model to stop generating.
    ///
    /// Our models will normally stop when they have naturally completed their turn, which will result
    /// in a response `stop_reason` of `"end_turn"`.
    ///
    /// If you want the model to stop generating when it encounters custom strings of text, you can use
    /// the `stop_sequences` parameter. If the model encounters one of the custom sequences, the response
    /// `stop_reason` value will be `"stop_sequence"` and the response `stop_sequence` value will contain
    /// the matched stop sequence.
    pub stop_sequences: Option<Vec<String>>,
    /// System prompt.
    ///
    /// A system prompt is a way of providing context and instructions to Claude, such as specifying
    /// a particular goal or role. See our [guide to system prompts](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices#give-claude-a-role).
    pub system: Option<MessageCreateSystem>,
    /// Configuration for Claude's thinking.
    ///
    /// With `{"type": "adaptive"}`, Claude decides when and how much to think. With `{"type": "enabled"}`
    /// (manual extended thinking), you set a `budget_tokens` of at least 1,024. Thinking tokens count
    /// toward your `max_tokens` limit.
    ///
    /// Which `type` values are accepted, and what happens when you omit `thinking`, depend on the model.
    /// See [thinking](https://platform.claude.com/docs/en/build-with-claude/thinking#configuring-thinking)
    /// for each model's behavior.
    pub thinking: Option<BetaThinkingConfigParam>,
    /// Server-held conversation state (a Thread). `{"type": "create"}` asks the server to hold this
    /// conversation's state under the response's `id`; `{"type": "continue", "previous_message_id": ...}`
    /// resumes from a previous response so only the new turn's messages are sent. The response shape
    /// is unchanged.
    pub thread: Nullable<BetaMessageThreadParam>,
    /// How the model should use the provided tools. The model can use a specific tool, any available
    /// tool, decide by itself, or not use tools at all.
    pub tool_choice: Option<BetaToolChoice>,
    /// Definitions of tools that the model may use.
    ///
    /// If you include `tools` in your API request, the model may return `tool_use` content blocks that
    /// represent the model's use of those tools. You can then run those tools using the tool input generated
    /// by the model and then optionally return results back to the model using `tool_result` content blocks.
    ///
    /// There are two types of tools: **client tools** and **server tools**. The behavior described below
    /// applies to client tools. For [server tools](https://platform.claude.com/docs/en/agents-and-tools/tool-use/server-tools),
    /// see their individual documentation as each has its own behavior (e.g., the [web search tool](https://platform.claude.com/docs/en/agents-and-tools/tool-use/web-search-tool)).
    ///
    /// Each tool definition includes:
    ///
    /// * `name`: Name of the tool.
    /// * `description`: Optional, but strongly-recommended description of the tool.
    /// * `input_schema`: [JSON schema](https://json-schema.org/draft/2020-12) for the tool `input` shape that the model will produce in `tool_use` output content blocks.
    ///
    /// For example, if you defined `tools` as:
    ///
    /// ```json
    /// [
    ///   {
    ///     "name": "get_stock_price",
    ///     "description": "Get the current stock price for a given ticker symbol.",
    ///     "input_schema": {
    ///       "type": "object",
    ///       "properties": {
    ///         "ticker": {
    ///           "type": "string",
    ///           "description": "The stock ticker symbol, e.g. AAPL for Apple Inc."
    ///         }
    ///       },
    ///       "required": ["ticker"]
    ///     }
    ///   }
    /// ]
    /// ```
    ///
    /// And then asked the model "What's the S&P 500 at today?", the model might produce `tool_use` content
    /// blocks in the response like this:
    ///
    /// ```json
    /// [
    ///   {
    ///     "type": "tool_use",
    ///     "id": "toolu_01D7FLrfh4GYq7yT1ULFeyMV",
    ///     "name": "get_stock_price",
    ///     "input": { "ticker": "^GSPC" }
    ///   }
    /// ]
    /// ```
    ///
    /// You might then run your `get_stock_price` tool with `{"ticker": "^GSPC"}` as an input, and return
    /// the following back to the model in a subsequent `user` message:
    ///
    /// ```json
    /// [
    ///   {
    ///     "type": "tool_result",
    ///     "tool_use_id": "toolu_01D7FLrfh4GYq7yT1ULFeyMV",
    ///     "content": "259.75 USD"
    ///   }
    /// ]
    /// ```
    ///
    /// Tools can be used for workflows that include running client-side tools and functions, or more
    /// generally whenever you want the model to produce a particular JSON structure of output.
    ///
    /// See our [guide](https://platform.claude.com/docs/en/agents-and-tools/tool-use/overview) for more details.
    pub tools: Option<Vec<BetaToolUnion>>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    /// The user profile ID to attribute this request to. Use when acting on behalf of a party other
    /// than your organization.
    ///
    /// Sent in the `anthropic-user-profile-id` header.
    #[wire(beside)]
    pub user_profile_id: Option<String>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    #[wire(beside)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl MessageCreateParams {
    /// Creates the params from the required `model`, `messages` and `max_tokens`.
    #[must_use]
    pub fn new(
        model: impl Into<Model>,
        messages: impl IntoIterator<Item = BetaMessageParam>,
        max_tokens: i64,
    ) -> Self {
        Self {
            model: model.into(),
            messages: messages.into_iter().collect(),
            max_tokens,
            billing_policy: Nullable::Unset,
            cache_control: Nullable::Unset,
            compaction: Nullable::Unset,
            container: Nullable::Unset,
            context_management: Nullable::Unset,
            diagnostics: Nullable::Unset,
            fallback_credit_token: Nullable::Unset,
            fallbacks: Nullable::Unset,
            inference_geo: Nullable::Unset,
            mcp_servers: None,
            metadata: None,
            output_config: None,
            output_format: Nullable::Unset,
            resumption: Nullable::Unset,
            server_timeout_minutes: Nullable::Unset,
            service_tier: None,
            speed: Nullable::Unset,
            stop_sequences: None,
            system: None,
            thinking: None,
            thread: Nullable::Unset,
            tool_choice: None,
            tools: None,
            betas: None,
            user_profile_id: None,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// The model that will complete your prompt.
    ///
    /// See the [`model`](field@Self::model) field for details.
    #[must_use]
    pub fn model(mut self, value: impl Into<Model>) -> Self {
        self.model = value.into();
        self.rest.reset(Self::SHAPE, "model");
        self
    }

    /// Input messages.
    ///
    /// See the [`messages`](field@Self::messages) field for details.
    #[must_use]
    pub fn messages(mut self, value: impl IntoIterator<Item = BetaMessageParam>) -> Self {
        self.messages = value.into_iter().collect();
        self.rest.reset(Self::SHAPE, "messages");
        self
    }

    /// The maximum number of tokens to generate before stopping.
    ///
    /// See the [`max_tokens`](field@Self::max_tokens) field for details.
    #[must_use]
    #[inline]
    pub fn max_tokens(mut self, value: i64) -> Self {
        self.max_tokens = value;
        self.rest.reset(Self::SHAPE, "max_tokens");
        self
    }

    /// Declares which organization is billed for this request. `{"type": "billing_policy", "bill_to": "user_profile"}`
    /// bills the customer behind the user profile named in the `anthropic-user-profile-id` header, instead
    /// of your organization. If that customer has not linked an Anthropic organization to the profile,
    /// or has not allowed your organization to bill it, the request is rejected rather than billed to
    /// you. Omit the field, or send `"bill_to": "self"` (the default), to be billed as usual.
    ///
    /// See the [`billing_policy`](field@Self::billing_policy) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn billing_policy(mut self, value: impl crate::IntoNullable<BetaBillingPolicy>) -> Self {
        self.billing_policy = value.into();
        self
    }

    /// Top-level cache control automatically applies a cache_control marker to the last cacheable block
    /// in the request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// Compaction configuration.
    ///
    /// See the [`compaction`](field@Self::compaction) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn compaction(mut self, value: impl crate::IntoNullable<BetaCompactionConfig>) -> Self {
        self.compaction = value.into();
        self
    }

    /// Container identifier for reuse across requests.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn container(mut self, value: impl crate::IntoNullable<MessageCreateContainer>) -> Self {
        self.container = value.into();
        self
    }

    /// Context management configuration.
    ///
    /// See the [`context_management`](field@Self::context_management) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn context_management(
        mut self,
        value: impl crate::IntoNullable<BetaContextManagementConfig>,
    ) -> Self {
        self.context_management = value.into();
        self
    }

    /// Request-level diagnostics. Supply `previous_message_id` to have the response include `diagnostics.cache_miss_reason`
    /// explaining any prompt-cache divergence from that prior request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn diagnostics(mut self, value: impl crate::IntoNullable<BetaDiagnosticsParam>) -> Self {
        self.diagnostics = value.into();
        self
    }

    /// The `fallback_credit_token` from a prior refusal's `stop_details`.
    ///
    /// See the [`fallback_credit_token`](field@Self::fallback_credit_token) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn fallback_credit_token(
        mut self,
        value: impl crate::IntoNullable<MessageCreateFallbackCreditToken>,
    ) -> Self {
        self.fallback_credit_token = value.into();
        self
    }

    /// Opt-in server-side retry on one or more substitute models when the requested model declines for
    /// policy reasons. Tried in order: if the first entry also declines, the second is tried, and so
    /// on. Some models don't support fallbacks; on those models, a list of fallback models returns a
    /// 400 error. See [Server-side fallback](https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback#server-side-fallback).
    /// The string "default" requests the requested model's server-defined default fallback configuration.
    /// On a model that doesn't support fallbacks, the request runs on the requested model alone, so
    /// a declined request stays declined.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn fallbacks(mut self, value: impl crate::IntoNullable<BetaFallbacksParam>) -> Self {
        self.fallbacks = value.into();
        self
    }

    /// Specifies the geographic region for inference processing. If not specified, the workspace's `default_inference_geo`
    /// is used.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn inference_geo(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.inference_geo = value.into();
        self
    }

    /// MCP servers to be utilized in this request
    #[must_use]
    pub fn mcp_servers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaRequestMcpServerUrlDefinition>>,
    ) -> Self {
        self.mcp_servers = value.into_option();
        self
    }

    /// An object describing metadata about the request.
    #[must_use]
    pub fn metadata(mut self, value: impl crate::IntoOption<BetaMetadata>) -> Self {
        self.metadata = value.into_option();
        self
    }

    /// Configuration options for the model's output, such as the output format.
    #[must_use]
    pub fn output_config(mut self, value: impl crate::IntoOption<BetaOutputConfig>) -> Self {
        self.output_config = value.into_option();
        self
    }

    /// A schema to specify Claude's output format in responses. `output_config.format` replaces this
    /// parameter. See [structured outputs](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[deprecated(
        note = "Use `output_config.format` instead. This parameter will be removed in a future release."
    )]
    #[must_use]
    pub fn output_format(mut self, value: impl crate::IntoNullable<BetaJsonOutputFormat>) -> Self {
        self.output_format = value.into();
        self
    }

    /// With `{"type": "enabled"}`, a response that stops at `max_tokens`, the server timeout, `pause_turn`
    /// or a refusal leaves any incomplete block out of `content`, and `stop_details.resumption` says
    /// whether a token continues the turn. After a refusal, the token is for another model. `{"type": "disabled"}`,
    /// the default, returns no token.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn resumption(mut self, value: impl crate::IntoNullable<BetaResumptionParam>) -> Self {
        self.resumption = value.into();
        self
    }

    /// How many minutes the server works on the request: an integer from 15 to 60\. The default is 60\.
    /// The value is an upper bound and is not precise. A request that is still running at the timeout
    /// ends in a `timeout_error`. With `resumption` enabled, it ends with `stop_reason: "server_timeout"`
    /// instead, unless it has no new output or the server cannot stop it cleanly. A client that enables
    /// `resumption` can set its own timeout to the same value.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn server_timeout_minutes(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.server_timeout_minutes = value.into();
        self
    }

    /// Determines whether to use priority capacity (if available) or standard capacity for this request.
    ///
    /// See the [`service_tier`](field@Self::service_tier) field for details.
    #[must_use]
    pub fn service_tier(mut self, value: impl crate::IntoOption<MessageCreateServiceTier>) -> Self {
        self.service_tier = value.into_option();
        self
    }

    /// The inference speed mode for this request. `"fast"` enables high output-tokens-per-second inference.
    ///
    /// See the [`speed`](field@Self::speed) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn speed(mut self, value: impl crate::IntoNullable<BetaSpeed>) -> Self {
        self.speed = value.into();
        self
    }

    /// Custom text sequences that will cause the model to stop generating.
    ///
    /// See the [`stop_sequences`](field@Self::stop_sequences) field for details.
    #[must_use]
    pub fn stop_sequences(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.stop_sequences = value.into_option();
        self
    }

    /// System prompt.
    ///
    /// See the [`system`](field@Self::system) field for details.
    #[must_use]
    pub fn system(mut self, value: impl crate::IntoOption<MessageCreateSystem>) -> Self {
        self.system = value.into_option();
        self
    }

    /// Configuration for Claude's thinking.
    ///
    /// See the [`thinking`](field@Self::thinking) field for details.
    #[must_use]
    pub fn thinking(mut self, value: impl crate::IntoOption<BetaThinkingConfigParam>) -> Self {
        self.thinking = value.into_option();
        self
    }

    /// Server-held conversation state (a Thread). `{"type": "create"}` asks the server to hold this
    /// conversation's state under the response's `id`; `{"type": "continue", "previous_message_id": ...}`
    /// resumes from a previous response so only the new turn's messages are sent. The response shape
    /// is unchanged.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn thread(mut self, value: impl crate::IntoNullable<BetaMessageThreadParam>) -> Self {
        self.thread = value.into();
        self
    }

    /// How the model should use the provided tools. The model can use a specific tool, any available
    /// tool, decide by itself, or not use tools at all.
    #[must_use]
    pub fn tool_choice(mut self, value: impl crate::IntoOption<BetaToolChoice>) -> Self {
        self.tool_choice = value.into_option();
        self
    }

    /// Definitions of tools that the model may use.
    ///
    /// See the [`tools`](field@Self::tools) field for details.
    #[must_use]
    pub fn tools(mut self, value: impl crate::IntoOption<Vec<BetaToolUnion>>) -> Self {
        self.tools = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// The user profile ID to attribute this request to. Use when acting on behalf of a party other
    /// than your organization.
    #[must_use]
    pub fn user_profile_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.user_profile_id = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`messages`](field@Self::messages).
    #[must_use]
    pub fn add_message(mut self, value: impl Into<BetaMessageParam>) -> Self {
        self.messages.push(value.into());
        self
    }

    /// Appends to [`mcp_servers`](field@Self::mcp_servers).
    #[must_use]
    pub fn add_mcp_server(mut self, value: impl Into<BetaRequestMcpServerUrlDefinition>) -> Self {
        self.mcp_servers.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`stop_sequences`](field@Self::stop_sequences).
    #[must_use]
    pub fn add_stop_sequence(mut self, value: impl Into<String>) -> Self {
        self.stop_sequences
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`tools`](field@Self::tools).
    #[must_use]
    pub fn add_tool(mut self, value: impl Into<BetaToolUnion>) -> Self {
        self.tools.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`MessageCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `model`
/// - `messages`
/// - `max_tokens`
#[must_use]
pub struct MessageCreateParamsBuilder<_S>(MessageCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum model {}

    #[derive(Debug)]
    pub enum messages {}

    #[derive(Debug)]
    pub enum max_tokens {}

    impl MessageCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](MessageCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> MessageCreateParamsBuilder<(Unset<model>, Unset<messages>, Unset<max_tokens>)> {
            let blank = Self {
                model: Wire::empty(),
                messages: Wire::empty(),
                max_tokens: Wire::empty(),
                billing_policy: Wire::empty(),
                cache_control: Wire::empty(),
                compaction: Wire::empty(),
                container: Wire::empty(),
                context_management: Wire::empty(),
                diagnostics: Wire::empty(),
                fallback_credit_token: Wire::empty(),
                fallbacks: Wire::empty(),
                inference_geo: Wire::empty(),
                mcp_servers: Wire::empty(),
                metadata: Wire::empty(),
                output_config: Wire::empty(),
                output_format: Wire::empty(),
                resumption: Wire::empty(),
                server_timeout_minutes: Wire::empty(),
                service_tier: Wire::empty(),
                speed: Wire::empty(),
                stop_sequences: Wire::empty(),
                system: Wire::empty(),
                thinking: Wire::empty(),
                thread: Wire::empty(),
                tool_choice: Wire::empty(),
                tools: Wire::empty(),
                betas: Wire::empty(),
                user_profile_id: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            MessageCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> MessageCreateParamsBuilder<(_S1, _S2, _S3)> {
    /// The model that will complete your prompt.
    #[inline]
    pub fn model(mut self, value: impl Into<Model>) -> MessageCreateParamsBuilder<(Set, _S2, _S3)> {
        self.0 = self.0.model(value);
        MessageCreateParamsBuilder(self.0, PhantomData)
    }

    /// Input messages.
    #[inline]
    pub fn messages(
        mut self,
        value: impl IntoIterator<Item = BetaMessageParam>,
    ) -> MessageCreateParamsBuilder<(_S1, Set, _S3)> {
        self.0 = self.0.messages(value);
        MessageCreateParamsBuilder(self.0, PhantomData)
    }

    /// The maximum number of tokens to generate before stopping.
    #[inline]
    pub fn max_tokens(mut self, value: i64) -> MessageCreateParamsBuilder<(_S1, _S2, Set)> {
        self.0 = self.0.max_tokens(value);
        MessageCreateParamsBuilder(self.0, PhantomData)
    }

    /// Appends to [`messages`](field@MessageCreateParams::messages).
    #[inline]
    pub fn add_message(
        mut self,
        value: impl Into<BetaMessageParam>,
    ) -> MessageCreateParamsBuilder<(_S1, Set, _S3)> {
        self.0 = self.0.add_message(value);
        MessageCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> MessageCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> MessageCreateParamsBuilder<_S> {
    /// Declares which organization is billed for this request. `{"type": "billing_policy", "bill_to": "user_profile"}`
    /// bills the customer behind the user profile named in the `anthropic-user-profile-id` header, instead
    /// of your organization. If that customer has not linked an Anthropic organization to the profile,
    /// or has not allowed your organization to bill it, the request is rejected rather than billed to
    /// you. Omit the field, or send `"bill_to": "self"` (the default), to be billed as usual.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn billing_policy(mut self, value: impl crate::IntoNullable<BetaBillingPolicy>) -> Self {
        self.0 = self.0.billing_policy(value);
        self
    }

    /// Top-level cache control automatically applies a cache_control marker to the last cacheable block
    /// in the request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// Compaction configuration.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn compaction(mut self, value: impl crate::IntoNullable<BetaCompactionConfig>) -> Self {
        self.0 = self.0.compaction(value);
        self
    }

    /// Container identifier for reuse across requests.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn container(mut self, value: impl crate::IntoNullable<MessageCreateContainer>) -> Self {
        self.0 = self.0.container(value);
        self
    }

    /// Context management configuration.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn context_management(
        mut self,
        value: impl crate::IntoNullable<BetaContextManagementConfig>,
    ) -> Self {
        self.0 = self.0.context_management(value);
        self
    }

    /// Request-level diagnostics. Supply `previous_message_id` to have the response include `diagnostics.cache_miss_reason`
    /// explaining any prompt-cache divergence from that prior request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn diagnostics(mut self, value: impl crate::IntoNullable<BetaDiagnosticsParam>) -> Self {
        self.0 = self.0.diagnostics(value);
        self
    }

    /// The `fallback_credit_token` from a prior refusal's `stop_details`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn fallback_credit_token(
        mut self,
        value: impl crate::IntoNullable<MessageCreateFallbackCreditToken>,
    ) -> Self {
        self.0 = self.0.fallback_credit_token(value);
        self
    }

    /// Opt-in server-side retry on one or more substitute models when the requested model declines for
    /// policy reasons. Tried in order: if the first entry also declines, the second is tried, and so
    /// on. Some models don't support fallbacks; on those models, a list of fallback models returns a
    /// 400 error. See [Server-side fallback](https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback#server-side-fallback).
    /// The string "default" requests the requested model's server-defined default fallback configuration.
    /// On a model that doesn't support fallbacks, the request runs on the requested model alone, so
    /// a declined request stays declined.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn fallbacks(mut self, value: impl crate::IntoNullable<BetaFallbacksParam>) -> Self {
        self.0 = self.0.fallbacks(value);
        self
    }

    /// Specifies the geographic region for inference processing. If not specified, the workspace's `default_inference_geo`
    /// is used.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn inference_geo(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.inference_geo(value);
        self
    }

    /// MCP servers to be utilized in this request
    #[inline]
    pub fn mcp_servers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaRequestMcpServerUrlDefinition>>,
    ) -> Self {
        self.0 = self.0.mcp_servers(value);
        self
    }

    /// An object describing metadata about the request.
    #[inline]
    pub fn metadata(mut self, value: impl crate::IntoOption<BetaMetadata>) -> Self {
        self.0 = self.0.metadata(value);
        self
    }

    /// Configuration options for the model's output, such as the output format.
    #[inline]
    pub fn output_config(mut self, value: impl crate::IntoOption<BetaOutputConfig>) -> Self {
        self.0 = self.0.output_config(value);
        self
    }

    /// A schema to specify Claude's output format in responses. `output_config.format` replaces this
    /// parameter. See [structured outputs](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[deprecated(
        note = "Use `output_config.format` instead. This parameter will be removed in a future release."
    )]
    #[inline]
    pub fn output_format(mut self, value: impl crate::IntoNullable<BetaJsonOutputFormat>) -> Self {
        self.0 = self.0.output_format(value);
        self
    }

    /// With `{"type": "enabled"}`, a response that stops at `max_tokens`, the server timeout, `pause_turn`
    /// or a refusal leaves any incomplete block out of `content`, and `stop_details.resumption` says
    /// whether a token continues the turn. After a refusal, the token is for another model. `{"type": "disabled"}`,
    /// the default, returns no token.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn resumption(mut self, value: impl crate::IntoNullable<BetaResumptionParam>) -> Self {
        self.0 = self.0.resumption(value);
        self
    }

    /// How many minutes the server works on the request: an integer from 15 to 60\. The default is 60\.
    /// The value is an upper bound and is not precise. A request that is still running at the timeout
    /// ends in a `timeout_error`. With `resumption` enabled, it ends with `stop_reason: "server_timeout"`
    /// instead, unless it has no new output or the server cannot stop it cleanly. A client that enables
    /// `resumption` can set its own timeout to the same value.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn server_timeout_minutes(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.0 = self.0.server_timeout_minutes(value);
        self
    }

    /// Determines whether to use priority capacity (if available) or standard capacity for this request.
    #[inline]
    pub fn service_tier(mut self, value: impl crate::IntoOption<MessageCreateServiceTier>) -> Self {
        self.0 = self.0.service_tier(value);
        self
    }

    /// The inference speed mode for this request. `"fast"` enables high output-tokens-per-second inference.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn speed(mut self, value: impl crate::IntoNullable<BetaSpeed>) -> Self {
        self.0 = self.0.speed(value);
        self
    }

    /// Custom text sequences that will cause the model to stop generating.
    #[inline]
    pub fn stop_sequences(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.0 = self.0.stop_sequences(value);
        self
    }

    /// System prompt.
    #[inline]
    pub fn system(mut self, value: impl crate::IntoOption<MessageCreateSystem>) -> Self {
        self.0 = self.0.system(value);
        self
    }

    /// Configuration for Claude's thinking.
    #[inline]
    pub fn thinking(mut self, value: impl crate::IntoOption<BetaThinkingConfigParam>) -> Self {
        self.0 = self.0.thinking(value);
        self
    }

    /// Server-held conversation state (a Thread). `{"type": "create"}` asks the server to hold this
    /// conversation's state under the response's `id`; `{"type": "continue", "previous_message_id": ...}`
    /// resumes from a previous response so only the new turn's messages are sent. The response shape
    /// is unchanged.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn thread(mut self, value: impl crate::IntoNullable<BetaMessageThreadParam>) -> Self {
        self.0 = self.0.thread(value);
        self
    }

    /// How the model should use the provided tools. The model can use a specific tool, any available
    /// tool, decide by itself, or not use tools at all.
    #[inline]
    pub fn tool_choice(mut self, value: impl crate::IntoOption<BetaToolChoice>) -> Self {
        self.0 = self.0.tool_choice(value);
        self
    }

    /// Definitions of tools that the model may use.
    #[inline]
    pub fn tools(mut self, value: impl crate::IntoOption<Vec<BetaToolUnion>>) -> Self {
        self.0 = self.0.tools(value);
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// The user profile ID to attribute this request to. Use when acting on behalf of a party other
    /// than your organization.
    #[inline]
    pub fn user_profile_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.user_profile_id(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Appends to [`mcp_servers`](field@MessageCreateParams::mcp_servers).
    #[inline]
    pub fn add_mcp_server(mut self, value: impl Into<BetaRequestMcpServerUrlDefinition>) -> Self {
        self.0 = self.0.add_mcp_server(value);
        self
    }

    /// Appends to [`stop_sequences`](field@MessageCreateParams::stop_sequences).
    #[inline]
    pub fn add_stop_sequence(mut self, value: impl Into<String>) -> Self {
        self.0 = self.0.add_stop_sequence(value);
        self
    }

    /// Appends to [`tools`](field@MessageCreateParams::tools).
    #[inline]
    pub fn add_tool(mut self, value: impl Into<BetaToolUnion>) -> Self {
        self.0 = self.0.add_tool(value);
        self
    }

    /// Appends to [`betas`](field@MessageCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`MessageCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for MessageCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for MessageCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MessageCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}
