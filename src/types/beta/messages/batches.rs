// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownValue, UnknownVariant,
        beta::{
            AnthropicBeta, BetaErrorResponse,
            messages::{
                BetaBillingPolicy, BetaCompactionConfig, BetaContextManagementConfig,
                BetaDiagnosticsParam, BetaFallbacksParam, BetaJsonOutputFormat, BetaMessage,
                BetaMessageParam, BetaMessageThreadParam, BetaMetadata, BetaOutputConfig,
                BetaRequestMcpServerUrlDefinition, BetaResumptionParam, BetaThinkingConfigParam,
                BetaToolChoice, BetaToolUnion,
            },
        },
        messages::Model,
    },
    wire::{Rest, Wire},
};

#[doc(no_inline)]
pub use crate::types::beta::messages::BetaCacheControl;

#[doc(no_inline)]
pub use crate::types::beta::messages::BetaSpeed;

#[doc(no_inline)]
pub use crate::types::beta::messages::MessageCreateContainer;

#[doc(no_inline)]
pub use crate::types::beta::messages::MessageCreateFallbackCreditToken;

#[doc(no_inline)]
pub use crate::types::beta::messages::MessageCreateServiceTier;

#[doc(no_inline)]
pub use crate::types::beta::messages::MessageCreateSystem;

/// Returned by [`Batches::delete`].
///
/// On the wire: a JSON object with `"type": "message_batch_deleted"`.
///
/// [`Batches::delete`]: crate::resources::beta::messages::batches::Batches::delete
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "message_batch_deleted")]
#[non_exhaustive]
pub struct BetaDeletedMessageBatch {
    /// ID of the Message Batch.
    #[deprecated(note = "Use `message_batch_id` instead; `id` always has the same value.")]
    pub id: String,
    /// ID of the Message Batch.
    pub message_batch_id: String,
    pub(crate) rest: Rest,
}

