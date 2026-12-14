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

/// Carried by the [`BetaManagedAgentsErrorObject::Conflict`] variant.
///
/// On the wire: a JSON object with `"type": "conflict_error"`.
///
/// [`BetaManagedAgentsErrorObject::Conflict`]: variant@crate::types::beta::memory_stores::memories::BetaManagedAgentsErrorObject::Conflict
#[derive(Clone, Object)]
#[wire(reply, tag = "conflict_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsConflictErrorObject {
    /// The `message` field.
    pub message: Option<String>,
    pub(crate) rest: Rest,
}

/// A precondition that applies an update only if the memory's current content has the hash in `content_sha256`.
///
/// If the hashes differ, the request fails with HTTP status 409\. Retrieve the memory and retry. If the
/// memory already has exactly the requested `content` and `path`, the request succeeds even though the
/// hashes differ.
///
/// On the wire: a JSON object with `"type": "content_sha256"`.
#[derive(Clone, Object)]
#[wire(request, tag = "content_sha256")]
#[non_exhaustive]
pub struct BetaManagedAgentsContentSha256Precondition {
    /// Expected `content_sha256` of the stored memory (64 lowercase hexadecimal characters). Typically
    /// the `content_sha256` returned by a prior read or list call. Because the server applies no content
    /// normalization, clients can also compute this locally as the SHA-256 of the UTF-8 content bytes.
    pub content_sha256: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsContentSha256Precondition {
    /// Creates a value from the fields that are usually set.
    #[must_use]
    pub fn new(content_sha256: impl Into<String>) -> Self {
        Self {
            content_sha256: Some(content_sha256.into()),
            rest: Rest::NONE,
        }
    }

    /// Expected `content_sha256` of the stored memory (64 lowercase hexadecimal characters). Typically
    /// the `content_sha256` returned by a prior read or list call. Because the server applies no content
    /// normalization, clients can also compute this locally as the SHA-256 of the UTF-8 content bytes.
    #[must_use]
    pub fn content_sha256(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.content_sha256 = value.into_option();
        self
    }
}

/// The confirmation that [Delete a Memory](https://platform.claude.com/docs/en/api/beta/memory_stores/memories/delete) returns.
///
/// Deleting a memory doesn't delete its versions. [List Memory Versions](https://platform.claude.com/docs/en/api/beta/memory_stores/memory_versions/list)
/// returns them while they are retained: each version is kept for at least the version retention period
/// after it was written, unless the store itself is deleted.
///
/// See the [memory guide](https://platform.claude.com/docs/en/managed-agents/memory#audit-memory-changes)
/// to learn more about how long versions are kept.
///
/// On the wire: a JSON object with `"type": "memory_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "memory_deleted")]
#[non_exhaustive]
pub struct BetaManagedAgentsDeletedMemory {
    /// ID of the deleted memory (a `mem_...` value).
    pub id: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsDeletedMemory {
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

/// Mirrors the API's `BetaManagedAgentsError` schema. No params or response type in this version of
/// the SDK holds this type.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsErrorObject {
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
    /// The error returned with HTTP status 409 when a request's precondition doesn't hold for the memory's
    /// current state, such as `precondition` on an update or `expected_content_sha256` on a delete.
    ///
    /// `"type": "memory_precondition_failed_error"`
    #[doc(alias = "memory_precondition_failed_error")]
    #[wire("memory_precondition_failed_error")]
    MemoryPreconditionFailed(BetaManagedAgentsMemoryPreconditionFailedErrorObject),
    /// The error returned with HTTP status 409 when you create or rename a memory and the path you give
    /// is already used by another memory or overlaps another memory's path.
    ///
    /// `"type": "memory_path_conflict_error"`
    #[doc(alias = "memory_path_conflict_error")]
    #[wire("memory_path_conflict_error")]
    MemoryPathConflict(BetaManagedAgentsMemoryPathConflictErrorObject),
    /// `"type": "conflict_error"`
    #[doc(alias = "conflict_error")]
    #[wire("conflict_error")]
    Conflict(BetaManagedAgentsConflictErrorObject),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsErrorObject {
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
            Self::MemoryPreconditionFailed(_) => "memory_precondition_failed_error",
            Self::MemoryPathConflict(_) => "memory_path_conflict_error",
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
            Self::MemoryPreconditionFailed(value) => value.message.as_deref(),
            Self::MemoryPathConflict(value) => value.message.as_deref(),
            Self::Conflict(value) => value.message.as_deref(),
            Self::Unknown(value) => value.as_json()["message"].as_str(),
        }
    }
}

impl From<BetaInvalidRequestErrorObject> for BetaManagedAgentsErrorObject {
    #[inline]
    fn from(value: BetaInvalidRequestErrorObject) -> Self {
        Self::InvalidRequest(value)
    }
}

impl From<BetaAuthenticationErrorObject> for BetaManagedAgentsErrorObject {
    #[inline]
    fn from(value: BetaAuthenticationErrorObject) -> Self {
        Self::Authentication(value)
    }
}

impl From<BetaBillingErrorObject> for BetaManagedAgentsErrorObject {
    #[inline]
    fn from(value: BetaBillingErrorObject) -> Self {
        Self::Billing(value)
    }
}

impl From<BetaPermissionErrorObject> for BetaManagedAgentsErrorObject {
    #[inline]
    fn from(value: BetaPermissionErrorObject) -> Self {
        Self::Permission(value)
    }
}

impl From<BetaNotFoundErrorObject> for BetaManagedAgentsErrorObject {
    #[inline]
    fn from(value: BetaNotFoundErrorObject) -> Self {
        Self::NotFound(value)
    }
}

impl From<BetaRateLimitErrorObject> for BetaManagedAgentsErrorObject {
    #[inline]
    fn from(value: BetaRateLimitErrorObject) -> Self {
        Self::RateLimit(value)
    }
}

impl From<BetaGatewayTimeoutErrorObject> for BetaManagedAgentsErrorObject {
    #[inline]
    fn from(value: BetaGatewayTimeoutErrorObject) -> Self {
        Self::Timeout(value)
    }
}

impl From<BetaApiErrorObject> for BetaManagedAgentsErrorObject {
    #[inline]
    fn from(value: BetaApiErrorObject) -> Self {
        Self::Api(value)
    }
}

impl From<BetaOverloadedErrorObject> for BetaManagedAgentsErrorObject {
    #[inline]
    fn from(value: BetaOverloadedErrorObject) -> Self {
        Self::Overloaded(value)
    }
}

impl From<BetaManagedAgentsMemoryPreconditionFailedErrorObject> for BetaManagedAgentsErrorObject {
    #[inline]
    fn from(value: BetaManagedAgentsMemoryPreconditionFailedErrorObject) -> Self {
        Self::MemoryPreconditionFailed(value)
    }
}

impl From<BetaManagedAgentsMemoryPathConflictErrorObject> for BetaManagedAgentsErrorObject {
    #[inline]
    fn from(value: BetaManagedAgentsMemoryPathConflictErrorObject) -> Self {
        Self::MemoryPathConflict(value)
    }
}

impl From<BetaManagedAgentsConflictErrorObject> for BetaManagedAgentsErrorObject {
    #[inline]
    fn from(value: BetaManagedAgentsConflictErrorObject) -> Self {
        Self::Conflict(value)
    }
}

/// A text document at a path inside a memory store.
///
/// `content` is `null` when the response uses `view=basic`. `content_size_bytes` and `content_sha256`
/// are always set, so you can detect changes without fetching the content. To retrieve, update, or delete
/// a memory, pass its ID, which stays the same when its path changes.
///
/// See the [memory guide](https://platform.claude.com/docs/en/managed-agents/memory#view-and-edit-memories)
/// to learn more about working with memories.
///
/// On the wire: a JSON object with `"type": "memory"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "memory")]
#[non_exhaustive]
pub struct BetaManagedAgentsMemory {
    /// The unique ID of the memory (`mem_...`). It stays the same when the memory's path changes.
    ///
    /// To retrieve, update, or delete the memory, pass this ID.
    pub id: String,
    /// Lowercase hex SHA-256 digest of the UTF-8 `content` bytes (64 characters). The server applies
    /// no normalization, so clients can compute the same hash locally for staleness checks and as the
    /// value for a `content_sha256` precondition on update. Always populated, regardless of `view`.
    pub content_sha256: String,
    /// The size of the memory's `content` in UTF-8 bytes. It is set regardless of `view`.
    pub content_size_bytes: i32,
    /// When this memory was created, in RFC 3339 format.
    pub created_at: Timestamp,
    /// ID of the memory store this memory belongs to (a `memstore_...` value).
    pub memory_store_id: String,
    /// The ID of the memory version that holds the memory's current content (`memver_...`).
    ///
    /// Memory versions don't have a flag that marks the latest one. Compare their IDs with this field instead.
    ///
    /// See the [memory guide](https://platform.claude.com/docs/en/managed-agents/memory#audit-memory-changes)
    /// to learn more about memory versions.
    pub memory_version_id: String,
    /// Hierarchical path of the memory within the store, e.g. `/projects/foo/notes.md`. Always starts
    /// with `/`. Paths are case-sensitive and unique within a store. Maximum 1,024 bytes.
    pub path: String,
    /// When the memory was last changed, in RFC 3339\.
    ///
    /// To find out who made the change, look at `created_by` on the memory version that `memory_version_id` references.
    pub updated_at: Timestamp,
    /// The memory's UTF-8 text content, or `null` when the response uses `view=basic`.
    ///
    /// The maximum size is 100 kB (102,400 bytes).
    pub content: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMemory {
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

/// One item in a [List Memories](https://platform.claude.com/docs/en/api/beta/memory_stores/memories/list)
/// response: a `memory`, or a `memory_prefix` marker when `depth` is `1`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMemoryListItem {
    /// A text document at a path inside a memory store.
    ///
    /// `"type": "memory"`
    #[wire("memory")]
    Memory(BetaManagedAgentsMemory),
    /// A directory marker that [List Memories](https://platform.claude.com/docs/en/api/beta/memory_stores/memories/list)
    /// returns instead of the memories below the requested `depth`.
    ///
    /// `"type": "memory_prefix"`
    #[wire("memory_prefix")]
    MemoryPrefix(BetaManagedAgentsMemoryPrefix),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMemoryListItem {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Memory(_) => "memory",
            Self::MemoryPrefix(_) => "memory_prefix",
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
            Self::Memory(value) => Some(value.path.as_str()),
            Self::MemoryPrefix(value) => Some(value.path.as_str()),
            Self::Unknown(value) => value.as_json()["path"].as_str(),
        }
    }
}

impl From<BetaManagedAgentsMemory> for BetaManagedAgentsMemoryListItem {
    #[inline]
    fn from(value: BetaManagedAgentsMemory) -> Self {
        Self::Memory(value)
    }
}

impl From<BetaManagedAgentsMemoryPrefix> for BetaManagedAgentsMemoryListItem {
    #[inline]
    fn from(value: BetaManagedAgentsMemoryPrefix) -> Self {
        Self::MemoryPrefix(value)
    }
}

/// The error returned with HTTP status 409 when you create or rename a memory and the path you give is
/// already used by another memory or overlaps another memory's path.
///
/// Two paths overlap when one is an ancestor of the other, such as `/notes` and `/notes/todo.md`. To
/// free the path, rename or delete the memory that `conflicting_memory_id` references, then retry. To
/// change that memory instead of creating a new one, update it.
///
/// To handle the error in code, use `conflicting_path` and `conflicting_memory_id` instead of `message`.
///
/// On the wire: a JSON object with `"type": "memory_path_conflict_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "memory_path_conflict_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMemoryPathConflictErrorObject {
    /// The ID of the memory that blocked the write (`mem_...`), or an empty string if that memory can't
    /// be identified.
    ///
    /// Retry the request when it is empty.
    pub conflicting_memory_id: Option<String>,
    /// The path that blocked the write: the requested path, or the path of a memory that is an ancestor
    /// or descendant of it.
    pub conflicting_path: Option<String>,
    /// The `message` field.
    pub message: Option<String>,
    pub(crate) rest: Rest,
}

