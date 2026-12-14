// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownValue, UnknownVariant,
        beta::{AnthropicBeta, memory_stores::memories::BetaManagedAgentsMemoryView},
    },
    wire::{Rest, Wire},
};

/// Identifies who performed an operation. Recorded when the operation happens and not updated afterwards,
/// so the ID may refer to a user, service account, API key, or session that has since been deleted.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsActor {
    /// An agent acting during a session, for example through the session's mounted filesystem. It names
    /// the session itself, not the user or API key that started the session.
    ///
    /// `"type": "session_actor"`
    #[doc(alias = "session_actor")]
    #[wire("session_actor")]
    Session(BetaManagedAgentsSessionActor),
    /// A direct caller of the public API, identified by the API key that authenticated the request.
    ///
    /// `"type": "api_actor"`
    #[doc(alias = "api_actor")]
    #[wire("api_actor")]
    Api(BetaManagedAgentsApiActor),
    /// A human user, for example acting through the Anthropic Console.
    ///
    /// `"type": "user_actor"`
    #[doc(alias = "user_actor")]
    #[wire("user_actor")]
    User(BetaManagedAgentsUserActor),
    /// A workload authenticated as a service account, for example via Workload Identity Federation.
    ///
    /// `"type": "service_account_actor"`
    #[doc(alias = "service_account_actor")]
    #[wire("service_account_actor")]
    ServiceAccount(BetaManagedAgentsServiceAccountActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsActor {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Session(_) => "session_actor",
            Self::Api(_) => "api_actor",
            Self::User(_) => "user_actor",
            Self::ServiceAccount(_) => "service_account_actor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsSessionActor> for BetaManagedAgentsActor {
    #[inline]
    fn from(value: BetaManagedAgentsSessionActor) -> Self {
        Self::Session(value)
    }
}

impl From<BetaManagedAgentsApiActor> for BetaManagedAgentsActor {
    #[inline]
    fn from(value: BetaManagedAgentsApiActor) -> Self {
        Self::Api(value)
    }
}

impl From<BetaManagedAgentsUserActor> for BetaManagedAgentsActor {
    #[inline]
    fn from(value: BetaManagedAgentsUserActor) -> Self {
        Self::User(value)
    }
}

impl From<BetaManagedAgentsServiceAccountActor> for BetaManagedAgentsActor {
    #[inline]
    fn from(value: BetaManagedAgentsServiceAccountActor) -> Self {
        Self::ServiceAccount(value)
    }
}

/// A direct caller of the public API, identified by the API key that authenticated the request.
///
/// On the wire: a JSON object with `"type": "api_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "api_actor")]
#[non_exhaustive]
pub struct BetaManagedAgentsApiActor {
    /// ID of the API key (an `apikey_...` value). This identifies the key, not the secret.
    pub api_key_id: String,
    pub(crate) rest: Rest,
}

/// One entry in a memory's history, recording a single change and who made it.
///
/// Every change to a memory adds one version. Only redaction can change a version after that. Versions
/// belong to the memory store and stay after the memory is deleted. Each version is retained for at least
/// the version retention period after it was written, unless the store itself is deleted.
///
/// Retrieving a redacted version succeeds, with `content`, `path`, `content_size_bytes`, and `content_sha256`
/// set to `null`. Check `redacted_at` to find out whether a version was redacted.
///
/// See the [memory guide](https://platform.claude.com/docs/en/managed-agents/memory#audit-memory-changes)
/// to learn more about memory versions.
///
/// On the wire: a JSON object with `"type": "memory_version"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "memory_version")]
#[non_exhaustive]
pub struct BetaManagedAgentsMemoryVersion {
    /// Unique identifier for this version (a `memver_...` value).
    pub id: String,
    /// When this version was written, in RFC 3339 format.
    pub created_at: Timestamp,
    /// The ID of the memory that this version belongs to (`mem_...`).
    ///
    /// The ID stays valid after the memory is deleted. Pass it as `memory_id` to [List Memory Versions](https://platform.claude.com/docs/en/api/beta/memory_stores/memory_versions/list)
    /// to get the memory's retained versions, including its `deleted` version while the lineage is retained.
    pub memory_id: String,
    /// ID of the memory store this version belongs to (a `memstore_...` value).
    pub memory_store_id: String,
    /// The kind of mutation this version records: `created`, `modified`, or `deleted`.
    pub operation: BetaManagedAgentsMemoryVersionOperation,
    /// The memory's UTF-8 text content as of this version. `null` when `view=basic`, when `operation`
    /// is `deleted`, or when `redacted_at` is set.
    pub content: Option<String>,
    /// Lowercase hex SHA-256 digest of `content` as of this version (64 characters). `null` when `redacted_at`
    /// is set or `operation` is `deleted`. Populated regardless of `view` otherwise.
    pub content_sha256: Option<String>,
    /// Size of `content` in bytes as of this version. `null` when `redacted_at` is set or `operation`
    /// is `deleted`. Populated regardless of `view` otherwise.
    pub content_size_bytes: Option<i32>,
    /// Who made this change to the memory, or `null` if the author wasn't recorded.
    ///
    /// Redacting the version doesn't change this field. A `session_actor` here is an agent that wrote
    /// through the store's mounted filesystem at `/mnt/memory/`. The version doesn't record the API
    /// key that created that session. So the author in `created_by` is who made the change, not who is
    /// ultimately responsible for it.
    ///
    /// You can [retrieve the session](https://platform.claude.com/docs/en/api/beta/sessions/retrieve)
    /// to learn more about where the change came from.
    #[wire(lazy)]
    pub created_by: Option<BetaManagedAgentsActor>,
    /// The memory's path at the time of this write. `null` if and only if `redacted_at` is set.
    pub path: Option<String>,
    /// When the version was redacted, in RFC 3339, or `null` if it hasn't been.
    ///
    /// When set, `content`, `path`, `content_size_bytes`, and `content_sha256` are `null`.
    ///
    /// See the [memory guide](https://platform.claude.com/docs/en/managed-agents/memory#redact-a-version)
    /// to learn more about redaction.
    pub redacted_at: Option<Timestamp>,
    /// Who redacted this version, or `null` if it has not been redacted. In practice always an `api_actor`,
    /// `user_actor`, or `service_account_actor` (agents do not have a redact capability).
    #[wire(lazy)]
    pub redacted_by: Option<BetaManagedAgentsActor>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMemoryVersion {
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

/// The kind of change that a memory version records.
///
/// Every change to a memory adds one version. If you update a memory and nothing changes, the memory
/// doesn't get a new version.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsMemoryVersionOperation {
    /// The memory was created. The first version in any memory's lineage.
    ///
    /// Wire value: `created`.
    Created,
    /// The memory's `content`, `path`, or both were changed via update. Writes the agent makes through
    /// the filesystem mount also appear as `modified`.
    ///
    /// Wire value: `modified`.
    Modified,
    /// The memory was deleted. The `content`, `content_size_bytes`, and `content_sha256` fields are `null`
    /// on this version. The preceding version, while it is retained, records the deleted content's size
    /// and hash.
    ///
    /// Wire value: `deleted`.
    Deleted,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsMemoryVersionOperation {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Created => "created",
            Self::Modified => "modified",
            Self::Deleted => "deleted",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["created", "modified", "deleted"]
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
            "created" => Some(Self::Created),
            "modified" => Some(Self::Modified),
            "deleted" => Some(Self::Deleted),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsMemoryVersionOperation {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsMemoryVersionOperation {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsMemoryVersionOperation {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsMemoryVersionOperation {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsMemoryVersionOperation {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsMemoryVersionOperation {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaManagedAgentsMemoryVersionOperation);

/// A workload authenticated as a service account, for example via Workload Identity Federation.
///
/// On the wire: a JSON object with `"type": "service_account_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "service_account_actor")]
#[non_exhaustive]
pub struct BetaManagedAgentsServiceAccountActor {
    /// ID of the service account (a `svac_...` value).
    pub service_account_id: String,
    pub(crate) rest: Rest,
}

/// An agent acting during a session, for example through the session's mounted filesystem. It names the
/// session itself, not the user or API key that started the session.
///
/// On the wire: a JSON object with `"type": "session_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session_actor")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionActor {
    /// ID of the session (a `sesn_...` value). Look up the session via [Retrieve a session](https://platform.claude.com/docs/en/api/beta/sessions/retrieve)
    /// for further provenance.
    pub session_id: String,
    pub(crate) rest: Rest,
}

/// A human user, for example acting through the Anthropic Console.
///
/// On the wire: a JSON object with `"type": "user_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user_actor")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserActor {
    /// ID of the user (a `user_...` value).
    pub user_id: String,
    pub(crate) rest: Rest,
}

/// Parameters for [`MemoryVersions::retrieve`](crate::resources::beta::memory_stores::memory_versions::MemoryVersions::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MemoryVersionRetrieveParams {
    /// The ID of the memory store that holds the version (`memstore_...`).
    pub memory_store_id: String,
    /// The ID of the memory version to retrieve (`memver_...`).
    pub memory_version_id: String,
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

impl MemoryVersionRetrieveParams {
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

/// A builder for [`MemoryVersionRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `memory_store_id`
/// - `memory_version_id`
#[must_use]
pub struct MemoryVersionRetrieveParamsBuilder<_S>(
    MemoryVersionRetrieveParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum memory_store_id {}

    #[derive(Debug)]
    pub enum memory_version_id {}

    impl MemoryVersionRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](MemoryVersionRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> MemoryVersionRetrieveParamsBuilder<(Unset<memory_store_id>, Unset<memory_version_id>)>
        {
            let blank = Self {
                memory_store_id: Wire::empty(),
                memory_version_id: Wire::empty(),
                view: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            MemoryVersionRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> MemoryVersionRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`memory_store_id`](field@MemoryVersionRetrieveParams::memory_store_id).
    #[inline]
    pub fn memory_store_id(
        mut self,
        value: impl Into<String>,
    ) -> MemoryVersionRetrieveParamsBuilder<(Set, _S2)> {
        self.0.memory_store_id = value.into();
        MemoryVersionRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`memory_version_id`](field@MemoryVersionRetrieveParams::memory_version_id).
    #[inline]
    pub fn memory_version_id(
        mut self,
        value: impl Into<String>,
    ) -> MemoryVersionRetrieveParamsBuilder<(_S1, Set)> {
        self.0.memory_version_id = value.into();
        MemoryVersionRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> MemoryVersionRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> MemoryVersionRetrieveParamsBuilder<_S> {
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

    /// Appends to [`betas`](field@MemoryVersionRetrieveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for MemoryVersionRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for MemoryVersionRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MemoryVersionRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`MemoryVersions::list`](crate::resources::beta::memory_stores::memory_versions::MemoryVersions::list).
///
/// `memory_store_id` is the only required value, so the method also accepts it alone: `list("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MemoryVersionListParams {
    /// The ID of the memory store whose version history to list (`memstore_...`).
    pub memory_store_id: String,
    /// Return only versions written with the API key that has this ID.
    ///
    /// Sent as the `api_key_id` query parameter.
    pub api_key_id: Option<String>,
    /// Return versions created at or after this time (inclusive).
    ///
    /// Sent as the `created_at[gte]` query parameter.
    pub created_at_gte: Option<Timestamp>,
    /// Return versions created at or before this time (inclusive).
    ///
    /// Sent as the `created_at[lte]` query parameter.
    pub created_at_lte: Option<Timestamp>,
    /// The maximum number of versions to return per page, from 1 to 100\. Defaults to 20\.
    ///
    /// With `view=full`, a page holds at most 20 versions.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Return only versions of the memory with this ID (`mem_...`).
    ///
    /// The filter still works after the memory is deleted. While that memory's versions are retained,
    /// the results include the version whose `operation` is `deleted`.
    ///
    /// Sent as the `memory_id` query parameter.
    pub memory_id: Option<String>,
    /// Return only versions that record this kind of change.
    ///
    /// Sent as the `operation` query parameter.
    pub operation: Option<BetaManagedAgentsMemoryVersionOperation>,
    /// The `next_page` value from a previous response, to get the next page. Omit it to get the first page.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Return only versions written by the service account with this ID (`svac_...`).
    ///
    /// Sent as the `service_account_id` query parameter.
    pub service_account_id: Option<String>,
    /// Return only versions written by the session with this ID.
    ///
    /// Sent as the `session_id` query parameter.
    pub session_id: Option<String>,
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

impl MemoryVersionListParams {
    /// Creates the params from the required `memory_store_id`.
    #[must_use]
    pub fn new(memory_store_id: impl Into<String>) -> Self {
        Self {
            memory_store_id: memory_store_id.into(),
            api_key_id: None,
            created_at_gte: None,
            created_at_lte: None,
            limit: None,
            memory_id: None,
            operation: None,
            page: None,
            service_account_id: None,
            session_id: None,
            view: None,
            betas: None,
            workspace_id: None,
        }
    }

    /// Return only versions written with the API key that has this ID.
    #[must_use]
    pub fn api_key_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.api_key_id = value.into_option();
        self
    }

    /// Return versions created at or after this time (inclusive).
    #[must_use]
    pub fn created_at_gte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gte = value.into_option();
        self
    }

    /// Return versions created at or before this time (inclusive).
    #[must_use]
    pub fn created_at_lte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lte = value.into_option();
        self
    }

    /// The maximum number of versions to return per page, from 1 to 100\. Defaults to 20\.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Return only versions of the memory with this ID (`mem_...`).
    ///
    /// See the [`memory_id`](field@Self::memory_id) field for details.
    #[must_use]
    pub fn memory_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.memory_id = value.into_option();
        self
    }

    /// Return only versions that record this kind of change.
    #[must_use]
    pub fn operation(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsMemoryVersionOperation>,
    ) -> Self {
        self.operation = value.into_option();
        self
    }

    /// The `next_page` value from a previous response, to get the next page. Omit it to get the first page.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Return only versions written by the service account with this ID (`svac_...`).
    #[must_use]
    pub fn service_account_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.service_account_id = value.into_option();
        self
    }

    /// Return only versions written by the session with this ID.
    #[must_use]
    pub fn session_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.session_id = value.into_option();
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

impl IntoParams<MemoryVersionListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryVersionListParams> {
        MemoryVersionListParams::new(self)
    }
}

impl IntoParams<MemoryVersionListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryVersionListParams> {
        MemoryVersionListParams::new(self)
    }
}

impl IntoParams<MemoryVersionListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryVersionListParams> {
        MemoryVersionListParams::new(self)
    }
}

/// Parameters for [`MemoryVersions::redact`](crate::resources::beta::memory_stores::memory_versions::MemoryVersions::redact).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MemoryVersionRedactParams {
    /// The ID of the memory store that holds the version (`memstore_...`).
    pub memory_store_id: String,
    /// The ID of the memory version to redact (`memver_...`).
    pub memory_version_id: String,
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

impl MemoryVersionRedactParams {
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

/// A builder for [`MemoryVersionRedactParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `memory_store_id`
/// - `memory_version_id`
#[must_use]
pub struct MemoryVersionRedactParamsBuilder<_S>(MemoryVersionRedactParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum memory_store_id {}

    #[derive(Debug)]
    pub enum memory_version_id {}

    impl MemoryVersionRedactParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](MemoryVersionRedactParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> MemoryVersionRedactParamsBuilder<(Unset<memory_store_id>, Unset<memory_version_id>)>
        {
            let blank = Self {
                memory_store_id: Wire::empty(),
                memory_version_id: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            MemoryVersionRedactParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> MemoryVersionRedactParamsBuilder<(_S1, _S2)> {
    /// Sets [`memory_store_id`](field@MemoryVersionRedactParams::memory_store_id).
    #[inline]
    pub fn memory_store_id(
        mut self,
        value: impl Into<String>,
    ) -> MemoryVersionRedactParamsBuilder<(Set, _S2)> {
        self.0.memory_store_id = value.into();
        MemoryVersionRedactParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`memory_version_id`](field@MemoryVersionRedactParams::memory_version_id).
    #[inline]
    pub fn memory_version_id(
        mut self,
        value: impl Into<String>,
    ) -> MemoryVersionRedactParamsBuilder<(_S1, Set)> {
        self.0.memory_version_id = value.into();
        MemoryVersionRedactParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> MemoryVersionRedactParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> MemoryVersionRedactParamsBuilder<_S> {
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

    /// Appends to [`betas`](field@MemoryVersionRedactParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for MemoryVersionRedactParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for MemoryVersionRedactParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MemoryVersionRedactParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl MemoryVersionRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/memory_stores/{}/memory_versions/{}",
            crate::dispatch::path_segment("memory_store_id", &self.memory_store_id)?,
            crate::dispatch::path_segment("memory_version_id", &self.memory_version_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.memory_stores.memory_versions.retrieve",
                    "/v1/memory_stores/{memory_store_id}/memory_versions/{memory_version_id}",
                )
                .query(&["view"])
                .path_ids(&[
                    "gen_ai.memory.store.id",
                    "anthropic.memory_store.memory_version.id",
                ])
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

impl MemoryVersionListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/memory_stores/{}/memory_versions",
            crate::dispatch::path_segment("memory_store_id", &self.memory_store_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.memory_stores.memory_versions.list",
                    "/v1/memory_stores/{memory_store_id}/memory_versions",
                )
                .query(&[
                    "api_key_id",
                    "created_at[gte]",
                    "created_at[lte]",
                    "limit",
                    "memory_id",
                    "operation",
                    "page",
                    "service_account_id",
                    "session_id",
                    "view",
                ])
                .path_ids(&["gen_ai.memory.store.id"])
            },
            http::Method::GET,
            path,
        )
        .query("api_key_id", &self.api_key_id)
        .query("created_at[gte]", &self.created_at_gte)
        .query("created_at[lte]", &self.created_at_lte)
        .query("limit", &self.limit)
        .query("memory_id", &self.memory_id)
        .query("operation", &self.operation)
        .query("page", &self.page)
        .query("service_account_id", &self.service_account_id)
        .query("session_id", &self.session_id)
        .query("view", &self.view)
        .list_header("anthropic-beta", &self.betas, "agent-memory-2026-07-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl MemoryVersionRedactParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/memory_stores/{}/memory_versions/{}/redact",
            crate::dispatch::path_segment("memory_store_id", &self.memory_store_id)?,
            crate::dispatch::path_segment("memory_version_id", &self.memory_version_id)?
        );
        Ok(RequestParts::for_operation(&const { crate::telemetry::Operation::new("anthropic.memory_stores.memory_versions.redact", "/v1/memory_stores/{memory_store_id}/memory_versions/{memory_version_id}/redact").path_ids(&["gen_ai.memory.store.id", "anthropic.memory_store.memory_version.id"]) }, http::Method::POST, path)
            .list_header("anthropic-beta", &self.betas, "agent-memory-2026-07-22")
            .header("anthropic-workspace-id", &self.workspace_id)
            .qualifiers(&[("beta", "true")]))
    }
}
