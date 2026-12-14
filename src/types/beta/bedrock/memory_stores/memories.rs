// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::Object;

use crate::{
    IntoParams, Nullable,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::beta::{
        AnthropicBeta,
        memory_stores::memories::{BetaManagedAgentsMemoryView, BetaManagedAgentsPrecondition},
    },
    wire::{Rest, Wire},
};

/// Parameters for [`Memories::create`](crate::resources::beta::bedrock::memory_stores::memories::Memories::create).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct BedrockMemoryCreateParams {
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
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl BedrockMemoryCreateParams {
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

/// A builder for [`BedrockMemoryCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `memory_store_id`
/// - `path`
/// - `content`
#[must_use]
pub struct BedrockMemoryCreateParamsBuilder<_S>(BedrockMemoryCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum memory_store_id {}

    #[derive(Debug)]
    pub enum path {}

    #[derive(Debug)]
    pub enum content {}

    impl BedrockMemoryCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BedrockMemoryCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BedrockMemoryCreateParamsBuilder<(Unset<memory_store_id>, Unset<path>, Unset<content>)>
        {
            let blank = Self {
                memory_store_id: Wire::empty(),
                path: Wire::empty(),
                content: Wire::empty(),
                view: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            BedrockMemoryCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> BedrockMemoryCreateParamsBuilder<(_S1, _S2, _S3)> {
    /// Sets [`memory_store_id`](field@BedrockMemoryCreateParams::memory_store_id).
    #[inline]
    pub fn memory_store_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockMemoryCreateParamsBuilder<(Set, _S2, _S3)> {
        self.0.memory_store_id = value.into();
        BedrockMemoryCreateParamsBuilder(self.0, PhantomData)
    }

    /// The path of the new memory, such as `/projects/foo/notes.md`. Paths are case-sensitive.
    #[inline]
    pub fn path(
        mut self,
        value: impl Into<String>,
    ) -> BedrockMemoryCreateParamsBuilder<(_S1, Set, _S3)> {
        self.0 = self.0.path(value);
        BedrockMemoryCreateParamsBuilder(self.0, PhantomData)
    }

    /// The UTF-8 text content of the new memory. Pass `""` to create an empty memory.
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn content(
        mut self,
        value: impl crate::types::TextOrNull,
    ) -> BedrockMemoryCreateParamsBuilder<(_S1, _S2, Set)> {
        self.0 = self.0.content(value);
        BedrockMemoryCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BedrockMemoryCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> BedrockMemoryCreateParamsBuilder<_S> {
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

    /// Appends to [`betas`](field@BedrockMemoryCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`BedrockMemoryCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BedrockMemoryCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BedrockMemoryCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BedrockMemoryCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Memories::retrieve`](crate::resources::beta::bedrock::memory_stores::memories::Memories::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockMemoryRetrieveParams {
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
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockMemoryRetrieveParams {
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

/// A builder for [`BedrockMemoryRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `memory_store_id`
/// - `memory_id`
#[must_use]
pub struct BedrockMemoryRetrieveParamsBuilder<_S>(
    BedrockMemoryRetrieveParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum memory_store_id {}

    #[derive(Debug)]
    pub enum memory_id {}

    impl BedrockMemoryRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BedrockMemoryRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BedrockMemoryRetrieveParamsBuilder<(Unset<memory_store_id>, Unset<memory_id>)> {
            let blank = Self {
                memory_store_id: Wire::empty(),
                memory_id: Wire::empty(),
                view: Wire::empty(),
                betas: Wire::empty(),
            };
            BedrockMemoryRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BedrockMemoryRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`memory_store_id`](field@BedrockMemoryRetrieveParams::memory_store_id).
    #[inline]
    pub fn memory_store_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockMemoryRetrieveParamsBuilder<(Set, _S2)> {
        self.0.memory_store_id = value.into();
        BedrockMemoryRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`memory_id`](field@BedrockMemoryRetrieveParams::memory_id).
    #[inline]
    pub fn memory_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockMemoryRetrieveParamsBuilder<(_S1, Set)> {
        self.0.memory_id = value.into();
        BedrockMemoryRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BedrockMemoryRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BedrockMemoryRetrieveParamsBuilder<_S> {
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

    /// Appends to [`betas`](field@BedrockMemoryRetrieveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for BedrockMemoryRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BedrockMemoryRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BedrockMemoryRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Memories::update`](crate::resources::beta::bedrock::memory_stores::memories::Memories::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct BedrockMemoryUpdateParams {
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
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl BedrockMemoryUpdateParams {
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

/// A builder for [`BedrockMemoryUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `memory_store_id`
/// - `memory_id`
#[must_use]
pub struct BedrockMemoryUpdateParamsBuilder<_S>(BedrockMemoryUpdateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum memory_store_id {}

    #[derive(Debug)]
    pub enum memory_id {}

    impl BedrockMemoryUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BedrockMemoryUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BedrockMemoryUpdateParamsBuilder<(Unset<memory_store_id>, Unset<memory_id>)> {
            let blank = Self {
                memory_store_id: Wire::empty(),
                memory_id: Wire::empty(),
                view: Wire::empty(),
                content: Wire::empty(),
                path: Wire::empty(),
                precondition: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            BedrockMemoryUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BedrockMemoryUpdateParamsBuilder<(_S1, _S2)> {
    /// Sets [`memory_store_id`](field@BedrockMemoryUpdateParams::memory_store_id).
    #[inline]
    pub fn memory_store_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockMemoryUpdateParamsBuilder<(Set, _S2)> {
        self.0.memory_store_id = value.into();
        BedrockMemoryUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`memory_id`](field@BedrockMemoryUpdateParams::memory_id).
    #[inline]
    pub fn memory_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockMemoryUpdateParamsBuilder<(_S1, Set)> {
        self.0.memory_id = value.into();
        BedrockMemoryUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BedrockMemoryUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BedrockMemoryUpdateParamsBuilder<_S> {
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

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@BedrockMemoryUpdateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`BedrockMemoryUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BedrockMemoryUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BedrockMemoryUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BedrockMemoryUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Memories::list`](crate::resources::beta::bedrock::memory_stores::memories::Memories::list).
///
/// `memory_store_id` is the only required value, so the method also accepts it alone: `list("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockMemoryListParams {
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
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockMemoryListParams {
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

impl IntoParams<BedrockMemoryListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryListParams> {
        BedrockMemoryListParams::new(self)
    }
}

impl IntoParams<BedrockMemoryListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryListParams> {
        BedrockMemoryListParams::new(self)
    }
}

impl IntoParams<BedrockMemoryListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockMemoryListParams> {
        BedrockMemoryListParams::new(self)
    }
}

/// Parameters for [`Memories::delete`](crate::resources::beta::bedrock::memory_stores::memories::Memories::delete).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockMemoryDeleteParams {
    /// The ID of the memory store that holds the memory (`memstore_...`).
    pub memory_store_id: String,
    /// The ID of the memory to delete (`mem_...`).
    pub memory_id: String,
    /// Delete the memory only if its current `content_sha256` equals this value, given as 64 lowercase
    /// hexadecimal characters. Omit it to delete unconditionally. If the hashes differ, the request
    /// fails with HTTP status 409 and nothing is deleted.
    ///
    /// Sent as the `expected_content_sha256` query parameter.
    pub expected_content_sha256: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockMemoryDeleteParams {
    /// Delete the memory only if its current `content_sha256` equals this value, given as 64 lowercase
    /// hexadecimal characters. Omit it to delete unconditionally. If the hashes differ, the request
    /// fails with HTTP status 409 and nothing is deleted.
    #[must_use]
    pub fn expected_content_sha256(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.expected_content_sha256 = value.into_option();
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

/// A builder for [`BedrockMemoryDeleteParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `memory_store_id`
/// - `memory_id`
#[must_use]
pub struct BedrockMemoryDeleteParamsBuilder<_S>(BedrockMemoryDeleteParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum memory_store_id {}

    #[derive(Debug)]
    pub enum memory_id {}

    impl BedrockMemoryDeleteParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BedrockMemoryDeleteParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BedrockMemoryDeleteParamsBuilder<(Unset<memory_store_id>, Unset<memory_id>)> {
            let blank = Self {
                memory_store_id: Wire::empty(),
                memory_id: Wire::empty(),
                expected_content_sha256: Wire::empty(),
                betas: Wire::empty(),
            };
            BedrockMemoryDeleteParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BedrockMemoryDeleteParamsBuilder<(_S1, _S2)> {
    /// Sets [`memory_store_id`](field@BedrockMemoryDeleteParams::memory_store_id).
    #[inline]
    pub fn memory_store_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockMemoryDeleteParamsBuilder<(Set, _S2)> {
        self.0.memory_store_id = value.into();
        BedrockMemoryDeleteParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`memory_id`](field@BedrockMemoryDeleteParams::memory_id).
    #[inline]
    pub fn memory_id(
        mut self,
        value: impl Into<String>,
    ) -> BedrockMemoryDeleteParamsBuilder<(_S1, Set)> {
        self.0.memory_id = value.into();
        BedrockMemoryDeleteParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BedrockMemoryDeleteParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BedrockMemoryDeleteParamsBuilder<_S> {
    /// Delete the memory only if its current `content_sha256` equals this value, given as 64 lowercase
    /// hexadecimal characters. Omit it to delete unconditionally. If the hashes differ, the request
    /// fails with HTTP status 409 and nothing is deleted.
    #[inline]
    pub fn expected_content_sha256(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.expected_content_sha256(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@BedrockMemoryDeleteParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for BedrockMemoryDeleteParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BedrockMemoryDeleteParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BedrockMemoryDeleteParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl BedrockMemoryCreateParams {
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
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")])
        .non_idempotent()
        .json(self))
    }
}

impl BedrockMemoryRetrieveParams {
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
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}

impl BedrockMemoryUpdateParams {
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
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")])
        .json(self))
    }
}

impl BedrockMemoryListParams {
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
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}

impl BedrockMemoryDeleteParams {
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
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}
