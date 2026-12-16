// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use wire_derive::{Object, Union};

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownVariant,
        beta::{
            AnthropicBeta,
            bedrock::agents::{
                BetaManagedAgentsCallerIdentity, BetaManagedAgentsIamUserActor,
                BetaManagedAgentsPersonActor, BetaManagedAgentsRoleActor,
                BetaManagedAgentsRootUserActor,
            },
            memory_stores::{
                memories::BetaManagedAgentsMemoryView,
                memory_versions::BetaManagedAgentsMemoryVersionOperation,
            },
        },
    },
    wire::{Rest, Wire},
};

/// Who wrote a memory version. A write through a memory tool is a `session_actor`. A write through the
/// API is the caller, with the fields `created_by` has on a memory store. Treat a `type` you don't know
/// as an unknown writer.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockMemoryActor {
    /// A write that an agent made through a memory tool.
    ///
    /// `"type": "session_actor"`
    #[doc(alias = "session_actor")]
    #[wire("session_actor")]
    Session(BetaManagedAgentsBedrockSessionActor),
    /// A person who signed in through an identity provider.
    ///
    /// `"type": "person_actor"`
    #[doc(alias = "person_actor")]
    #[wire("person_actor")]
    Person(BetaManagedAgentsPersonActor),
    /// An IAM role.
    ///
    /// `"type": "role_actor"`
    #[doc(alias = "role_actor")]
    #[wire("role_actor")]
    Role(BetaManagedAgentsRoleActor),
    /// An IAM user.
    ///
    /// `"type": "iam_user_actor"`
    #[doc(alias = "iam_user_actor")]
    #[wire("iam_user_actor")]
    IamUser(BetaManagedAgentsIamUserActor),
    /// The root user of an AWS account.
    ///
    /// `"type": "root_user_actor"`
    #[doc(alias = "root_user_actor")]
    #[wire("root_user_actor")]
    RootUser(BetaManagedAgentsRootUserActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockMemoryActor {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Session(_) => "session_actor",
            Self::Person(_) => "person_actor",
            Self::Role(_) => "role_actor",
            Self::IamUser(_) => "iam_user_actor",
            Self::RootUser(_) => "root_user_actor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `arn` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn arn(&self) -> Option<&str> {
        match self {
            Self::Role(value) => Some(value.arn.as_str()),
            Self::IamUser(value) => Some(value.arn.as_str()),
            Self::RootUser(value) => Some(value.arn.as_str()),
            Self::Unknown(value) => value.as_json()["arn"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsBedrockSessionActor> for BetaManagedAgentsBedrockMemoryActor {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockSessionActor) -> Self {
        Self::Session(value)
    }
}

impl From<BetaManagedAgentsPersonActor> for BetaManagedAgentsBedrockMemoryActor {
    #[inline]
    fn from(value: BetaManagedAgentsPersonActor) -> Self {
        Self::Person(value)
    }
}

impl From<BetaManagedAgentsRoleActor> for BetaManagedAgentsBedrockMemoryActor {
    #[inline]
    fn from(value: BetaManagedAgentsRoleActor) -> Self {
        Self::Role(value)
    }
}

impl From<BetaManagedAgentsIamUserActor> for BetaManagedAgentsBedrockMemoryActor {
    #[inline]
    fn from(value: BetaManagedAgentsIamUserActor) -> Self {
        Self::IamUser(value)
    }
}

impl From<BetaManagedAgentsRootUserActor> for BetaManagedAgentsBedrockMemoryActor {
    #[inline]
    fn from(value: BetaManagedAgentsRootUserActor) -> Self {
        Self::RootUser(value)
    }
}

/// One entry in a memory's history on Amazon Bedrock, recording a single change and who made it.
///
/// Every change to a memory adds one version, whether it came through the API or through a memory tool.
/// Retrieving a redacted version succeeds, with `content`, `path`, `content_size_bytes`, and `content_sha256`
/// set to `null`. Check `redacted_at` to find out whether a version was redacted.
///
/// On the wire: a JSON object with `"type": "memory_version"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "memory_version")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockMemoryVersion {
    /// Unique identifier for this version (a `memver_...` value).
    pub id: String,
    /// The memory's UTF-8 text content as of this version. `null` when `view=basic`, when `operation`
    /// is `deleted`, or when redacted.
    #[wire(required)]
    pub content: Option<String>,
    /// Lowercase hex SHA-256 digest of `content` as of this version (64 characters). `null` when `operation`
    /// is `deleted` or when redacted.
    #[wire(required)]
    pub content_sha256: Option<String>,
    /// Size of `content` in bytes as of this version. `null` when `operation` is `deleted` or when redacted.
    #[wire(required)]
    pub content_size_bytes: Option<i32>,
    /// When this version was written.
    pub created_at: Timestamp,
    /// Who made this change to the memory. Redacting the version doesn't change this field.
    #[wire(lazy)]
    pub created_by: BetaManagedAgentsBedrockMemoryActor,
    /// The ID of the memory that this version belongs to (`mem_...`). It stays valid as a filter after
    /// the memory is deleted.
    pub memory_id: String,
    /// ID of the memory store this version belongs to (a `memstore_...` value).
    pub memory_store_id: String,
    /// The kind of change this version records: `created`, `modified`, or `deleted`.
    pub operation: BetaManagedAgentsMemoryVersionOperation,
    /// The memory's path at the time of this write. `null` when redacted.
    #[wire(required)]
    pub path: Option<String>,
    /// When the version was redacted, or `null` if it hasn't been.
    #[wire(required)]
    pub redacted_at: Option<Timestamp>,
    /// The caller that redacted this version, or `null` if it has not been redacted. Never a session:
    /// no memory tool redacts.
    #[wire(required, lazy)]
    pub redacted_by: Option<BetaManagedAgentsCallerIdentity>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBedrockMemoryVersion {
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

/// A write that an agent made through a memory tool.
///
/// On the wire: a JSON object with `"type": "session_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session_actor")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockSessionActor {
    /// ID of the session (`sesn_...`).
    pub session_id: String,
    /// ID of the thread whose agent made the call (`sthr_...`).
    pub session_thread_id: String,
    /// The `id` of the call's `agent.tool_use` event (`sevt_...`).
    pub tool_use_id: String,
    pub(crate) rest: Rest,
}

/// Parameters for [`MemoryVersions::retrieve`](crate::resources::beta::bedrock::memory_stores::memory_versions::MemoryVersions::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockMemoryVersionRetrieveParams {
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
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockMemoryVersionRetrieveParams {
    /// Whether a `memory` or `memory_version` in the response includes its `content`. Defaults to `full`
    /// on retrieve operations and to `basic` on list, create, and update operations.
    ///
    /// See the [`view`](field@Self::view) field for details.
    #[must_use]
    pub fn view(mut self, value: impl crate::IntoOption<BetaManagedAgentsMemoryView>) -> Self {
        self.view = value.into_option();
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

/// A builder for [`BedrockMemoryVersionRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `memory_store_id`
/// - `memory_version_id`
#[must_use]
pub struct BedrockMemoryVersionRetrieveParamsBuilder<_S>(
    BedrockMemoryVersionRetrieveParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum memory_store_id {}

    #[derive(Debug)]
    pub enum memory_version_id {}

    impl BedrockMemoryVersionRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BedrockMemoryVersionRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BedrockMemoryVersionRetrieveParamsBuilder<(
            Unset<memory_store_id>,
            Unset<memory_version_id>,
        )> {
            let blank = Self {
                memory_store_id: Wire::empty(),
                memory_version_id: Wire::empty(),
                view: Wire::empty(),
                betas: Wire::empty(),
            };
            BedrockMemoryVersionRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BedrockMemoryVersionRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`memory_store_id`](field@BedrockMemoryVersionRetrieveParams::memory_store_id).
    #[inline]
    pub fn memory_store_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockMemoryVersionRetrieveParamsBuilder<(Set, _S2)> {
        self.0.memory_store_id = value.into();
        BedrockMemoryVersionRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`memory_version_id`](field@BedrockMemoryVersionRetrieveParams::memory_version_id).
    #[inline]
    pub fn memory_version_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockMemoryVersionRetrieveParamsBuilder<(_S1, Set)> {
        self.0.memory_version_id = value.into();
        BedrockMemoryVersionRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BedrockMemoryVersionRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BedrockMemoryVersionRetrieveParamsBuilder<_S> {
    /// Whether a `memory` or `memory_version` in the response includes its `content`. Defaults to `full`
    /// on retrieve operations and to `basic` on list, create, and update operations.
    #[inline]
    pub fn view(mut self, value: impl crate::IntoOption<BetaManagedAgentsMemoryView>) -> Self {
        self.0 = self.0.view(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@BedrockMemoryVersionRetrieveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for BedrockMemoryVersionRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BedrockMemoryVersionRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BedrockMemoryVersionRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`MemoryVersions::list`](crate::resources::beta::bedrock::memory_stores::memory_versions::MemoryVersions::list).
///
/// `memory_store_id` is the only required value, so the method also accepts it alone: `list("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockMemoryVersionListParams {
    /// The ID of the memory store whose version history to list (`memstore_...`).
    pub memory_store_id: String,
    /// Return versions created at or after this time (inclusive).
    ///
    /// Sent as the `created_at[gte]` query parameter.
    pub created_at_gte: Option<Timestamp>,
    /// Return versions created at or before this time (inclusive).
    ///
    /// Sent as the `created_at[lte]` query parameter.
    pub created_at_lte: Option<Timestamp>,
    /// When true, returns only versions that the caller wrote through the API. Default: false.
    ///
    /// Sent as the `created_by_me` query parameter.
    pub created_by_me: Option<bool>,
    /// The maximum number of versions to return per page, from 1 to 100\. Defaults to 20\. With `view=full`,
    /// a page holds at most 20 versions.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Return only versions of the memory with this ID (`mem_...`). The filter follows renames and still
    /// works after the memory is deleted.
    ///
    /// Sent as the `memory_id` query parameter.
    pub memory_id: Option<String>,
    /// Return only versions that record this kind of change.
    ///
    /// Sent as the `operation` query parameter.
    pub operation: Option<BetaManagedAgentsMemoryVersionOperation>,
    /// Opaque pagination cursor from a previous response.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Return only versions that an agent of the session with this ID wrote.
    ///
    /// Sent as the `session_id` query parameter.
    pub session_id: Option<String>,
    /// Return only versions that the agent of the thread with this ID wrote.
    ///
    /// Sent as the `session_thread_id` query parameter.
    pub session_thread_id: Option<String>,
    /// Return only the version that the tool call with this `agent.tool_use` event ID appended, if it
    /// appended one.
    ///
    /// Sent as the `tool_use_id` query parameter.
    pub tool_use_id: Option<String>,
    /// Whether a `memory` or `memory_version` in the response includes its `content`. Defaults to `full`
    /// on retrieve operations and to `basic` on list, create, and update operations.
    ///
    /// With `full`, list operations return at most 20 items per page.
    ///
    /// Sent as the `view` query parameter.
    pub view: Option<BetaManagedAgentsMemoryView>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockMemoryVersionListParams {
    /// Creates the params from the required `memory_store_id`.
    #[must_use]
    pub fn new(memory_store_id: impl Into<String>) -> Self {
        Self {
            memory_store_id: memory_store_id.into(),
            created_at_gte: None,
            created_at_lte: None,
            created_by_me: None,
            limit: None,
            memory_id: None,
            operation: None,
            page: None,
            session_id: None,
            session_thread_id: None,
            tool_use_id: None,
            view: None,
            betas: None,
        }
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

    /// When true, returns only versions that the caller wrote through the API. Default: false.
    #[must_use]
    pub fn created_by_me(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.created_by_me = value.into_option();
        self
    }

    /// The maximum number of versions to return per page, from 1 to 100\. Defaults to 20\. With `view=full`,
    /// a page holds at most 20 versions.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Return only versions of the memory with this ID (`mem_...`). The filter follows renames and still
    /// works after the memory is deleted.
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

    /// Opaque pagination cursor from a previous response.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Return only versions that an agent of the session with this ID wrote.
    #[must_use]
    pub fn session_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.session_id = value.into_option();
        self
    }

    /// Return only versions that the agent of the thread with this ID wrote.
    #[must_use]
    pub fn session_thread_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.session_thread_id = value.into_option();
        self
    }

    /// Return only the version that the tool call with this `agent.tool_use` event ID appended, if it
    /// appended one.
    #[must_use]
    pub fn tool_use_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.tool_use_id = value.into_option();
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

impl IntoParams<BedrockMemoryVersionListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryVersionListParams> {
        BedrockMemoryVersionListParams::new(self)
    }
}

impl IntoParams<BedrockMemoryVersionListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryVersionListParams> {
        BedrockMemoryVersionListParams::new(self)
    }
}

impl IntoParams<BedrockMemoryVersionListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryVersionListParams> {
        BedrockMemoryVersionListParams::new(self)
    }
}

/// Parameters for [`MemoryVersions::redact`](crate::resources::beta::bedrock::memory_stores::memory_versions::MemoryVersions::redact).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockMemoryVersionRedactParams {
    /// The ID of the memory store that holds the version (`memstore_...`).
    pub memory_store_id: String,
    /// The ID of the memory version to redact (`memver_...`).
    pub memory_version_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockMemoryVersionRedactParams {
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

/// A builder for [`BedrockMemoryVersionRedactParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `memory_store_id`
/// - `memory_version_id`
#[must_use]
pub struct BedrockMemoryVersionRedactParamsBuilder<_S>(
    BedrockMemoryVersionRedactParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum memory_store_id {}

    #[derive(Debug)]
    pub enum memory_version_id {}

    impl BedrockMemoryVersionRedactParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BedrockMemoryVersionRedactParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BedrockMemoryVersionRedactParamsBuilder<(
            Unset<memory_store_id>,
            Unset<memory_version_id>,
        )> {
            let blank = Self {
                memory_store_id: Wire::empty(),
                memory_version_id: Wire::empty(),
                betas: Wire::empty(),
            };
            BedrockMemoryVersionRedactParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BedrockMemoryVersionRedactParamsBuilder<(_S1, _S2)> {
    /// Sets [`memory_store_id`](field@BedrockMemoryVersionRedactParams::memory_store_id).
    #[inline]
    pub fn memory_store_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockMemoryVersionRedactParamsBuilder<(Set, _S2)> {
        self.0.memory_store_id = value.into();
        BedrockMemoryVersionRedactParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`memory_version_id`](field@BedrockMemoryVersionRedactParams::memory_version_id).
    #[inline]
    pub fn memory_version_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockMemoryVersionRedactParamsBuilder<(_S1, Set)> {
        self.0.memory_version_id = value.into();
        BedrockMemoryVersionRedactParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BedrockMemoryVersionRedactParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BedrockMemoryVersionRedactParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@BedrockMemoryVersionRedactParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for BedrockMemoryVersionRedactParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BedrockMemoryVersionRedactParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BedrockMemoryVersionRedactParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl BedrockMemoryVersionRetrieveParams {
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
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}

impl BedrockMemoryVersionListParams {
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
                    "created_at[gte]",
                    "created_at[lte]",
                    "created_by_me",
                    "limit",
                    "memory_id",
                    "operation",
                    "page",
                    "session_id",
                    "session_thread_id",
                    "tool_use_id",
                    "view",
                ])
                .path_ids(&["gen_ai.memory.store.id"])
            },
            http::Method::GET,
            path,
        )
        .query("created_at[gte]", &self.created_at_gte)
        .query("created_at[lte]", &self.created_at_lte)
        .query("created_by_me", &self.created_by_me)
        .query("limit", &self.limit)
        .query("memory_id", &self.memory_id)
        .query("operation", &self.operation)
        .query("page", &self.page)
        .query("session_id", &self.session_id)
        .query("session_thread_id", &self.session_thread_id)
        .query("tool_use_id", &self.tool_use_id)
        .query("view", &self.view)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}

impl BedrockMemoryVersionRedactParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/memory_stores/{}/memory_versions/{}/redact",
            crate::dispatch::path_segment("memory_store_id", &self.memory_store_id)?,
            crate::dispatch::path_segment("memory_version_id", &self.memory_version_id)?
        );
        Ok(RequestParts::for_operation(&const { crate::telemetry::Operation::new("anthropic.memory_stores.memory_versions.redact", "/v1/memory_stores/{memory_store_id}/memory_versions/{memory_version_id}/redact").path_ids(&["gen_ai.memory.store.id", "anthropic.memory_store.memory_version.id"]) }, http::Method::POST, path)
            .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
            .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}