impl BetaDeletedMessageBatch {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// Returned by [`Batches::create`], [`Batches::retrieve`], and [`Batches::cancel`].
///
/// Also the item type of pages returned by [`Batches::list`].
///
/// On the wire: a JSON object with `"type": "message_batch"`.
///
/// [`Batches::create`]: crate::resources::beta::messages::batches::Batches::create
/// [`Batches::retrieve`]: crate::resources::beta::messages::batches::Batches::retrieve
/// [`Batches::cancel`]: crate::resources::beta::messages::batches::Batches::cancel
/// [`Batches::list`]: crate::resources::beta::messages::batches::Batches::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "message_batch")]
#[non_exhaustive]
pub struct BetaMessageBatch {
    /// Unique object identifier.
    ///
    /// The format and length of IDs may change over time.
    pub id: String,
    /// RFC 3339 datetime string representing the time at which the Message Batch was archived and its
    /// results became unavailable.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// RFC 3339 datetime string representing the time at which cancellation was initiated for the Message
    /// Batch. Specified only if cancellation was initiated.
    #[wire(required)]
    pub cancel_initiated_at: Option<Timestamp>,
    /// RFC 3339 datetime string representing the time at which the Message Batch was created.
    pub created_at: Timestamp,
    /// RFC 3339 datetime string representing the time at which processing for the Message Batch ended.
    /// Specified only once processing ends.
    ///
    /// Processing ends when every request in a Message Batch has either succeeded, errored, canceled,
    /// or expired.
    #[wire(required)]
    pub ended_at: Option<Timestamp>,
    /// RFC 3339 datetime string representing the time at which the Message Batch will expire and end
    /// processing, which is 24 hours after creation.
    pub expires_at: Timestamp,
    /// Processing status of the Message Batch.
    pub processing_status: BetaMessageBatchProcessingStatus,
    /// Tallies requests within the Message Batch, categorized by their status.
    ///
    /// Requests start as `processing` and move to one of the other statuses only once processing of
    /// the entire batch ends. The sum of all values always matches the total number of requests in the batch.
    #[wire(lazy)]
    pub request_counts: BetaMessageBatchRequestCounts,
    /// URL to a `.jsonl` file containing the results of the Message Batch requests. Specified only once
    /// processing ends.
    ///
    /// Results in the file are not guaranteed to be in the same order as requests. Use the `custom_id`
    /// field to match results to requests.
    #[wire(required)]
    pub results_url: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaMessageBatch {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// Processing status of the Message Batch.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaMessageBatchProcessingStatus {
    /// Wire value: `in_progress`.
    InProgress,
    /// Wire value: `canceling`.
    Canceling,
    /// Wire value: `ended`.
    Ended,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaMessageBatchProcessingStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Canceling => "canceling",
            Self::Ended => "ended",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["in_progress", "canceling", "ended"]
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
            "in_progress" => Some(Self::InProgress),
            "canceling" => Some(Self::Canceling),
            "ended" => Some(Self::Ended),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaMessageBatchProcessingStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaMessageBatchProcessingStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaMessageBatchProcessingStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaMessageBatchProcessingStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaMessageBatchProcessingStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaMessageBatchProcessingStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaMessageBatchResult::Canceled`] variant.
///
/// On the wire: a JSON object with `"type": "canceled"`.
///
/// [`BetaMessageBatchResult::Canceled`]: variant@crate::types::beta::messages::batches::BetaMessageBatchResult::Canceled
#[derive(Clone, Object)]
#[wire(reply, tag = "canceled")]
#[non_exhaustive]
pub struct BetaMessageBatchCanceledResult {
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaMessageBatchResult::Errored`] variant.
///
/// On the wire: a JSON object with `"type": "errored"`.
///
/// [`BetaMessageBatchResult::Errored`]: variant@crate::types::beta::messages::batches::BetaMessageBatchResult::Errored
#[derive(Clone, Object)]
#[wire(reply, tag = "errored")]
#[non_exhaustive]
pub struct BetaMessageBatchErroredResult {
    /// The `error` field.
    #[wire(lazy)]
    pub error: BetaErrorResponse,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaMessageBatchResult::Expired`] variant.
///
/// On the wire: a JSON object with `"type": "expired"`.
///
/// [`BetaMessageBatchResult::Expired`]: variant@crate::types::beta::messages::batches::BetaMessageBatchResult::Expired
#[derive(Clone, Object)]
#[wire(reply, tag = "expired")]
#[non_exhaustive]
pub struct BetaMessageBatchExpiredResult {
    pub(crate) rest: Rest,
}

/// This is a single line in the response `.jsonl` file and does not represent the response as a whole.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaMessageBatchIndividualResponse {
    /// Developer-provided ID created for each request in a Message Batch. Useful for matching results
    /// to requests, as results may be given out of request order.
    ///
    /// Must be unique for each request within the Message Batch.
    pub custom_id: String,
    /// Processing result for this request.
    ///
    /// Contains a Message output if processing was successful, an error response if processing failed,
    /// or the reason why processing was not attempted, such as cancellation or expiration.
    #[wire(lazy)]
    pub result: BetaMessageBatchResult,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaMessageBatch::request_counts`] field.
///
/// [`BetaMessageBatch::request_counts`]: field@crate::types::beta::messages::batches::BetaMessageBatch::request_counts
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaMessageBatchRequestCounts {
    /// Number of requests in the Message Batch that have been canceled.
    ///
    /// This is zero until processing of the entire Message Batch has ended.
    #[wire(default = "0")]
    pub canceled: i64,
    /// Number of requests in the Message Batch that encountered an error.
    ///
    /// This is zero until processing of the entire Message Batch has ended.
    #[wire(default = "0")]
    pub errored: i64,
    /// Number of requests in the Message Batch that have expired.
    ///
    /// This is zero until processing of the entire Message Batch has ended.
    #[wire(default = "0")]
    pub expired: i64,
    /// Number of requests in the Message Batch that are processing.
    #[wire(default = "0")]
    pub processing: i64,
    /// Number of requests in the Message Batch that have completed successfully.
    ///
    /// This is zero until processing of the entire Message Batch has ended.
    #[wire(default = "0")]
    pub succeeded: i64,
    pub(crate) rest: Rest,
}

/// Processing result for this request.
///
/// Contains a Message output if processing was successful, an error response if processing failed, or
/// the reason why processing was not attempted, such as cancellation or expiration.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaMessageBatchResult {
    /// `"type": "succeeded"`
    #[wire("succeeded")]
    Succeeded(BetaMessageBatchSucceededResult),
    /// `"type": "errored"`
    #[wire("errored")]
    Errored(BetaMessageBatchErroredResult),
    /// `"type": "canceled"`
    #[wire("canceled")]
    Canceled(BetaMessageBatchCanceledResult),
    /// `"type": "expired"`
    #[wire("expired")]
    Expired(BetaMessageBatchExpiredResult),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaMessageBatchResult {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Succeeded(_) => "succeeded",
            Self::Errored(_) => "errored",
            Self::Canceled(_) => "canceled",
            Self::Expired(_) => "expired",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaMessageBatchSucceededResult> for BetaMessageBatchResult {
    #[inline]
    fn from(value: BetaMessageBatchSucceededResult) -> Self {
        Self::Succeeded(value)
    }
}

impl From<BetaMessageBatchErroredResult> for BetaMessageBatchResult {
    #[inline]
    fn from(value: BetaMessageBatchErroredResult) -> Self {
        Self::Errored(value)
    }
}

impl From<BetaMessageBatchCanceledResult> for BetaMessageBatchResult {
    #[inline]
    fn from(value: BetaMessageBatchCanceledResult) -> Self {
        Self::Canceled(value)
    }
}

impl From<BetaMessageBatchExpiredResult> for BetaMessageBatchResult {
    #[inline]
    fn from(value: BetaMessageBatchExpiredResult) -> Self {
        Self::Expired(value)
    }
}

/// Carried by the [`BetaMessageBatchResult::Succeeded`] variant.
///
/// On the wire: a JSON object with `"type": "succeeded"`.
///
/// [`BetaMessageBatchResult::Succeeded`]: variant@crate::types::beta::messages::batches::BetaMessageBatchResult::Succeeded
#[derive(Clone, Object)]
#[wire(reply, tag = "succeeded")]
#[non_exhaustive]
pub struct BetaMessageBatchSucceededResult {
    /// The `message` field.
    #[wire(lazy)]
    pub message: BetaMessage,
    pub(crate) rest: Rest,
}

/// The element type of the `requests` parameter of [`BatchCreateParams`].
///
/// [`BatchCreateParams`]: crate::types::beta::messages::batches::BatchCreateParams
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BatchCreateRequest {
    /// Developer-provided ID created for each request in a Message Batch. Useful for matching results
    /// to requests, as results may be given out of request order.
    ///
    /// Must be unique for each request within the Message Batch.
    pub custom_id: String,
    /// Messages API creation parameters for the individual request.
    ///
    /// See the [Messages API reference](https://platform.claude.com/docs/en/api/messages) for full documentation
    /// on available parameters.
    pub params: BatchCreateRequestParams,
    pub(crate) rest: Rest,
}

/// A builder for [`BatchCreateRequest`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `custom_id`
/// - `params`
#[must_use]
pub struct BatchCreateRequestBuilder<_S>(BatchCreateRequest, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum custom_id {}

    #[derive(Debug)]
    pub enum params {}

    impl BatchCreateRequest {
        /// Creates a builder that sets each field by name.
        /// [`build`](BatchCreateRequestBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BatchCreateRequestBuilder<(Unset<custom_id>, Unset<params>)> {
            let blank = Self {
                custom_id: Wire::empty(),
                params: Wire::empty(),
                rest: Rest::NONE,
            };
            BatchCreateRequestBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BatchCreateRequestBuilder<(_S1, _S2)> {
    /// Developer-provided ID created for each request in a Message Batch. Useful for matching results
    /// to requests, as results may be given out of request order.
    #[inline]
    pub fn custom_id(mut self, value: impl Into<String>) -> BatchCreateRequestBuilder<(Set, _S2)> {
        self.0.custom_id = value.into();
        BatchCreateRequestBuilder(self.0, PhantomData)
    }

    /// Messages API creation parameters for the individual request.
    #[inline]
    pub fn params(
        mut self,
        value: impl Into<BatchCreateRequestParams>,
    ) -> BatchCreateRequestBuilder<(_S1, Set)> {
        self.0.params = value.into();
        BatchCreateRequestBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BatchCreateRequest
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BatchCreateRequestBuilder<_S> {
    /// Sets a field by its JSON name, as [`BatchCreateRequest::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BatchCreateRequestBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BatchCreateRequestBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BatchCreateRequestBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Messages API creation parameters for the individual request.
///
/// See the [Messages API reference](https://platform.claude.com/docs/en/api/messages) for full documentation
/// on available parameters.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BatchCreateRequestParams {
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
    /// The model that will complete your prompt.
    ///
    /// See [models](https://docs.anthropic.com/en/docs/models-overview) for additional details and options.
    pub model: Model,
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
    /// Whether to incrementally stream the response using server-sent events. When `true`, SDKs return
    /// a raw event stream.
    ///
    /// In the TypeScript, Python and Ruby SDKs, the recommended way to stream is `messages.stream()`.
    /// It sets `stream` for you and accumulates the events into the final message. See [Streaming with
    /// SDKs](https://platform.claude.com/docs/en/build-with-claude/streaming#streaming-with-sdks) for
    /// an example in each language.
    pub stream: Option<bool>,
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
    pub(crate) rest: Rest,
}

impl BatchCreateRequestParams {
    /// Creates a value from its required fields.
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
            stream: None,
            system: None,
            thinking: None,
            thread: Nullable::Unset,
            tool_choice: None,
            tools: None,
            rest: Rest::NONE,
        }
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

    /// Appends to [`tools`](field@Self::tools).
    #[must_use]
    pub fn add_tool(mut self, value: impl Into<BetaToolUnion>) -> Self {
        self.tools.get_or_insert_default().push(value.into());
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

    /// Whether to incrementally stream the response using server-sent events. When `true`, SDKs return
    /// a raw event stream.
    ///
    /// See the [`stream`](field@Self::stream) field for details.
    #[must_use]
    pub fn stream(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.stream = value.into_option();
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
}

/// A builder for [`BatchCreateRequestParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `model`
/// - `messages`
/// - `max_tokens`
#[must_use]
pub struct BatchCreateRequestParamsBuilder<_S>(BatchCreateRequestParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum model {}

    #[derive(Debug)]
    pub enum messages {}

    #[derive(Debug)]
    pub enum max_tokens {}

    impl BatchCreateRequestParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BatchCreateRequestParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BatchCreateRequestParamsBuilder<(Unset<model>, Unset<messages>, Unset<max_tokens>)>
        {
            let blank = Self {
                max_tokens: Wire::empty(),
                messages: Wire::empty(),
                model: Wire::empty(),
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
                stream: Wire::empty(),
                system: Wire::empty(),
                thinking: Wire::empty(),
                thread: Wire::empty(),
                tool_choice: Wire::empty(),
                tools: Wire::empty(),
                rest: Rest::NONE,
            };
            BatchCreateRequestParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> BatchCreateRequestParamsBuilder<(_S1, _S2, _S3)> {
    /// The maximum number of tokens to generate before stopping.
    #[inline]
    pub fn max_tokens(mut self, value: i64) -> BatchCreateRequestParamsBuilder<(_S1, _S2, Set)> {
        self.0.max_tokens = value;
        BatchCreateRequestParamsBuilder(self.0, PhantomData)
    }

    /// Input messages.
    #[inline]
    pub fn messages(
        mut self,
        value: impl IntoIterator<Item = BetaMessageParam>,
    ) -> BatchCreateRequestParamsBuilder<(_S1, Set, _S3)> {
        self.0.messages = value.into_iter().collect();
        BatchCreateRequestParamsBuilder(self.0, PhantomData)
    }

    /// The model that will complete your prompt.
    #[inline]
    pub fn model(
        mut self,
        value: impl Into<Model>,
    ) -> BatchCreateRequestParamsBuilder<(Set, _S2, _S3)> {
        self.0.model = value.into();
        BatchCreateRequestParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BatchCreateRequestParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> BatchCreateRequestParamsBuilder<_S> {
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

    /// Whether to incrementally stream the response using server-sent events. When `true`, SDKs return
    /// a raw event stream.
    #[inline]
    pub fn stream(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.0 = self.0.stream(value);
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

    /// Sets a field by its JSON name, as [`BatchCreateRequestParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BatchCreateRequestParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BatchCreateRequestParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BatchCreateRequestParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Batches::create`](crate::resources::beta::messages::batches::Batches::create).
///
/// `requests` is the only required value, so the method also accepts it alone: `create(requests)`. Use
/// this struct to set optional parameters.
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BatchCreateParams {
    /// List of requests for prompt completion. Each is an individual request to create a Message.
    pub requests: Vec<BatchCreateRequest>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    /// The user profile ID to attribute the requests in this batch to. Use when acting on behalf of
    /// a party other than your organization. Applies to every request in the batch; an individual request
    /// whose `user_profile_id` body field conflicts with this header is errored.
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

impl BatchCreateParams {
    /// Creates the params from the required `requests`.
    #[must_use]
    pub fn new(requests: impl IntoIterator<Item = BatchCreateRequest>) -> Self {
        Self {
            requests: requests.into_iter().collect(),
            betas: None,
            user_profile_id: None,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// List of requests for prompt completion. Each is an individual request to create a Message.
    #[must_use]
    pub fn requests(mut self, value: impl IntoIterator<Item = BatchCreateRequest>) -> Self {
        self.requests = value.into_iter().collect();
        self.rest.reset(Self::SHAPE, "requests");
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// The user profile ID to attribute the requests in this batch to. Use when acting on behalf of
    /// a party other than your organization. Applies to every request in the batch; an individual request
    /// whose `user_profile_id` body field conflicts with this header is errored.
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

    /// Appends to [`requests`](field@Self::requests).
    #[must_use]
    pub fn add_request(mut self, value: impl Into<BatchCreateRequest>) -> Self {
        self.requests.push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<BatchCreateParams> for Vec<BatchCreateRequest> {
    #[inline]
    fn into_params(self) -> impl Borrow<BatchCreateParams> {
        BatchCreateParams::new(self)
    }
}

impl<const N: usize> IntoParams<BatchCreateParams> for [BatchCreateRequest; N] {
    fn into_params(self) -> impl Borrow<BatchCreateParams> {
        BatchCreateParams::new(self)
    }
}

/// Parameters for [`Batches::retrieve`](crate::resources::beta::messages::batches::Batches::retrieve).
///
/// `message_batch_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BatchRetrieveParams {
    /// ID of the Message Batch.
    pub message_batch_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl BatchRetrieveParams {
    /// Creates the params from the required `message_batch_id`.
    #[must_use]
    pub fn new(message_batch_id: impl Into<String>) -> Self {
        Self {
            message_batch_id: message_batch_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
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

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<BatchRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BatchRetrieveParams> {
        BatchRetrieveParams::new(self)
    }
}

impl IntoParams<BatchRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BatchRetrieveParams> {
        BatchRetrieveParams::new(self)
    }
}

impl IntoParams<BatchRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BatchRetrieveParams> {
        BatchRetrieveParams::new(self)
    }
}

/// Parameters for [`Batches::list`](crate::resources::beta::messages::batches::Batches::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct BatchListParams {
    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately after this object.
    ///
    /// Sent as the `after_id` query parameter.
    pub after_id: Option<String>,
    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately before this object.
    ///
    /// Sent as the `before_id` query parameter.
    pub before_id: Option<String>,
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `1000`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl BatchListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately after this object.
    #[must_use]
    pub fn after_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.after_id = value.into_option();
        self
    }

    /// ID of the object to use as a cursor for pagination. When provided, returns the page of results
    /// immediately before this object.
    #[must_use]
    pub fn before_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.before_id = value.into_option();
        self
    }

    /// Number of items to return per page.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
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

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`Batches::delete`](crate::resources::beta::messages::batches::Batches::delete).
///
/// `message_batch_id` is the only required value, so the method also accepts it alone: `delete("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BatchDeleteParams {
    /// ID of the Message Batch.
    pub message_batch_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl BatchDeleteParams {
    /// Creates the params from the required `message_batch_id`.
    #[must_use]
    pub fn new(message_batch_id: impl Into<String>) -> Self {
        Self {
            message_batch_id: message_batch_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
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

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<BatchDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BatchDeleteParams> {
        BatchDeleteParams::new(self)
    }
}

impl IntoParams<BatchDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BatchDeleteParams> {
        BatchDeleteParams::new(self)
    }
}

impl IntoParams<BatchDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BatchDeleteParams> {
        BatchDeleteParams::new(self)
    }
}

/// Parameters for [`Batches::cancel`](crate::resources::beta::messages::batches::Batches::cancel).
///
/// `message_batch_id` is the only required value, so the method also accepts it alone: `cancel("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BatchCancelParams {
    /// ID of the Message Batch.
    pub message_batch_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl BatchCancelParams {
    /// Creates the params from the required `message_batch_id`.
    #[must_use]
    pub fn new(message_batch_id: impl Into<String>) -> Self {
        Self {
            message_batch_id: message_batch_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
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

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<BatchCancelParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BatchCancelParams> {
        BatchCancelParams::new(self)
    }
}

impl IntoParams<BatchCancelParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BatchCancelParams> {
        BatchCancelParams::new(self)
    }
}

impl IntoParams<BatchCancelParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BatchCancelParams> {
        BatchCancelParams::new(self)
    }
}

/// Parameters for [`Batches::results`](crate::resources::beta::messages::batches::Batches::results).
///
/// `message_batch_id` is the only required value, so the method also accepts it alone: `results("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BatchResultsParams {
    /// ID of the Message Batch.
    pub message_batch_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl BatchResultsParams {
    /// Creates the params from the required `message_batch_id`.
    #[must_use]
    pub fn new(message_batch_id: impl Into<String>) -> Self {
        Self {
            message_batch_id: message_batch_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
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

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<BatchResultsParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BatchResultsParams> {
        BatchResultsParams::new(self)
    }
}

impl IntoParams<BatchResultsParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BatchResultsParams> {
        BatchResultsParams::new(self)
    }
}

impl IntoParams<BatchResultsParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BatchResultsParams> {
        BatchResultsParams::new(self)
    }
}

impl BatchCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.messages.batches.create",
                    "/v1/messages/batches",
                )
                .created_id("anthropic.message.batch.id", "id")
            },
            http::Method::POST,
            "/v1/messages/batches",
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-user-profile-id", &self.user_profile_id)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self)
        .batch_size(self)
    }
}

impl BatchRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/messages/batches/{}",
            crate::dispatch::path_segment("message_batch_id", &self.message_batch_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.messages.batches.retrieve",
                    "/v1/messages/batches/{message_batch_id}",
                )
                .path_ids(&["anthropic.message.batch.id"])
            },
            http::Method::GET,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl BatchListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.messages.batches.list",
                    "/v1/messages/batches",
                )
                .query(&["after_id", "before_id", "limit"])
            },
            http::Method::GET,
            "/v1/messages/batches",
        )
        .query("after_id", &self.after_id)
        .query("before_id", &self.before_id)
        .query("limit", &self.limit)
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
    }
}

impl BatchDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/messages/batches/{}",
            crate::dispatch::path_segment("message_batch_id", &self.message_batch_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.messages.batches.delete",
                    "/v1/messages/batches/{message_batch_id}",
                )
                .path_ids(&["anthropic.message.batch.id"])
            },
            http::Method::DELETE,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl BatchCancelParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/messages/batches/{}/cancel",
            crate::dispatch::path_segment("message_batch_id", &self.message_batch_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.messages.batches.cancel",
                    "/v1/messages/batches/{message_batch_id}/cancel",
                )
                .path_ids(&["anthropic.message.batch.id"])
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl BatchResultsParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/messages/batches/{}/results",
            crate::dispatch::path_segment("message_batch_id", &self.message_batch_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.messages.batches.results",
                    "/v1/messages/batches/{message_batch_id}/results",
                )
                .path_ids(&["anthropic.message.batch.id"])
            },
            http::Method::GET,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}
