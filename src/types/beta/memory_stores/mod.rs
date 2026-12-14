// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, collections::BTreeMap};

use wire_derive::Object;

use crate::{
    IntoParams, Nullable, Timestamp, dispatch::RequestParts, types::beta::AnthropicBeta, wire::Rest,
};

/// Params and responses of `client.beta().memory_stores().memories()`.
///
/// - [`create`](crate::resources::beta::memory_stores::memories::Memories::create) takes [`MemoryCreateParams`](crate::types::beta::memory_stores::memories::MemoryCreateParams) and returns [`BetaManagedAgentsMemory`](crate::types::beta::memory_stores::memories::BetaManagedAgentsMemory).
/// - [`retrieve`](crate::resources::beta::memory_stores::memories::Memories::retrieve) takes [`MemoryRetrieveParams`](crate::types::beta::memory_stores::memories::MemoryRetrieveParams) and returns [`BetaManagedAgentsMemory`](crate::types::beta::memory_stores::memories::BetaManagedAgentsMemory).
/// - [`update`](crate::resources::beta::memory_stores::memories::Memories::update) takes [`MemoryUpdateParams`](crate::types::beta::memory_stores::memories::MemoryUpdateParams) and returns [`BetaManagedAgentsMemory`](crate::types::beta::memory_stores::memories::BetaManagedAgentsMemory).
/// - [`list`](crate::resources::beta::memory_stores::memories::Memories::list) takes [`MemoryListParams`](crate::types::beta::memory_stores::memories::MemoryListParams) and returns pages of [`BetaManagedAgentsMemoryListItem`](crate::types::beta::memory_stores::memories::BetaManagedAgentsMemoryListItem).
/// - [`delete`](crate::resources::beta::memory_stores::memories::Memories::delete) takes [`MemoryDeleteParams`](crate::types::beta::memory_stores::memories::MemoryDeleteParams) and returns [`BetaManagedAgentsDeletedMemory`](crate::types::beta::memory_stores::memories::BetaManagedAgentsDeletedMemory).
pub mod memories;
/// Params and responses of `client.beta().memory_stores().memory_versions()`.
///
/// - [`retrieve`](crate::resources::beta::memory_stores::memory_versions::MemoryVersions::retrieve) takes [`MemoryVersionRetrieveParams`](crate::types::beta::memory_stores::memory_versions::MemoryVersionRetrieveParams) and returns [`BetaManagedAgentsMemoryVersion`](crate::types::beta::memory_stores::memory_versions::BetaManagedAgentsMemoryVersion).
/// - [`list`](crate::resources::beta::memory_stores::memory_versions::MemoryVersions::list) takes [`MemoryVersionListParams`](crate::types::beta::memory_stores::memory_versions::MemoryVersionListParams) and returns pages of [`BetaManagedAgentsMemoryVersion`](crate::types::beta::memory_stores::memory_versions::BetaManagedAgentsMemoryVersion).
/// - [`redact`](crate::resources::beta::memory_stores::memory_versions::MemoryVersions::redact) takes [`MemoryVersionRedactParams`](crate::types::beta::memory_stores::memory_versions::MemoryVersionRedactParams) and returns [`BetaManagedAgentsMemoryVersion`](crate::types::beta::memory_stores::memory_versions::BetaManagedAgentsMemoryVersion).
pub mod memory_versions;

