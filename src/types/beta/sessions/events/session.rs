// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The agent stopped because the session's tracked list cost reached its budget, or because its usage
/// includes a model with no list price (which the budget cannot measure). Raise the budget to continue
/// — or, if raising is rejected because a model has no list price, remove the budget.
///
/// On the wire: a JSON object with `"type": "budget_reached"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "budget_reached")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionBudgetReached {
    pub(crate) rest: Rest,
}

/// Emitted when a session has been deleted. Terminates any active event stream — no further events will
/// be emitted for this session.
///
/// On the wire: a JSON object with `"type": "session.deleted"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session.deleted")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionDeletedEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp when the session was deleted.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// The agent completed its turn naturally and is ready for the next user message.
///
/// On the wire: a JSON object with `"type": "end_turn"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "end_turn")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionEndTurn {
    pub(crate) rest: Rest,
}

/// An error event indicating a problem occurred during session execution.
///
/// On the wire: a JSON object with `"type": "session.error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session.error")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionErrorEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// The `error` field.
    #[wire(lazy)]
    pub error: BetaManagedAgentsSessionErrorEventError,
    /// Timestamp when the error occurred.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaManagedAgentsSessionErrorEvent::error`] field.
///
/// [`BetaManagedAgentsSessionErrorEvent::error`]: field@crate::types::beta::sessions::events::BetaManagedAgentsSessionErrorEvent::error
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionErrorEventError {
    /// An unknown or unexpected error occurred during session execution. A fallback variant; clients
    /// that don't recognize a new error code can match on `retry_status` and `message` alone.
    ///
    /// `"type": "unknown_error"`
    #[wire("unknown_error")]
    UnknownError(BetaManagedAgentsUnknownErrorObject),
    /// The model is currently overloaded. Emitted after automatic retries are exhausted.
    ///
    /// `"type": "model_overloaded_error"`
    #[doc(alias = "model_overloaded_error")]
    #[wire("model_overloaded_error")]
    ModelOverloaded(BetaManagedAgentsModelOverloadedErrorObject),
    /// The model request was rate-limited.
    ///
    /// `"type": "model_rate_limited_error"`
    #[doc(alias = "model_rate_limited_error")]
    #[wire("model_rate_limited_error")]
    ModelRateLimited(BetaManagedAgentsModelRateLimitedErrorObject),
    /// A model request failed for a reason other than overload or rate-limiting.
    ///
    /// `"type": "model_request_failed_error"`
    #[doc(alias = "model_request_failed_error")]
    #[wire("model_request_failed_error")]
    ModelRequestFailed(BetaManagedAgentsModelRequestFailedErrorObject),
    /// Failed to connect to an MCP server.
    ///
    /// `"type": "mcp_connection_failed_error"`
    #[doc(alias = "mcp_connection_failed_error")]
    #[wire("mcp_connection_failed_error")]
    McpConnectionFailed(BetaManagedAgentsMcpConnectionFailedErrorObject),
    /// Authentication to an MCP server failed.
    ///
    /// `"type": "mcp_authentication_failed_error"`
    #[doc(alias = "mcp_authentication_failed_error")]
    #[wire("mcp_authentication_failed_error")]
    McpAuthenticationFailed(BetaManagedAgentsMcpAuthenticationFailedErrorObject),
    /// The caller's organization or workspace cannot make model requests — out of credits or spend limit
    /// reached. Retrying with the same credentials will not succeed; the caller must resolve the billing state.
    ///
    /// `"type": "billing_error"`
    #[doc(alias = "billing_error")]
    #[wire("billing_error")]
    Billing(BetaManagedAgentsBillingErrorObject),
    /// An `environment_variable` credential's `auth.networking.allowed_hosts` includes a host the environment's
    /// network policy does not permit.
    ///
    /// `"type": "credential_host_unreachable_error"`
    #[doc(alias = "credential_host_unreachable_error")]
    #[wire("credential_host_unreachable_error")]
    CredentialHostUnreachable(BetaManagedAgentsCredentialHostUnreachableErrorObject),
    /// The turn stopped at one of two limits on tool use, not because a request failed. One limit is
    /// on tool-use rounds (one model response that calls tools, plus running those tools, is one round).
    /// The other is on model responses in a row that each request a single tool call and are cut off
    /// by the model's output or context limit before the call is complete. None of those calls runs.
    /// `message` states the limit that applied. The thread goes idle with `stop_reason: retries_exhausted`
    /// (a child thread then terminates); the next `user.message` starts a new turn. If the session has
    /// `async_tools` enabled, the thread can stay `running` first. It can also go idle with `requires_action`,
    /// without terminating, if a tool call still waits on the client.
    ///
    /// `"type": "tool_use_limit_reached_error"`
    #[doc(alias = "tool_use_limit_reached_error")]
    #[wire("tool_use_limit_reached_error")]
    ToolUseLimitReached(BetaManagedAgentsToolUseLimitReachedErrorObject),
    /// The turn stopped because the context was compacted the maximum number of times in a row without
    /// the model producing a message or a tool call, not because a request failed. The thread goes idle
    /// with `stop_reason: retries_exhausted` (a child thread then terminates); the next `user.message`
    /// starts a new turn. If the session has `async_tools` enabled, the thread can stay `running` first.
    /// It can also go idle with `requires_action`, without terminating, if a tool call still waits on
    /// the client.
    ///
    /// `"type": "compaction_limit_reached_error"`
    #[doc(alias = "compaction_limit_reached_error")]
    #[wire("compaction_limit_reached_error")]
    CompactionLimitReached(BetaManagedAgentsCompactionLimitReachedErrorObject),
    /// The repository host rejected the credentials, or required credentials and received none.
    ///
    /// `"type": "repository_authentication_error"`
    #[doc(alias = "repository_authentication_error")]
    #[wire("repository_authentication_error")]
    RepositoryAuthentication(BetaManagedAgentsRepositoryAuthenticationErrorObject),
    /// The repository host refused access to the repository.
    ///
    /// `"type": "repository_forbidden_error"`
    #[doc(alias = "repository_forbidden_error")]
    #[wire("repository_forbidden_error")]
    RepositoryForbidden(BetaManagedAgentsRepositoryForbiddenErrorObject),
    /// The repository host reported the repository as not found.
    ///
    /// `"type": "repository_not_found_error"`
    #[doc(alias = "repository_not_found_error")]
    #[wire("repository_not_found_error")]
    RepositoryNotFound(BetaManagedAgentsRepositoryNotFoundErrorObject),
    /// The requested branch or commit does not exist in the repository.
    ///
    /// `"type": "repository_checkout_error"`
    #[doc(alias = "repository_checkout_error")]
    #[wire("repository_checkout_error")]
    RepositoryCheckout(BetaManagedAgentsRepositoryCheckoutErrorObject),
    /// The repository could not be cloned.
    ///
    /// `"type": "repository_clone_error"`
    #[doc(alias = "repository_clone_error")]
    #[wire("repository_clone_error")]
    RepositoryClone(BetaManagedAgentsRepositoryCloneErrorObject),
    /// The agent went on without an image or document, because its URL could not be downloaded.
    ///
    /// `"type": "media_download_failed_error"`
    #[doc(alias = "media_download_failed_error")]
    #[wire("media_download_failed_error")]
    MediaDownloadFailed(BetaManagedAgentsMediaDownloadFailedErrorObject),
    /// The agent went on without an image or document, because its content could not be read.
    ///
    /// `"type": "media_processing_failed_error"`
    #[doc(alias = "media_processing_failed_error")]
    #[wire("media_processing_failed_error")]
    MediaProcessingFailed(BetaManagedAgentsMediaProcessingFailedErrorObject),
    /// The agent went on without an image, because its width or height is over the limit. The limit
    /// is lower on a model request with many images.
    ///
    /// `"type": "image_dimensions_too_large_error"`
    #[doc(alias = "image_dimensions_too_large_error")]
    #[wire("image_dimensions_too_large_error")]
    ImageDimensionsTooLarge(BetaManagedAgentsImageDimensionsTooLargeErrorObject),
    /// The agent went on without an image or document, because its File no longer exists or the session
    /// cannot access it.
    ///
    /// `"type": "file_not_found_error"`
    #[doc(alias = "file_not_found_error")]
    #[wire("file_not_found_error")]
    FileNotFound(BetaManagedAgentsFileNotFoundErrorObject),
    /// The agent went on without an image or document, because a model request was rejected for a cause
    /// that has no type of its own. The image or document may be fine.
    ///
    /// `"type": "media_rejected_error"`
    #[doc(alias = "media_rejected_error")]
    #[wire("media_rejected_error")]
    MediaRejected(BetaManagedAgentsMediaRejectedErrorObject),
    /// The agent is missing some or all of an MCP server's skills. The server's tools aren't affected.
    ///
    /// `"type": "mcp_skills_skipped_error"`
    #[doc(alias = "mcp_skills_skipped_error")]
    #[wire("mcp_skills_skipped_error")]
    McpSkillsSkipped(BetaManagedAgentsMcpSkillsSkippedErrorObject),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionErrorEventError {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::UnknownError(_) => "unknown_error",
            Self::ModelOverloaded(_) => "model_overloaded_error",
            Self::ModelRateLimited(_) => "model_rate_limited_error",
            Self::ModelRequestFailed(_) => "model_request_failed_error",
            Self::McpConnectionFailed(_) => "mcp_connection_failed_error",
            Self::McpAuthenticationFailed(_) => "mcp_authentication_failed_error",
            Self::Billing(_) => "billing_error",
            Self::CredentialHostUnreachable(_) => "credential_host_unreachable_error",
            Self::ToolUseLimitReached(_) => "tool_use_limit_reached_error",
            Self::CompactionLimitReached(_) => "compaction_limit_reached_error",
            Self::RepositoryAuthentication(_) => "repository_authentication_error",
            Self::RepositoryForbidden(_) => "repository_forbidden_error",
            Self::RepositoryNotFound(_) => "repository_not_found_error",
            Self::RepositoryCheckout(_) => "repository_checkout_error",
            Self::RepositoryClone(_) => "repository_clone_error",
            Self::MediaDownloadFailed(_) => "media_download_failed_error",
            Self::MediaProcessingFailed(_) => "media_processing_failed_error",
            Self::ImageDimensionsTooLarge(_) => "image_dimensions_too_large_error",
            Self::FileNotFound(_) => "file_not_found_error",
            Self::MediaRejected(_) => "media_rejected_error",
            Self::McpSkillsSkipped(_) => "mcp_skills_skipped_error",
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
            Self::UnknownError(value) => Some(value.message.as_str()),
            Self::ModelOverloaded(value) => Some(value.message.as_str()),
            Self::ModelRateLimited(value) => Some(value.message.as_str()),
            Self::ModelRequestFailed(value) => Some(value.message.as_str()),
            Self::McpConnectionFailed(value) => Some(value.message.as_str()),
            Self::McpAuthenticationFailed(value) => Some(value.message.as_str()),
            Self::Billing(value) => Some(value.message.as_str()),
            Self::CredentialHostUnreachable(value) => Some(value.message.as_str()),
            Self::ToolUseLimitReached(value) => Some(value.message.as_str()),
            Self::CompactionLimitReached(value) => Some(value.message.as_str()),
            Self::RepositoryAuthentication(value) => Some(value.message.as_str()),
            Self::RepositoryForbidden(value) => Some(value.message.as_str()),
            Self::RepositoryNotFound(value) => Some(value.message.as_str()),
            Self::RepositoryCheckout(value) => Some(value.message.as_str()),
            Self::RepositoryClone(value) => Some(value.message.as_str()),
            Self::MediaDownloadFailed(value) => Some(value.message.as_str()),
            Self::MediaProcessingFailed(value) => Some(value.message.as_str()),
            Self::ImageDimensionsTooLarge(value) => Some(value.message.as_str()),
            Self::FileNotFound(value) => Some(value.message.as_str()),
            Self::MediaRejected(value) => Some(value.message.as_str()),
            Self::McpSkillsSkipped(value) => Some(value.message.as_str()),
            Self::Unknown(value) => value.as_json()["message"].as_str(),
        }
    }

    /// Returns the variant's `retry_status` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn retry_status(&self) -> Option<Cow<'_, BetaManagedAgentsRetryStatus>> {
        match self {
            Self::UnknownError(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::ModelOverloaded(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::ModelRateLimited(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::ModelRequestFailed(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::McpConnectionFailed(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::McpAuthenticationFailed(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::Billing(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::CredentialHostUnreachable(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::ToolUseLimitReached(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::CompactionLimitReached(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::RepositoryAuthentication(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::RepositoryForbidden(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::RepositoryNotFound(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::RepositoryCheckout(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::RepositoryClone(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::MediaDownloadFailed(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::MediaProcessingFailed(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::ImageDimensionsTooLarge(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::FileNotFound(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::MediaRejected(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::McpSkillsSkipped(value) => Some(Cow::Borrowed(&value.retry_status)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["retry_status"]).map(Cow::Owned)
            }
        }
    }

    /// Returns the variant's `mcp_server_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mcp_server_name(&self) -> Option<&str> {
        match self {
            Self::McpConnectionFailed(value) => Some(value.mcp_server_name.as_str()),
            Self::McpAuthenticationFailed(value) => Some(value.mcp_server_name.as_str()),
            Self::McpSkillsSkipped(value) => Some(value.mcp_server_name.as_str()),
            Self::Unknown(value) => value.as_json()["mcp_server_name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `repository_url` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn repository_url(&self) -> Option<&str> {
        match self {
            Self::RepositoryAuthentication(value) => value.repository_url.as_deref(),
            Self::RepositoryForbidden(value) => value.repository_url.as_deref(),
            Self::RepositoryNotFound(value) => value.repository_url.as_deref(),
            Self::RepositoryCheckout(value) => value.repository_url.as_deref(),
            Self::RepositoryClone(value) => value.repository_url.as_deref(),
            Self::Unknown(value) => value.as_json()["repository_url"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `content_index` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn content_index(&self) -> Option<i32> {
        match self {
            Self::MediaDownloadFailed(value) => value.content_index,
            Self::MediaProcessingFailed(value) => value.content_index,
            Self::ImageDimensionsTooLarge(value) => value.content_index,
            Self::FileNotFound(value) => value.content_index,
            Self::MediaRejected(value) => value.content_index,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["content_index"]),
            _ => None,
        }
    }

    /// Returns the variant's `event_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn event_id(&self) -> Option<&str> {
        match self {
            Self::MediaDownloadFailed(value) => value.event_id.as_deref(),
            Self::MediaProcessingFailed(value) => value.event_id.as_deref(),
            Self::ImageDimensionsTooLarge(value) => value.event_id.as_deref(),
            Self::FileNotFound(value) => value.event_id.as_deref(),
            Self::MediaRejected(value) => value.event_id.as_deref(),
            Self::Unknown(value) => value.as_json()["event_id"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsUnknownErrorObject> for BetaManagedAgentsSessionErrorEventError {
    #[inline]
    fn from(value: BetaManagedAgentsUnknownErrorObject) -> Self {
        Self::UnknownError(value)
    }
}

impl From<BetaManagedAgentsModelOverloadedErrorObject> for BetaManagedAgentsSessionErrorEventError {
    #[inline]
    fn from(value: BetaManagedAgentsModelOverloadedErrorObject) -> Self {
        Self::ModelOverloaded(value)
    }
}

impl From<BetaManagedAgentsModelRateLimitedErrorObject>
    for BetaManagedAgentsSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsModelRateLimitedErrorObject) -> Self {
        Self::ModelRateLimited(value)
    }
}

impl From<BetaManagedAgentsModelRequestFailedErrorObject>
    for BetaManagedAgentsSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsModelRequestFailedErrorObject) -> Self {
        Self::ModelRequestFailed(value)
    }
}

impl From<BetaManagedAgentsMcpConnectionFailedErrorObject>
    for BetaManagedAgentsSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsMcpConnectionFailedErrorObject) -> Self {
        Self::McpConnectionFailed(value)
    }
}

impl From<BetaManagedAgentsMcpAuthenticationFailedErrorObject>
    for BetaManagedAgentsSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsMcpAuthenticationFailedErrorObject) -> Self {
        Self::McpAuthenticationFailed(value)
    }
}

impl From<BetaManagedAgentsBillingErrorObject> for BetaManagedAgentsSessionErrorEventError {
    #[inline]
    fn from(value: BetaManagedAgentsBillingErrorObject) -> Self {
        Self::Billing(value)
    }
}

impl From<BetaManagedAgentsCredentialHostUnreachableErrorObject>
    for BetaManagedAgentsSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsCredentialHostUnreachableErrorObject) -> Self {
        Self::CredentialHostUnreachable(value)
    }
}

impl From<BetaManagedAgentsToolUseLimitReachedErrorObject>
    for BetaManagedAgentsSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsToolUseLimitReachedErrorObject) -> Self {
        Self::ToolUseLimitReached(value)
    }
}

impl From<BetaManagedAgentsCompactionLimitReachedErrorObject>
    for BetaManagedAgentsSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsCompactionLimitReachedErrorObject) -> Self {
        Self::CompactionLimitReached(value)
    }
}

impl From<BetaManagedAgentsRepositoryAuthenticationErrorObject>
    for BetaManagedAgentsSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsRepositoryAuthenticationErrorObject) -> Self {
        Self::RepositoryAuthentication(value)
    }
}

impl From<BetaManagedAgentsRepositoryForbiddenErrorObject>
    for BetaManagedAgentsSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsRepositoryForbiddenErrorObject) -> Self {
        Self::RepositoryForbidden(value)
    }
}

impl From<BetaManagedAgentsRepositoryNotFoundErrorObject>
    for BetaManagedAgentsSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsRepositoryNotFoundErrorObject) -> Self {
        Self::RepositoryNotFound(value)
    }
}

impl From<BetaManagedAgentsRepositoryCheckoutErrorObject>
    for BetaManagedAgentsSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsRepositoryCheckoutErrorObject) -> Self {
        Self::RepositoryCheckout(value)
    }
}

impl From<BetaManagedAgentsRepositoryCloneErrorObject> for BetaManagedAgentsSessionErrorEventError {
    #[inline]
    fn from(value: BetaManagedAgentsRepositoryCloneErrorObject) -> Self {
        Self::RepositoryClone(value)
    }
}

impl From<BetaManagedAgentsMediaDownloadFailedErrorObject>
    for BetaManagedAgentsSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsMediaDownloadFailedErrorObject) -> Self {
        Self::MediaDownloadFailed(value)
    }
}

