// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, collections::BTreeMap};

use wire_derive::{Object, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    dispatch::RequestParts,
    types::{
        UnknownVariant,
        beta::{AnthropicBeta, bedrock::agents::BetaManagedAgentsCallerIdentity},
    },
    wire::Rest,
};

/// Params and responses of `anthropic::resources::beta::bedrock::Bedrock::new(client.clone()).memory_stores().memories()`.
///
/// - [`create`](crate::resources::beta::bedrock::memory_stores::memories::Memories::create) takes [`BedrockMemoryCreateParams`](crate::types::beta::bedrock::memory_stores::memories::BedrockMemoryCreateParams) and returns [`BetaManagedAgentsMemory`](crate::types::beta::memory_stores::memories::BetaManagedAgentsMemory).
/// - [`retrieve`](crate::resources::beta::bedrock::memory_stores::memories::Memories::retrieve) takes [`BedrockMemoryRetrieveParams`](crate::types::beta::bedrock::memory_stores::memories::BedrockMemoryRetrieveParams) and returns [`BetaManagedAgentsMemory`](crate::types::beta::memory_stores::memories::BetaManagedAgentsMemory).
/// - [`update`](crate::resources::beta::bedrock::memory_stores::memories::Memories::update) takes [`BedrockMemoryUpdateParams`](crate::types::beta::bedrock::memory_stores::memories::BedrockMemoryUpdateParams) and returns [`BetaManagedAgentsMemory`](crate::types::beta::memory_stores::memories::BetaManagedAgentsMemory).
/// - [`list`](crate::resources::beta::bedrock::memory_stores::memories::Memories::list) takes [`BedrockMemoryListParams`](crate::types::beta::bedrock::memory_stores::memories::BedrockMemoryListParams) and returns pages of [`BetaManagedAgentsMemoryListItem`](crate::types::beta::memory_stores::memories::BetaManagedAgentsMemoryListItem).
/// - [`delete`](crate::resources::beta::bedrock::memory_stores::memories::Memories::delete) takes [`BedrockMemoryDeleteParams`](crate::types::beta::bedrock::memory_stores::memories::BedrockMemoryDeleteParams) and returns [`BetaManagedAgentsDeletedMemory`](crate::types::beta::memory_stores::memories::BetaManagedAgentsDeletedMemory).
#[doc(hidden)]
pub mod memories;
/// Params and responses of `anthropic::resources::beta::bedrock::Bedrock::new(client.clone()).memory_stores().memory_versions()`.
///
/// - [`retrieve`](crate::resources::beta::bedrock::memory_stores::memory_versions::MemoryVersions::retrieve) takes [`BedrockMemoryVersionRetrieveParams`](crate::types::beta::bedrock::memory_stores::memory_versions::BedrockMemoryVersionRetrieveParams) and returns [`BetaManagedAgentsBedrockMemoryVersion`](crate::types::beta::bedrock::memory_stores::memory_versions::BetaManagedAgentsBedrockMemoryVersion).
/// - [`list`](crate::resources::beta::bedrock::memory_stores::memory_versions::MemoryVersions::list) takes [`BedrockMemoryVersionListParams`](crate::types::beta::bedrock::memory_stores::memory_versions::BedrockMemoryVersionListParams) and returns pages of [`BetaManagedAgentsBedrockMemoryVersion`](crate::types::beta::bedrock::memory_stores::memory_versions::BetaManagedAgentsBedrockMemoryVersion).
/// - [`redact`](crate::resources::beta::bedrock::memory_stores::memory_versions::MemoryVersions::redact) takes [`BedrockMemoryVersionRedactParams`](crate::types::beta::bedrock::memory_stores::memory_versions::BedrockMemoryVersionRedactParams) and returns [`BetaManagedAgentsBedrockMemoryVersion`](crate::types::beta::bedrock::memory_stores::memory_versions::BetaManagedAgentsBedrockMemoryVersion).
#[doc(hidden)]
pub mod memory_versions;