/// Confirmation that a `memory_store` was deleted.
///
/// On the wire: a JSON object with `"type": "memory_store_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "memory_store_deleted")]
#[non_exhaustive]
pub struct BetaManagedAgentsDeletedMemoryStore {
    /// ID of the deleted memory store (a `memstore_...` identifier). The store and all its memories and
    /// versions are no longer retrievable.
    pub id: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsDeletedMemoryStore {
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

/// A `memory_store`: a named container for agent memories, scoped to a workspace. Attach a store to
/// a session via `resources[]` to mount it as a directory the agent can read and write.
///
/// On the wire: a JSON object with `"type": "memory_store"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "memory_store")]
#[non_exhaustive]
pub struct BetaManagedAgentsMemoryStore {
    /// The unique ID of the memory store (`memstore_...`). Use it to attach the store to a session.
    pub id: String,
    /// When the memory store was archived, in RFC 3339, or `null` if it hasn't been.
    ///
    /// Archiving can't be undone. An archived store can't be attached to new sessions. You can't create
    /// or update its memories or update the store. You can still read and delete its memories, redact
    /// their versions, and delete the store.
    ///
    /// See the [memory guide](https://platform.claude.com/docs/en/managed-agents/memory#archive-a-store)
    /// to learn more about archiving.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// When the memory store was created, in RFC 3339\.
    pub created_at: Timestamp,
    /// Free-text description of what the store contains, up to 1,024 characters. Included in the agent's
    /// system prompt when the store is attached, so word it to be useful to the agent. Empty string when unset.
    pub description: String,
    /// Key-value pairs for your own use, such as the end user that the store belongs to.
    ///
    /// A store has at most 16 pairs. Keys are 1 to 64 characters long and values at most 512 characters.
    /// You can't filter lists by metadata.
    pub metadata: BTreeMap<String, String>,
    /// Human-readable name for the store. 1–255 characters. The store's mount-path slug under `/mnt/memory/`
    /// is derived from this name.
    pub name: String,
    /// When the memory store was last changed, in RFC 3339\.
    ///
    /// Changing its `name`, `description`, or `metadata` updates it. Archiving the store does too. Changes
    /// to the store's memories don't.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMemoryStore {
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

/// Parameters for [`MemoryStores::create`](crate::resources::beta::memory_stores::MemoryStores::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct MemoryStoreCreateParams {
    /// The name of the memory store, 1 to 255 characters long, without control characters. Names don't
    /// have to be unique in a workspace.
    ///
    /// In a session, the store's directory under `/mnt/memory/` is based on this name. The name is lowercased
    /// and every run of characters other than ASCII letters and digits becomes one hyphen. The session's
    /// memory store resource gives the exact path in `mount_path`.
    ///
    /// See the [memory guide](https://platform.claude.com/docs/en/managed-agents/memory#how-the-agent-accesses-memory)
    /// to learn more about how agents access memory stores.
    pub name: String,
    /// Free-text description of what the store contains, up to 1,024 characters. Included in the agent's
    /// system prompt when the store is attached, so word it to be useful to the agent.
    pub description: Option<String>,
    /// Key-value pairs for your own use, such as the end user that the store belongs to. The agent doesn't
    /// see them.
    ///
    /// A store has at most 16 pairs. Keys are 1 to 64 characters long and values at most 512 characters.
    pub metadata: Option<BTreeMap<String, String>>,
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

impl MemoryStoreCreateParams {
    /// Creates the params from the required `name`.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            metadata: None,
            betas: None,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// The name of the memory store, 1 to 255 characters long, without control characters. Names don't
    /// have to be unique in a workspace.
    ///
    /// See the [`name`](field@Self::name) field for details.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self.rest.reset(Self::SHAPE, "name");
        self
    }

    /// Free-text description of what the store contains, up to 1,024 characters. Included in the agent's
    /// system prompt when the store is attached, so word it to be useful to the agent.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.description = value.into_option();
        self
    }

    /// Key-value pairs for your own use, such as the end user that the store belongs to. The agent doesn't
    /// see them.
    ///
    /// See the [`metadata`](field@Self::metadata) field for details.
    #[must_use]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.metadata = value.into_option();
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

/// Parameters for [`MemoryStores::retrieve`](crate::resources::beta::memory_stores::MemoryStores::retrieve).
///
/// `memory_store_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MemoryStoreRetrieveParams {
    /// The ID of the memory store to retrieve (`memstore_...`).
    pub memory_store_id: String,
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

impl MemoryStoreRetrieveParams {
    /// Creates the params from the required `memory_store_id`.
    #[must_use]
    pub fn new(memory_store_id: impl Into<String>) -> Self {
        Self {
            memory_store_id: memory_store_id.into(),
            betas: None,
            workspace_id: None,
        }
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

impl IntoParams<MemoryStoreRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryStoreRetrieveParams> {
        MemoryStoreRetrieveParams::new(self)
    }
}

impl IntoParams<MemoryStoreRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryStoreRetrieveParams> {
        MemoryStoreRetrieveParams::new(self)
    }
}

impl IntoParams<MemoryStoreRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryStoreRetrieveParams> {
        MemoryStoreRetrieveParams::new(self)
    }
}

/// Parameters for [`MemoryStores::update`](crate::resources::beta::memory_stores::MemoryStores::update).
///
/// `memory_store_id` is the only required value, so the method also accepts it alone: `update("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct MemoryStoreUpdateParams {
    /// The ID of the memory store to update (`memstore_...`).
    ///
    /// The request fails with HTTP status 400 if the store is archived.
    #[wire(beside)]
    pub memory_store_id: String,
    /// New description for the store, up to 1,024 characters. Pass an empty string to clear it.
    pub description: Nullable<String>,
    /// Changes to apply to the memory store's metadata. Keys you leave out keep their values.
    ///
    /// Set a key to a string to add or replace it, or to `null` to remove it. After the change, the metadata
    /// can hold at most 16 key-value pairs. Keys are 1 to 64 characters long and values at most 512 characters.
    pub metadata: Nullable<BTreeMap<String, Option<String>>>,
    /// The new name of the memory store, 1 to 255 characters long, without control characters.
    ///
    /// Sessions created after the change use the new name for the store's directory under `/mnt/memory/`.
    pub name: Nullable<String>,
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

impl MemoryStoreUpdateParams {
    /// Creates the params from the required `memory_store_id`.
    #[must_use]
    pub fn new(memory_store_id: impl Into<String>) -> Self {
        Self {
            memory_store_id: memory_store_id.into(),
            description: Nullable::Unset,
            metadata: Nullable::Unset,
            name: Nullable::Unset,
            betas: None,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// New description for the store, up to 1,024 characters. Pass an empty string to clear it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }

    /// Changes to apply to the memory store's metadata. Keys you leave out keep their values.
    ///
    /// See the [`metadata`](field@Self::metadata) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn metadata(
        mut self,
        value: impl crate::IntoNullable<BTreeMap<String, Option<String>>>,
    ) -> Self {
        self.metadata = value.into();
        self
    }

    /// The new name of the memory store, 1 to 255 characters long, without control characters.
    ///
    /// See the [`name`](field@Self::name) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn name(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.name = value.into();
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

impl IntoParams<MemoryStoreUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryStoreUpdateParams> {
        MemoryStoreUpdateParams::new(self)
    }
}

impl IntoParams<MemoryStoreUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryStoreUpdateParams> {
        MemoryStoreUpdateParams::new(self)
    }
}

impl IntoParams<MemoryStoreUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryStoreUpdateParams> {
        MemoryStoreUpdateParams::new(self)
    }
}