/// The error returned with HTTP status 409 when a request's precondition doesn't hold for the memory's
/// current state, such as `precondition` on an update or `expected_content_sha256` on a delete.
///
/// The error doesn't include the memory's current state. Retrieve the memory to see its current content
/// and `content_sha256` before you retry.
///
/// See the [memory guide](https://platform.claude.com/docs/en/managed-agents/memory#safe-content-edits-optimistic-concurrency)
/// to learn more about safe content edits with content hash preconditions.
///
/// On the wire: a JSON object with `"type": "memory_precondition_failed_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "memory_precondition_failed_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMemoryPreconditionFailedErrorObject {
    /// The `message` field.
    pub message: Option<String>,
    pub(crate) rest: Rest,
}

/// A directory marker that [List Memories](https://platform.claude.com/docs/en/api/beta/memory_stores/memories/list)
/// returns instead of the memories below the requested `depth`.
///
/// It stands for one or more memories whose paths start with `path`. It isn't a stored object and doesn't
/// have an ID. Each marker counts toward the page `limit`.
///
/// On the wire: a JSON object with `"type": "memory_prefix"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "memory_prefix")]
#[non_exhaustive]
pub struct BetaManagedAgentsMemoryPrefix {
    /// The rolled-up path prefix, including a trailing `/` (e.g. `/projects/foo/`). Pass this value as
    /// `path_prefix` on a subsequent list call to drill into the directory.
    pub path: String,
    pub(crate) rest: Rest,
}

