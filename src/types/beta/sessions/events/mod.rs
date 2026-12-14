// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    borrow::{Borrow, Cow},
    marker::PhantomData,
};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownValue, UnknownVariant,
        beta::{
            AnthropicBeta, BetaMonetaryAmount,
            sessions::{
                BetaManagedAgentsBudget, BetaManagedAgentsCacheCreationUsage,
                BetaManagedAgentsDeltaEvent, BetaManagedAgentsDeltaType,
                BetaManagedAgentsServerToolUsage, BetaManagedAgentsSessionUpdatedEvent,
                BetaManagedAgentsSessionUsageEvent, BetaManagedAgentsStartEvent,
                BetaManagedAgentsSystemContentBlock, BetaManagedAgentsSystemMessageEvent,
                BetaManagedAgentsUserToolResultEvent,
                threads::BetaManagedAgentsStreamSessionThreadEvents,
            },
        },
    },
    wire::{Rest, Wire},
};

mod agent;
mod base64;
mod document;
mod event;
mod input;
mod search;
mod session;
mod stream;
mod user;
mod workflow;

pub use agent::*;
pub use base64::*;
pub use document::*;
pub use event::*;
pub use input::*;
pub use search::*;
pub use session::*;
pub use stream::*;
pub use user::*;
pub use workflow::*;

/// The caller's organization or workspace cannot make model requests — out of credits or spend limit
/// reached. Retrying with the same credentials will not succeed; the caller must resolve the billing state.
///
/// On the wire: a JSON object with `"type": "billing_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "billing_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsBillingErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// The turn stopped because the context was compacted the maximum number of times in a row without the
/// model producing a message or a tool call, not because a request failed. The thread goes idle with
/// `stop_reason: retries_exhausted` (a child thread then terminates); the next `user.message` starts
/// a new turn. If the session has `async_tools` enabled, the thread can stay `running` first. It can
/// also go idle with `requires_action`, without terminating, if a tool call still waits on the client.
///
/// On the wire: a JSON object with `"type": "compaction_limit_reached_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "compaction_limit_reached_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsCompactionLimitReachedErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// An `environment_variable` credential's `auth.networking.allowed_hosts` includes a host the environment's
/// network policy does not permit.
///
/// On the wire: a JSON object with `"type": "credential_host_unreachable_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "credential_host_unreachable_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsCredentialHostUnreachableErrorObject {
    /// ID of the affected credential.
    pub credential_id: String,
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    /// ID of the vault containing the affected credential.
    pub vault_id: String,
    pub(crate) rest: Rest,
}

