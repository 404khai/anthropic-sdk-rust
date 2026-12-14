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
            AnthropicBeta, BetaApiErrorObject, BetaAuthenticationErrorObject,
            BetaBillingErrorObject, BetaGatewayTimeoutErrorObject, BetaInvalidRequestErrorObject,
            BetaNotFoundErrorObject, BetaOverloadedErrorObject, BetaPermissionErrorObject,
            BetaRateLimitErrorObject,
        },
    },
    wire::{Rest, Wire},
};

/// An asynchronous job that reads a memory store and past sessions, then writes a reorganized version
/// of that memory store.
///
/// By default the dream writes its result to a new memory store and doesn't change the input memory
/// store. With `output_behavior` set to `update_existing`, it writes its result into the input memory
/// store instead.
///
/// The Dreams API is in research preview: the request and response shapes are volatile and may change
/// without the deprecation period that applies to stable endpoints.
///
/// See the [Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#how-it-works) for
/// what a dream reads and produces.
///
/// On the wire: a JSON object with `"type": "dream"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "dream")]
#[non_exhaustive]
pub struct BetaDream {
    /// The unique ID of the dream (`drm_...`).
    pub id: String,
    /// When the dream was archived, in RFC 3339, or `null` if it hasn't been archived.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// When the dream was created, in RFC 3339\.
    ///
    /// Lists of dreams are sorted by this time, newest first.
    pub created_at: Timestamp,
    /// When the dream reached `completed`, `failed`, or `canceled`, in RFC 3339, or `null` if it is
    /// still `pending` or `running`.
    #[wire(required)]
    pub ended_at: Option<Timestamp>,
    /// Why the dream failed, or `null` if `status` isn't `failed`.
    #[wire(required, lazy)]
    pub error: Option<BetaDreamErrorObject>,
    /// The sources that the dream reads, from the request that created it.
    #[wire(lazy)]
    pub inputs: Vec<BetaDreamInput>,
    /// The guidance given when the dream was created, or `null` if none was given.
    #[wire(required)]
    pub instructions: Option<String>,
    /// The model that runs a dream, from the request that created it.
    ///
    /// The dream uses this model for all of its work. The response always gives the model as an object,
    /// even if the request gave only a model ID.
    #[wire(lazy)]
    pub model: BetaDreamModelConfig,
    /// Where the dream writes its result, as set in the request that created the dream. If that request
    /// left out `output_behavior`, the dream used the `create_new` behavior.
    #[wire(lazy)]
    pub output_behavior: BetaOutputBehavior,
    /// The memory store that holds the dream's result, as a one-item array, or an empty array until the
    /// dream records that memory store.
    ///
    /// The array is empty while the dream is `pending` and for a short time after it starts `running`.
    /// It can stay empty if the dream fails or is canceled before then. The memory store holds the complete
    /// result only once `status` is `completed`.
    ///
    /// See the [Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#use-the-output)
    /// for how to review and use the result.
    #[wire(lazy)]
    pub outputs: Vec<BetaDreamOutput>,
    /// The ID of the session that runs the dream (`sesn_...`), or `null` if that session hasn't started.
    ///
    /// Stream that session's events to follow what the dream reads and writes.
    ///
    /// See the [Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#watch-the-pipeline-run)
    /// for how to watch a running dream.
    #[wire(required)]
    pub session_id: Option<String>,
    /// Where a dream is in its lifecycle.
    ///
    /// `completed`, `failed`, and `canceled` are final: once a dream has one of these statuses, its status
    /// doesn't change again.
    ///
    /// See the [Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#lifecycle) for
    /// what each status means.
    pub status: BetaDreamStatus,
    /// The dream's token counts, which stop changing once its `status` is `completed` or `failed`. After
    /// a cancel, they can keep changing.
    #[wire(lazy)]
    pub usage: BetaDreamUsage,
    pub(crate) rest: Rest,
}

impl BetaDream {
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

/// Failure detail for a Dream whose `status` is `failed`.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaDreamErrorObject {
    /// A human-readable explanation of why the dream failed.
    pub message: String,
    /// A code for why the dream failed, such as `timeout` or `internal_error`.
    ///
    /// The [Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#errors) lists common
    /// error codes and when they occur.
    #[wire(rename = "type")]
    pub error_type: String,
    pub(crate) rest: Rest,
}