impl From<BetaManagedAgentsMediaProcessingFailedErrorObject>
    for BetaManagedAgentsSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsMediaProcessingFailedErrorObject) -> Self {
        Self::MediaProcessingFailed(value)
    }
}

impl From<BetaManagedAgentsImageDimensionsTooLargeErrorObject>
    for BetaManagedAgentsSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsImageDimensionsTooLargeErrorObject) -> Self {
        Self::ImageDimensionsTooLarge(value)
    }
}

impl From<BetaManagedAgentsFileNotFoundErrorObject> for BetaManagedAgentsSessionErrorEventError {
    #[inline]
    fn from(value: BetaManagedAgentsFileNotFoundErrorObject) -> Self {
        Self::FileNotFound(value)
    }
}

impl From<BetaManagedAgentsMediaRejectedErrorObject> for BetaManagedAgentsSessionErrorEventError {
    #[inline]
    fn from(value: BetaManagedAgentsMediaRejectedErrorObject) -> Self {
        Self::MediaRejected(value)
    }
}

impl From<BetaManagedAgentsMcpSkillsSkippedErrorObject>
    for BetaManagedAgentsSessionErrorEventError
{
    #[inline]
    fn from(value: BetaManagedAgentsMcpSkillsSkippedErrorObject) -> Self {
        Self::McpSkillsSkipped(value)
    }
}