/// Document referenced by file ID.
///
/// On the wire: a JSON object with `"type": "file"`.
#[derive(Clone, Object)]
#[wire(both, tag = "file")]
#[non_exhaustive]
pub struct BetaManagedAgentsFileDocumentSource {
    /// ID of a previously uploaded file.
    pub file_id: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsFileDocumentSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// Image referenced by file ID.
///
/// On the wire: a JSON object with `"type": "file"`.
#[derive(Clone, Object)]
#[wire(both, tag = "file")]
#[non_exhaustive]
pub struct BetaManagedAgentsFileImageSource {
    /// ID of a previously uploaded file.
    pub file_id: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsFileImageSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// The agent went on without an image or document, because its File no longer exists or the session
/// cannot access it.
///
/// On the wire: a JSON object with `"type": "file_not_found_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "file_not_found_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsFileNotFoundErrorObject {
    /// The block's zero-based position in that event's `content`. Null when the position is not known.
    #[wire(required)]
    pub content_index: Option<i32>,
    /// The `id` of the event whose `content` holds the block. Null when the event is not known.
    #[wire(required)]
    pub event_id: Option<String>,
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next. Always `retrying`: the session keeps running without the content block.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// Rubric referenced by a file uploaded via the Files API.
///
/// On the wire: a JSON object with `"type": "file"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "file")]
#[non_exhaustive]
pub struct BetaManagedAgentsFileRubric {
    /// ID of the rubric file.
    pub file_id: String,
    pub(crate) rest: Rest,
}

/// Rubric referenced by a file uploaded via the Files API.
///
/// On the wire: a JSON object with `"type": "file"`.
#[derive(Clone, Object)]
#[wire(request, tag = "file")]
#[non_exhaustive]
pub struct BetaManagedAgentsFileRubricParams {
    /// ID of the rubric file.
    pub file_id: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsFileRubricParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// Image content specified directly as base64 data or as a reference via a URL.
///
/// On the wire: a JSON object with `"type": "image"`.
#[derive(Clone, Object)]
#[wire(both, tag = "image")]
#[non_exhaustive]
pub struct BetaManagedAgentsImageBlock {
    /// The source of the image data.
    #[wire(lazy)]
    pub source: BetaManagedAgentsImageSource,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsImageBlock {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(source: impl Into<BetaManagedAgentsImageSource>) -> Self {
        Self {
            source: source.into(),
            rest: Rest::NONE,
        }
    }
}

/// The agent went on without an image, because its width or height is over the limit. The limit is lower
/// on a model request with many images.
///
/// On the wire: a JSON object with `"type": "image_dimensions_too_large_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "image_dimensions_too_large_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsImageDimensionsTooLargeErrorObject {
    /// The block's zero-based position in that event's `content`. Null when the position is not known.
    #[wire(required)]
    pub content_index: Option<i32>,
    /// The `id` of the event whose `content` holds the block. Null when the event is not known.
    #[wire(required)]
    pub event_id: Option<String>,
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next. Always `retrying`: the session keeps running without the content block.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// Union type for image source variants.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsImageSource {
    /// Base64-encoded image data.
    ///
    /// `"type": "base64"`
    #[wire("base64")]
    Base64(BetaManagedAgentsBase64ImageSource),
    /// Image referenced by URL.
    ///
    /// `"type": "url"`
    #[wire("url")]
    Url(BetaManagedAgentsUrlImageSource),
    /// Image referenced by file ID.
    ///
    /// `"type": "file"`
    #[wire("file")]
    File(BetaManagedAgentsFileImageSource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsImageSource {
    /// Creates a value whose `type` field is `url`.
    ///
    /// Image referenced by URL.
    #[must_use]
    pub fn url(url: impl Into<String>) -> Self {
        Self::Url(BetaManagedAgentsUrlImageSource::new(url))
    }

    /// Creates a value whose `type` field is `file`.
    ///
    /// Image referenced by file ID.
    #[must_use]
    pub fn file(file_id: impl Into<String>) -> Self {
        Self::File(BetaManagedAgentsFileImageSource::new(file_id))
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
            Self::Base64(_) => "base64",
            Self::Url(_) => "url",
            Self::File(_) => "file",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsBase64ImageSource> for BetaManagedAgentsImageSource {
    #[inline]
    fn from(value: BetaManagedAgentsBase64ImageSource) -> Self {
        Self::Base64(value)
    }
}

impl From<BetaManagedAgentsUrlImageSource> for BetaManagedAgentsImageSource {
    #[inline]
    fn from(value: BetaManagedAgentsUrlImageSource) -> Self {
        Self::Url(value)
    }
}

impl From<BetaManagedAgentsFileImageSource> for BetaManagedAgentsImageSource {
    #[inline]
    fn from(value: BetaManagedAgentsFileImageSource) -> Self {
        Self::File(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsImageSource {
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

/// No run was created, because the session was at its limit of open workflow runs, which are runs that
/// have not ended. Only `workflow_run.error` carries this type.
///
/// On the wire: a JSON object with `"type": "max_workflow_runs_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "max_workflow_runs_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMaxWorkflowRunsWorkflowRunErrorObject {
    /// Short explanation written by the server. It never contains content from the run or its agents.
    pub message: String,
    pub(crate) rest: Rest,
}

/// Authentication to an MCP server failed.
///
/// On the wire: a JSON object with `"type": "mcp_authentication_failed_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "mcp_authentication_failed_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpAuthenticationFailedErrorObject {
    /// Name of the MCP server that failed authentication.
    pub mcp_server_name: String,
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// Failed to connect to an MCP server.
///
/// On the wire: a JSON object with `"type": "mcp_connection_failed_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "mcp_connection_failed_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpConnectionFailedErrorObject {
    /// Name of the MCP server that failed to connect.
    pub mcp_server_name: String,
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// The agent went on without an image or document, because its URL could not be downloaded.
///
/// On the wire: a JSON object with `"type": "media_download_failed_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "media_download_failed_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMediaDownloadFailedErrorObject {
    /// The block's zero-based position in that event's `content`. Null when the position is not known.
    #[wire(required)]
    pub content_index: Option<i32>,
    /// The `id` of the event whose `content` holds the block. Null when the event is not known.
    #[wire(required)]
    pub event_id: Option<String>,
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next. Always `retrying`: the session keeps running without the content block.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// The agent went on without an image or document, because its content could not be read.
///
/// On the wire: a JSON object with `"type": "media_processing_failed_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "media_processing_failed_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMediaProcessingFailedErrorObject {
    /// The block's zero-based position in that event's `content`. Null when the position is not known.
    #[wire(required)]
    pub content_index: Option<i32>,
    /// The `id` of the event whose `content` holds the block. Null when the event is not known.
    #[wire(required)]
    pub event_id: Option<String>,
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next. Always `retrying`: the session keeps running without the content block.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// The agent went on without an image or document, because a model request was rejected for a cause
/// that has no type of its own. The image or document may be fine.
///
/// On the wire: a JSON object with `"type": "media_rejected_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "media_rejected_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMediaRejectedErrorObject {
    /// The block's zero-based position in that event's `content`. Null when the position is not known.
    #[wire(required)]
    pub content_index: Option<i32>,
    /// The `id` of the event whose `content` holds the block. Null when the event is not known.
    #[wire(required)]
    pub event_id: Option<String>,
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next. Always `retrying`: the session keeps running without the content block.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// The model is currently overloaded. Emitted after automatic retries are exhausted.
///
/// On the wire: a JSON object with `"type": "model_overloaded_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "model_overloaded_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsModelOverloadedErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// The model request was rate-limited.
///
/// On the wire: a JSON object with `"type": "model_rate_limited_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "model_rate_limited_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsModelRateLimitedErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// A model request failed for a reason other than overload or rate-limiting.
///
/// On the wire: a JSON object with `"type": "model_request_failed_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "model_request_failed_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsModelRequestFailedErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// Plain text document content.
///
/// On the wire: a JSON object with `"type": "text"` and `"media_type": "text/plain"`.
#[derive(Clone, Object)]
#[wire(both, tag = "text", constant("media_type" = "text/plain"))]
#[non_exhaustive]
pub struct BetaManagedAgentsPlainTextDocumentSource {
    /// The plain text content.
    pub data: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsPlainTextDocumentSource {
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

/// The plan, a program that the agent wrote, failed, or the server refused it.
///
/// On the wire: a JSON object with `"type": "program_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "program_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsProgramWorkflowRunErrorObject {
    /// Short explanation written by the server. It never contains content from the run or its agents.
    pub message: String,
    pub(crate) rest: Rest,
}

/// Placeholder for content withheld by Anthropic model policy.
///
/// On the wire: a JSON object with `"type": "redacted"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "redacted")]
#[non_exhaustive]
pub struct BetaManagedAgentsRedactedBlock {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsRedactedBlock {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The repository host rejected the credentials, or required credentials and received none.
///
/// On the wire: a JSON object with `"type": "repository_authentication_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "repository_authentication_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsRepositoryAuthenticationErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// URL of the repository that could not be cloned. Null when it could not be identified.
    #[wire(required)]
    pub repository_url: Option<String>,
    /// What the client should do next. Always `retrying`: the session keeps running without the repository.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// The requested branch or commit does not exist in the repository.
///
/// On the wire: a JSON object with `"type": "repository_checkout_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "repository_checkout_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsRepositoryCheckoutErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// URL of the repository that could not be cloned. Null when it could not be identified.
    #[wire(required)]
    pub repository_url: Option<String>,
    /// What the client should do next. Always `retrying`: the session keeps running without the repository.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// The repository could not be cloned.
///
/// On the wire: a JSON object with `"type": "repository_clone_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "repository_clone_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsRepositoryCloneErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// URL of the repository that could not be cloned. Null when it could not be identified.
    #[wire(required)]
    pub repository_url: Option<String>,
    /// What the client should do next. Always `retrying`: the session keeps running without the repository.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// The repository host refused access to the repository.
///
/// On the wire: a JSON object with `"type": "repository_forbidden_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "repository_forbidden_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsRepositoryForbiddenErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// URL of the repository that could not be cloned. Null when it could not be identified.
    #[wire(required)]
    pub repository_url: Option<String>,
    /// What the client should do next. Always `retrying`: the session keeps running without the repository.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// The repository host reported the repository as not found.
///
/// On the wire: a JSON object with `"type": "repository_not_found_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "repository_not_found_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsRepositoryNotFoundErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// URL of the repository that could not be cloned. Null when it could not be identified.
    #[wire(required)]
    pub repository_url: Option<String>,
    /// What the client should do next. Always `retrying`: the session keeps running without the repository.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// What the client should do next in response to this error.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsRetryStatus {
    /// The server is retrying automatically. Client should wait; the same error type may fire again as
    /// retrying, then once as exhausted when the retry budget runs out.
    ///
    /// `"type": "retrying"`
    #[wire("retrying")]
    Retrying(BetaManagedAgentsRetryStatusRetrying),
    /// This turn is dead and the session returns to idle. Client may send a new prompt. User messages
    /// that the agent has not yet read stay queued for a later turn. If the session has `async_tools`
    /// enabled, it can stay `running` with no time limit. The client can send a new prompt before it
    /// goes idle, which can end open tool calls. It can also go idle with `requires_action` if a tool
    /// call still waits on the client.
    ///
    /// `"type": "exhausted"`
    #[wire("exhausted")]
    Exhausted(BetaManagedAgentsRetryStatusExhausted),
    /// The session encountered a terminal error and will transition to `terminated` state.
    ///
    /// `"type": "terminal"`
    #[wire("terminal")]
    Terminal(BetaManagedAgentsRetryStatusTerminal),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsRetryStatus {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Retrying(_) => "retrying",
            Self::Exhausted(_) => "exhausted",
            Self::Terminal(_) => "terminal",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsRetryStatusRetrying> for BetaManagedAgentsRetryStatus {
    #[inline]
    fn from(value: BetaManagedAgentsRetryStatusRetrying) -> Self {
        Self::Retrying(value)
    }
}

impl From<BetaManagedAgentsRetryStatusExhausted> for BetaManagedAgentsRetryStatus {
    #[inline]
    fn from(value: BetaManagedAgentsRetryStatusExhausted) -> Self {
        Self::Exhausted(value)
    }
}

impl From<BetaManagedAgentsRetryStatusTerminal> for BetaManagedAgentsRetryStatus {
    #[inline]
    fn from(value: BetaManagedAgentsRetryStatusTerminal) -> Self {
        Self::Terminal(value)
    }
}

/// This turn is dead and the session returns to idle. Client may send a new prompt. User messages that
/// the agent has not yet read stay queued for a later turn. If the session has `async_tools` enabled,
/// it can stay `running` with no time limit. The client can send a new prompt before it goes idle, which
/// can end open tool calls. It can also go idle with `requires_action` if a tool call still waits on
/// the client.
///
/// On the wire: a JSON object with `"type": "exhausted"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "exhausted")]
#[non_exhaustive]
pub struct BetaManagedAgentsRetryStatusExhausted {
    pub(crate) rest: Rest,
}

/// The server is retrying automatically. Client should wait; the same error type may fire again as retrying,
/// then once as exhausted when the retry budget runs out.
///
/// On the wire: a JSON object with `"type": "retrying"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "retrying")]
#[non_exhaustive]
pub struct BetaManagedAgentsRetryStatusRetrying {
    pub(crate) rest: Rest,
}

/// The session encountered a terminal error and will transition to `terminated` state.
///
/// On the wire: a JSON object with `"type": "terminal"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "terminal")]
#[non_exhaustive]
pub struct BetaManagedAgentsRetryStatusTerminal {
    pub(crate) rest: Rest,
}

/// Rubric for grading the quality of an outcome.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsRubric {
    /// Rubric referenced by a file uploaded via the Files API.
    ///
    /// `"type": "file"`
    #[wire("file")]
    File(BetaManagedAgentsFileRubric),
    /// Rubric content provided inline as text.
    ///
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaManagedAgentsTextRubric),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsRubric {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::File(_) => "file",
            Self::Text(_) => "text",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsFileRubric> for BetaManagedAgentsRubric {
    #[inline]
    fn from(value: BetaManagedAgentsFileRubric) -> Self {
        Self::File(value)
    }
}

impl From<BetaManagedAgentsTextRubric> for BetaManagedAgentsRubric {
    #[inline]
    fn from(value: BetaManagedAgentsTextRubric) -> Self {
        Self::Text(value)
    }
}

/// Rubric for grading the quality of an outcome.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsRubricParams {
    /// Rubric referenced by a file uploaded via the Files API.
    ///
    /// `"type": "file"`
    #[wire("file")]
    File(BetaManagedAgentsFileRubricParams),
    /// Rubric content provided inline as text.
    ///
    /// `"type": "text"`
    #[wire("text")]
    Text(BetaManagedAgentsTextRubricParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsRubricParams {
    /// Creates a value whose `type` field is `file`.
    ///
    /// Rubric referenced by a file uploaded via the Files API.
    #[must_use]
    pub fn file(file_id: impl Into<String>) -> Self {
        Self::File(BetaManagedAgentsFileRubricParams::new(file_id))
    }

    /// Creates a value whose `type` field is `text`.
    ///
    /// Rubric content provided inline as text.
    #[must_use]
    pub fn text(content: impl Into<String>) -> Self {
        Self::Text(BetaManagedAgentsTextRubricParams::new(content))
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
            Self::File(_) => "file",
            Self::Text(_) => "text",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsFileRubricParams> for BetaManagedAgentsRubricParams {
    #[inline]
    fn from(value: BetaManagedAgentsFileRubricParams) -> Self {
        Self::File(value)
    }
}

impl From<BetaManagedAgentsTextRubricParams> for BetaManagedAgentsRubricParams {
    #[inline]
    fn from(value: BetaManagedAgentsTextRubricParams) -> Self {
        Self::Text(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsRubricParams {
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

/// Events that were successfully sent to the session.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsSendSessionEvents {
    /// Sent events
    #[wire(lazy)]
    pub data: Option<Vec<BetaManagedAgentsInputEvent>>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsSendSessionEvents {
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

/// Emitted when a model request completes.
///
/// On the wire: a JSON object with `"type": "span.model_request_end"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "span.model_request_end")]
#[non_exhaustive]
pub struct BetaManagedAgentsSpanModelRequestEndEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Whether the model request resulted in an error.
    #[wire(required)]
    pub is_error: Option<bool>,
    /// The id of the corresponding `span.model_request_start` event.
    pub model_request_start_id: String,
    /// Token usage for this model request.
    #[wire(lazy)]
    pub model_usage: BetaManagedAgentsSpanModelUsage,
    /// Timestamp when the model request completed.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// Emitted when a model request is initiated by the agent.
///
/// On the wire: a JSON object with `"type": "span.model_request_start"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "span.model_request_start")]
#[non_exhaustive]
pub struct BetaManagedAgentsSpanModelRequestStartEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp when the model request started.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// Token usage for a single model request.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsSpanModelUsage {
    /// Tokens used to create prompt cache in this request.
    pub cache_creation_input_tokens: i32,
    /// Tokens read from prompt cache in this request.
    pub cache_read_input_tokens: i32,
    /// Input tokens consumed by this request.
    pub input_tokens: i32,
    /// Output tokens generated by this request.
    pub output_tokens: i32,
    /// Inference speed tier this request actually ran at. Mirrors `usage.speed` on /v1/messages. Only
    /// present when the fast-mode beta is active.
    pub speed: Option<BetaManagedAgentsSpeed>,
    pub(crate) rest: Rest,
}

/// Emitted when an outcome evaluation cycle completes. Carries the verdict and aggregate token usage.
/// A verdict of `needs_revision` means another evaluation cycle follows; `satisfied`, `max_iterations_reached`,
/// `failed`, or `interrupted` are terminal — no further evaluation cycles follow.
///
/// On the wire: a JSON object with `"type": "span.outcome_evaluation_end"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "span.outcome_evaluation_end")]
#[non_exhaustive]
pub struct BetaManagedAgentsSpanOutcomeEvaluationEndEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Human-readable explanation of the verdict. For `needs_revision`, describes which criteria failed
    /// and why.
    pub explanation: String,
    /// 0-indexed revision cycle, matching the corresponding `span.outcome_evaluation_start`.
    pub iteration: i32,
    /// The id of the corresponding `span.outcome_evaluation_start` event.
    pub outcome_evaluation_start_id: String,
    /// The `outc_` ID of the outcome being evaluated.
    pub outcome_id: String,
    /// Timestamp when outcome evaluation ended.
    pub processed_at: Option<Timestamp>,
    /// Evaluation verdict. 'satisfied': criteria met, session goes idle. 'needs_revision': criteria
    /// not met, another revision cycle follows. 'max_iterations_reached': evaluation budget exhausted
    /// with criteria still unmet — one final acknowledgment turn follows before the session goes idle,
    /// but no further evaluation runs. 'failed': grader determined the rubric does not apply to the
    /// deliverables. 'interrupted': user sent an interrupt while evaluation was in progress.
    pub result: String,
    /// Aggregate token usage for this evaluation cycle. Sums across all grader model requests within
    /// the cycle.
    #[wire(lazy)]
    pub usage: BetaManagedAgentsSpanModelUsage,
    pub(crate) rest: Rest,
}

/// Periodic heartbeat emitted while an outcome evaluation cycle is in progress. Distinguishes 'evaluation
/// is actively running' from 'evaluation is stuck' between the corresponding `span.outcome_evaluation_start`
/// and `span.outcome_evaluation_end` events.
///
/// On the wire: a JSON object with `"type": "span.outcome_evaluation_ongoing"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "span.outcome_evaluation_ongoing")]
#[non_exhaustive]
pub struct BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// 0-indexed revision cycle, matching the corresponding `span.outcome_evaluation_start`.
    pub iteration: i32,
    /// The `outc_` ID of the outcome being evaluated.
    pub outcome_id: String,
    /// Timestamp when this heartbeat was emitted.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// Emitted when an outcome evaluation cycle begins.
///
/// On the wire: a JSON object with `"type": "span.outcome_evaluation_start"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "span.outcome_evaluation_start")]
#[non_exhaustive]
pub struct BetaManagedAgentsSpanOutcomeEvaluationStartEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// 0-indexed revision cycle. 0 is the first evaluation; 1 is the re-evaluation after the first revision; etc.
    pub iteration: i32,
    /// The `outc_` ID of the outcome being evaluated.
    pub outcome_id: String,
    /// Timestamp when outcome evaluation started.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// Privileged context for the accompanying turn and all subsequent turns, appended to the session's
/// system context as a `role: "system"` turn rather than replacing the top-level system prompt. At most
/// one per request: it must be the final event and immediately follow the `user.message`, `user.tool_result`,
/// or `user.custom_tool_result` it accompanies. Only supported on models that accept mid-conversation
/// system messages.
///
/// On the wire: a JSON object with `"type": "system.message"`.
#[derive(Clone, Object)]
#[wire(request, tag = "system.message")]
#[non_exhaustive]
pub struct BetaManagedAgentsSystemMessageEventParams {
    /// System content blocks to append. Text-only.
    pub content: Vec<BetaManagedAgentsSystemContentBlock>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsSystemMessageEventParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        content: impl crate::types::TextOrList<BetaManagedAgentsSystemContentBlock>,
    ) -> Self {
        Self {
            content: content.into_list(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`content`](field@Self::content).
    #[must_use]
    pub fn add_content(mut self, value: impl Into<BetaManagedAgentsSystemContentBlock>) -> Self {
        self.content.push(value.into());
        self
    }
}

/// Regular text content.
///
/// On the wire: a JSON object with `"type": "text"`.
#[derive(Clone, Object)]
#[wire(both, tag = "text")]
#[non_exhaustive]
pub struct BetaManagedAgentsTextBlock {
    /// The text content.
    pub text: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsTextBlock {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            rest: Rest::NONE,
        }
    }
}

impl From<String> for BetaManagedAgentsTextBlock {
    #[inline]
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl From<&str> for BetaManagedAgentsTextBlock {
    #[inline]
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<&String> for BetaManagedAgentsTextBlock {
    #[inline]
    fn from(value: &String) -> Self {
        Self::new(value)
    }
}

/// Rubric content provided inline as text.
///
/// On the wire: a JSON object with `"type": "text"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "text")]
#[non_exhaustive]
pub struct BetaManagedAgentsTextRubric {
    /// Rubric content. Plain text or markdown — the grader treats it as freeform text.
    pub content: String,
    pub(crate) rest: Rest,
}

/// Rubric content provided inline as text.
///
/// On the wire: a JSON object with `"type": "text"`.
#[derive(Clone, Object)]
#[wire(request, tag = "text")]
#[non_exhaustive]
pub struct BetaManagedAgentsTextRubricParams {
    /// Rubric content. Plain text or markdown — the grader treats it as freeform text. Maximum 262144 characters.
    pub content: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsTextRubricParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            rest: Rest::NONE,
        }
    }
}

/// The run exceeded the limit on the number of threads that a run can create.
///
/// On the wire: a JSON object with `"type": "thread_limit_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "thread_limit_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsThreadLimitWorkflowRunErrorObject {
    /// Short explanation written by the server. It never contains content from the run or its agents.
    pub message: String,
    pub(crate) rest: Rest,
}

/// The run reached its time limit.
///
/// On the wire: a JSON object with `"type": "timeout_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "timeout_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsTimeoutWorkflowRunErrorObject {
    /// Short explanation written by the server. It never contains content from the run or its agents.
    pub message: String,
    pub(crate) rest: Rest,
}

/// The turn stopped at one of two limits on tool use, not because a request failed. One limit is on
/// tool-use rounds (one model response that calls tools, plus running those tools, is one round). The
/// other is on model responses in a row that each request a single tool call and are cut off by the model's
/// output or context limit before the call is complete. None of those calls runs. `message` states the
/// limit that applied. The thread goes idle with `stop_reason: retries_exhausted` (a child thread then
/// terminates); the next `user.message` starts a new turn. If the session has `async_tools` enabled,
/// the thread can stay `running` first. It can also go idle with `requires_action`, without terminating,
/// if a tool call still waits on the client.
///
/// On the wire: a JSON object with `"type": "tool_use_limit_reached_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_use_limit_reached_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsToolUseLimitReachedErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// An unknown or unexpected error occurred during session execution. A fallback variant; clients that
/// don't recognize a new error code can match on `retry_status` and `message` alone.
///
/// On the wire: a JSON object with `"type": "unknown_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "unknown_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsUnknownErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// A failure that has no type of its own.
///
/// On the wire: a JSON object with `"type": "unknown_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "unknown_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsUnknownWorkflowRunErrorObject {
    /// Short explanation written by the server. It never contains content from the run or its agents.
    pub message: String,
    pub(crate) rest: Rest,
}

/// Document referenced by URL.
///
/// On the wire: a JSON object with `"type": "url"`.
#[derive(Clone, Object)]
#[wire(both, tag = "url")]
#[non_exhaustive]
pub struct BetaManagedAgentsUrlDocumentSource {
    /// URL of the document to fetch.
    pub url: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsUrlDocumentSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            rest: Rest::NONE,
        }
    }
}

/// Image referenced by URL.
///
/// On the wire: a JSON object with `"type": "url"`.
#[derive(Clone, Object)]
#[wire(both, tag = "url")]
#[non_exhaustive]
pub struct BetaManagedAgentsUrlImageSource {
    /// URL of the image to fetch.
    pub url: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsUrlImageSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            rest: Rest::NONE,
        }
    }
}

#[doc(no_inline)]
pub use crate::types::beta::agents::BetaManagedAgentsSpeed;

#[doc(no_inline)]
pub use crate::types::beta::sessions::BetaManagedAgentsListOrder;

#[doc(no_inline)]
pub use crate::types::beta::sessions::BetaManagedAgentsToolResultContentBlock;
