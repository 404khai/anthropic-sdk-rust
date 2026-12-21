// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, Union};

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownVariant,
        beta::{AnthropicBeta, sessions::BetaManagedAgentsFileResourceParams},
    },
    wire::{Rest, Wire},
};

#[doc(no_inline)]
pub use crate::types::beta::sessions::BetaManagedAgentsMountMode;

#[doc(no_inline)]
pub use crate::types::beta::sessions::BetaManagedAgentsRepositoryCheckout;

/// Confirmation of resource deletion.
///
/// On the wire: a JSON object with `"type": "session_resource_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "session_resource_deleted")]
#[non_exhaustive]
pub struct BetaManagedAgentsDeleteSessionResource {
    /// The `id` field.
    #[deprecated(note = "Use `session_resource_id` instead; `id` always has the same value.")]
    pub id: String,
    /// ID of the deleted session resource.
    pub session_resource_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsDeleteSessionResource {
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

/// Returned by [`Resources::add`].
///
/// Also carried by the [`BetaManagedAgentsSessionResource::File`], [`BetaManagedAgentsGetSessionResource::File`],
/// and [`BetaManagedAgentsUpdateSessionResource::File`] variants.
///
/// On the wire: a JSON object with `"type": "file"`.
///
/// [`Resources::add`]: crate::resources::beta::sessions::resources::Resources::add
/// [`BetaManagedAgentsSessionResource::File`]: variant@crate::types::beta::sessions::resources::BetaManagedAgentsSessionResource::File
/// [`BetaManagedAgentsGetSessionResource::File`]: variant@crate::types::beta::sessions::resources::BetaManagedAgentsGetSessionResource::File
/// [`BetaManagedAgentsUpdateSessionResource::File`]: variant@crate::types::beta::sessions::resources::BetaManagedAgentsUpdateSessionResource::File
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "file")]
#[non_exhaustive]
pub struct BetaManagedAgentsFileResource {
    /// The `id` field.
    pub id: String,
    /// A timestamp in RFC 3339 format
    pub created_at: Timestamp,
    /// The `file_id` field.
    pub file_id: String,
    /// The `mount_path` field.
    pub mount_path: String,
    /// A timestamp in RFC 3339 format
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsFileResource {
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

/// The requested session resource.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsGetSessionResource {
    /// `"type": "github_repository"`
    #[wire("github_repository", getter_name = "as_github_repository")]
    GitHubRepository(BetaManagedAgentsGitHubRepositoryResource),
    /// `"type": "file"`
    #[wire("file")]
    File(BetaManagedAgentsFileResource),
    /// A memory store attached to an agent session.
    ///
    /// `"type": "memory_store"`
    #[wire("memory_store")]
    MemoryStore(BetaManagedAgentsMemoryStoreResource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsGetSessionResource {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::GitHubRepository(_) => "github_repository",
            Self::File(_) => "file",
            Self::MemoryStore(_) => "memory_store",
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
            Self::GitHubRepository(value) => Some(value.id.as_str()),
            Self::File(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `created_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn created_at(&self) -> Option<Timestamp> {
        match self {
            Self::GitHubRepository(value) => Some(value.created_at),
            Self::File(value) => Some(value.created_at),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["created_at"]),
            _ => None,
        }
    }

    /// Returns the variant's `mount_path` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mount_path(&self) -> Option<&str> {
        match self {
            Self::GitHubRepository(value) => Some(value.mount_path.as_str()),
            Self::File(value) => Some(value.mount_path.as_str()),
            Self::MemoryStore(value) => value.mount_path.as_deref(),
            Self::Unknown(value) => value.as_json()["mount_path"].as_str(),
        }
    }

    /// Returns the variant's `updated_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn updated_at(&self) -> Option<Timestamp> {
        match self {
            Self::GitHubRepository(value) => Some(value.updated_at),
            Self::File(value) => Some(value.updated_at),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["updated_at"]),
            _ => None,
        }
    }

    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response. Also returns `None` if the variant is
    /// `Unknown` or if the response body was not a JSON object (a string, for example).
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

impl From<BetaManagedAgentsGitHubRepositoryResource> for BetaManagedAgentsGetSessionResource {
    #[inline]
    fn from(value: BetaManagedAgentsGitHubRepositoryResource) -> Self {
        Self::GitHubRepository(value)
    }
}

impl From<BetaManagedAgentsFileResource> for BetaManagedAgentsGetSessionResource {
    #[inline]
    fn from(value: BetaManagedAgentsFileResource) -> Self {
        Self::File(value)
    }
}

impl From<BetaManagedAgentsMemoryStoreResource> for BetaManagedAgentsGetSessionResource {
    #[inline]
    fn from(value: BetaManagedAgentsMemoryStoreResource) -> Self {
        Self::MemoryStore(value)
    }
}

/// Carried by the [`BetaManagedAgentsSessionResource::GitHubRepository`], [`BetaManagedAgentsGetSessionResource::GitHubRepository`],
/// and [`BetaManagedAgentsUpdateSessionResource::GitHubRepository`] variants.
///
/// On the wire: a JSON object with `"type": "github_repository"`.
///
/// [`BetaManagedAgentsSessionResource::GitHubRepository`]: variant@crate::types::beta::sessions::resources::BetaManagedAgentsSessionResource::GitHubRepository
/// [`BetaManagedAgentsGetSessionResource::GitHubRepository`]: variant@crate::types::beta::sessions::resources::BetaManagedAgentsGetSessionResource::GitHubRepository
/// [`BetaManagedAgentsUpdateSessionResource::GitHubRepository`]: variant@crate::types::beta::sessions::resources::BetaManagedAgentsUpdateSessionResource::GitHubRepository
#[derive(Clone, Object)]
#[wire(reply, tag = "github_repository")]
#[non_exhaustive]
pub struct BetaManagedAgentsGitHubRepositoryResource {
    /// The `id` field.
    pub id: String,
    /// A timestamp in RFC 3339 format
    pub created_at: Timestamp,
    /// The `mount_path` field.
    pub mount_path: String,
    /// A timestamp in RFC 3339 format
    pub updated_at: Timestamp,
    /// The `url` field.
    pub url: String,
    /// The `checkout` field.
    #[wire(lazy)]
    pub checkout: Option<BetaManagedAgentsRepositoryCheckout>,
    pub(crate) rest: Rest,
}

/// A memory store attached to an agent session.
///
/// On the wire: a JSON object with `"type": "memory_store"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "memory_store")]
#[non_exhaustive]
pub struct BetaManagedAgentsMemoryStoreResource {
    /// The memory store ID (memstore_...). Must belong to the caller's organization and workspace.
    pub memory_store_id: String,
    /// Access mode for the mounted store. Defaults to `read_write`. `read_only` mounts the store as
    /// a read-only filesystem.
    pub access: Option<BetaManagedAgentsMountMode>,
    /// Description of the memory store, snapshotted at attach time. Rendered into the agent's system
    /// prompt. Empty string when the store has no description.
    pub description: Option<String>,
    /// Per-attachment guidance for the agent on how to use this store. Rendered into the memory section
    /// of the system prompt. Max 4096 chars.
    pub instructions: Option<String>,
    /// Filesystem path where the store is mounted in the session container, e.g. /mnt/memory/user-preferences.
    /// Derived from the store's name. Output-only.
    pub mount_path: Option<String>,
    /// Display name of the memory store, snapshotted at attach time. Later edits to the store's name
    /// do not propagate to this resource.
    pub name: Option<String>,
    pub(crate) rest: Rest,
}

/// The item type of pages returned by [`Resources::list`].
///
/// Also the element type of the [`BetaManagedAgentsSession::resources`] field.
///
/// [`Resources::list`]: crate::resources::beta::sessions::resources::Resources::list
/// [`BetaManagedAgentsSession::resources`]: field@crate::types::beta::sessions::BetaManagedAgentsSession::resources
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionResource {
    /// `"type": "github_repository"`
    #[wire("github_repository", getter_name = "as_github_repository")]
    GitHubRepository(BetaManagedAgentsGitHubRepositoryResource),
    /// `"type": "file"`
    #[wire("file")]
    File(BetaManagedAgentsFileResource),
    /// A memory store attached to an agent session.
    ///
    /// `"type": "memory_store"`
    #[wire("memory_store")]
    MemoryStore(BetaManagedAgentsMemoryStoreResource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionResource {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::GitHubRepository(_) => "github_repository",
            Self::File(_) => "file",
            Self::MemoryStore(_) => "memory_store",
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
            Self::GitHubRepository(value) => Some(value.id.as_str()),
            Self::File(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `created_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn created_at(&self) -> Option<Timestamp> {
        match self {
            Self::GitHubRepository(value) => Some(value.created_at),
            Self::File(value) => Some(value.created_at),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["created_at"]),
            _ => None,
        }
    }

    /// Returns the variant's `mount_path` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mount_path(&self) -> Option<&str> {
        match self {
            Self::GitHubRepository(value) => Some(value.mount_path.as_str()),
            Self::File(value) => Some(value.mount_path.as_str()),
            Self::MemoryStore(value) => value.mount_path.as_deref(),
            Self::Unknown(value) => value.as_json()["mount_path"].as_str(),
        }
    }

    /// Returns the variant's `updated_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn updated_at(&self) -> Option<Timestamp> {
        match self {
            Self::GitHubRepository(value) => Some(value.updated_at),
            Self::File(value) => Some(value.updated_at),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["updated_at"]),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsGitHubRepositoryResource> for BetaManagedAgentsSessionResource {
    #[inline]
    fn from(value: BetaManagedAgentsGitHubRepositoryResource) -> Self {
        Self::GitHubRepository(value)
    }
}

impl From<BetaManagedAgentsFileResource> for BetaManagedAgentsSessionResource {
    #[inline]
    fn from(value: BetaManagedAgentsFileResource) -> Self {
        Self::File(value)
    }
}

impl From<BetaManagedAgentsMemoryStoreResource> for BetaManagedAgentsSessionResource {
    #[inline]
    fn from(value: BetaManagedAgentsMemoryStoreResource) -> Self {
        Self::MemoryStore(value)
    }
}

/// The updated session resource.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsUpdateSessionResource {
    /// `"type": "github_repository"`
    #[wire("github_repository", getter_name = "as_github_repository")]
    GitHubRepository(BetaManagedAgentsGitHubRepositoryResource),
    /// `"type": "file"`
    #[wire("file")]
    File(BetaManagedAgentsFileResource),
    /// A memory store attached to an agent session.
    ///
    /// `"type": "memory_store"`
    #[wire("memory_store")]
    MemoryStore(BetaManagedAgentsMemoryStoreResource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsUpdateSessionResource {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::GitHubRepository(_) => "github_repository",
            Self::File(_) => "file",
            Self::MemoryStore(_) => "memory_store",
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
            Self::GitHubRepository(value) => Some(value.id.as_str()),
            Self::File(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `created_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn created_at(&self) -> Option<Timestamp> {
        match self {
            Self::GitHubRepository(value) => Some(value.created_at),
            Self::File(value) => Some(value.created_at),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["created_at"]),
            _ => None,
        }
    }

    /// Returns the variant's `mount_path` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mount_path(&self) -> Option<&str> {
        match self {
            Self::GitHubRepository(value) => Some(value.mount_path.as_str()),
            Self::File(value) => Some(value.mount_path.as_str()),
            Self::MemoryStore(value) => value.mount_path.as_deref(),
            Self::Unknown(value) => value.as_json()["mount_path"].as_str(),
        }
    }

    /// Returns the variant's `updated_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn updated_at(&self) -> Option<Timestamp> {
        match self {
            Self::GitHubRepository(value) => Some(value.updated_at),
            Self::File(value) => Some(value.updated_at),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["updated_at"]),
            _ => None,
        }
    }

    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response. Also returns `None` if the variant is
    /// `Unknown` or if the response body was not a JSON object (a string, for example).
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

impl From<BetaManagedAgentsGitHubRepositoryResource> for BetaManagedAgentsUpdateSessionResource {
    #[inline]
    fn from(value: BetaManagedAgentsGitHubRepositoryResource) -> Self {
        Self::GitHubRepository(value)
    }
}

impl From<BetaManagedAgentsFileResource> for BetaManagedAgentsUpdateSessionResource {
    #[inline]
    fn from(value: BetaManagedAgentsFileResource) -> Self {
        Self::File(value)
    }
}

impl From<BetaManagedAgentsMemoryStoreResource> for BetaManagedAgentsUpdateSessionResource {
    #[inline]
    fn from(value: BetaManagedAgentsMemoryStoreResource) -> Self {
        Self::MemoryStore(value)
    }
}

/// Parameters for [`Resources::retrieve`](crate::resources::beta::sessions::resources::Resources::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ResourceRetrieveParams {
    /// The `session_id` field.
    pub session_id: String,
    /// The `resource_id` field.
    pub resource_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl ResourceRetrieveParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

/// A builder for [`ResourceRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `session_id`
/// - `resource_id`
#[must_use]
pub struct ResourceRetrieveParamsBuilder<_S>(ResourceRetrieveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum session_id {}

    #[derive(Debug)]
    pub enum resource_id {}

    impl ResourceRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](ResourceRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> ResourceRetrieveParamsBuilder<(Unset<session_id>, Unset<resource_id>)> {
            let blank = Self {
                session_id: Wire::empty(),
                resource_id: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            ResourceRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> ResourceRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`session_id`](field@ResourceRetrieveParams::session_id).
    #[inline]
    pub fn session_id(
        mut self,
        value: impl Into<String>,
    ) -> ResourceRetrieveParamsBuilder<(Set, _S2)> {
        self.0.session_id = value.into();
        ResourceRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`resource_id`](field@ResourceRetrieveParams::resource_id).
    #[inline]
    pub fn resource_id(
        mut self,
        value: impl Into<String>,
    ) -> ResourceRetrieveParamsBuilder<(_S1, Set)> {
        self.0.resource_id = value.into();
        ResourceRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> ResourceRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> ResourceRetrieveParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

    /// Appends to [`betas`](field@ResourceRetrieveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for ResourceRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ResourceRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ResourceRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Resources::update`](crate::resources::beta::sessions::resources::Resources::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct ResourceUpdateParams {
    /// The `session_id` field.
    #[wire(beside)]
    pub session_id: String,
    /// The `resource_id` field.
    #[wire(beside)]
    pub resource_id: String,
    /// New authorization token for the resource. Currently only `github_repository` resources support
    /// token rotation.
    #[wire(secret)]
    pub authorization_token: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl ResourceUpdateParams {
    /// New authorization token for the resource. Currently only `github_repository` resources support
    /// token rotation.
    #[must_use]
    pub fn authorization_token(mut self, value: impl Into<String>) -> Self {
        self.authorization_token = value.into();
        self.rest.reset(Self::SHAPE, "authorization_token");
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

/// A builder for [`ResourceUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `session_id`
/// - `resource_id`
/// - `authorization_token`
#[must_use]
pub struct ResourceUpdateParamsBuilder<_S>(ResourceUpdateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum session_id {}

    #[derive(Debug)]
    pub enum resource_id {}

    #[derive(Debug)]
    pub enum authorization_token {}

    impl ResourceUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](ResourceUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> ResourceUpdateParamsBuilder<(
            Unset<session_id>,
            Unset<resource_id>,
            Unset<authorization_token>,
        )> {
            let blank = Self {
                session_id: Wire::empty(),
                resource_id: Wire::empty(),
                authorization_token: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            ResourceUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> ResourceUpdateParamsBuilder<(_S1, _S2, _S3)> {
    /// Sets [`session_id`](field@ResourceUpdateParams::session_id).
    #[inline]
    pub fn session_id(
        mut self,
        value: impl Into<String>,
    ) -> ResourceUpdateParamsBuilder<(Set, _S2, _S3)> {
        self.0.session_id = value.into();
        ResourceUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`resource_id`](field@ResourceUpdateParams::resource_id).
    #[inline]
    pub fn resource_id(
        mut self,
        value: impl Into<String>,
    ) -> ResourceUpdateParamsBuilder<(_S1, Set, _S3)> {
        self.0.resource_id = value.into();
        ResourceUpdateParamsBuilder(self.0, PhantomData)
    }

    /// New authorization token for the resource. Currently only `github_repository` resources support
    /// token rotation.
    #[inline]
    pub fn authorization_token(
        mut self,
        value: impl Into<String>,
    ) -> ResourceUpdateParamsBuilder<(_S1, _S2, Set)> {
        self.0 = self.0.authorization_token(value);
        ResourceUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> ResourceUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> ResourceUpdateParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

    /// Appends to [`betas`](field@ResourceUpdateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`ResourceUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for ResourceUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ResourceUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ResourceUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Resources::list`](crate::resources::beta::sessions::resources::Resources::list).
///
/// `session_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ResourceListParams {
    /// The `session_id` field.
    pub session_id: String,
    /// Maximum number of resources to return per page (max 1000). If omitted, returns all resources.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque cursor from a previous response's `next_page` field.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl ResourceListParams {
    /// Creates the params from the required `session_id`.
    #[must_use]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            limit: None,
            page: None,
            betas: None,
            workspace_id: None,
        }
    }

    /// Maximum number of resources to return per page (max 1000). If omitted, returns all resources.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page` field.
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

impl IntoParams<ResourceListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ResourceListParams> {
        ResourceListParams::new(self)
    }
}

impl IntoParams<ResourceListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ResourceListParams> {
        ResourceListParams::new(self)
    }
}

impl IntoParams<ResourceListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ResourceListParams> {
        ResourceListParams::new(self)
    }
}

/// Parameters for [`Resources::delete`](crate::resources::beta::sessions::resources::Resources::delete).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ResourceDeleteParams {
    /// The `session_id` field.
    pub session_id: String,
    /// The `resource_id` field.
    pub resource_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl ResourceDeleteParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

/// A builder for [`ResourceDeleteParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `session_id`
/// - `resource_id`
#[must_use]
pub struct ResourceDeleteParamsBuilder<_S>(ResourceDeleteParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum session_id {}

    #[derive(Debug)]
    pub enum resource_id {}

    impl ResourceDeleteParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](ResourceDeleteParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> ResourceDeleteParamsBuilder<(Unset<session_id>, Unset<resource_id>)> {
            let blank = Self {
                session_id: Wire::empty(),
                resource_id: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            ResourceDeleteParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> ResourceDeleteParamsBuilder<(_S1, _S2)> {
    /// Sets [`session_id`](field@ResourceDeleteParams::session_id).
    #[inline]
    pub fn session_id(
        mut self,
        value: impl Into<String>,
    ) -> ResourceDeleteParamsBuilder<(Set, _S2)> {
        self.0.session_id = value.into();
        ResourceDeleteParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`resource_id`](field@ResourceDeleteParams::resource_id).
    #[inline]
    pub fn resource_id(
        mut self,
        value: impl Into<String>,
    ) -> ResourceDeleteParamsBuilder<(_S1, Set)> {
        self.0.resource_id = value.into();
        ResourceDeleteParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> ResourceDeleteParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> ResourceDeleteParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

    /// Appends to [`betas`](field@ResourceDeleteParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for ResourceDeleteParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ResourceDeleteParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ResourceDeleteParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Request parameters for adding a resource to a session.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum ResourceAddBody {
    /// Mount a file uploaded via the Files API into the session.
    ///
    /// `"type": "file"`
    #[wire("file")]
    File(BetaManagedAgentsFileResourceParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ResourceAddBody {
    /// Creates a value whose `type` field is `file`.
    ///
    /// Mount a file uploaded via the Files API into the session.
    #[must_use]
    pub fn file(file_id: impl Into<String>) -> Self {
        Self::File(BetaManagedAgentsFileResourceParams::new(file_id))
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::File(_) => "file",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsFileResourceParams> for ResourceAddBody {
    #[inline]
    fn from(value: BetaManagedAgentsFileResourceParams) -> Self {
        Self::File(value)
    }
}

impl TryFrom<Value> for ResourceAddBody {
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

/// Parameters for [`Resources::add`](crate::resources::beta::sessions::resources::Resources::add).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ResourceAddParams {
    /// The `session_id` field.
    pub session_id: String,
    /// Request parameters for adding a resource to a session.
    ///
    /// Sent as the body of the request.
    pub body: ResourceAddBody,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

impl ResourceAddParams {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

/// A builder for [`ResourceAddParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `session_id`
/// - `body`
#[must_use]
pub struct ResourceAddParamsBuilder<_S>(ResourceAddParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum session_id {}

    #[derive(Debug)]
    pub enum body {}

    impl ResourceAddParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](ResourceAddParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> ResourceAddParamsBuilder<(Unset<session_id>, Unset<body>)> {
            let blank = Self {
                session_id: Wire::empty(),
                body: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
            };
            ResourceAddParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> ResourceAddParamsBuilder<(_S1, _S2)> {
    /// Sets [`session_id`](field@ResourceAddParams::session_id).
    #[inline]
    pub fn session_id(mut self, value: impl Into<String>) -> ResourceAddParamsBuilder<(Set, _S2)> {
        self.0.session_id = value.into();
        ResourceAddParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`body`](field@ResourceAddParams::body).
    #[inline]
    pub fn body(
        mut self,
        value: impl Into<ResourceAddBody>,
    ) -> ResourceAddParamsBuilder<(_S1, Set)> {
        self.0.body = value.into();
        ResourceAddParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> ResourceAddParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> ResourceAddParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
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

    /// Appends to [`betas`](field@ResourceAddParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for ResourceAddParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for ResourceAddParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ResourceAddParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Serializes the value that is sent as the request body.
impl serde::Serialize for ResourceAddParams {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.body.serialize(serializer)
    }
}

impl ResourceRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}/resources/{}",
            crate::dispatch::path_segment("session_id", &self.session_id)?,
            crate::dispatch::path_segment("resource_id", &self.resource_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.resources.retrieve",
                    "/v1/sessions/{session_id}/resources/{resource_id}",
                )
                .path_ids(&["anthropic.session.id", "anthropic.session.resource.id"])
            },
            http::Method::GET,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl ResourceUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}/resources/{}",
            crate::dispatch::path_segment("session_id", &self.session_id)?,
            crate::dispatch::path_segment("resource_id", &self.resource_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.resources.update",
                    "/v1/sessions/{session_id}/resources/{resource_id}",
                )
                .path_ids(&["anthropic.session.id", "anthropic.session.resource.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl ResourceListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}/resources",
            crate::dispatch::path_segment("session_id", &self.session_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.resources.list",
                    "/v1/sessions/{session_id}/resources",
                )
                .query(&["limit", "page"])
                .path_ids(&["anthropic.session.id"])
            },
            http::Method::GET,
            path,
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl ResourceDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}/resources/{}",
            crate::dispatch::path_segment("session_id", &self.session_id)?,
            crate::dispatch::path_segment("resource_id", &self.resource_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.resources.delete",
                    "/v1/sessions/{session_id}/resources/{resource_id}",
                )
                .path_ids(&["anthropic.session.id", "anthropic.session.resource.id"])
            },
            http::Method::DELETE,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl ResourceAddParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/sessions/{}/resources",
            crate::dispatch::path_segment("session_id", &self.session_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.sessions.resources.add",
                    "/v1/sessions/{session_id}/resources",
                )
                .path_ids(&["anthropic.session.id"])
                .created_id("anthropic.session.resource.id", "id")
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}
