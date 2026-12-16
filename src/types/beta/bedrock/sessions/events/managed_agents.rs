// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The `mount_path` of an `s3_mount` or `s3_object` is at, above, or under a mount the sandbox already
/// holds. An `s3_object` under storage kept for this session alone, such as AgentCore session storage,
/// is not a conflict. A retry cannot clear the conflict: create a new session with another path, or
/// change the sandbox.
///
/// On the wire: a JSON object with `"type": "mount_path_conflict_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "mount_path_conflict_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMountPathConflictErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// The `mount_path` of the entry that failed. Null when it could not be identified.
    #[wire(required)]
    pub path: Option<String>,
    /// What the client should do next. Always `exhausted`. Create a new session with another path, or
    /// change the sandbox. This error can end a running turn with the stop reason `retries_exhausted`.
    /// If the session is already idle, it keeps its stop reason, and no `session.status_idle` event follows.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// S3 refused the sandbox's execution role, or the bucket does not belong to the account that created
/// the session. No tool runs in the sandbox until it starts successfully.
///
/// On the wire: a JSON object with `"type": "s3_access_denied_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "s3_access_denied_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsS3AccessDeniedErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// The `mount_path` of the entry that failed. Null when it could not be identified.
    #[wire(required)]
    pub path: Option<String>,
    /// What the client should do next. Always `exhausted`. Fix the cause before trying again. This error
    /// can end a running turn with the stop reason `retries_exhausted`. To retry, send a new message,
    /// which tries the mounts and copies again. Messages the session already accepted are kept, so do
    /// not send them again. If the session is already idle, it keeps its stop reason, and no `session.status_idle`
    /// event follows.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// A copy failed, and no more specific error type describes the cause. An object over the `s3_object`
/// size limits is one such cause. No tool runs in the sandbox until it starts successfully.
///
/// On the wire: a JSON object with `"type": "s3_copy_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "s3_copy_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsS3CopyErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// The `mount_path` of the entry that failed. Null when it could not be identified.
    #[wire(required)]
    pub path: Option<String>,
    /// What the client should do next. Always `exhausted`. Fix the cause before trying again. This error
    /// can end a running turn with the stop reason `retries_exhausted`. To retry, send a new message,
    /// which tries the mounts and copies again. Messages the session already accepted are kept, so do
    /// not send them again. If the session is already idle, it keeps its stop reason, and no `session.status_idle`
    /// event follows.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// A mount failed, and no more specific error type describes the cause. It can also be sent, with a null
/// `path`, when the sandbox is not ready in time. No tool runs in the sandbox until it starts successfully.
///
/// On the wire: a JSON object with `"type": "s3_mount_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "s3_mount_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsS3MountErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// The `mount_path` of the entry that failed. Null when it could not be identified.
    #[wire(required)]
    pub path: Option<String>,
    /// What the client should do next. Always `exhausted`. Fix the cause, if there is one, before trying
    /// again. This error can end a running turn with the stop reason `retries_exhausted`. To retry,
    /// send a new message, which tries the mounts and copies again. Messages the session already accepted
    /// are kept, so do not send them again. If the session is already idle, it keeps its stop reason,
    /// and no `session.status_idle` event follows. If the sandbox stopped while a tool call was running
    /// and the retry fails too, create a new session.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// The bucket of a mount, or the object of a copy, does not exist. No tool runs in the sandbox until
/// it starts successfully.
///
/// On the wire: a JSON object with `"type": "s3_not_found_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "s3_not_found_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsS3NotFoundErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// The `mount_path` of the entry that failed. Null when it could not be identified.
    #[wire(required)]
    pub path: Option<String>,
    /// What the client should do next. Always `exhausted`. Fix the cause before trying again. This error
    /// can end a running turn with the stop reason `retries_exhausted`. To retry, send a new message,
    /// which tries the mounts and copies again. Messages the session already accepted are kept, so do
    /// not send them again. If the session is already idle, it keeps its stop reason, and no `session.status_idle`
    /// event follows.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// Events that were successfully sent to the session.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsSendBedrockSessionEvents {
    /// Sent events
    #[wire(lazy)]
    pub data: Vec<BetaManagedAgentsBedrockInputEvent>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsSendBedrockSessionEvents {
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

/// `working_directory` does not exist, and the user the session's tools run as may not create it. A retry
/// cannot clear it: create a new session with another path, or change the sandbox.
///
/// On the wire: a JSON object with `"type": "working_directory_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "working_directory_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsWorkingDirectoryErrorObject {
    /// Human-readable error description.
    pub message: String,
    /// The session's `working_directory`. Null when it could not be identified.
    #[wire(required)]
    pub path: Option<String>,
    /// What the client should do next. Always `exhausted`. Create a new session with another path, or
    /// change the sandbox. This error can end a running turn with the stop reason `retries_exhausted`.
    /// If the session is already idle, it keeps its stop reason, and no `session.status_idle` event follows.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}