/// Parameters for [`MemoryStores::list`](crate::resources::beta::memory_stores::MemoryStores::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct MemoryStoreListParams {
    /// Return only memory stores created at or after this time (inclusive).
    ///
    /// Sent as the `created_at[gte]` query parameter.
    pub created_at_gte: Option<Timestamp>,
    /// Return only memory stores created at or before this time (inclusive).
    ///
    /// Sent as the `created_at[lte]` query parameter.
    pub created_at_lte: Option<Timestamp>,
    /// When `true`, archived stores are included in the results. Defaults to `false` (archived stores
    /// are excluded).
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// Maximum number of stores to return per page. Must be between 1 and 100\. Defaults to 20 when omitted.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// The `next_page` value from a previous response, to get the next page. Omit it to get the first page.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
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

impl MemoryStoreListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return only memory stores created at or after this time (inclusive).
    #[must_use]
    pub fn created_at_gte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gte = value.into_option();
        self
    }

    /// Return only memory stores created at or before this time (inclusive).
    #[must_use]
    pub fn created_at_lte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lte = value.into_option();
        self
    }

    /// When `true`, archived stores are included in the results. Defaults to `false` (archived stores
    /// are excluded).
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// Maximum number of stores to return per page. Must be between 1 and 100\. Defaults to 20 when omitted.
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

/// Parameters for [`MemoryStores::delete`](crate::resources::beta::memory_stores::MemoryStores::delete).
///
/// `memory_store_id` is the only required value, so the method also accepts it alone: `delete("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MemoryStoreDeleteParams {
    /// The ID of the memory store to delete (`memstore_...`).
    ///
    /// Deleting a store also deletes all its memories and memory versions. It can't be undone.
    pub memory_store_id: String,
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