/// Union type for all event types in a session.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionEvent {
    /// A user message event in the session conversation.
    ///
    /// `"type": "user.message"`
    #[doc(alias = "user.message")]
    #[wire("user.message")]
    UserMessage(BetaManagedAgentsUserMessageEvent),
    /// An interrupt event that pauses agent execution and returns control to the user.
    ///
    /// `"type": "user.interrupt"`
    #[doc(alias = "user.interrupt")]
    #[wire("user.interrupt")]
    UserInterrupt(BetaManagedAgentsUserInterruptEvent),
    /// A tool confirmation event that approves or denies a pending tool execution.
    ///
    /// `"type": "user.tool_confirmation"`
    #[doc(alias = "user.tool_confirmation")]
    #[wire("user.tool_confirmation")]
    UserToolConfirmation(BetaManagedAgentsUserToolConfirmationEvent),
    /// Event sent by the client providing the result of a custom tool execution.
    ///
    /// `"type": "user.custom_tool_result"`
    #[doc(alias = "user.custom_tool_result")]
    #[wire("user.custom_tool_result")]
    UserCustomToolResult(BetaManagedAgentsUserCustomToolResultEvent),
    /// Event emitted when the agent calls a custom tool. When `evaluated_permission` is present, act
    /// on it as soon as this event arrives, without waiting for `session.status_idle`: on `allow`, run
    /// the tool and send `user.custom_tool_result`; on `ask`, send `user.tool_confirmation`; on `deny`,
    /// do not run the tool. The session stays `running` while it has other work to do, so an idle event
    /// for this call can come much later, or never. When `evaluated_permission` is absent, no decision
    /// is shown and the server may have refused the call: run it only once a `session.status_idle` lists
    /// its id in `stop_reason.event_ids`, even if that takes a long time or never happens. In either
    /// case, the server can close a call before the client answers it, for example at an interrupt: a
    /// result for this event's id that the client did not send then appears on the thread that made
    /// the call. The call is then over: do not start the tool, stop it if it is running, and send nothing
    /// more for this id.
    ///
    /// `"type": "agent.custom_tool_use"`
    #[doc(alias = "agent.custom_tool_use")]
    #[wire("agent.custom_tool_use")]
    AgentCustomToolUse(BetaManagedAgentsAgentCustomToolUseEvent),
    /// An agent response event in the session conversation.
    ///
    /// `"type": "agent.message"`
    #[doc(alias = "agent.message")]
    #[wire("agent.message")]
    AgentMessage(BetaManagedAgentsAgentMessageEvent),
    /// Indicates the agent is making forward progress via extended thinking. A progress signal, not
    /// a content carrier.
    ///
    /// `"type": "agent.thinking"`
    #[doc(alias = "agent.thinking")]
    #[wire("agent.thinking")]
    AgentThinking(BetaManagedAgentsAgentThinkingEvent),
    /// Event emitted when the agent invokes a tool provided by an MCP server.
    ///
    /// `"type": "agent.mcp_tool_use"`
    #[doc(alias = "agent.mcp_tool_use")]
    #[wire("agent.mcp_tool_use")]
    AgentMcpToolUse(BetaManagedAgentsAgentMcpToolUseEvent),
    /// Event representing the result of an MCP tool execution.
    ///
    /// `"type": "agent.mcp_tool_result"`
    #[doc(alias = "agent.mcp_tool_result")]
    #[wire("agent.mcp_tool_result")]
    AgentMcpToolResult(BetaManagedAgentsAgentMcpToolResultEvent),
    /// Event emitted when the agent invokes a built-in agent tool.
    ///
    /// `"type": "agent.tool_use"`
    #[doc(alias = "agent.tool_use")]
    #[wire("agent.tool_use")]
    AgentToolUse(BetaManagedAgentsAgentToolUseEvent),
    /// Event representing the result of an agent tool execution.
    ///
    /// `"type": "agent.tool_result"`
    #[doc(alias = "agent.tool_result")]
    #[wire("agent.tool_result")]
    AgentToolResult(BetaManagedAgentsAgentToolResultEvent),
    /// Delivery event written to the target thread's input stream when an agent-to-agent message arrives.
    ///
    /// `"type": "agent.thread_message_received"`
    #[doc(alias = "agent.thread_message_received")]
    #[wire("agent.thread_message_received")]
    AgentThreadMessageReceived(BetaManagedAgentsAgentThreadMessageReceivedEvent),
    /// Observability event emitted to the sender's output stream when an agent-to-agent message is sent.
    ///
    /// `"type": "agent.thread_message_sent"`
    #[doc(alias = "agent.thread_message_sent")]
    #[wire("agent.thread_message_sent")]
    AgentThreadMessageSent(BetaManagedAgentsAgentThreadMessageSentEvent),
    /// Indicates that context compaction (summarization) occurred during the session.
    ///
    /// `"type": "agent.thread_context_compacted"`
    #[doc(alias = "agent.thread_context_compacted")]
    #[wire("agent.thread_context_compacted")]
    AgentThreadContextCompacted(BetaManagedAgentsAgentThreadContextCompactedEvent),
    /// An error event indicating a problem occurred during session execution.
    ///
    /// `"type": "session.error"`
    #[doc(alias = "session.error")]
    #[wire("session.error")]
    SessionError(BetaManagedAgentsSessionErrorEvent),
    /// Indicates the session is recovering from an error state and is rescheduled for execution.
    ///
    /// `"type": "session.status_rescheduled"`
    #[doc(alias = "session.status_rescheduled")]
    #[wire("session.status_rescheduled")]
    SessionStatusRescheduled(BetaManagedAgentsSessionStatusRescheduledEvent),
    /// Indicates the session is actively running and the agent is working.
    ///
    /// `"type": "session.status_running"`
    #[doc(alias = "session.status_running")]
    #[wire("session.status_running")]
    SessionStatusRunning(BetaManagedAgentsSessionStatusRunningEvent),
    /// Indicates the agent has paused and is awaiting user input.
    ///
    /// `"type": "session.status_idle"`
    #[doc(alias = "session.status_idle")]
    #[wire("session.status_idle")]
    SessionStatusIdle(BetaManagedAgentsSessionStatusIdleEvent),
    /// Indicates the session has terminated, either due to an error or completion.
    ///
    /// `"type": "session.status_terminated"`
    #[doc(alias = "session.status_terminated")]
    #[wire("session.status_terminated")]
    SessionStatusTerminated(BetaManagedAgentsSessionStatusTerminatedEvent),
    /// Emitted when a child thread is created. Written to the parent thread's output stream so clients
    /// observing the session see child creation.
    ///
    /// `"type": "session.thread_created"`
    #[doc(alias = "session.thread_created")]
    #[wire("session.thread_created")]
    SessionThreadCreated(BetaManagedAgentsSessionThreadCreatedEvent),
    /// Emitted when an outcome evaluation cycle begins.
    ///
    /// `"type": "span.outcome_evaluation_start"`
    #[doc(alias = "span.outcome_evaluation_start")]
    #[wire("span.outcome_evaluation_start")]
    SpanOutcomeEvaluationStart(BetaManagedAgentsSpanOutcomeEvaluationStartEvent),
    /// Emitted when an outcome evaluation cycle completes. Carries the verdict and aggregate token usage.
    /// A verdict of `needs_revision` means another evaluation cycle follows; `satisfied`, `max_iterations_reached`,
    /// `failed`, or `interrupted` are terminal — no further evaluation cycles follow.
    ///
    /// `"type": "span.outcome_evaluation_end"`
    #[doc(alias = "span.outcome_evaluation_end")]
    #[wire("span.outcome_evaluation_end")]
    SpanOutcomeEvaluationEnd(BetaManagedAgentsSpanOutcomeEvaluationEndEvent),
    /// Emitted when a model request is initiated by the agent.
    ///
    /// `"type": "span.model_request_start"`
    #[doc(alias = "span.model_request_start")]
    #[wire("span.model_request_start")]
    SpanModelRequestStart(BetaManagedAgentsSpanModelRequestStartEvent),
    /// Emitted when a model request completes.
    ///
    /// `"type": "span.model_request_end"`
    #[doc(alias = "span.model_request_end")]
    #[wire("span.model_request_end")]
    SpanModelRequestEnd(BetaManagedAgentsSpanModelRequestEndEvent),
    /// Periodic heartbeat emitted while an outcome evaluation cycle is in progress. Distinguishes 'evaluation
    /// is actively running' from 'evaluation is stuck' between the corresponding `span.outcome_evaluation_start`
    /// and `span.outcome_evaluation_end` events.
    ///
    /// `"type": "span.outcome_evaluation_ongoing"`
    #[doc(alias = "span.outcome_evaluation_ongoing")]
    #[wire("span.outcome_evaluation_ongoing")]
    SpanOutcomeEvaluationOngoing(BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent),
    /// Echo of a `user.define_outcome` input event. Carries the server-generated `outcome_id` that subsequent
    /// `span.outcome_evaluation_*` events reference.
    ///
    /// `"type": "user.define_outcome"`
    #[doc(alias = "user.define_outcome")]
    #[wire("user.define_outcome")]
    UserDefineOutcome(BetaManagedAgentsUserDefineOutcomeEvent),
    /// Emitted when a session has been deleted. Terminates any active event stream — no further events
    /// will be emitted for this session.
    ///
    /// `"type": "session.deleted"`
    #[doc(alias = "session.deleted")]
    #[wire("session.deleted")]
    SessionDeleted(BetaManagedAgentsSessionDeletedEvent),
    /// A session thread has begun executing. Emitted on the thread's own stream and cross-posted to the
    /// primary stream for child threads.
    ///
    /// `"type": "session.thread_status_running"`
    #[doc(alias = "session.thread_status_running")]
    #[wire("session.thread_status_running")]
    SessionThreadStatusRunning(BetaManagedAgentsSessionThreadStatusRunningEvent),
    /// A session thread has yielded and is awaiting input. Emitted on the thread's own stream and cross-posted
    /// to the primary stream for child threads.
    ///
    /// `"type": "session.thread_status_idle"`
    #[doc(alias = "session.thread_status_idle")]
    #[wire("session.thread_status_idle")]
    SessionThreadStatusIdle(BetaManagedAgentsSessionThreadStatusIdleEvent),
    /// A session thread has terminated and will accept no further input. Emitted on the thread's own
    /// stream and cross-posted to the primary stream for child threads.
    ///
    /// `"type": "session.thread_status_terminated"`
    #[doc(alias = "session.thread_status_terminated")]
    #[wire("session.thread_status_terminated")]
    SessionThreadStatusTerminated(BetaManagedAgentsSessionThreadStatusTerminatedEvent),
    /// Event sent by the client providing the result of an agent-toolset tool execution. Only valid on
    /// `self_hosted` environments, where sandbox-routed tools are executed by the client rather than
    /// the server.
    ///
    /// `"type": "user.tool_result"`
    #[doc(alias = "user.tool_result")]
    #[wire("user.tool_result")]
    UserToolResult(BetaManagedAgentsUserToolResultEvent),
    /// A session thread hit a transient error and is retrying automatically. Emitted on the thread's
    /// own stream and cross-posted to the primary stream for child threads.
    ///
    /// `"type": "session.thread_status_rescheduled"`
    #[doc(alias = "session.thread_status_rescheduled")]
    #[wire("session.thread_status_rescheduled")]
    SessionThreadStatusRescheduled(BetaManagedAgentsSessionThreadStatusRescheduledEvent),
    /// Emitted when an UpdateSession request changed at least one field. Carries only the fields that
    /// changed; absent fields were not part of the update. The new configuration applies from the next turn.
    ///
    /// `"type": "session.updated"`
    #[doc(alias = "session.updated")]
    #[wire("session.updated")]
    SessionUpdated(BetaManagedAgentsSessionUpdatedEvent),
    /// A mid-conversation system message event. Carries system-role content that is appended to the session
    /// as a `role: "system"` turn.
    ///
    /// `"type": "system.message"`
    #[doc(alias = "system.message")]
    #[wire("system.message")]
    SystemMessage(BetaManagedAgentsSystemMessageEvent),
    /// Periodic snapshot of the session's cumulative usage and tracked list cost.
    ///
    /// `"type": "session.usage"`
    #[doc(alias = "session.usage")]
    #[wire("session.usage")]
    SessionUsage(BetaManagedAgentsSessionUsageEvent),
    /// Event emitted when the agent asks to read one file of a skill from an MCP server.
    ///
    /// `"type": "agent.mcp_skill_read"`
    #[doc(alias = "agent.mcp_skill_read")]
    #[wire("agent.mcp_skill_read")]
    AgentMcpSkillRead(BetaManagedAgentsAgentMcpSkillReadEvent),
    /// Event representing the result of reading one file of a skill from an MCP server.
    ///
    /// `"type": "agent.mcp_skill_read_result"`
    #[doc(alias = "agent.mcp_skill_read_result")]
    #[wire("agent.mcp_skill_read_result")]
    AgentMcpSkillReadResult(BetaManagedAgentsAgentMcpSkillReadResultEvent),
    /// An event that approves or denies the agent's pending request to read a skill from an MCP server.
    ///
    /// `"type": "user.mcp_skill_confirmation"`
    #[doc(alias = "user.mcp_skill_confirmation")]
    #[wire("user.mcp_skill_confirmation")]
    UserMcpSkillConfirmation(BetaManagedAgentsUserMcpSkillConfirmationEvent),
    /// A workflow run was created. A workflow run is background work that the session's agent starts.
    /// Emitted once per run, before the run's other `workflow_run.*` events.
    ///
    /// `"type": "workflow_run.created"`
    #[doc(alias = "workflow_run.created")]
    #[wire("workflow_run.created")]
    WorkflowRunCreated(BetaManagedAgentsWorkflowRunCreatedEvent),
    /// A workflow run ended. Emitted once per run, as the last of the run's `workflow_run.*` events.
    ///
    /// `"type": "workflow_run.status_ended"`
    #[doc(alias = "workflow_run.status_ended")]
    #[wire("workflow_run.status_ended")]
    WorkflowRunStatusEnded(BetaManagedAgentsWorkflowRunStatusEndedEvent),
    /// A workflow run's plan entered a phase.
    ///
    /// `"type": "workflow_run.phase_started"`
    #[doc(alias = "workflow_run.phase_started")]
    #[wire("workflow_run.phase_started")]
    WorkflowRunPhaseStarted(BetaManagedAgentsWorkflowRunPhaseStartedEvent),
    /// A workflow run's plan left a phase, or the run's end closed it. Emitted once for every `workflow_run.phase_started`
    /// event, before the run's `workflow_run.status_ended` event. The event does not say whether the
    /// plan finished the phase's work, or why it left.
    ///
    /// `"type": "workflow_run.phase_ended"`
    #[doc(alias = "workflow_run.phase_ended")]
    #[wire("workflow_run.phase_ended")]
    WorkflowRunPhaseEnded(BetaManagedAgentsWorkflowRunPhaseEndedEvent),
    /// A workflow run is running. Emitted when the run starts to execute, and each time it resumes after
    /// being idle. A run that starts idle emits `workflow_run.status_idle` first.
    ///
    /// `"type": "workflow_run.status_running"`
    #[doc(alias = "workflow_run.status_running")]
    #[wire("workflow_run.status_running")]
    WorkflowRunStatusRunning(BetaManagedAgentsWorkflowRunStatusRunningEvent),
    /// A workflow run is idle. Emitted each time the run goes idle, whatever the cause. If the run ends
    /// while idle, no `workflow_run.status_running` comes between this event and its `workflow_run.status_ended`.
    ///
    /// `"type": "workflow_run.status_idle"`
    #[doc(alias = "workflow_run.status_idle")]
    #[wire("workflow_run.status_idle")]
    WorkflowRunStatusIdle(BetaManagedAgentsWorkflowRunStatusIdleEvent),
    /// A workflow run met an error, or an error kept a run from being created. A run that ends with
    /// a `result.type` of `error` emits this event before its `workflow_run.status_ended`, with the
    /// same `error`.
    ///
    /// `"type": "workflow_run.error"`
    #[doc(alias = "workflow_run.error")]
    #[wire("workflow_run.error")]
    WorkflowRunError(BetaManagedAgentsWorkflowRunErrorEvent),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionEvent {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::UserMessage(_) => "user.message",
            Self::UserInterrupt(_) => "user.interrupt",
            Self::UserToolConfirmation(_) => "user.tool_confirmation",
            Self::UserCustomToolResult(_) => "user.custom_tool_result",
            Self::AgentCustomToolUse(_) => "agent.custom_tool_use",
            Self::AgentMessage(_) => "agent.message",
            Self::AgentThinking(_) => "agent.thinking",
            Self::AgentMcpToolUse(_) => "agent.mcp_tool_use",
            Self::AgentMcpToolResult(_) => "agent.mcp_tool_result",
            Self::AgentToolUse(_) => "agent.tool_use",
            Self::AgentToolResult(_) => "agent.tool_result",
            Self::AgentThreadMessageReceived(_) => "agent.thread_message_received",
            Self::AgentThreadMessageSent(_) => "agent.thread_message_sent",
            Self::AgentThreadContextCompacted(_) => "agent.thread_context_compacted",
            Self::SessionError(_) => "session.error",
            Self::SessionStatusRescheduled(_) => "session.status_rescheduled",
            Self::SessionStatusRunning(_) => "session.status_running",
            Self::SessionStatusIdle(_) => "session.status_idle",
            Self::SessionStatusTerminated(_) => "session.status_terminated",
            Self::SessionThreadCreated(_) => "session.thread_created",
            Self::SpanOutcomeEvaluationStart(_) => "span.outcome_evaluation_start",
            Self::SpanOutcomeEvaluationEnd(_) => "span.outcome_evaluation_end",
            Self::SpanModelRequestStart(_) => "span.model_request_start",
            Self::SpanModelRequestEnd(_) => "span.model_request_end",
            Self::SpanOutcomeEvaluationOngoing(_) => "span.outcome_evaluation_ongoing",
            Self::UserDefineOutcome(_) => "user.define_outcome",
            Self::SessionDeleted(_) => "session.deleted",
            Self::SessionThreadStatusRunning(_) => "session.thread_status_running",
            Self::SessionThreadStatusIdle(_) => "session.thread_status_idle",
            Self::SessionThreadStatusTerminated(_) => "session.thread_status_terminated",
            Self::UserToolResult(_) => "user.tool_result",
            Self::SessionThreadStatusRescheduled(_) => "session.thread_status_rescheduled",
            Self::SessionUpdated(_) => "session.updated",
            Self::SystemMessage(_) => "system.message",
            Self::SessionUsage(_) => "session.usage",
            Self::AgentMcpSkillRead(_) => "agent.mcp_skill_read",
            Self::AgentMcpSkillReadResult(_) => "agent.mcp_skill_read_result",
            Self::UserMcpSkillConfirmation(_) => "user.mcp_skill_confirmation",
            Self::WorkflowRunCreated(_) => "workflow_run.created",
            Self::WorkflowRunStatusEnded(_) => "workflow_run.status_ended",
            Self::WorkflowRunPhaseStarted(_) => "workflow_run.phase_started",
            Self::WorkflowRunPhaseEnded(_) => "workflow_run.phase_ended",
            Self::WorkflowRunStatusRunning(_) => "workflow_run.status_running",
            Self::WorkflowRunStatusIdle(_) => "workflow_run.status_idle",
            Self::WorkflowRunError(_) => "workflow_run.error",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::UserMessage(value) => Some(value.id.as_str()),
            Self::UserInterrupt(value) => Some(value.id.as_str()),
            Self::UserToolConfirmation(value) => Some(value.id.as_str()),
            Self::UserCustomToolResult(value) => Some(value.id.as_str()),
            Self::AgentCustomToolUse(value) => Some(value.id.as_str()),
            Self::AgentMessage(value) => Some(value.id.as_str()),
            Self::AgentThinking(value) => Some(value.id.as_str()),
            Self::AgentMcpToolUse(value) => Some(value.id.as_str()),
            Self::AgentMcpToolResult(value) => Some(value.id.as_str()),
            Self::AgentToolUse(value) => Some(value.id.as_str()),
            Self::AgentToolResult(value) => Some(value.id.as_str()),
            Self::AgentThreadMessageReceived(value) => Some(value.id.as_str()),
            Self::AgentThreadMessageSent(value) => Some(value.id.as_str()),
            Self::AgentThreadContextCompacted(value) => Some(value.id.as_str()),
            Self::SessionError(value) => Some(value.id.as_str()),
            Self::SessionStatusRescheduled(value) => Some(value.id.as_str()),
            Self::SessionStatusRunning(value) => Some(value.id.as_str()),
            Self::SessionStatusIdle(value) => Some(value.id.as_str()),
            Self::SessionStatusTerminated(value) => Some(value.id.as_str()),
            Self::SessionThreadCreated(value) => Some(value.id.as_str()),
            Self::SpanOutcomeEvaluationStart(value) => Some(value.id.as_str()),
            Self::SpanOutcomeEvaluationEnd(value) => Some(value.id.as_str()),
            Self::SpanModelRequestStart(value) => Some(value.id.as_str()),
            Self::SpanModelRequestEnd(value) => Some(value.id.as_str()),
            Self::SpanOutcomeEvaluationOngoing(value) => Some(value.id.as_str()),
            Self::UserDefineOutcome(value) => Some(value.id.as_str()),
            Self::SessionDeleted(value) => Some(value.id.as_str()),
            Self::SessionThreadStatusRunning(value) => Some(value.id.as_str()),
            Self::SessionThreadStatusIdle(value) => Some(value.id.as_str()),
            Self::SessionThreadStatusTerminated(value) => Some(value.id.as_str()),
            Self::UserToolResult(value) => Some(value.id.as_str()),
            Self::SessionThreadStatusRescheduled(value) => Some(value.id.as_str()),
            Self::SessionUpdated(value) => Some(value.id.as_str()),
            Self::SystemMessage(value) => Some(value.id.as_str()),
            Self::SessionUsage(value) => Some(value.id.as_str()),
            Self::AgentMcpSkillRead(value) => Some(value.id.as_str()),
            Self::AgentMcpSkillReadResult(value) => Some(value.id.as_str()),
            Self::UserMcpSkillConfirmation(value) => Some(value.id.as_str()),
            Self::WorkflowRunCreated(value) => Some(value.id.as_str()),
            Self::WorkflowRunStatusEnded(value) => Some(value.id.as_str()),
            Self::WorkflowRunPhaseStarted(value) => Some(value.id.as_str()),
            Self::WorkflowRunPhaseEnded(value) => Some(value.id.as_str()),
            Self::WorkflowRunStatusRunning(value) => Some(value.id.as_str()),
            Self::WorkflowRunStatusIdle(value) => Some(value.id.as_str()),
            Self::WorkflowRunError(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
        }
    }

    /// Returns the variant's `processed_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn processed_at(&self) -> Option<Timestamp> {
        match self {
            Self::UserMessage(value) => value.processed_at,
            Self::UserInterrupt(value) => value.processed_at,
            Self::UserToolConfirmation(value) => value.processed_at,
            Self::UserCustomToolResult(value) => value.processed_at,
            Self::AgentCustomToolUse(value) => value.processed_at,
            Self::AgentMessage(value) => value.processed_at,
            Self::AgentThinking(value) => value.processed_at,
            Self::AgentMcpToolUse(value) => value.processed_at,
            Self::AgentMcpToolResult(value) => value.processed_at,
            Self::AgentToolUse(value) => value.processed_at,
            Self::AgentToolResult(value) => value.processed_at,
            Self::AgentThreadMessageReceived(value) => value.processed_at,
            Self::AgentThreadMessageSent(value) => value.processed_at,
            Self::AgentThreadContextCompacted(value) => value.processed_at,
            Self::SessionError(value) => value.processed_at,
            Self::SessionStatusRescheduled(value) => value.processed_at,
            Self::SessionStatusRunning(value) => value.processed_at,
            Self::SessionStatusIdle(value) => value.processed_at,
            Self::SessionStatusTerminated(value) => value.processed_at,
            Self::SessionThreadCreated(value) => value.processed_at,
            Self::SpanOutcomeEvaluationStart(value) => value.processed_at,
            Self::SpanOutcomeEvaluationEnd(value) => value.processed_at,
            Self::SpanModelRequestStart(value) => value.processed_at,
            Self::SpanModelRequestEnd(value) => value.processed_at,
            Self::SpanOutcomeEvaluationOngoing(value) => value.processed_at,
            Self::UserDefineOutcome(value) => value.processed_at,
            Self::SessionDeleted(value) => value.processed_at,
            Self::SessionThreadStatusRunning(value) => value.processed_at,
            Self::SessionThreadStatusIdle(value) => value.processed_at,
            Self::SessionThreadStatusTerminated(value) => value.processed_at,
            Self::UserToolResult(value) => value.processed_at,
            Self::SessionThreadStatusRescheduled(value) => value.processed_at,
            Self::SessionUpdated(value) => value.processed_at,
            Self::SystemMessage(value) => value.processed_at,
            Self::SessionUsage(value) => value.processed_at,
            Self::AgentMcpSkillRead(value) => value.processed_at,
            Self::AgentMcpSkillReadResult(value) => value.processed_at,
            Self::UserMcpSkillConfirmation(value) => value.processed_at,
            Self::WorkflowRunCreated(value) => value.processed_at,
            Self::WorkflowRunStatusEnded(value) => value.processed_at,
            Self::WorkflowRunPhaseStarted(value) => value.processed_at,
            Self::WorkflowRunPhaseEnded(value) => value.processed_at,
            Self::WorkflowRunStatusRunning(value) => value.processed_at,
            Self::WorkflowRunStatusIdle(value) => value.processed_at,
            Self::WorkflowRunError(value) => value.processed_at,
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["processed_at"]),
        }
    }

    /// Returns the variant's `session_thread_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn session_thread_id(&self) -> Option<&str> {
        match self {
            Self::UserInterrupt(value) => value.session_thread_id.as_deref(),
            Self::UserToolConfirmation(value) => value.session_thread_id.as_deref(),
            Self::UserCustomToolResult(value) => value.session_thread_id.as_deref(),
            Self::AgentCustomToolUse(value) => value.session_thread_id.as_deref(),
            Self::AgentMcpToolUse(value) => value.session_thread_id.as_deref(),
            Self::AgentToolUse(value) => value.session_thread_id.as_deref(),
            Self::SessionThreadCreated(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadStatusRunning(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadStatusIdle(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadStatusTerminated(value) => Some(value.session_thread_id.as_str()),
            Self::UserToolResult(value) => value.session_thread_id.as_deref(),
            Self::SessionThreadStatusRescheduled(value) => Some(value.session_thread_id.as_str()),
            Self::AgentMcpSkillRead(value) => value.session_thread_id.as_deref(),
            Self::UserMcpSkillConfirmation(value) => value.session_thread_id.as_deref(),
            Self::Unknown(value) => value.as_json()["session_thread_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `tool_use_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn tool_use_id(&self) -> Option<&str> {
        match self {
            Self::UserToolConfirmation(value) => Some(value.tool_use_id.as_str()),
            Self::AgentToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::UserToolResult(value) => Some(value.tool_use_id.as_str()),
            Self::Unknown(value) => value.as_json()["tool_use_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `is_error` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn is_error(&self) -> Option<bool> {
        match self {
            Self::UserCustomToolResult(value) => value.is_error,
            Self::AgentMcpToolResult(value) => value.is_error,
            Self::AgentToolResult(value) => value.is_error,
            Self::SpanModelRequestEnd(value) => value.is_error,
            Self::UserToolResult(value) => value.is_error,
            Self::AgentMcpSkillReadResult(value) => Some(value.is_error),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["is_error"]),
            _ => None,
        }
    }

    /// Returns the variant's `input` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn input(&self) -> Option<&Value> {
        match self {
            Self::AgentCustomToolUse(value) => Some(&value.input),
            Self::AgentMcpToolUse(value) => Some(&value.input),
            Self::AgentToolUse(value) => Some(&value.input),
            Self::Unknown(value) => value.as_json().get("input"),
            _ => None,
        }
    }

    /// Returns the variant's `name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::AgentCustomToolUse(value) => Some(value.name.as_str()),
            Self::AgentMcpToolUse(value) => Some(value.name.as_str()),
            Self::AgentToolUse(value) => Some(value.name.as_str()),
            Self::WorkflowRunCreated(value) => Some(value.name.as_str()),
            Self::Unknown(value) => value.as_json()["name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `evaluated_permission` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn evaluated_permission(
        &self,
    ) -> Option<Cow<'_, BetaManagedAgentsAgentEvaluatedPermission>> {
        match self {
            Self::AgentCustomToolUse(value) => {
                value.evaluated_permission.as_ref().map(Cow::Borrowed)
            }
            Self::AgentMcpToolUse(value) => value.evaluated_permission.as_ref().map(Cow::Borrowed),
            Self::AgentToolUse(value) => value.evaluated_permission.as_ref().map(Cow::Borrowed),
            Self::AgentMcpSkillRead(value) => Some(Cow::Borrowed(&value.evaluated_permission)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["evaluated_permission"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `evaluation` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn evaluation(&self) -> Option<Cow<'_, BetaManagedAgentsAgentToolEvaluation>> {
        match self {
            Self::AgentCustomToolUse(value) => value.evaluation.as_ref().map(Cow::Borrowed),
            Self::AgentMcpToolUse(value) => value.evaluation.as_ref().map(Cow::Borrowed),
            Self::AgentToolUse(value) => value.evaluation.as_ref().map(Cow::Borrowed),
            Self::AgentMcpSkillRead(value) => value.evaluation.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["evaluation"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `mcp_server_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mcp_server_name(&self) -> Option<&str> {
        match self {
            Self::AgentMcpToolUse(value) => Some(value.mcp_server_name.as_str()),
            Self::AgentMcpSkillRead(value) => Some(value.mcp_server_name.as_str()),
            Self::Unknown(value) => value.as_json()["mcp_server_name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `stop_details` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn stop_details(&self) -> Option<Cow<'_, BetaManagedAgentsSessionStopDetails>> {
        match self {
            Self::SessionStatusIdle(value) => value.stop_details.as_ref().map(Cow::Borrowed),
            Self::SessionThreadStatusIdle(value) => value.stop_details.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["stop_details"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `agent_name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn agent_name(&self) -> Option<&str> {
        match self {
            Self::SessionThreadCreated(value) => Some(value.agent_name.as_str()),
            Self::SessionThreadStatusRunning(value) => Some(value.agent_name.as_str()),
            Self::SessionThreadStatusIdle(value) => Some(value.agent_name.as_str()),
            Self::SessionThreadStatusTerminated(value) => Some(value.agent_name.as_str()),
            Self::SessionThreadStatusRescheduled(value) => Some(value.agent_name.as_str()),
            Self::Unknown(value) => value.as_json()["agent_name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `workflow_run_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn workflow_run_id(&self) -> Option<&str> {
        match self {
            Self::SessionThreadCreated(value) => value.workflow_run_id.as_deref(),
            Self::WorkflowRunCreated(value) => Some(value.workflow_run_id.as_str()),
            Self::WorkflowRunStatusEnded(value) => Some(value.workflow_run_id.as_str()),
            Self::WorkflowRunPhaseStarted(value) => Some(value.workflow_run_id.as_str()),
            Self::WorkflowRunPhaseEnded(value) => Some(value.workflow_run_id.as_str()),
            Self::WorkflowRunStatusRunning(value) => Some(value.workflow_run_id.as_str()),
            Self::WorkflowRunStatusIdle(value) => Some(value.workflow_run_id.as_str()),
            Self::WorkflowRunError(value) => value.workflow_run_id.as_deref(),
            Self::Unknown(value) => value.as_json()["workflow_run_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `iteration` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn iteration(&self) -> Option<i32> {
        match self {
            Self::SpanOutcomeEvaluationStart(value) => Some(value.iteration),
            Self::SpanOutcomeEvaluationEnd(value) => Some(value.iteration),
            Self::SpanOutcomeEvaluationOngoing(value) => Some(value.iteration),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["iteration"]),
            _ => None,
        }
    }

    /// Returns the variant's `outcome_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn outcome_id(&self) -> Option<&str> {
        match self {
            Self::SpanOutcomeEvaluationStart(value) => Some(value.outcome_id.as_str()),
            Self::SpanOutcomeEvaluationEnd(value) => Some(value.outcome_id.as_str()),
            Self::SpanOutcomeEvaluationOngoing(value) => Some(value.outcome_id.as_str()),
            Self::UserDefineOutcome(value) => Some(value.outcome_id.as_str()),
            Self::Unknown(value) => value.as_json()["outcome_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `description` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn description(&self) -> Option<&str> {
        match self {
            Self::UserDefineOutcome(value) => Some(value.description.as_str()),
            Self::WorkflowRunCreated(value) => value.description.as_deref(),
            Self::Unknown(value) => value.as_json()["description"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `budget` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn budget(&self) -> Option<Cow<'_, BetaManagedAgentsBudget>> {
        match self {
            Self::SessionUpdated(value) => value.budget.as_ref().map(Cow::Borrowed),
            Self::SessionUsage(value) => value.budget.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["budget"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `mcp_skill_read_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mcp_skill_read_id(&self) -> Option<&str> {
        match self {
            Self::AgentMcpSkillReadResult(value) => Some(value.mcp_skill_read_id.as_str()),
            Self::UserMcpSkillConfirmation(value) => Some(value.mcp_skill_read_id.as_str()),
            Self::Unknown(value) => value.as_json()["mcp_skill_read_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `workflow_run_phase_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn workflow_run_phase_id(&self) -> Option<&str> {
        match self {
            Self::WorkflowRunPhaseStarted(value) => Some(value.workflow_run_phase_id.as_str()),
            Self::WorkflowRunPhaseEnded(value) => Some(value.workflow_run_phase_id.as_str()),
            Self::Unknown(value) => value.as_json()["workflow_run_phase_id"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsUserMessageEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsUserMessageEvent) -> Self {
        Self::UserMessage(value)
    }
}

impl From<BetaManagedAgentsUserInterruptEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsUserInterruptEvent) -> Self {
        Self::UserInterrupt(value)
    }
}

impl From<BetaManagedAgentsUserToolConfirmationEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsUserToolConfirmationEvent) -> Self {
        Self::UserToolConfirmation(value)
    }
}

impl From<BetaManagedAgentsUserCustomToolResultEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsUserCustomToolResultEvent) -> Self {
        Self::UserCustomToolResult(value)
    }
}

impl From<BetaManagedAgentsAgentCustomToolUseEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentCustomToolUseEvent) -> Self {
        Self::AgentCustomToolUse(value)
    }
}

impl From<BetaManagedAgentsAgentMessageEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMessageEvent) -> Self {
        Self::AgentMessage(value)
    }
}

impl From<BetaManagedAgentsAgentThinkingEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentThinkingEvent) -> Self {
        Self::AgentThinking(value)
    }
}

impl From<BetaManagedAgentsAgentMcpToolUseEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMcpToolUseEvent) -> Self {
        Self::AgentMcpToolUse(value)
    }
}

impl From<BetaManagedAgentsAgentMcpToolResultEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMcpToolResultEvent) -> Self {
        Self::AgentMcpToolResult(value)
    }
}

impl From<BetaManagedAgentsAgentToolUseEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolUseEvent) -> Self {
        Self::AgentToolUse(value)
    }
}

impl From<BetaManagedAgentsAgentToolResultEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolResultEvent) -> Self {
        Self::AgentToolResult(value)
    }
}