/// Whether a `memory` or `memory_version` in the response includes its `content`. Defaults to `full`
/// on retrieve operations and to `basic` on list, create, and update operations.
///
/// With `full`, list operations return at most 20 items per page.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsMemoryView {
    /// Return the object with `content` set to `null`. The `content_size_bytes` and `content_sha256`
    /// fields remain populated, so sync clients can diff without fetching content.
    ///
    /// Wire value: `basic`.
    Basic,
    /// Return the object with `content` populated. On list endpoints, `view=full` caps `limit` at 20\.
    ///
    /// Wire value: `full`.
    Full,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsMemoryView {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Basic => "basic",
            Self::Full => "full",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["basic", "full"]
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
            "basic" => Some(Self::Basic),
            "full" => Some(Self::Full),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsMemoryView {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsMemoryView {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsMemoryView {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsMemoryView {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsMemoryView {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsMemoryView {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaManagedAgentsMemoryView);

/// Optional condition that must hold for an update to apply. When omitted, the update is unconditional.
/// Asserts the current state of the memory being updated. When an update changes `path`, the precondition
/// still refers to the memory's current content, not the destination path. Currently the only supported
/// variant is `content_sha256`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsPrecondition {
    /// A precondition that applies an update only if the memory's current content has the hash in `content_sha256`.
    ///
    /// `"type": "content_sha256"`
    #[wire("content_sha256")]
    ContentSha256(BetaManagedAgentsContentSha256Precondition),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsPrecondition {
    /// Creates a value whose `type` field is `content_sha256`.
    ///
    /// A precondition that applies an update only if the memory's current content has the hash in `content_sha256`.
    #[must_use]
    pub fn content_sha256(content_sha256: impl Into<String>) -> Self {
        Self::ContentSha256(BetaManagedAgentsContentSha256Precondition::new(
            content_sha256,
        ))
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
            Self::ContentSha256(_) => "content_sha256",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsContentSha256Precondition> for BetaManagedAgentsPrecondition {
    #[inline]
    fn from(value: BetaManagedAgentsContentSha256Precondition) -> Self {
        Self::ContentSha256(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsPrecondition {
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

crate::optional::values!(BetaManagedAgentsPrecondition);

/// Parameters for [`Memories::create`](crate::resources::beta::memory_stores::memories::Memories::create).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct MemoryCreateParams {
    /// The ID of the memory store to create the memory in (`memstore_...`).
    #[wire(beside)]
    pub memory_store_id: String,
    /// The path of the new memory, such as `/projects/foo/notes.md`. Paths are case-sensitive.
    ///
    /// A path starts with `/` and has 1 to 20 segments. A segment can't be empty and can't be `.` or
    /// `..`. A path can't contain control characters, format characters, or the line and paragraph separators
    /// U+2028 and U+2029. It must be in Unicode Normalization Form C and at most 1,024 bytes long.
    pub path: String,
    /// The UTF-8 text content of the new memory. Pass `""` to create an empty memory.
    ///
    /// The maximum size is 100 kB (102,400 bytes).
    #[wire(required)]
    pub content: Option<String>,
    /// Whether a `memory` or `memory_version` in the response includes its `content`. Defaults to `full`
    /// on retrieve operations and to `basic` on list, create, and update operations.
    ///
    /// With `full`, list operations return at most 20 items per page.
    ///
    /// Sent as the `view` query parameter.
    #[wire(beside)]
    pub view: Option<BetaManagedAgentsMemoryView>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `agent-memory-2026-07-22`.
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

impl MemoryCreateParams {
    /// The path of the new memory, such as `/projects/foo/notes.md`. Paths are case-sensitive.
    ///
    /// See the [`path`](field@Self::path) field for details.
    #[must_use]
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = value.into();
        self.rest.reset(Self::SHAPE, "path");
        self
    }

    /// The UTF-8 text content of the new memory. Pass `""` to create an empty memory.
    ///
    /// See the [`content`](field@Self::content) field for details.
    ///
    /// Pass `None` to send `null`.
    #[must_use]
    pub fn content(mut self, value: impl crate::types::TextOrNull) -> Self {
        self.content = value.into_option();
        self.rest.reset(Self::SHAPE, "content");
        self
    }

    /// Whether a `memory` or `memory_version` in the response includes its `content`. Defaults to `full`
    /// on retrieve operations and to `basic` on list, create, and update operations.
    ///
    /// See the [`view`](field@Self::view) field for details.
    #[must_use]
    pub fn view(mut self, value: impl crate::IntoOption<BetaManagedAgentsMemoryView>) -> Self {
        self.view = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `agent-memory-2026-07-22`.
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

/// A builder for [`MemoryCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `memory_store_id`
/// - `path`
/// - `content`
#[must_use]
pub struct MemoryCreateParamsBuilder<_S>(MemoryCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum memory_store_id {}

    #[derive(Debug)]
    pub enum path {}

    #[derive(Debug)]
    pub enum content {}

    impl MemoryCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](MemoryCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> MemoryCreateParamsBuilder<(Unset<memory_store_id>, Unset<path>, Unset<content>)>
        {
            let blank = Self {
                memory_store_id: Wire::empty(),
                path: Wire::empty(),
                content: Wire::empty(),
                view: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            MemoryCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> MemoryCreateParamsBuilder<(_S1, _S2, _S3)> {
    /// Sets [`memory_store_id`](field@MemoryCreateParams::memory_store_id).
    #[inline]
    pub fn memory_store_id(
        mut self,
        value: impl Into<String>,
    ) -> MemoryCreateParamsBuilder<(Set, _S2, _S3)> {
        self.0.memory_store_id = value.into();
        MemoryCreateParamsBuilder(self.0, PhantomData)
    }

    /// The path of the new memory, such as `/projects/foo/notes.md`. Paths are case-sensitive.
    #[inline]
    pub fn path(mut self, value: impl Into<String>) -> MemoryCreateParamsBuilder<(_S1, Set, _S3)> {
        self.0 = self.0.path(value);
        MemoryCreateParamsBuilder(self.0, PhantomData)
    }

    /// The UTF-8 text content of the new memory. Pass `""` to create an empty memory.
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn content(
        mut self,
        value: impl crate::types::TextOrNull,
    ) -> MemoryCreateParamsBuilder<(_S1, _S2, Set)> {
        self.0 = self.0.content(value);
        MemoryCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> MemoryCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> MemoryCreateParamsBuilder<_S> {
    /// Whether a `memory` or `memory_version` in the response includes its `content`. Defaults to `full`
    /// on retrieve operations and to `basic` on list, create, and update operations.
    #[inline]
    pub fn view(mut self, value: impl crate::IntoOption<BetaManagedAgentsMemoryView>) -> Self {
        self.0 = self.0.view(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `agent-memory-2026-07-22`.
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

    /// Appends to [`betas`](field@MemoryCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`MemoryCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for MemoryCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for MemoryCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MemoryCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Memories::retrieve`](crate::resources::beta::memory_stores::memories::Memories::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MemoryRetrieveParams {
    /// The ID of the memory store that holds the memory (`memstore_...`).
    pub memory_store_id: String,
    /// The ID of the memory to retrieve (`mem_...`).
    pub memory_id: String,
    /// Whether a `memory` or `memory_version` in the response includes its `content`. Defaults to `full`
    /// on retrieve operations and to `basic` on list, create, and update operations.
    ///
    /// With `full`, list operations return at most 20 items per page.
    ///
    /// Sent as the `view` query parameter.
    pub view: Option<BetaManagedAgentsMemoryView>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `agent-memory-2026-07-22`.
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

impl MemoryRetrieveParams {
    /// Whether a `memory` or `memory_version` in the response includes its `content`. Defaults to `full`
    /// on retrieve operations and to `basic` on list, create, and update operations.
    ///
    /// See the [`view`](field@Self::view) field for details.
    #[must_use]
    pub fn view(mut self, value: impl crate::IntoOption<BetaManagedAgentsMemoryView>) -> Self {
        self.view = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `agent-memory-2026-07-22`.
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

/// A builder for [`MemoryRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `memory_store_id`
/// - `memory_id`
#[must_use]
pub struct MemoryRetrieveParamsBuilder<_S>(MemoryRetrieveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum memory_store_id {}

    #[derive(Debug)]
    pub enum memory_id {}

    impl MemoryRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](MemoryRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> MemoryRetrieveParamsBuilder<(Unset<memory_store_id>, Unset<memory_id>)>
        {
            let blank = Self {
                memory_store_id: Wire::empty(),
                memory_id: Wire::empty(),
                view: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            MemoryRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> MemoryRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`memory_store_id`](field@MemoryRetrieveParams::memory_store_id).
    #[inline]
    pub fn memory_store_id(
        mut self,
        value: impl Into<String>,
    ) -> MemoryRetrieveParamsBuilder<(Set, _S2)> {
        self.0.memory_store_id = value.into();
        MemoryRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`memory_id`](field@MemoryRetrieveParams::memory_id).
    #[inline]
    pub fn memory_id(
        mut self,
        value: impl Into<String>,
    ) -> MemoryRetrieveParamsBuilder<(_S1, Set)> {
        self.0.memory_id = value.into();
        MemoryRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> MemoryRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> MemoryRetrieveParamsBuilder<_S> {
    /// Whether a `memory` or `memory_version` in the response includes its `content`. Defaults to `full`
    /// on retrieve operations and to `basic` on list, create, and update operations.
    #[inline]
    pub fn view(mut self, value: impl crate::IntoOption<BetaManagedAgentsMemoryView>) -> Self {
        self.0 = self.0.view(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `agent-memory-2026-07-22`.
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

    /// Appends to [`betas`](field@MemoryRetrieveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for MemoryRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for MemoryRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MemoryRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Memories::update`](crate::resources::beta::memory_stores::memories::Memories::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct MemoryUpdateParams {
    /// The ID of the memory store that holds the memory (`memstore_...`).
    #[wire(beside)]
    pub memory_store_id: String,
    /// The ID of the memory to update (`mem_...`).
    #[wire(beside)]
    pub memory_id: String,
    /// Whether a `memory` or `memory_version` in the response includes its `content`. Defaults to `full`
    /// on retrieve operations and to `basic` on list, create, and update operations.
    ///
    /// With `full`, list operations return at most 20 items per page.
    ///
    /// Sent as the `view` query parameter.
    #[wire(beside)]
    pub view: Option<BetaManagedAgentsMemoryView>,
    /// New UTF-8 text content for the memory. Maximum 100 kB (102,400 bytes). Omit to leave the content
    /// unchanged (e.g., for a rename-only update).
    pub content: Nullable<String>,
    /// The new path of the memory, which renames it. Omit it to keep the current path.
    ///
    /// The memory keeps its `id`. A path starts with `/` and has 1 to 20 segments. A segment can't be
    /// empty and can't be `.` or `..`. A path can't contain control characters, format characters, or
    /// the line and paragraph separators U+2028 and U+2029. It must be in Unicode Normalization Form
    /// C and at most 1,024 bytes long. Paths are case-sensitive.
    pub path: Nullable<String>,
    /// The condition that the memory must meet for the update to apply. Omit it to update unconditionally.
    ///
    /// If the condition fails, the request fails with HTTP status 409\.
    pub precondition: Option<BetaManagedAgentsPrecondition>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `agent-memory-2026-07-22`.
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

impl MemoryUpdateParams {
    /// Whether a `memory` or `memory_version` in the response includes its `content`. Defaults to `full`
    /// on retrieve operations and to `basic` on list, create, and update operations.
    ///
    /// See the [`view`](field@Self::view) field for details.
    #[must_use]
    pub fn view(mut self, value: impl crate::IntoOption<BetaManagedAgentsMemoryView>) -> Self {
        self.view = value.into_option();
        self
    }

    /// New UTF-8 text content for the memory. Maximum 100 kB (102,400 bytes). Omit to leave the content
    /// unchanged (e.g., for a rename-only update).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn content(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.content = value.into();
        self
    }

    /// The new path of the memory, which renames it. Omit it to keep the current path.
    ///
    /// See the [`path`](field@Self::path) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn path(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.path = value.into();
        self
    }

    /// The condition that the memory must meet for the update to apply. Omit it to update unconditionally.
    ///
    /// See the [`precondition`](field@Self::precondition) field for details.
    #[must_use]
    pub fn precondition(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsPrecondition>,
    ) -> Self {
        self.precondition = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `agent-memory-2026-07-22`.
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

/// A builder for [`MemoryUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `memory_store_id`
/// - `memory_id`
#[must_use]
pub struct MemoryUpdateParamsBuilder<_S>(MemoryUpdateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum memory_store_id {}

    #[derive(Debug)]
    pub enum memory_id {}

    impl MemoryUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](MemoryUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> MemoryUpdateParamsBuilder<(Unset<memory_store_id>, Unset<memory_id>)> {
            let blank = Self {
                memory_store_id: Wire::empty(),
                memory_id: Wire::empty(),
                view: Wire::empty(),
                content: Wire::empty(),
                path: Wire::empty(),
                precondition: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            MemoryUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> MemoryUpdateParamsBuilder<(_S1, _S2)> {
    /// Sets [`memory_store_id`](field@MemoryUpdateParams::memory_store_id).
    #[inline]
    pub fn memory_store_id(
        mut self,
        value: impl Into<String>,
    ) -> MemoryUpdateParamsBuilder<(Set, _S2)> {
        self.0.memory_store_id = value.into();
        MemoryUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`memory_id`](field@MemoryUpdateParams::memory_id).
    #[inline]
    pub fn memory_id(mut self, value: impl Into<String>) -> MemoryUpdateParamsBuilder<(_S1, Set)> {
        self.0.memory_id = value.into();
        MemoryUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> MemoryUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> MemoryUpdateParamsBuilder<_S> {
    /// Whether a `memory` or `memory_version` in the response includes its `content`. Defaults to `full`
    /// on retrieve operations and to `basic` on list, create, and update operations.
    #[inline]
    pub fn view(mut self, value: impl crate::IntoOption<BetaManagedAgentsMemoryView>) -> Self {
        self.0 = self.0.view(value);
        self
    }

    /// New UTF-8 text content for the memory. Maximum 100 kB (102,400 bytes). Omit to leave the content
    /// unchanged (e.g., for a rename-only update).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn content(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.content(value);
        self
    }

    /// The new path of the memory, which renames it. Omit it to keep the current path.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn path(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.path(value);
        self
    }

    /// The condition that the memory must meet for the update to apply. Omit it to update unconditionally.
    #[inline]
    pub fn precondition(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsPrecondition>,
    ) -> Self {
        self.0 = self.0.precondition(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `agent-memory-2026-07-22`.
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

    /// Appends to [`betas`](field@MemoryUpdateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`MemoryUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for MemoryUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for MemoryUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MemoryUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Memories::list`](crate::resources::beta::memory_stores::memories::Memories::list).
///
/// `memory_store_id` is the only required value, so the method also accepts it alone: `list("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MemoryListParams {
    /// The ID of the memory store to list memories from (`memstore_...`).
    pub memory_store_id: String,
    /// How far below `path_prefix` to list. Defaults to `0`, which lists every memory below the prefix.
    ///
    /// Pass `1` to list only the direct children. Deeper memories are then grouped into `memory_prefix` items.
    ///
    /// Sent as the `depth` query parameter.
    pub depth: Option<i32>,
    /// The maximum number of items to return per page, from 1 to 100\. Defaults to 20\.
    ///
    /// With `view=full`, a page holds at most 20 items. `memory` and `memory_prefix` items both count
    /// toward the limit.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// The `next_page` value from a previous response, to get the next page. Omit it to get the first page.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Return only memories whose path starts with this prefix, such as `/notes/`. This value appears
    /// in request URLs. Do not include secrets or personally identifiable information.
    ///
    /// Omit it to list the whole store. The prefix must end with `/` and matches whole segments, so
    /// `/notes/` matches `/notes/todo.md` but not `/notes-archive/todo.md`.
    ///
    /// Sent as the `path_prefix` query parameter.
    pub path_prefix: Option<String>,
    /// Whether each memory in the response includes `content`. Defaults to `basic`, which sets it to `null`.
    ///
    /// With `full`, a page holds at most 20 items.
    ///
    /// Sent as the `view` query parameter.
    pub view: Option<BetaManagedAgentsMemoryView>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `agent-memory-2026-07-22`.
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

impl MemoryListParams {
    /// Creates the params from the required `memory_store_id`.
    #[must_use]
    pub fn new(memory_store_id: impl Into<String>) -> Self {
        Self {
            memory_store_id: memory_store_id.into(),
            depth: None,
            limit: None,
            page: None,
            path_prefix: None,
            view: None,
            betas: None,
            workspace_id: None,
        }
    }

    /// How far below `path_prefix` to list. Defaults to `0`, which lists every memory below the prefix.
    ///
    /// See the [`depth`](field@Self::depth) field for details.
    #[must_use]
    pub fn depth(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.depth = value.into_option();
        self
    }

    /// The maximum number of items to return per page, from 1 to 100\. Defaults to 20\.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// The `next_page` value from a previous response, to get the next page. Omit it to get the first page.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Return only memories whose path starts with this prefix, such as `/notes/`. This value appears
    /// in request URLs. Do not include secrets or personally identifiable information.
    ///
    /// See the [`path_prefix`](field@Self::path_prefix) field for details.
    #[must_use]
    pub fn path_prefix(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.path_prefix = value.into_option();
        self
    }

    /// Whether each memory in the response includes `content`. Defaults to `basic`, which sets it to `null`.
    ///
    /// See the [`view`](field@Self::view) field for details.
    #[must_use]
    pub fn view(mut self, value: impl crate::IntoOption<BetaManagedAgentsMemoryView>) -> Self {
        self.view = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `agent-memory-2026-07-22`.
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

impl IntoParams<MemoryListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryListParams> {
        MemoryListParams::new(self)
    }
}

impl IntoParams<MemoryListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryListParams> {
        MemoryListParams::new(self)
    }
}

impl IntoParams<MemoryListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryListParams> {
        MemoryListParams::new(self)
    }
}

/// Parameters for [`Memories::delete`](crate::resources::beta::memory_stores::memories::Memories::delete).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MemoryDeleteParams {
    /// The ID of the memory store that holds the memory (`memstore_...`).
    pub memory_store_id: String,
    /// The ID of the memory to delete (`mem_...`).
    pub memory_id: String,
    /// Delete the memory only if its current `content_sha256` equals this value, given as 64 lowercase
    /// hexadecimal characters. Omit it to delete unconditionally.
    ///
    /// If the hashes differ, the request fails with HTTP status 409 and nothing is deleted.
    ///
    /// Sent as the `expected_content_sha256` query parameter.
    pub expected_content_sha256: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `agent-memory-2026-07-22`.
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

impl MemoryDeleteParams {
    /// Delete the memory only if its current `content_sha256` equals this value, given as 64 lowercase
    /// hexadecimal characters. Omit it to delete unconditionally.
    ///
    /// See the [`expected_content_sha256`](field@Self::expected_content_sha256) field for details.
    #[must_use]
    pub fn expected_content_sha256(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.expected_content_sha256 = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `agent-memory-2026-07-22`.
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

/// A builder for [`MemoryDeleteParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `memory_store_id`
/// - `memory_id`
#[must_use]
pub struct MemoryDeleteParamsBuilder<_S>(MemoryDeleteParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum memory_store_id {}

    #[derive(Debug)]
    pub enum memory_id {}

    impl MemoryDeleteParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](MemoryDeleteParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> MemoryDeleteParamsBuilder<(Unset<memory_store_id>, Unset<memory_id>)> {
            let blank = Self {
                memory_store_id: Wire::empty(),
                memory_id: Wire::empty(),
                expected_content_sha256: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            MemoryDeleteParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> MemoryDeleteParamsBuilder<(_S1, _S2)> {
    /// Sets [`memory_store_id`](field@MemoryDeleteParams::memory_store_id).
    #[inline]
    pub fn memory_store_id(
        mut self,
        value: impl Into<String>,
    ) -> MemoryDeleteParamsBuilder<(Set, _S2)> {
        self.0.memory_store_id = value.into();
        MemoryDeleteParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`memory_id`](field@MemoryDeleteParams::memory_id).
    #[inline]
    pub fn memory_id(mut self, value: impl Into<String>) -> MemoryDeleteParamsBuilder<(_S1, Set)> {
        self.0.memory_id = value.into();
        MemoryDeleteParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> MemoryDeleteParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> MemoryDeleteParamsBuilder<_S> {
    /// Delete the memory only if its current `content_sha256` equals this value, given as 64 lowercase
    /// hexadecimal characters. Omit it to delete unconditionally.
    #[inline]
    pub fn expected_content_sha256(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.expected_content_sha256(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `agent-memory-2026-07-22`.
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

    /// Appends to [`betas`](field@MemoryDeleteParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for MemoryDeleteParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for MemoryDeleteParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MemoryDeleteParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl MemoryCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/memory_stores/{}/memories",
            crate::dispatch::path_segment("memory_store_id", &self.memory_store_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.memory_stores.memories.create",
                    "/v1/memory_stores/{memory_store_id}/memories",
                )
                .query(&["view"])
                .path_ids(&["gen_ai.memory.store.id"])
                .created_id("gen_ai.memory.record.id", "id")
            },
            http::Method::POST,
            path,
        )
        .query("view", &self.view)
        .list_header("anthropic-beta", &self.betas, "agent-memory-2026-07-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self))
    }
}

impl MemoryRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/memory_stores/{}/memories/{}",
            crate::dispatch::path_segment("memory_store_id", &self.memory_store_id)?,
            crate::dispatch::path_segment("memory_id", &self.memory_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.memory_stores.memories.retrieve",
                    "/v1/memory_stores/{memory_store_id}/memories/{memory_id}",
                )
                .query(&["view"])
                .path_ids(&["gen_ai.memory.store.id", "gen_ai.memory.record.id"])
            },
            http::Method::GET,
            path,
        )
        .query("view", &self.view)
        .list_header("anthropic-beta", &self.betas, "agent-memory-2026-07-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl MemoryUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/memory_stores/{}/memories/{}",
            crate::dispatch::path_segment("memory_store_id", &self.memory_store_id)?,
            crate::dispatch::path_segment("memory_id", &self.memory_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.memory_stores.memories.update",
                    "/v1/memory_stores/{memory_store_id}/memories/{memory_id}",
                )
                .query(&["view"])
                .path_ids(&["gen_ai.memory.store.id", "gen_ai.memory.record.id"])
            },
            http::Method::POST,
            path,
        )
        .query("view", &self.view)
        .list_header("anthropic-beta", &self.betas, "agent-memory-2026-07-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl MemoryListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/memory_stores/{}/memories",
            crate::dispatch::path_segment("memory_store_id", &self.memory_store_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.memory_stores.memories.list",
                    "/v1/memory_stores/{memory_store_id}/memories",
                )
                .query(&["depth", "limit", "page", "path_prefix", "view"])
                .content_query(&["page"])
                .path_ids(&["gen_ai.memory.store.id"])
            },
            http::Method::GET,
            path,
        )
        .query("depth", &self.depth)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .query("path_prefix", &self.path_prefix)
        .query("view", &self.view)
        .list_header("anthropic-beta", &self.betas, "agent-memory-2026-07-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl MemoryDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/memory_stores/{}/memories/{}",
            crate::dispatch::path_segment("memory_store_id", &self.memory_store_id)?,
            crate::dispatch::path_segment("memory_id", &self.memory_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.memory_stores.memories.delete",
                    "/v1/memory_stores/{memory_store_id}/memories/{memory_id}",
                )
                .query(&["expected_content_sha256"])
                .path_ids(&["gen_ai.memory.store.id", "gen_ai.memory.record.id"])
            },
            http::Method::DELETE,
            path,
        )
        .query("expected_content_sha256", &self.expected_content_sha256)
        .list_header("anthropic-beta", &self.betas, "agent-memory-2026-07-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}