/// A `memory_store` on Amazon Bedrock: a named container for agent memories. Attach a store to a session
/// via `resources[]`.
///
/// On the wire: a JSON object with `"type": "memory_store"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "memory_store")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockMemoryStore {
    /// The unique ID of the memory store (`memstore_...`). Use it to attach the store to a session.
    pub id: String,
    /// When the memory store was archived. Null if it hasn't been.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// Where the store's memories are kept. It never changes.
    #[wire(lazy)]
    pub backend: BetaManagedAgentsMemoryStoreBackend,
    /// When the memory store was created.
    pub created_at: Timestamp,
    /// The caller that created the memory store. Null when no creator was recorded.
    #[wire(required, lazy)]
    pub created_by: Option<BetaManagedAgentsCallerIdentity>,
    /// Free-text description of what the store contains. Empty string when unset.
    pub description: String,
    /// Key-value pairs for your own use.
    pub metadata: BTreeMap<String, String>,
    /// Human-readable name for the store.
    pub name: String,
    /// ARN of the memory store itself, not of an IAM role. It never changes. Null for a store that was
    /// created without one.
    #[wire(required)]
    pub resource_arn: Option<String>,
    /// When the memory store was last changed. Archiving the store sets it too, the first time only.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBedrockMemoryStore {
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

/// A `memory_store` on Amazon Bedrock, as the list of memory stores returns it. This item has only these
/// fields. To read the other fields, such as `description`, `metadata` and `backend`, retrieve the store
/// by its `id`.
///
/// On the wire: a JSON object with `"type": "memory_store"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "memory_store")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockMemoryStoreListItem {
    /// The unique ID of the memory store (`memstore_...`). Use it to attach the store to a session.
    pub id: String,
    /// When the memory store was archived. Null if it hasn't been.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// When the memory store was created.
    pub created_at: Timestamp,
    /// True when the caller that made this list request created the memory store. Otherwise false.
    pub created_by_me: bool,
    /// Human-readable name for the store.
    pub name: String,
    /// ARN of the memory store itself, not of an IAM role. It never changes. Null for a store that was
    /// created without one.
    #[wire(required)]
    pub resource_arn: Option<String>,
    /// When the memory store was last changed. Archiving the store sets it too, the first time only.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