impl From<BetaManagedAgentsAgentThreadMessageReceivedEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadMessageReceivedEvent) -> Self {
        Self::AgentThreadMessageReceived(value)
    }
}

impl From<BetaManagedAgentsAgentThreadMessageSentEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadMessageSentEvent) -> Self {
        Self::AgentThreadMessageSent(value)
    }
}

impl From<BetaManagedAgentsAgentThreadContextCompactedEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentThreadContextCompactedEvent) -> Self {
        Self::AgentThreadContextCompacted(value)
    }
}

impl From<BetaManagedAgentsSessionErrorEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionErrorEvent) -> Self {
        Self::SessionError(value)
    }
}

impl From<BetaManagedAgentsSessionStatusRescheduledEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusRescheduledEvent) -> Self {
        Self::SessionStatusRescheduled(value)
    }
}

impl From<BetaManagedAgentsSessionStatusRunningEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusRunningEvent) -> Self {
        Self::SessionStatusRunning(value)
    }
}

impl From<BetaManagedAgentsSessionStatusIdleEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusIdleEvent) -> Self {
        Self::SessionStatusIdle(value)
    }
}

impl From<BetaManagedAgentsSessionStatusTerminatedEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionStatusTerminatedEvent) -> Self {
        Self::SessionStatusTerminated(value)
    }
}

