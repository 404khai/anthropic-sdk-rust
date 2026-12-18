// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Reference to a single MCP tool by its server and remote name; the same `server_name`/`name` pair
/// `mcp_tool_use` carries.
///
/// On the wire: a JSON object with `"type": "mcp_tool_reference"`.
#[derive(Clone, Object)]
#[wire(request, tag = "mcp_tool_reference")]
#[non_exhaustive]
pub struct BetaToolChangeMcpToolReference {
    /// The `name` field.
    pub name: String,
    /// The `server_name` field.
    pub server_name: String,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaToolChangeMcpToolReference`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `name`
/// - `server_name`
#[must_use]
pub struct BetaToolChangeMcpToolReferenceBuilder<_S>(
    BetaToolChangeMcpToolReference,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum name {}

    #[derive(Debug)]
    pub enum server_name {}

    impl BetaToolChangeMcpToolReference {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaToolChangeMcpToolReferenceBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaToolChangeMcpToolReferenceBuilder<(Unset<name>, Unset<server_name>)>
        {
            let blank = Self {
                name: Wire::empty(),
                server_name: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaToolChangeMcpToolReferenceBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaToolChangeMcpToolReferenceBuilder<(_S1, _S2)> {
    /// Sets [`name`](field@BetaToolChangeMcpToolReference::name).
    #[inline]
    pub fn name(
        mut self,
        value: impl Into<String>,
    ) -> BetaToolChangeMcpToolReferenceBuilder<(Set, _S2)> {
        self.0.name = value.into();
        BetaToolChangeMcpToolReferenceBuilder(self.0, PhantomData)
    }

    /// Sets [`server_name`](field@BetaToolChangeMcpToolReference::server_name).
    #[inline]
    pub fn server_name(
        mut self,
        value: impl Into<String>,
    ) -> BetaToolChangeMcpToolReferenceBuilder<(_S1, Set)> {
        self.0.server_name = value.into();
        BetaToolChangeMcpToolReferenceBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaToolChangeMcpToolReference
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaToolChangeMcpToolReferenceBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaToolChangeMcpToolReference::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaToolChangeMcpToolReferenceBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaToolChangeMcpToolReferenceBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaToolChangeMcpToolReferenceBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaResponseToolChangeMcpToolReference> for BetaToolChangeMcpToolReference {
    #[inline]
    fn from(value: BetaResponseToolChangeMcpToolReference) -> Self {
        crate::wire::promote_unknown_fields(Self {
            name: value.name,
            server_name: value.server_name,
            rest: value
                .rest
                .convert(BetaResponseToolChangeMcpToolReference::SHAPE, Self::SHAPE),
        })
    }
}

/// Reference to every tool in the named MCP server's toolset.
///
/// On the wire: a JSON object with `"type": "mcp_toolset_reference"`.
#[derive(Clone, Object)]
#[wire(request, tag = "mcp_toolset_reference")]
#[non_exhaustive]
pub struct BetaToolChangeMcpToolsetReference {
    /// The `server_name` field.
    pub server_name: String,
    pub(crate) rest: Rest,
}

impl BetaToolChangeMcpToolsetReference {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(server_name: impl Into<String>) -> Self {
        Self {
            server_name: server_name.into(),
            rest: Rest::NONE,
        }
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaResponseToolChangeMcpToolsetReference> for BetaToolChangeMcpToolsetReference {
    #[inline]
    fn from(value: BetaResponseToolChangeMcpToolsetReference) -> Self {
        crate::wire::promote_unknown_fields(Self {
            server_name: value.server_name,
            rest: value.rest.convert(
                BetaResponseToolChangeMcpToolsetReference::SHAPE,
                Self::SHAPE,
            ),
        })
    }
}

/// A tool defined by value, as a `compaction` block's `tool_changes` entry reports it: `definition`
/// is the tool's definition as it was sent, in the form of a `tools` entry, without `cache_control`.
/// Send it back unchanged with the block.
///
/// On the wire: a JSON object with `"type": "tool_definition"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "tool_definition")]
#[non_exhaustive]
pub struct BetaToolChangeToolDefinition {
    /// The `definition` field.
    #[wire(lazy)]
    pub definition: BetaResponseToolUnion,
    pub(crate) rest: Rest,
}

/// A tool defined by value: `definition` is a `tools` entry (any kind `tools` accepts, an MCP toolset
/// included). An `mcp_toolset` given here also requires `mcp-client-2026-09-15` or a later MCP beta.
///
/// On the wire: a JSON object with `"type": "tool_definition"`.
#[derive(Clone, Object)]
#[wire(request, tag = "tool_definition")]
#[non_exhaustive]
pub struct BetaToolChangeToolDefinitionParam {
    /// The `definition` field.
    pub definition: BetaToolUnion,
    pub(crate) rest: Rest,
}

impl BetaToolChangeToolDefinitionParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(definition: impl Into<BetaToolUnion>) -> Self {
        Self {
            definition: definition.into(),
            rest: Rest::NONE,
        }
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaToolChangeToolDefinition> for BetaToolChangeToolDefinitionParam {
    #[inline]
    fn from(value: BetaToolChangeToolDefinition) -> Self {
        crate::wire::promote_unknown_fields(Self {
            definition: value.definition.into(),
            rest: value
                .rest
                .convert(BetaToolChangeToolDefinition::SHAPE, Self::SHAPE),
        })
    }
}

/// Reference to a single tool, by the name the model uses to call it: a tool declared in `tools` or
/// defined by an earlier `tool_addition` block. Does not accept the composed `{server}_{name}` form the
/// server assigns to MCP-resolved tools; use `mcp_tool_reference` or `mcp_toolset_reference` for those.
///
/// On the wire: a JSON object with `"type": "tool_reference"`.
#[derive(Clone, Object)]
#[wire(request, tag = "tool_reference")]
#[non_exhaustive]
pub struct BetaToolChangeToolReference {
    /// The `name` field.
    pub name: String,
    pub(crate) rest: Rest,
}

impl BetaToolChangeToolReference {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            rest: Rest::NONE,
        }
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaResponseToolChangeToolReference> for BetaToolChangeToolReference {
    #[inline]
    fn from(value: BetaResponseToolChangeToolReference) -> Self {
        crate::wire::promote_unknown_fields(Self {
            name: value.name,
            rest: value
                .rest
                .convert(BetaResponseToolChangeToolReference::SHAPE, Self::SHAPE),
        })
    }
}