/// The service manages the memories. You supply no S3 bucket, and nothing is mounted in the sandbox.
///
/// On the wire: a JSON object with `"type": "managed"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "managed")]
#[non_exhaustive]
pub struct BetaManagedAgentsManagedMemoryStoreBackend {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsManagedMemoryStoreBackend {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Where a memory store's memories are kept. Set on create and never changed.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMemoryStoreBackend {
    /// The service manages the memories. You supply no S3 bucket, and nothing is mounted in the sandbox.
    ///
    /// `"type": "managed"`
    #[wire("managed")]
    Managed(BetaManagedAgentsManagedMemoryStoreBackend),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMemoryStoreBackend {
    /// Creates a value whose `type` field is `managed`.
    ///
    /// The service manages the memories. You supply no S3 bucket, and nothing is mounted in the sandbox.
    #[must_use]
    #[inline]
    pub fn managed() -> Self {
        Self::Managed(BetaManagedAgentsManagedMemoryStoreBackend::new())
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
            Self::Managed(_) => "managed",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsManagedMemoryStoreBackend> for BetaManagedAgentsMemoryStoreBackend {
    #[inline]
    fn from(value: BetaManagedAgentsManagedMemoryStoreBackend) -> Self {
        Self::Managed(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsMemoryStoreBackend {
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

impl<T: Into<BetaManagedAgentsMemoryStoreBackend>> From<T>
    for Nullable<BetaManagedAgentsMemoryStoreBackend>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Parameters for [`MemoryStores::create`](crate::resources::beta::bedrock::memory_stores::MemoryStores::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BedrockMemoryStoreCreateParams {
    /// The name of the memory store, 1 to 255 characters long, without control characters. Names don't
    /// have to be unique. Shown to the agent in sessions that attach the store.
    pub name: String,
    /// Where the store's memories are kept. Omitted and null mean `{"type": "managed"}`. Can't be changed
    /// after create.
    pub backend: Nullable<BetaManagedAgentsMemoryStoreBackend>,
    /// Free-text description of what the store contains, up to 1,024 characters. Shown to the agent in
    /// sessions that attach the store, so word it to be useful to the agent.
    pub description: Option<String>,
    /// Key-value pairs for your own use. At most 16 pairs, keys up to 64 characters, values up to 512 characters.
    pub metadata: Option<BTreeMap<String, String>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl BedrockMemoryStoreCreateParams {
    /// Creates the params from the required `name`.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            backend: Nullable::Unset,
            description: None,
            metadata: None,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// The name of the memory store, 1 to 255 characters long, without control characters. Names don't
    /// have to be unique. Shown to the agent in sessions that attach the store.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self.rest.reset(Self::SHAPE, "name");
        self
    }

    /// Where the store's memories are kept. Omitted and null mean `{"type": "managed"}`. Can't be changed
    /// after create.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn backend(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMemoryStoreBackend>,
    ) -> Self {
        self.backend = value.into();
        self
    }

    /// Free-text description of what the store contains, up to 1,024 characters. Shown to the agent in
    /// sessions that attach the store, so word it to be useful to the agent.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.description = value.into_option();
        self
    }

    /// Key-value pairs for your own use. At most 16 pairs, keys up to 64 characters, values up to 512 characters.
    #[must_use]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.metadata = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`MemoryStores::retrieve`](crate::resources::beta::bedrock::memory_stores::MemoryStores::retrieve).
///
/// `memory_store_id` is the only required value, so the method also accepts it alone: `retrieve("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockMemoryStoreRetrieveParams {
    /// The ID of the memory store to retrieve (`memstore_...`).
    pub memory_store_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockMemoryStoreRetrieveParams {
    /// Creates the params from the required `memory_store_id`.
    #[must_use]
    pub fn new(memory_store_id: impl Into<String>) -> Self {
        Self {
            memory_store_id: memory_store_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<BedrockMemoryStoreRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryStoreRetrieveParams> {
        BedrockMemoryStoreRetrieveParams::new(self)
    }
}

impl IntoParams<BedrockMemoryStoreRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryStoreRetrieveParams> {
        BedrockMemoryStoreRetrieveParams::new(self)
    }
}

impl IntoParams<BedrockMemoryStoreRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryStoreRetrieveParams> {
        BedrockMemoryStoreRetrieveParams::new(self)
    }
}

/// Parameters for [`MemoryStores::update`](crate::resources::beta::bedrock::memory_stores::MemoryStores::update).
///
/// `memory_store_id` is the only required value, so the method also accepts it alone: `update("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct BedrockMemoryStoreUpdateParams {
    /// The ID of the memory store to update (`memstore_...`). The request fails with HTTP status 400
    /// if the store is archived.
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
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl BedrockMemoryStoreUpdateParams {
    /// Creates the params from the required `memory_store_id`.
    #[must_use]
    pub fn new(memory_store_id: impl Into<String>) -> Self {
        Self {
            memory_store_id: memory_store_id.into(),
            description: Nullable::Unset,
            metadata: Nullable::Unset,
            name: Nullable::Unset,
            betas: None,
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

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<BedrockMemoryStoreUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryStoreUpdateParams> {
        BedrockMemoryStoreUpdateParams::new(self)
    }
}

impl IntoParams<BedrockMemoryStoreUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryStoreUpdateParams> {
        BedrockMemoryStoreUpdateParams::new(self)
    }
}

impl IntoParams<BedrockMemoryStoreUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryStoreUpdateParams> {
        BedrockMemoryStoreUpdateParams::new(self)
    }
}

/// Parameters for [`MemoryStores::list`](crate::resources::beta::bedrock::memory_stores::MemoryStores::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct BedrockMemoryStoreListParams {
    /// Return only memory stores created at or after this time (inclusive).
    ///
    /// Sent as the `created_at[gte]` query parameter.
    pub created_at_gte: Option<Timestamp>,
    /// Return only memory stores created at or before this time.
    ///
    /// Sent as the `created_at[lte]` query parameter.
    pub created_at_lte: Option<Timestamp>,
    /// When true, returns only memory stores that the caller created. Default: false.
    ///
    /// Sent as the `created_by_me` query parameter.
    pub created_by_me: Option<bool>,
    /// Include archived stores in results. Defaults to false.
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// Maximum number of stores to return per page. Default 20, maximum 100\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque pagination cursor from a previous response. It doesn't carry filters: resend them with
    /// every request.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockMemoryStoreListParams {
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

    /// Return only memory stores created at or before this time.
    #[must_use]
    pub fn created_at_lte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lte = value.into_option();
        self
    }

    /// When true, returns only memory stores that the caller created. Default: false.
    #[must_use]
    pub fn created_by_me(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.created_by_me = value.into_option();
        self
    }

    /// Include archived stores in results. Defaults to false.
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// Maximum number of stores to return per page. Default 20, maximum 100\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque pagination cursor from a previous response. It doesn't carry filters: resend them with
    /// every request.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`MemoryStores::delete`](crate::resources::beta::bedrock::memory_stores::MemoryStores::delete).
///
/// `memory_store_id` is the only required value, so the method also accepts it alone: `delete("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockMemoryStoreDeleteParams {
    /// The ID of the memory store to delete (`memstore_...`). Deleting a store can't be undone, and
    /// no other store can take its ID.
    pub memory_store_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockMemoryStoreDeleteParams {
    /// Creates the params from the required `memory_store_id`.
    #[must_use]
    pub fn new(memory_store_id: impl Into<String>) -> Self {
        Self {
            memory_store_id: memory_store_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<BedrockMemoryStoreDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryStoreDeleteParams> {
        BedrockMemoryStoreDeleteParams::new(self)
    }
}

impl IntoParams<BedrockMemoryStoreDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryStoreDeleteParams> {
        BedrockMemoryStoreDeleteParams::new(self)
    }
}

impl IntoParams<BedrockMemoryStoreDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryStoreDeleteParams> {
        BedrockMemoryStoreDeleteParams::new(self)
    }
}

/// Parameters for [`MemoryStores::archive`](crate::resources::beta::bedrock::memory_stores::MemoryStores::archive).
///
/// `memory_store_id` is the only required value, so the method also accepts it alone: `archive("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockMemoryStoreArchiveParams {
    /// The ID of the memory store to archive (`memstore_...`). Archiving can't be undone. Archiving
    /// a store that is already archived returns it unchanged.
    pub memory_store_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockMemoryStoreArchiveParams {
    /// Creates the params from the required `memory_store_id`.
    #[must_use]
    pub fn new(memory_store_id: impl Into<String>) -> Self {
        Self {
            memory_store_id: memory_store_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<BedrockMemoryStoreArchiveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryStoreArchiveParams> {
        BedrockMemoryStoreArchiveParams::new(self)
    }
}

impl IntoParams<BedrockMemoryStoreArchiveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryStoreArchiveParams> {
        BedrockMemoryStoreArchiveParams::new(self)
    }
}

impl IntoParams<BedrockMemoryStoreArchiveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryStoreArchiveParams> {
        BedrockMemoryStoreArchiveParams::new(self)
    }
}

impl BedrockMemoryStoreCreateParams {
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
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")])
        .non_idempotent()
        .json(self)
    }
}

impl BedrockMemoryStoreRetrieveParams {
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
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}

impl BedrockMemoryStoreUpdateParams {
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
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")])
        .json(self))
    }
}

impl BedrockMemoryStoreListParams {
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
                    "created_by_me",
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
        .query("created_by_me", &self.created_by_me)
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")])
    }
}

impl BedrockMemoryStoreDeleteParams {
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
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}

impl BedrockMemoryStoreArchiveParams {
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
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}