impl From<BetaManagedAgentsSessionThreadCreatedEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadCreatedEvent) -> Self {
        Self::SessionThreadCreated(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationStartEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationStartEvent) -> Self {
        Self::SpanOutcomeEvaluationStart(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationEndEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationEndEvent) -> Self {
        Self::SpanOutcomeEvaluationEnd(value)
    }
}

impl From<BetaManagedAgentsSpanModelRequestStartEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSpanModelRequestStartEvent) -> Self {
        Self::SpanModelRequestStart(value)
    }
}

impl From<BetaManagedAgentsSpanModelRequestEndEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSpanModelRequestEndEvent) -> Self {
        Self::SpanModelRequestEnd(value)
    }
}

impl From<BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent) -> Self {
        Self::SpanOutcomeEvaluationOngoing(value)
    }
}

impl From<BetaManagedAgentsUserDefineOutcomeEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsUserDefineOutcomeEvent) -> Self {
        Self::UserDefineOutcome(value)
    }
}

impl From<BetaManagedAgentsSessionDeletedEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionDeletedEvent) -> Self {
        Self::SessionDeleted(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusRunningEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusRunningEvent) -> Self {
        Self::SessionThreadStatusRunning(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusIdleEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusIdleEvent) -> Self {
        Self::SessionThreadStatusIdle(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusTerminatedEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusTerminatedEvent) -> Self {
        Self::SessionThreadStatusTerminated(value)
    }
}

impl From<BetaManagedAgentsUserToolResultEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsUserToolResultEvent) -> Self {
        Self::UserToolResult(value)
    }
}