/// A source that a dream reads, such as a memory store or a set of sessions.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaDreamInput {
    /// The memory store that a dream reads, given as an entry in `inputs`.
    ///
    /// `"type": "memory_store"`
    #[wire("memory_store")]
    MemoryStore(BetaDreamMemoryStoreInput),
    /// The sessions that a dream reads, given as an entry in `inputs`.
    ///
    /// `"type": "sessions"`
    #[wire("sessions")]
    Sessions(BetaDreamSessionsInput),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaDreamInput {
    /// Creates a value whose `type` field is `memory_store`.
    ///
    /// The memory store that a dream reads, given as an entry in `inputs`.
    #[must_use]
    pub fn memory_store(memory_store_id: impl Into<String>) -> Self {
        Self::MemoryStore(BetaDreamMemoryStoreInput::new(memory_store_id))
    }

    /// Creates a value whose `type` field is `sessions`.
    ///
    /// The sessions that a dream reads, given as an entry in `inputs`.
    #[must_use]
    pub fn sessions(session_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self::Sessions(BetaDreamSessionsInput::new(session_ids))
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
            Self::MemoryStore(_) => "memory_store",
            Self::Sessions(_) => "sessions",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaDreamMemoryStoreInput> for BetaDreamInput {
    #[inline]
    fn from(value: BetaDreamMemoryStoreInput) -> Self {
        Self::MemoryStore(value)
    }
}

impl From<BetaDreamSessionsInput> for BetaDreamInput {
    #[inline]
    fn from(value: BetaDreamSessionsInput) -> Self {
        Self::Sessions(value)
    }
}

impl TryFrom<serde_json::Value> for BetaDreamInput {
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

/// The memory store that a dream reads, given as an entry in `inputs`.
///
/// With `output_behavior` set to `update_existing`, the dream writes its result into this memory store.
/// Otherwise the dream doesn't change it.
///
/// On the wire: a JSON object with `"type": "memory_store"`.
#[derive(Clone, Object)]
#[wire(both, tag = "memory_store")]
#[non_exhaustive]
pub struct BetaDreamMemoryStoreInput {
    /// The ID of the memory store for the dream to read (`memstore_...`).
    ///
    /// The memory store must be in the same workspace as the dream and must not be archived.
    pub memory_store_id: String,
    pub(crate) rest: Rest,
}

impl BetaDreamMemoryStoreInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(memory_store_id: impl Into<String>) -> Self {
        Self {
            memory_store_id: memory_store_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// The memory store that holds a dream's result, as an entry in `outputs`.
///
/// On the wire: a JSON object with `"type": "memory_store"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "memory_store")]
#[non_exhaustive]
pub struct BetaDreamMemoryStoreOutput {
    /// The ID of the memory store that the dream writes its result to (`memstore_...`).
    ///
    /// With `output_behavior` set to `create_new`, this is a new memory store. With `update_existing`,
    /// it is the input memory store.
    pub memory_store_id: String,
    pub(crate) rest: Rest,
}

/// The model that runs a dream, from the request that created it.
///
/// The dream uses this model for all of its work. The response always gives the model as an object, even
/// if the request gave only a model ID.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaDreamModelConfig {
    /// The ID of the model that runs the dream, as given in the request that created it.
    pub id: String,
    /// How fast the model generates output for the dream. Always `standard`.
    pub speed: Option<BetaSpeed>,
    pub(crate) rest: Rest,
}

/// The object form of `model` in a request to create a dream.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaDreamModelConfigParam {
    /// The ID of the model to run the dream with.
    ///
    /// The ID can be 1 to 256 characters long.
    ///
    /// The [Availability section of the Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#feature-availability)
    /// lists the supported models.
    pub id: String,
    /// How fast the model generates output for the dream. Defaults to `standard`.
    ///
    /// Dreams accept only `standard`.
    pub speed: Nullable<BetaSpeed>,
    pub(crate) rest: Rest,
}

impl BetaDreamModelConfigParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            speed: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// How fast the model generates output for the dream. Defaults to `standard`.
    ///
    /// See the [`speed`](field@Self::speed) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn speed(mut self, value: impl crate::IntoNullable<BetaSpeed>) -> Self {
        self.speed = value.into();
        self
    }
}

/// The model that runs a dream, given as a model ID or as an object with `id` and `speed`.
///
/// In the object form, `speed` can only be `standard`.
///
/// The [Availability section of the Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#feature-availability)
/// lists the supported models.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaDreamModelParams {
    /// A JSON string.
    String(String),
    /// The object form of `model` in a request to create a dream.
    Config(BetaDreamModelConfigParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaDreamModelParams {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }
}

impl From<String> for BetaDreamModelParams {
    #[inline]
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for BetaDreamModelParams {
    #[inline]
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}

impl From<&String> for BetaDreamModelParams {
    #[inline]
    fn from(value: &String) -> Self {
        Self::String(value.into())
    }
}

impl From<BetaDreamModelConfigParam> for BetaDreamModelParams {
    #[inline]
    fn from(value: BetaDreamModelConfigParam) -> Self {
        Self::Config(value)
    }
}

impl TryFrom<serde_json::Value> for BetaDreamModelParams {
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

/// An entry in a dream's `outputs` that references the memory store holding its result.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaDreamOutput {
    /// The memory store that holds a dream's result, as an entry in `outputs`.
    ///
    /// `"type": "memory_store"`
    #[wire("memory_store")]
    MemoryStore(BetaDreamMemoryStoreOutput),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaDreamOutput {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::MemoryStore(_) => "memory_store",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaDreamMemoryStoreOutput> for BetaDreamOutput {
    #[inline]
    fn from(value: BetaDreamMemoryStoreOutput) -> Self {
        Self::MemoryStore(value)
    }
}

/// The sessions that a dream reads, given as an entry in `inputs`.
///
/// On the wire: a JSON object with `"type": "sessions"`.
#[derive(Clone, Object)]
#[wire(both, tag = "sessions")]
#[non_exhaustive]
pub struct BetaDreamSessionsInput {
    /// The IDs of the sessions whose transcripts the dream reads (`sesn_...`).
    ///
    /// Give 1 to 100 IDs, with no duplicates. Each session must be in the same workspace as the dream.
    /// Responses list the IDs in sorted order.
    pub session_ids: Vec<String>,
    pub(crate) rest: Rest,
}

impl BetaDreamSessionsInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(session_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            session_ids: session_ids.into_iter().map(Into::into).collect(),
            rest: Rest::NONE,
        }
    }
}

/// Where a dream is in its lifecycle.
///
/// `completed`, `failed`, and `canceled` are final: once a dream has one of these statuses, its status
/// doesn't change again.
///
/// See the [Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#lifecycle) for what
/// each status means.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaDreamStatus {
    /// The dream is waiting to start and hasn't read its inputs yet.
    ///
    /// `outputs` is empty and every `usage` count is zero.
    ///
    /// Wire value: `pending`.
    Pending,
    /// The dream is reading its inputs and writing its result.
    ///
    /// `usage` updates while the dream has this status.
    ///
    /// Wire value: `running`.
    Running,
    /// The dream finished and its output memory store holds the complete result.
    ///
    /// Wire value: `completed`.
    Completed,
    /// The dream stopped with an error, which `error` describes.
    ///
    /// If `outputs` references a memory store, that memory store keeps what the dream wrote before it stopped.
    ///
    /// Wire value: `failed`.
    Failed,
    /// A cancel request stopped the dream before it reached `completed` or `failed`.
    ///
    /// If `outputs` references a memory store, that memory store keeps what the dream wrote. `usage`
    /// can keep changing after the cancel.
    ///
    /// Wire value: `canceled`.
    Canceled,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaDreamStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Canceled => "canceled",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["pending", "running", "completed", "failed", "canceled"]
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
            "pending" => Some(Self::Pending),
            "running" => Some(Self::Running),
            "completed" => Some(Self::Completed),
            "failed" => Some(Self::Failed),
            "canceled" => Some(Self::Canceled),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaDreamStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaDreamStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaDreamStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaDreamStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaDreamStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaDreamStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The tokens that a dream has used so far.
///
/// The counts are zero while the dream is `pending` and update while it is `running`. They can keep
/// changing after a cancel.
///
/// See the [Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#billing) for how
/// dreams are billed. See the [prompt caching guide](https://platform.claude.com/docs/en/build-with-claude/prompt-caching#tracking-cache-performance)
/// for how the input token counts add up.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaDreamUsage {
    /// The dream's input tokens that were written to the prompt cache, for both the 5-minute and 1-hour
    /// cache durations.
    pub cache_creation_input_tokens: i32,
    /// The dream's input tokens that were read from the prompt cache.
    pub cache_read_input_tokens: i32,
    /// The dream's input tokens that weren't read from or written to the prompt cache.
    pub input_tokens: i32,
    /// The tokens that the model generated for the dream.
    pub output_tokens: i32,
    pub(crate) rest: Rest,
}

/// Mirrors the API's `BetaDreamingError` schema. No params or response type in this version of the SDK
/// holds this type.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaDreamingErrorObject {
    /// `"type": "invalid_request_error"`
    #[doc(alias = "invalid_request_error")]
    #[wire("invalid_request_error")]
    InvalidRequest(BetaInvalidRequestErrorObject),
    /// `"type": "authentication_error"`
    #[doc(alias = "authentication_error")]
    #[wire("authentication_error")]
    Authentication(BetaAuthenticationErrorObject),
    /// `"type": "billing_error"`
    #[doc(alias = "billing_error")]
    #[wire("billing_error")]
    Billing(BetaBillingErrorObject),
    /// `"type": "permission_error"`
    #[doc(alias = "permission_error")]
    #[wire("permission_error")]
    Permission(BetaPermissionErrorObject),
    /// `"type": "not_found_error"`
    #[doc(alias = "not_found_error")]
    #[wire("not_found_error")]
    NotFound(BetaNotFoundErrorObject),
    /// `"type": "rate_limit_error"`
    #[doc(alias = "rate_limit_error")]
    #[wire("rate_limit_error")]
    RateLimit(BetaRateLimitErrorObject),
    /// `"type": "timeout_error"`
    #[doc(alias = "timeout_error")]
    #[wire("timeout_error")]
    Timeout(BetaGatewayTimeoutErrorObject),
    /// `"type": "api_error"`
    #[doc(alias = "api_error")]
    #[wire("api_error")]
    Api(BetaApiErrorObject),
    /// `"type": "overloaded_error"`
    #[doc(alias = "overloaded_error")]
    #[wire("overloaded_error")]
    Overloaded(BetaOverloadedErrorObject),
    /// Returned with status 409 when a request to create a dream sets `output_behavior` to `update_existing`
    /// and another dream that writes into the same memory store hasn't fully stopped.
    ///
    /// `"type": "conflict_error"`
    #[doc(alias = "conflict_error")]
    #[wire("conflict_error")]
    Conflict(BetaTargetStoreHeldErrorObject),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaDreamingErrorObject {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::InvalidRequest(_) => "invalid_request_error",
            Self::Authentication(_) => "authentication_error",
            Self::Billing(_) => "billing_error",
            Self::Permission(_) => "permission_error",
            Self::NotFound(_) => "not_found_error",
            Self::RateLimit(_) => "rate_limit_error",
            Self::Timeout(_) => "timeout_error",
            Self::Api(_) => "api_error",
            Self::Overloaded(_) => "overloaded_error",
            Self::Conflict(_) => "conflict_error",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `message` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn message(&self) -> Option<&str> {
        match self {
            Self::InvalidRequest(value) => Some(value.message.as_str()),
            Self::Authentication(value) => Some(value.message.as_str()),
            Self::Billing(value) => Some(value.message.as_str()),
            Self::Permission(value) => Some(value.message.as_str()),
            Self::NotFound(value) => Some(value.message.as_str()),
            Self::RateLimit(value) => Some(value.message.as_str()),
            Self::Timeout(value) => Some(value.message.as_str()),
            Self::Api(value) => Some(value.message.as_str()),
            Self::Overloaded(value) => Some(value.message.as_str()),
            Self::Conflict(value) => value.message.as_deref(),
            Self::Unknown(value) => value.as_json()["message"].as_str(),
        }
    }
}

impl From<BetaInvalidRequestErrorObject> for BetaDreamingErrorObject {
    #[inline]
    fn from(value: BetaInvalidRequestErrorObject) -> Self {
        Self::InvalidRequest(value)
    }
}

impl From<BetaAuthenticationErrorObject> for BetaDreamingErrorObject {
    #[inline]
    fn from(value: BetaAuthenticationErrorObject) -> Self {
        Self::Authentication(value)
    }
}

impl From<BetaBillingErrorObject> for BetaDreamingErrorObject {
    #[inline]
    fn from(value: BetaBillingErrorObject) -> Self {
        Self::Billing(value)
    }
}

impl From<BetaPermissionErrorObject> for BetaDreamingErrorObject {
    #[inline]
    fn from(value: BetaPermissionErrorObject) -> Self {
        Self::Permission(value)
    }
}

impl From<BetaNotFoundErrorObject> for BetaDreamingErrorObject {
    #[inline]
    fn from(value: BetaNotFoundErrorObject) -> Self {
        Self::NotFound(value)
    }
}

impl From<BetaRateLimitErrorObject> for BetaDreamingErrorObject {
    #[inline]
    fn from(value: BetaRateLimitErrorObject) -> Self {
        Self::RateLimit(value)
    }
}

impl From<BetaGatewayTimeoutErrorObject> for BetaDreamingErrorObject {
    #[inline]
    fn from(value: BetaGatewayTimeoutErrorObject) -> Self {
        Self::Timeout(value)
    }
}

impl From<BetaApiErrorObject> for BetaDreamingErrorObject {
    #[inline]
    fn from(value: BetaApiErrorObject) -> Self {
        Self::Api(value)
    }
}

impl From<BetaOverloadedErrorObject> for BetaDreamingErrorObject {
    #[inline]
    fn from(value: BetaOverloadedErrorObject) -> Self {
        Self::Overloaded(value)
    }
}

impl From<BetaTargetStoreHeldErrorObject> for BetaDreamingErrorObject {
    #[inline]
    fn from(value: BetaTargetStoreHeldErrorObject) -> Self {
        Self::Conflict(value)
    }
}

/// Which memory store a dream writes its result to. Defaults to `create_new` when left out of a create request.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaOutputBehavior {
    /// Write the result to a new memory store that starts as a copy of the input memory store. This is
    /// the default.
    ///
    /// `"type": "create_new"`
    #[wire("create_new")]
    CreateNew(BetaOutputBehaviorCreateNew),
    /// Write the result into the input memory store instead of a new memory store.
    ///
    /// `"type": "update_existing"`
    #[wire("update_existing")]
    UpdateExisting(BetaOutputBehaviorUpdateExisting),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaOutputBehavior {
    /// Creates a value whose `type` field is `create_new`.
    ///
    /// Write the result to a new memory store that starts as a copy of the input memory store. This is
    /// the default.
    #[must_use]
    #[inline]
    pub fn create_new() -> Self {
        Self::CreateNew(BetaOutputBehaviorCreateNew::new())
    }

    /// Creates a value whose `type` field is `update_existing`.
    ///
    /// Write the result into the input memory store instead of a new memory store.
    #[must_use]
    pub fn update_existing(memory_store_id: impl Into<String>) -> Self {
        Self::UpdateExisting(BetaOutputBehaviorUpdateExisting::new(memory_store_id))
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
            Self::CreateNew(_) => "create_new",
            Self::UpdateExisting(_) => "update_existing",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaOutputBehaviorCreateNew> for BetaOutputBehavior {
    #[inline]
    fn from(value: BetaOutputBehaviorCreateNew) -> Self {
        Self::CreateNew(value)
    }
}

impl From<BetaOutputBehaviorUpdateExisting> for BetaOutputBehavior {
    #[inline]
    fn from(value: BetaOutputBehaviorUpdateExisting) -> Self {
        Self::UpdateExisting(value)
    }
}

impl TryFrom<serde_json::Value> for BetaOutputBehavior {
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

crate::optional::values!(BetaOutputBehavior);

/// Write the result to a new memory store that starts as a copy of the input memory store. This is the default.
///
/// The new memory store is in the same workspace as the dream. The dream doesn't change the input memory store.
///
/// On the wire: a JSON object with `"type": "create_new"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "create_new")]
#[non_exhaustive]
pub struct BetaOutputBehaviorCreateNew {
    pub(crate) rest: Rest,
}

impl BetaOutputBehaviorCreateNew {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Write the result into the input memory store instead of a new memory store.
///
/// The credential must be allowed to write memory stores, or the request returns a 403 error. While another
/// `update_existing` dream on the same memory store hasn't fully stopped, the request returns a 409 error.
///
/// On the wire: a JSON object with `"type": "update_existing"`.
#[derive(Clone, Object)]
#[wire(both, tag = "update_existing")]
#[non_exhaustive]
pub struct BetaOutputBehaviorUpdateExisting {
    /// The ID of the memory store for the dream to write its result to (`memstore_...`). It must be
    /// the memory store in the `memory_store` entry of `inputs`.
    pub memory_store_id: String,
    pub(crate) rest: Rest,
}

impl BetaOutputBehaviorUpdateExisting {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(memory_store_id: impl Into<String>) -> Self {
        Self {
            memory_store_id: memory_store_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// Returned with status 409 when a request to create a dream sets `output_behavior` to `update_existing`
/// and another dream that writes into the same memory store hasn't fully stopped.
///
/// The other dream is `pending` or `running`, or it has just stopped and is still finishing its last
/// writes. `message` gives the ID of the other dream when the server can identify it. If that dream
/// has already reached `completed`, `failed`, or `canceled`, retry after a short wait. Otherwise, wait
/// for the other dream to end or cancel it, then retry. The response sets the `x-should-retry` header
/// to `false`.
///
/// On the wire: a JSON object with `"type": "conflict_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "conflict_error")]
#[non_exhaustive]
pub struct BetaTargetStoreHeldErrorObject {
    /// The `message` field.
    pub message: Option<String>,
    pub(crate) rest: Rest,
}

/// Parameters for [`Dreams::create`](crate::resources::beta::dreams::Dreams::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct DreamCreateParams {
    /// The memory store and sessions for the dream to read, as exactly one `memory_store` entry and
    /// exactly one `sessions` entry.
    pub inputs: Vec<BetaDreamInput>,
    /// The model that runs a dream, given as a model ID or as an object with `id` and `speed`.
    ///
    /// In the object form, `speed` can only be `standard`.
    ///
    /// The [Availability section of the Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#feature-availability)
    /// lists the supported models.
    pub model: BetaDreamModelParams,
    /// Guidance that steers how the dream reads the sessions and organizes the output memory store, from
    /// 1 to 4,096 characters.
    ///
    /// See the [Dreams guide](https://platform.claude.com/docs/en/managed-agents/dreams#steer-with-instructions)
    /// for what kinds of instructions work well.
    pub instructions: Nullable<String>,
    /// Which memory store a dream writes its result to. Defaults to `create_new` when left out of a create request.
    pub output_behavior: Option<BetaOutputBehavior>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `dreaming-2026-04-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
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

impl DreamCreateParams {
    /// The memory store and sessions for the dream to read, as exactly one `memory_store` entry and
    /// exactly one `sessions` entry.
    #[must_use]
    pub fn inputs(mut self, value: impl IntoIterator<Item = BetaDreamInput>) -> Self {
        self.inputs = value.into_iter().collect();
        self.rest.reset(Self::SHAPE, "inputs");
        self
    }

    /// The model that runs a dream, given as a model ID or as an object with `id` and `speed`.
    ///
    /// See the [`model`](field@Self::model) field for details.
    #[must_use]
    pub fn model(mut self, value: impl Into<BetaDreamModelParams>) -> Self {
        self.model = value.into();
        self.rest.reset(Self::SHAPE, "model");
        self
    }

    /// Guidance that steers how the dream reads the sessions and organizes the output memory store, from
    /// 1 to 4,096 characters.
    ///
    /// See the [`instructions`](field@Self::instructions) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn instructions(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.instructions = value.into();
        self
    }

    /// Which memory store a dream writes its result to. Defaults to `create_new` when left out of a create request.
    #[must_use]
    pub fn output_behavior(mut self, value: impl crate::IntoOption<BetaOutputBehavior>) -> Self {
        self.output_behavior = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `dreaming-2026-04-21`.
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

    /// Appends to [`inputs`](field@Self::inputs).
    #[must_use]
    pub fn add_input(mut self, value: impl Into<BetaDreamInput>) -> Self {
        self.inputs.push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`DreamCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `inputs`
/// - `model`
#[must_use]
pub struct DreamCreateParamsBuilder<_S>(DreamCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum inputs {}

    #[derive(Debug)]
    pub enum model {}

    impl DreamCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](DreamCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> DreamCreateParamsBuilder<(Unset<inputs>, Unset<model>)> {
            let blank = Self {
                inputs: Wire::empty(),
                model: Wire::empty(),
                instructions: Wire::empty(),
                output_behavior: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            DreamCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> DreamCreateParamsBuilder<(_S1, _S2)> {
    /// The memory store and sessions for the dream to read, as exactly one `memory_store` entry and
    /// exactly one `sessions` entry.
    #[inline]
    pub fn inputs(
        mut self,
        value: impl IntoIterator<Item = BetaDreamInput>,
    ) -> DreamCreateParamsBuilder<(Set, _S2)> {
        self.0 = self.0.inputs(value);
        DreamCreateParamsBuilder(self.0, PhantomData)
    }

    /// The model that runs a dream, given as a model ID or as an object with `id` and `speed`.
    #[inline]
    pub fn model(
        mut self,
        value: impl Into<BetaDreamModelParams>,
    ) -> DreamCreateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.model(value);
        DreamCreateParamsBuilder(self.0, PhantomData)
    }

    /// Appends to [`inputs`](field@DreamCreateParams::inputs).
    #[inline]
    pub fn add_input(
        mut self,
        value: impl Into<BetaDreamInput>,
    ) -> DreamCreateParamsBuilder<(Set, _S2)> {
        self.0 = self.0.add_input(value);
        DreamCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> DreamCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> DreamCreateParamsBuilder<_S> {
    /// Guidance that steers how the dream reads the sessions and organizes the output memory store, from
    /// 1 to 4,096 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn instructions(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.instructions(value);
        self
    }

    /// Which memory store a dream writes its result to. Defaults to `create_new` when left out of a create request.
    #[inline]
    pub fn output_behavior(mut self, value: impl crate::IntoOption<BetaOutputBehavior>) -> Self {
        self.0 = self.0.output_behavior(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `dreaming-2026-04-21`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Appends to [`betas`](field@DreamCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`DreamCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for DreamCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for DreamCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("DreamCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Dreams::retrieve`](crate::resources::beta::dreams::Dreams::retrieve).
///
/// `dream_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DreamRetrieveParams {
    /// The ID of the dream to get (`drm_...`).
    pub dream_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `dreaming-2026-04-21`.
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

impl DreamRetrieveParams {
    /// Creates the params from the required `dream_id`.
    #[must_use]
    pub fn new(dream_id: impl Into<String>) -> Self {
        Self {
            dream_id: dream_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `dreaming-2026-04-21`.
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

impl IntoParams<DreamRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<DreamRetrieveParams> {
        DreamRetrieveParams::new(self)
    }
}

impl IntoParams<DreamRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<DreamRetrieveParams> {
        DreamRetrieveParams::new(self)
    }
}

impl IntoParams<DreamRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<DreamRetrieveParams> {
        DreamRetrieveParams::new(self)
    }
}

/// Parameters for [`Dreams::list`](crate::resources::beta::dreams::Dreams::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct DreamListParams {
    /// Return only dreams created after this time (exclusive), in RFC 3339\.
    ///
    /// Sent as the `created_at[gt]` query parameter.
    pub created_at_gt: Option<Timestamp>,
    /// Return only dreams created before this time (exclusive), in RFC 3339\.
    ///
    /// Sent as the `created_at[lt]` query parameter.
    pub created_at_lt: Option<Timestamp>,
    /// Whether to include archived dreams. Defaults to `false`.
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// The maximum number of dreams to return, from 1 to 100\. Defaults to 20\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// The cursor for the page to return, taken from `next_page` in a previous response.
    ///
    /// Leave it out to get the first page.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Return only dreams that have one of these statuses.
    ///
    /// Repeat the parameter to give more than one status. Leave it out to return dreams of every status.
    ///
    /// Sent as the `statuses[]` query parameter, once for each item.
    pub statuses: Option<Vec<BetaDreamStatus>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `dreaming-2026-04-21`.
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

impl DreamListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return only dreams created after this time (exclusive), in RFC 3339\.
    #[must_use]
    pub fn created_at_gt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gt = value.into_option();
        self
    }

    /// Return only dreams created before this time (exclusive), in RFC 3339\.
    #[must_use]
    pub fn created_at_lt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lt = value.into_option();
        self
    }

    /// Whether to include archived dreams. Defaults to `false`.
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// The maximum number of dreams to return, from 1 to 100\. Defaults to 20\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// The cursor for the page to return, taken from `next_page` in a previous response.
    ///
    /// See the [`page`](field@Self::page) field for details.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Return only dreams that have one of these statuses.
    ///
    /// See the [`statuses`](field@Self::statuses) field for details.
    #[must_use]
    pub fn statuses(mut self, value: impl crate::IntoOption<Vec<BetaDreamStatus>>) -> Self {
        self.statuses = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `dreaming-2026-04-21`.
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

    /// Appends to [`statuses`](field@Self::statuses).
    #[must_use]
    pub fn add_status(mut self, value: impl Into<BetaDreamStatus>) -> Self {
        self.statuses.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`Dreams::archive`](crate::resources::beta::dreams::Dreams::archive).
///
/// `dream_id` is the only required value, so the method also accepts it alone: `archive("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DreamArchiveParams {
    /// The ID of the dream to archive (`drm_...`).
    pub dream_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `dreaming-2026-04-21`.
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

impl DreamArchiveParams {
    /// Creates the params from the required `dream_id`.
    #[must_use]
    pub fn new(dream_id: impl Into<String>) -> Self {
        Self {
            dream_id: dream_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `dreaming-2026-04-21`.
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

impl IntoParams<DreamArchiveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<DreamArchiveParams> {
        DreamArchiveParams::new(self)
    }
}

impl IntoParams<DreamArchiveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<DreamArchiveParams> {
        DreamArchiveParams::new(self)
    }
}

impl IntoParams<DreamArchiveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<DreamArchiveParams> {
        DreamArchiveParams::new(self)
    }
}

/// Parameters for [`Dreams::cancel`](crate::resources::beta::dreams::Dreams::cancel).
///
/// `dream_id` is the only required value, so the method also accepts it alone: `cancel("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DreamCancelParams {
    /// The ID of the dream to cancel (`drm_...`).
    pub dream_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `dreaming-2026-04-21`.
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

impl DreamCancelParams {
    /// Creates the params from the required `dream_id`.
    #[must_use]
    pub fn new(dream_id: impl Into<String>) -> Self {
        Self {
            dream_id: dream_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `dreaming-2026-04-21`.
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

impl IntoParams<DreamCancelParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<DreamCancelParams> {
        DreamCancelParams::new(self)
    }
}

impl IntoParams<DreamCancelParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<DreamCancelParams> {
        DreamCancelParams::new(self)
    }
}

impl IntoParams<DreamCancelParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<DreamCancelParams> {
        DreamCancelParams::new(self)
    }
}

impl DreamCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.dreams.create", "/v1/dreams")
                    .created_id("anthropic.dream.id", "id")
            },
            http::Method::POST,
            "/v1/dreams",
        )
        .list_header("anthropic-beta", &self.betas, "dreaming-2026-04-21")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .json(self)
    }
}

impl DreamRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/dreams/{}",
            crate::dispatch::path_segment("dream_id", &self.dream_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.dreams.retrieve",
                    "/v1/dreams/{dream_id}",
                )
                .path_ids(&["anthropic.dream.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "dreaming-2026-04-21")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl DreamListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.dreams.list", "/v1/dreams").query(&[
                    "created_at[gt]",
                    "created_at[lt]",
                    "include_archived",
                    "limit",
                    "page",
                    "statuses",
                ])
            },
            http::Method::GET,
            "/v1/dreams",
        )
        .query("created_at[gt]", &self.created_at_gt)
        .query("created_at[lt]", &self.created_at_lt)
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .query("statuses", &self.statuses)
        .list_header("anthropic-beta", &self.betas, "dreaming-2026-04-21")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
    }
}

impl DreamArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/dreams/{}/archive",
            crate::dispatch::path_segment("dream_id", &self.dream_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.dreams.archive",
                    "/v1/dreams/{dream_id}/archive",
                )
                .path_ids(&["anthropic.dream.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "dreaming-2026-04-21")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl DreamCancelParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/dreams/{}/cancel",
            crate::dispatch::path_segment("dream_id", &self.dream_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.dreams.cancel",
                    "/v1/dreams/{dream_id}/cancel",
                )
                .path_ids(&["anthropic.dream.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "dreaming-2026-04-21")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

#[doc(no_inline)]
pub use crate::types::beta::messages::BetaSpeed;