impl MemoryStoreDeleteParams {
    /// Creates the params from the required `memory_store_id`.
    #[must_use]
    pub fn new(memory_store_id: impl Into<String>) -> Self {
        Self {
            memory_store_id: memory_store_id.into(),
            betas: None,
            workspace_id: None,
        }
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

impl IntoParams<MemoryStoreDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryStoreDeleteParams> {
        MemoryStoreDeleteParams::new(self)
    }
}

impl IntoParams<MemoryStoreDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryStoreDeleteParams> {
        MemoryStoreDeleteParams::new(self)
    }
}

impl IntoParams<MemoryStoreDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryStoreDeleteParams> {
        MemoryStoreDeleteParams::new(self)
    }
}

/// Parameters for [`MemoryStores::archive`](crate::resources::beta::memory_stores::MemoryStores::archive).
///
/// `memory_store_id` is the only required value, so the method also accepts it alone: `archive("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MemoryStoreArchiveParams {
    /// The ID of the memory store to archive (`memstore_...`).
    ///
    /// Archiving can't be undone. Archiving a store that is already archived returns it unchanged.
    pub memory_store_id: String,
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

impl MemoryStoreArchiveParams {
    /// Creates the params from the required `memory_store_id`.
    #[must_use]
    pub fn new(memory_store_id: impl Into<String>) -> Self {
        Self {
            memory_store_id: memory_store_id.into(),
            betas: None,
            workspace_id: None,
        }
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

impl IntoParams<MemoryStoreArchiveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryStoreArchiveParams> {
        MemoryStoreArchiveParams::new(self)
    }
}

impl IntoParams<MemoryStoreArchiveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryStoreArchiveParams> {
        MemoryStoreArchiveParams::new(self)
    }
}

impl IntoParams<MemoryStoreArchiveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<MemoryStoreArchiveParams> {
        MemoryStoreArchiveParams::new(self)
    }
}

impl MemoryStoreCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.memory_stores.create",
                    "/v1/memory_stores",
                )
                .created_id("gen_ai.memory.store.id", "id")
            },
            http::Method::POST,
            "/v1/memory_stores",
        )
        .list_header("anthropic-beta", &self.betas, "agent-memory-2026-07-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self)
    }
}

impl MemoryStoreRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/memory_stores/{}",
            crate::dispatch::path_segment("memory_store_id", &self.memory_store_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.memory_stores.retrieve",
                    "/v1/memory_stores/{memory_store_id}",
                )
                .path_ids(&["gen_ai.memory.store.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "agent-memory-2026-07-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl MemoryStoreUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/memory_stores/{}",
            crate::dispatch::path_segment("memory_store_id", &self.memory_store_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.memory_stores.update",
                    "/v1/memory_stores/{memory_store_id}",
                )
                .path_ids(&["gen_ai.memory.store.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "agent-memory-2026-07-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl MemoryStoreListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.memory_stores.list",
                    "/v1/memory_stores",
                )
                .query(&[
                    "created_at[gte]",
                    "created_at[lte]",
                    "include_archived",
                    "limit",
                    "page",
                ])
            },
            http::Method::GET,
            "/v1/memory_stores",
        )
        .query("created_at[gte]", &self.created_at_gte)
        .query("created_at[lte]", &self.created_at_lte)
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header("anthropic-beta", &self.betas, "agent-memory-2026-07-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
    }
}

impl MemoryStoreDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/memory_stores/{}",
            crate::dispatch::path_segment("memory_store_id", &self.memory_store_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.memory_stores.delete",
                    "/v1/memory_stores/{memory_store_id}",
                )
                .path_ids(&["gen_ai.memory.store.id"])
            },
            http::Method::DELETE,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "agent-memory-2026-07-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl MemoryStoreArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/memory_stores/{}/archive",
            crate::dispatch::path_segment("memory_store_id", &self.memory_store_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.memory_stores.archive",
                    "/v1/memory_stores/{memory_store_id}/archive",
                )
                .path_ids(&["gen_ai.memory.store.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "agent-memory-2026-07-22")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}