impl From<BetaManagedAgentsSessionThreadStatusRescheduledEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionThreadStatusRescheduledEvent) -> Self {
        Self::SessionThreadStatusRescheduled(value)
    }
}

impl From<BetaManagedAgentsSessionUpdatedEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionUpdatedEvent) -> Self {
        Self::SessionUpdated(value)
    }
}

impl From<BetaManagedAgentsSystemMessageEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSystemMessageEvent) -> Self {
        Self::SystemMessage(value)
    }
}

impl From<BetaManagedAgentsSessionUsageEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsSessionUsageEvent) -> Self {
        Self::SessionUsage(value)
    }
}

impl From<BetaManagedAgentsAgentMcpSkillReadEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMcpSkillReadEvent) -> Self {
        Self::AgentMcpSkillRead(value)
    }
}

impl From<BetaManagedAgentsAgentMcpSkillReadResultEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsAgentMcpSkillReadResultEvent) -> Self {
        Self::AgentMcpSkillReadResult(value)
    }
}

impl From<BetaManagedAgentsUserMcpSkillConfirmationEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsUserMcpSkillConfirmationEvent) -> Self {
        Self::UserMcpSkillConfirmation(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunCreatedEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunCreatedEvent) -> Self {
        Self::WorkflowRunCreated(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunStatusEndedEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunStatusEndedEvent) -> Self {
        Self::WorkflowRunStatusEnded(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunPhaseStartedEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunPhaseStartedEvent) -> Self {
        Self::WorkflowRunPhaseStarted(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunPhaseEndedEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunPhaseEndedEvent) -> Self {
        Self::WorkflowRunPhaseEnded(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunStatusRunningEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunStatusRunningEvent) -> Self {
        Self::WorkflowRunStatusRunning(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunStatusIdleEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunStatusIdleEvent) -> Self {
        Self::WorkflowRunStatusIdle(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunErrorEvent> for BetaManagedAgentsSessionEvent {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunErrorEvent) -> Self {
        Self::WorkflowRunError(value)
    }
}

/// The `type` of a session event.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionEventType {
    /// Wire value: `user.message`.
    UserMessage,
    /// Wire value: `user.interrupt`.
    UserInterrupt,
    /// Wire value: `user.tool_confirmation`.
    UserToolConfirmation,
    /// Wire value: `user.custom_tool_result`.
    UserCustomToolResult,
    /// Wire value: `agent.custom_tool_use`.
    AgentCustomToolUse,
    /// Wire value: `agent.message`.
    AgentMessage,
    /// Wire value: `agent.thinking`.
    AgentThinking,
    /// Wire value: `agent.mcp_tool_use`.
    AgentMcpToolUse,
    /// Wire value: `agent.mcp_tool_result`.
    AgentMcpToolResult,
    /// Wire value: `agent.tool_use`.
    AgentToolUse,
    /// Wire value: `agent.tool_result`.
    AgentToolResult,
    /// Wire value: `agent.thread_message_received`.
    AgentThreadMessageReceived,
    /// Wire value: `agent.thread_message_sent`.
    AgentThreadMessageSent,
    /// Wire value: `agent.thread_context_compacted`.
    AgentThreadContextCompacted,
    /// Wire value: `session.error`.
    SessionError,
    /// Wire value: `session.status_rescheduled`.
    SessionStatusRescheduled,
    /// Wire value: `session.status_running`.
    SessionStatusRunning,
    /// Wire value: `session.status_idle`.
    SessionStatusIdle,
    /// Wire value: `session.status_terminated`.
    SessionStatusTerminated,
    /// Wire value: `session.thread_created`.
    SessionThreadCreated,
    /// Wire value: `span.outcome_evaluation_start`.
    SpanOutcomeEvaluationStart,
    /// Wire value: `span.outcome_evaluation_end`.
    SpanOutcomeEvaluationEnd,
    /// Wire value: `span.model_request_start`.
    SpanModelRequestStart,
    /// Wire value: `span.model_request_end`.
    SpanModelRequestEnd,
    /// Wire value: `span.outcome_evaluation_ongoing`.
    SpanOutcomeEvaluationOngoing,
    /// Wire value: `user.define_outcome`.
    UserDefineOutcome,
    /// Wire value: `session.thread_status_running`.
    SessionThreadStatusRunning,
    /// Wire value: `session.thread_status_idle`.
    SessionThreadStatusIdle,
    /// Wire value: `session.thread_status_terminated`.
    SessionThreadStatusTerminated,
    /// Wire value: `user.tool_result`.
    UserToolResult,
    /// Wire value: `session.thread_status_rescheduled`.
    SessionThreadStatusRescheduled,
    /// Wire value: `session.updated`.
    SessionUpdated,
    /// Wire value: `system.message`.
    SystemMessage,
    /// Wire value: `session.usage`.
    SessionUsage,
    /// Wire value: `workflow_run.created`.
    WorkflowRunCreated,
    /// Wire value: `workflow_run.status_running`.
    WorkflowRunStatusRunning,
    /// Wire value: `workflow_run.status_idle`.
    WorkflowRunStatusIdle,
    /// Wire value: `workflow_run.status_ended`.
    WorkflowRunStatusEnded,
    /// Wire value: `workflow_run.error`.
    WorkflowRunError,
    /// Wire value: `workflow_run.phase_started`.
    WorkflowRunPhaseStarted,
    /// Wire value: `workflow_run.phase_ended`.
    WorkflowRunPhaseEnded,
    /// Wire value: `agent.mcp_skill_read`.
    AgentMcpSkillRead,
    /// Wire value: `agent.mcp_skill_read_result`.
    AgentMcpSkillReadResult,
    /// Wire value: `user.mcp_skill_confirmation`.
    UserMcpSkillConfirmation,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsSessionEventType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::UserMessage => "user.message",
            Self::UserInterrupt => "user.interrupt",
            Self::UserToolConfirmation => "user.tool_confirmation",
            Self::UserCustomToolResult => "user.custom_tool_result",
            Self::AgentCustomToolUse => "agent.custom_tool_use",
            Self::AgentMessage => "agent.message",
            Self::AgentThinking => "agent.thinking",
            Self::AgentMcpToolUse => "agent.mcp_tool_use",
            Self::AgentMcpToolResult => "agent.mcp_tool_result",
            Self::AgentToolUse => "agent.tool_use",
            Self::AgentToolResult => "agent.tool_result",
            Self::AgentThreadMessageReceived => "agent.thread_message_received",
            Self::AgentThreadMessageSent => "agent.thread_message_sent",
            Self::AgentThreadContextCompacted => "agent.thread_context_compacted",
            Self::SessionError => "session.error",
            Self::SessionStatusRescheduled => "session.status_rescheduled",
            Self::SessionStatusRunning => "session.status_running",
            Self::SessionStatusIdle => "session.status_idle",
            Self::SessionStatusTerminated => "session.status_terminated",
            Self::SessionThreadCreated => "session.thread_created",
            Self::SpanOutcomeEvaluationStart => "span.outcome_evaluation_start",
            Self::SpanOutcomeEvaluationEnd => "span.outcome_evaluation_end",
            Self::SpanModelRequestStart => "span.model_request_start",
            Self::SpanModelRequestEnd => "span.model_request_end",
            Self::SpanOutcomeEvaluationOngoing => "span.outcome_evaluation_ongoing",
            Self::UserDefineOutcome => "user.define_outcome",
            Self::SessionThreadStatusRunning => "session.thread_status_running",
            Self::SessionThreadStatusIdle => "session.thread_status_idle",
            Self::SessionThreadStatusTerminated => "session.thread_status_terminated",
            Self::UserToolResult => "user.tool_result",
            Self::SessionThreadStatusRescheduled => "session.thread_status_rescheduled",
            Self::SessionUpdated => "session.updated",
            Self::SystemMessage => "system.message",
            Self::SessionUsage => "session.usage",
            Self::WorkflowRunCreated => "workflow_run.created",
            Self::WorkflowRunStatusRunning => "workflow_run.status_running",
            Self::WorkflowRunStatusIdle => "workflow_run.status_idle",
            Self::WorkflowRunStatusEnded => "workflow_run.status_ended",
            Self::WorkflowRunError => "workflow_run.error",
            Self::WorkflowRunPhaseStarted => "workflow_run.phase_started",
            Self::WorkflowRunPhaseEnded => "workflow_run.phase_ended",
            Self::AgentMcpSkillRead => "agent.mcp_skill_read",
            Self::AgentMcpSkillReadResult => "agent.mcp_skill_read_result",
            Self::UserMcpSkillConfirmation => "user.mcp_skill_confirmation",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "user.message",
            "user.interrupt",
            "user.tool_confirmation",
            "user.custom_tool_result",
            "agent.custom_tool_use",
            "agent.message",
            "agent.thinking",
            "agent.mcp_tool_use",
            "agent.mcp_tool_result",
            "agent.tool_use",
            "agent.tool_result",
            "agent.thread_message_received",
            "agent.thread_message_sent",
            "agent.thread_context_compacted",
            "session.error",
            "session.status_rescheduled",
            "session.status_running",
            "session.status_idle",
            "session.status_terminated",
            "session.thread_created",
            "span.outcome_evaluation_start",
            "span.outcome_evaluation_end",
            "span.model_request_start",
            "span.model_request_end",
            "span.outcome_evaluation_ongoing",
            "user.define_outcome",
            "session.thread_status_running",
            "session.thread_status_idle",
            "session.thread_status_terminated",
            "user.tool_result",
            "session.thread_status_rescheduled",
            "session.updated",
            "system.message",
            "session.usage",
            "workflow_run.created",
            "workflow_run.status_running",
            "workflow_run.status_idle",
            "workflow_run.status_ended",
            "workflow_run.error",
            "workflow_run.phase_started",
            "workflow_run.phase_ended",
            "agent.mcp_skill_read",
            "agent.mcp_skill_read_result",
            "user.mcp_skill_confirmation",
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
            "user.message" => Some(Self::UserMessage),
            "user.interrupt" => Some(Self::UserInterrupt),
            "user.tool_confirmation" => Some(Self::UserToolConfirmation),
            "user.custom_tool_result" => Some(Self::UserCustomToolResult),
            "agent.custom_tool_use" => Some(Self::AgentCustomToolUse),
            "agent.message" => Some(Self::AgentMessage),
            "agent.thinking" => Some(Self::AgentThinking),
            "agent.mcp_tool_use" => Some(Self::AgentMcpToolUse),
            "agent.mcp_tool_result" => Some(Self::AgentMcpToolResult),
            "agent.tool_use" => Some(Self::AgentToolUse),
            "agent.tool_result" => Some(Self::AgentToolResult),
            "agent.thread_message_received" => Some(Self::AgentThreadMessageReceived),
            "agent.thread_message_sent" => Some(Self::AgentThreadMessageSent),
            "agent.thread_context_compacted" => Some(Self::AgentThreadContextCompacted),
            "session.error" => Some(Self::SessionError),
            "session.status_rescheduled" => Some(Self::SessionStatusRescheduled),
            "session.status_running" => Some(Self::SessionStatusRunning),
            "session.status_idle" => Some(Self::SessionStatusIdle),
            "session.status_terminated" => Some(Self::SessionStatusTerminated),
            "session.thread_created" => Some(Self::SessionThreadCreated),
            "span.outcome_evaluation_start" => Some(Self::SpanOutcomeEvaluationStart),
            "span.outcome_evaluation_end" => Some(Self::SpanOutcomeEvaluationEnd),
            "span.model_request_start" => Some(Self::SpanModelRequestStart),
            "span.model_request_end" => Some(Self::SpanModelRequestEnd),
            "span.outcome_evaluation_ongoing" => Some(Self::SpanOutcomeEvaluationOngoing),
            "user.define_outcome" => Some(Self::UserDefineOutcome),
            "session.thread_status_running" => Some(Self::SessionThreadStatusRunning),
            "session.thread_status_idle" => Some(Self::SessionThreadStatusIdle),
            "session.thread_status_terminated" => Some(Self::SessionThreadStatusTerminated),
            "user.tool_result" => Some(Self::UserToolResult),
            "session.thread_status_rescheduled" => Some(Self::SessionThreadStatusRescheduled),
            "session.updated" => Some(Self::SessionUpdated),
            "system.message" => Some(Self::SystemMessage),
            "session.usage" => Some(Self::SessionUsage),
            "workflow_run.created" => Some(Self::WorkflowRunCreated),
            "workflow_run.status_running" => Some(Self::WorkflowRunStatusRunning),
            "workflow_run.status_idle" => Some(Self::WorkflowRunStatusIdle),
            "workflow_run.status_ended" => Some(Self::WorkflowRunStatusEnded),
            "workflow_run.error" => Some(Self::WorkflowRunError),
            "workflow_run.phase_started" => Some(Self::WorkflowRunPhaseStarted),
            "workflow_run.phase_ended" => Some(Self::WorkflowRunPhaseEnded),
            "agent.mcp_skill_read" => Some(Self::AgentMcpSkillRead),
            "agent.mcp_skill_read_result" => Some(Self::AgentMcpSkillReadResult),
            "user.mcp_skill_confirmation" => Some(Self::UserMcpSkillConfirmation),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsSessionEventType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsSessionEventType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsSessionEventType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsSessionEventType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsSessionEventType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsSessionEventType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The turn ended because the model's response was refused, for example by a safety classifier.
///
/// On the wire: a JSON object with `"type": "refusal"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "refusal")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionRefusal {
    pub(crate) rest: Rest,
}

/// Structured information about a refusal.
///
/// On the wire: a JSON object with `"type": "refusal"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "refusal")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionRefusalStopDetails {
    /// The policy category that triggered the refusal, or `null` when there is no named category. New
    /// values can be added over time.
    #[wire(required)]
    pub category: Option<BetaManagedAgentsSessionRefusalStopDetailsCategory>,
    /// Human-readable explanation of the refusal, or `null` when none is available. The wording can
    /// change, so do not parse it.
    #[wire(required)]
    pub explanation: Option<String>,
    pub(crate) rest: Rest,
}

/// The policy category that triggered the refusal, or `null` when there is no named category. New values
/// can be added over time.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionRefusalStopDetailsCategory {
    /// Wire value: `cyber`.
    Cyber,
    /// Wire value: `bio`.
    Bio,
    /// Wire value: `frontier_llm`.
    FrontierLlm,
    /// Wire value: `reasoning_extraction`.
    ReasoningExtraction,
    /// Wire value: `general_harms`.
    GeneralHarms,
    /// Wire value: `cryptanalysis`.
    Cryptanalysis,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsSessionRefusalStopDetailsCategory {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Cyber => "cyber",
            Self::Bio => "bio",
            Self::FrontierLlm => "frontier_llm",
            Self::ReasoningExtraction => "reasoning_extraction",
            Self::GeneralHarms => "general_harms",
            Self::Cryptanalysis => "cryptanalysis",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "cyber",
            "bio",
            "frontier_llm",
            "reasoning_extraction",
            "general_harms",
            "cryptanalysis",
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
            "cyber" => Some(Self::Cyber),
            "bio" => Some(Self::Bio),
            "frontier_llm" => Some(Self::FrontierLlm),
            "reasoning_extraction" => Some(Self::ReasoningExtraction),
            "general_harms" => Some(Self::GeneralHarms),
            "cryptanalysis" => Some(Self::Cryptanalysis),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsSessionRefusalStopDetailsCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsSessionRefusalStopDetailsCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsSessionRefusalStopDetailsCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsSessionRefusalStopDetailsCategory {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsSessionRefusalStopDetailsCategory {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsSessionRefusalStopDetailsCategory {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The agent is idle waiting on one or more blocking user-input events (tool confirmation, custom tool
/// result, etc.). Resolving all of them transitions the session back to running. If the session has
/// `async_tools` enabled, it can also go back to running after some of them are resolved, after an accepted
/// `user.message`, or with no input from the client.
///
/// On the wire: a JSON object with `"type": "requires_action"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "requires_action")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionRequiresAction {
    /// The ids of events the agent is blocked on. Resolving fewer than all re-emits `session.status_idle`
    /// with the remainder. If the session has `async_tools` enabled, it can go to `running` first, and
    /// the next idle event can list other ids. Several idle events can list the same id, so execute each
    /// call only once.
    pub event_ids: Vec<String>,
    pub(crate) rest: Rest,
}

/// The turn ended because repeated errors exhausted the retry budget or an error escalated to `retry_status: 'exhausted'`.
///
/// On the wire: a JSON object with `"type": "retries_exhausted"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "retries_exhausted")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionRetriesExhausted {
    pub(crate) rest: Rest,
}

/// Indicates the agent has paused and is awaiting user input.
///
/// On the wire: a JSON object with `"type": "session.status_idle"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session.status_idle")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionStatusIdleEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp of status change.
    pub processed_at: Option<Timestamp>,
    /// Structured information about why the session stopped. `null` when there is nothing more to report.
    #[wire(required, lazy)]
    pub stop_details: Option<BetaManagedAgentsSessionStopDetails>,
    /// The `stop_reason` field.
    #[wire(lazy)]
    pub stop_reason: BetaManagedAgentsSessionStatusIdleEventStopReason,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaManagedAgentsSessionStatusIdleEvent::stop_reason`] field.
///
/// [`BetaManagedAgentsSessionStatusIdleEvent::stop_reason`]: field@crate::types::beta::sessions::events::BetaManagedAgentsSessionStatusIdleEvent::stop_reason
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionStatusIdleEventStopReason {
    /// The agent completed its turn naturally and is ready for the next user message.
    ///
    /// `"type": "end_turn"`
    #[wire("end_turn")]
    EndTurn(BetaManagedAgentsSessionEndTurn),
    /// The agent is idle waiting on one or more blocking user-input events (tool confirmation, custom
    /// tool result, etc.). Resolving all of them transitions the session back to running. If the session
    /// has `async_tools` enabled, it can also go back to running after some of them are resolved, after
    /// an accepted `user.message`, or with no input from the client.
    ///
    /// `"type": "requires_action"`
    #[wire("requires_action")]
    RequiresAction(BetaManagedAgentsSessionRequiresAction),
    /// The turn ended because repeated errors exhausted the retry budget or an error escalated to `retry_status: 'exhausted'`.
    ///
    /// `"type": "retries_exhausted"`
    #[wire("retries_exhausted")]
    RetriesExhausted(BetaManagedAgentsSessionRetriesExhausted),
    /// The agent stopped because the session's tracked list cost reached its budget, or because its usage
    /// includes a model with no list price (which the budget cannot measure). Raise the budget to continue
    /// — or, if raising is rejected because a model has no list price, remove the budget.
    ///
    /// `"type": "budget_reached"`
    #[wire("budget_reached")]
    BudgetReached(BetaManagedAgentsSessionBudgetReached),
    /// The turn ended because the model's response was refused, for example by a safety classifier.
    ///
    /// `"type": "refusal"`
    #[wire("refusal")]
    Refusal(BetaManagedAgentsSessionRefusal),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionStatusIdleEventStopReason {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::EndTurn(_) => "end_turn",
            Self::RequiresAction(_) => "requires_action",
            Self::RetriesExhausted(_) => "retries_exhausted",
            Self::BudgetReached(_) => "budget_reached",
            Self::Refusal(_) => "refusal",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsSessionEndTurn> for BetaManagedAgentsSessionStatusIdleEventStopReason {
    #[inline]
    fn from(value: BetaManagedAgentsSessionEndTurn) -> Self {
        Self::EndTurn(value)
    }
}

impl From<BetaManagedAgentsSessionRequiresAction>
    for BetaManagedAgentsSessionStatusIdleEventStopReason
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionRequiresAction) -> Self {
        Self::RequiresAction(value)
    }
}

impl From<BetaManagedAgentsSessionRetriesExhausted>
    for BetaManagedAgentsSessionStatusIdleEventStopReason
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionRetriesExhausted) -> Self {
        Self::RetriesExhausted(value)
    }
}

impl From<BetaManagedAgentsSessionBudgetReached>
    for BetaManagedAgentsSessionStatusIdleEventStopReason
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionBudgetReached) -> Self {
        Self::BudgetReached(value)
    }
}

impl From<BetaManagedAgentsSessionRefusal> for BetaManagedAgentsSessionStatusIdleEventStopReason {
    #[inline]
    fn from(value: BetaManagedAgentsSessionRefusal) -> Self {
        Self::Refusal(value)
    }
}

/// Indicates the session is recovering from an error state and is rescheduled for execution.
///
/// On the wire: a JSON object with `"type": "session.status_rescheduled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session.status_rescheduled")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionStatusRescheduledEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp of status change.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// Indicates the session is actively running and the agent is working.
///
/// On the wire: a JSON object with `"type": "session.status_running"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session.status_running")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionStatusRunningEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp of status change.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// Indicates the session has terminated, either due to an error or completion.
///
/// On the wire: a JSON object with `"type": "session.status_terminated"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session.status_terminated")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionStatusTerminatedEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp of status change.
    pub processed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// Structured information about why a session or thread stopped. Open union: clients must tolerate unknown variants.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionStopDetails {
    /// Structured information about a refusal.
    ///
    /// `"type": "refusal"`
    #[wire("refusal")]
    Refusal(BetaManagedAgentsSessionRefusalStopDetails),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionStopDetails {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Refusal(_) => "refusal",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsSessionRefusalStopDetails> for BetaManagedAgentsSessionStopDetails {
    #[inline]
    fn from(value: BetaManagedAgentsSessionRefusalStopDetails) -> Self {
        Self::Refusal(value)
    }
}

/// Emitted when a child thread is created. Written to the parent thread's output stream so clients observing
/// the session see child creation.
///
/// On the wire: a JSON object with `"type": "session.thread_created"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session.thread_created")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionThreadCreatedEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Name of the callable agent the thread runs.
    pub agent_name: String,
    /// Timestamp when the thread was created.
    pub processed_at: Option<Timestamp>,
    /// Public `sthr_` ID of the newly created thread.
    pub session_thread_id: String,
    /// Identifier of the workflow run that created the thread, or `null` for any other thread.
    #[wire(required)]
    pub workflow_run_id: Option<String>,
    pub(crate) rest: Rest,
}

/// A session thread has yielded and is awaiting input. Emitted on the thread's own stream and cross-posted
/// to the primary stream for child threads.
///
/// On the wire: a JSON object with `"type": "session.thread_status_idle"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session.thread_status_idle")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionThreadStatusIdleEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Name of the agent the thread runs.
    pub agent_name: String,
    /// Timestamp of the status transition.
    pub processed_at: Option<Timestamp>,
    /// Public sthr_ ID of the thread that went idle.
    pub session_thread_id: String,
    /// Structured information about why the thread stopped. `null` when there is nothing more to report.
    #[wire(required, lazy)]
    pub stop_details: Option<BetaManagedAgentsSessionStopDetails>,
    /// The `stop_reason` field.
    #[wire(lazy)]
    pub stop_reason: BetaManagedAgentsSessionThreadStatusIdleEventStopReason,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaManagedAgentsSessionThreadStatusIdleEvent::stop_reason`] field.
///
/// [`BetaManagedAgentsSessionThreadStatusIdleEvent::stop_reason`]: field@crate::types::beta::sessions::events::BetaManagedAgentsSessionThreadStatusIdleEvent::stop_reason
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionThreadStatusIdleEventStopReason {
    /// The agent completed its turn naturally and is ready for the next user message.
    ///
    /// `"type": "end_turn"`
    #[wire("end_turn")]
    EndTurn(BetaManagedAgentsSessionEndTurn),
    /// The agent is idle waiting on one or more blocking user-input events (tool confirmation, custom
    /// tool result, etc.). Resolving all of them transitions the session back to running. If the session
    /// has `async_tools` enabled, it can also go back to running after some of them are resolved, after
    /// an accepted `user.message`, or with no input from the client.
    ///
    /// `"type": "requires_action"`
    #[wire("requires_action")]
    RequiresAction(BetaManagedAgentsSessionRequiresAction),
    /// The turn ended because repeated errors exhausted the retry budget or an error escalated to `retry_status: 'exhausted'`.
    ///
    /// `"type": "retries_exhausted"`
    #[wire("retries_exhausted")]
    RetriesExhausted(BetaManagedAgentsSessionRetriesExhausted),
    /// The agent stopped because the session's tracked list cost reached its budget, or because its usage
    /// includes a model with no list price (which the budget cannot measure). Raise the budget to continue
    /// — or, if raising is rejected because a model has no list price, remove the budget.
    ///
    /// `"type": "budget_reached"`
    #[wire("budget_reached")]
    BudgetReached(BetaManagedAgentsSessionBudgetReached),
    /// The turn ended because the model's response was refused, for example by a safety classifier.
    ///
    /// `"type": "refusal"`
    #[wire("refusal")]
    Refusal(BetaManagedAgentsSessionRefusal),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionThreadStatusIdleEventStopReason {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::EndTurn(_) => "end_turn",
            Self::RequiresAction(_) => "requires_action",
            Self::RetriesExhausted(_) => "retries_exhausted",
            Self::BudgetReached(_) => "budget_reached",
            Self::Refusal(_) => "refusal",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsSessionEndTurn>
    for BetaManagedAgentsSessionThreadStatusIdleEventStopReason
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionEndTurn) -> Self {
        Self::EndTurn(value)
    }
}

impl From<BetaManagedAgentsSessionRequiresAction>
    for BetaManagedAgentsSessionThreadStatusIdleEventStopReason
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionRequiresAction) -> Self {
        Self::RequiresAction(value)
    }
}

impl From<BetaManagedAgentsSessionRetriesExhausted>
    for BetaManagedAgentsSessionThreadStatusIdleEventStopReason
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionRetriesExhausted) -> Self {
        Self::RetriesExhausted(value)
    }
}

impl From<BetaManagedAgentsSessionBudgetReached>
    for BetaManagedAgentsSessionThreadStatusIdleEventStopReason
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionBudgetReached) -> Self {
        Self::BudgetReached(value)
    }
}

impl From<BetaManagedAgentsSessionRefusal>
    for BetaManagedAgentsSessionThreadStatusIdleEventStopReason
{
    #[inline]
    fn from(value: BetaManagedAgentsSessionRefusal) -> Self {
        Self::Refusal(value)
    }
}

/// A session thread hit a transient error and is retrying automatically. Emitted on the thread's own
/// stream and cross-posted to the primary stream for child threads.
///
/// On the wire: a JSON object with `"type": "session.thread_status_rescheduled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session.thread_status_rescheduled")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionThreadStatusRescheduledEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Name of the agent the thread runs.
    pub agent_name: String,
    /// Timestamp of the status transition.
    pub processed_at: Option<Timestamp>,
    /// Public sthr_ ID of the thread that is retrying.
    pub session_thread_id: String,
    pub(crate) rest: Rest,
}

/// A session thread has begun executing. Emitted on the thread's own stream and cross-posted to the
/// primary stream for child threads.
///
/// On the wire: a JSON object with `"type": "session.thread_status_running"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session.thread_status_running")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionThreadStatusRunningEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Name of the agent the thread runs.
    pub agent_name: String,
    /// Timestamp of the status transition.
    pub processed_at: Option<Timestamp>,
    /// Public sthr_ ID of the thread that started running.
    pub session_thread_id: String,
    pub(crate) rest: Rest,
}

/// A session thread has terminated and will accept no further input. Emitted on the thread's own stream
/// and cross-posted to the primary stream for child threads.
///
/// On the wire: a JSON object with `"type": "session.thread_status_terminated"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session.thread_status_terminated")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionThreadStatusTerminatedEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Name of the agent the thread runs.
    pub agent_name: String,
    /// Timestamp of the status transition.
    pub processed_at: Option<Timestamp>,
    /// Public sthr_ ID of the thread that terminated.
    pub session_thread_id: String,
    pub(crate) rest: Rest,
}

/// Point-in-time snapshot of a session's cumulative usage.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionUsageSnapshot {
    /// Cumulative time in seconds during which the session had at least one thread in running status.
    /// Overlapping activity from concurrent threads is counted once. This is the duration the session's
    /// runtime cost is priced on.
    pub active_seconds: Option<f64>,
    /// Tokens used to create prompt cache entries, broken down by cache TTL.
    #[wire(lazy)]
    pub cache_creation: Option<BetaManagedAgentsCacheCreationUsage>,
    /// Total tokens read from prompt cache.
    pub cache_read_input_tokens: Option<i64>,
    /// Total input tokens consumed across all turns.
    pub input_tokens: Option<i64>,
    /// Cumulative list cost of the session across all turns, priced at public list rates.
    #[wire(lazy)]
    pub list_cost: Option<BetaMonetaryAmount>,
    /// Total output tokens generated across all turns.
    pub output_tokens: Option<i64>,
    /// Cumulative server-executed tool usage across all turns.
    #[wire(lazy)]
    pub server_tool_use: Option<BetaManagedAgentsServerToolUsage>,
    pub(crate) rest: Rest,
}
