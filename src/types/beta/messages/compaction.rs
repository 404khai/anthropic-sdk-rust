// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// A summary that stands in for the messages it summarizes.
///
/// A block that carries a `signature` (the compact-2026-09-04 beta) never has null content. A block without
/// a `signature` has null content when no summary was produced. A block with null content can be sent
/// back as returned, and the server ignores it.
///
/// On the wire: a JSON object with `"type": "compaction"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "compaction")]
#[non_exhaustive]
pub struct BetaCompactionBlock {
    /// The summary text, or null when no summary was produced. Never null on a block that carries a `signature`.
    #[wire(required)]
    pub content: Option<String>,
    /// Opaque metadata from prior compaction, to be round-tripped verbatim
    #[wire(required)]
    pub encrypted_content: Option<String>,
    /// Signature over the summary, to be sent back with the block verbatim
    pub signature: Option<String>,
    /// Under compact-2026-09-04, the `tool_addition` and `tool_removal` blocks that take the request's
    /// `tools` to the tool set in effect when the summarized messages end. Absent, never `[]`, when those
    /// messages held no tool block or the server did not record the changes. The request's `tools` then
    /// apply after the summary, and a caller that still needs the changes sends them itself in a `role: "system"`
    /// message after the block. Send the block back unchanged. `null` and `[]` sent back mean absent.
    #[wire(lazy)]
    pub tool_changes: Option<Vec<BetaCompactionBlockToolChange>>,
    pub(crate) rest: Rest,
}

/// The element type of the [`BetaCompactionBlock::tool_changes`] field.
///
/// [`BetaCompactionBlock::tool_changes`]: field@crate::types::beta::messages::BetaCompactionBlock::tool_changes
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaCompactionBlockToolChange {
    /// An entry of a `compaction` block's `tool_changes`: a tool the compacted range made available,
    /// as a reference to a `tools` entry or MCP toolset, or as the tool definition in effect at the end
    /// of the range, by value. Send it back unchanged.
    ///
    /// `"type": "tool_addition"`
    #[wire("tool_addition")]
    ToolAddition(BetaResponseToolAdditionBlock),
    /// An entry of a `compaction` block's `tool_changes`: a tool of the request's `tools` (or an MCP
    /// tool or toolset) that the compacted range withdrew. Send it back unchanged.
    ///
    /// `"type": "tool_removal"`
    #[wire("tool_removal")]
    ToolRemoval(BetaResponseToolRemovalBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaCompactionBlockToolChange {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::ToolAddition(_) => "tool_addition",
            Self::ToolRemoval(_) => "tool_removal",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaResponseToolAdditionBlock> for BetaCompactionBlockToolChange {
    #[inline]
    fn from(value: BetaResponseToolAdditionBlock) -> Self {
        Self::ToolAddition(value)
    }
}

impl From<BetaResponseToolRemovalBlock> for BetaCompactionBlockToolChange {
    #[inline]
    fn from(value: BetaResponseToolRemovalBlock) -> Self {
        Self::ToolRemoval(value)
    }
}

/// A compaction block containing summary of previous context.
///
/// Users should round-trip these blocks from responses to subsequent requests to maintain context across
/// compaction boundaries.
///
/// When content is None, the block represents a failed compaction. The server treats these as no-ops.
/// Empty string content is not allowed.
///
/// On the wire: a JSON object with `"type": "compaction"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "compaction")]
#[non_exhaustive]
pub struct BetaCompactionBlockParam {
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    /// Summary of previously compacted content, or null if compaction failed
    pub content: Nullable<String>,
    /// Opaque metadata from prior compaction, to be round-tripped verbatim
    pub encrypted_content: Nullable<String>,
    /// The block's signature as returned, to be sent back verbatim
    pub signature: Nullable<String>,
    /// The tool changes of the compacted range, as the server returned them on this block: the `tool_addition`
    /// and `tool_removal` entries that take the request's `tools` to the tool set in effect at the end
    /// of the range. Send them back unchanged with the block.
    pub tool_changes: Nullable<Vec<BetaCompactionBlockParamToolChange>>,
    pub(crate) rest: Rest,
}

impl BetaCompactionBlockParam {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends to [`tool_changes`](field@Self::tool_changes).
    #[must_use]
    pub fn add_tool_change(mut self, value: impl Into<BetaCompactionBlockParamToolChange>) -> Self {
        self.tool_changes.get_or_insert_default().push(value.into());
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// Summary of previously compacted content, or null if compaction failed
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn content(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.content = value.into();
        self
    }

    /// Opaque metadata from prior compaction, to be round-tripped verbatim
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn encrypted_content(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.encrypted_content = value.into();
        self
    }

    /// The block's signature as returned, to be sent back verbatim
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn signature(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.signature = value.into();
        self
    }

    /// The tool changes of the compacted range, as the server returned them on this block: the `tool_addition`
    /// and `tool_removal` entries that take the request's `tools` to the tool set in effect at the end
    /// of the range. Send them back unchanged with the block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn tool_changes(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaCompactionBlockParamToolChange>>,
    ) -> Self {
        self.tool_changes = value.into();
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaCompactionBlock> for BetaCompactionBlockParam {
    #[inline]
    fn from(value: BetaCompactionBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            cache_control: Nullable::Unset,
            content: Nullable::some_or_unset(value.content),
            encrypted_content: Nullable::some_or_unset(value.encrypted_content),
            signature: Nullable::some_or_unset(value.signature),
            tool_changes: Nullable::some_or_unset(
                value
                    .tool_changes
                    .map(|item| item.into_iter().map(Into::into).collect()),
            ),
            rest: value.rest.convert(BetaCompactionBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The element type of the [`BetaCompactionBlockParam::tool_changes`] field.
///
/// [`BetaCompactionBlockParam::tool_changes`]: field@crate::types::beta::messages::BetaCompactionBlockParam::tool_changes
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaCompactionBlockParamToolChange {
    /// Mid-conversation directive to make a tool available.
    ///
    /// `"type": "tool_addition"`
    #[wire("tool_addition")]
    ToolAddition(BetaRequestToolAdditionBlock),
    /// Mid-conversation directive to withdraw a tool.
    ///
    /// `"type": "tool_removal"`
    #[wire("tool_removal")]
    ToolRemoval(BetaRequestToolRemovalBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaCompactionBlockParamToolChange {
    /// Creates a value whose `type` field is `tool_addition`.
    ///
    /// Mid-conversation directive to make a tool available.
    #[must_use]
    pub fn tool_addition(tool: impl Into<BetaRequestToolAdditionBlockTool>) -> Self {
        Self::ToolAddition(BetaRequestToolAdditionBlock::new(tool))
    }

    /// Creates a value whose `type` field is `tool_removal`.
    ///
    /// Mid-conversation directive to withdraw a tool.
    #[must_use]
    pub fn tool_removal(tool: impl Into<BetaRequestToolRemovalBlockTool>) -> Self {
        Self::ToolRemoval(BetaRequestToolRemovalBlock::new(tool))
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
            Self::ToolAddition(_) => "tool_addition",
            Self::ToolRemoval(_) => "tool_removal",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `cache_control` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn cache_control(&self) -> Option<Cow<'_, BetaCacheControl>> {
        match self {
            Self::ToolAddition(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::ToolRemoval(value) => value.cache_control.as_option().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["cache_control"]).map(Cow::Owned)
            }
        }
    }
}

impl From<BetaRequestToolAdditionBlock> for BetaCompactionBlockParamToolChange {
    #[inline]
    fn from(value: BetaRequestToolAdditionBlock) -> Self {
        Self::ToolAddition(value)
    }
}

impl From<BetaRequestToolRemovalBlock> for BetaCompactionBlockParamToolChange {
    #[inline]
    fn from(value: BetaRequestToolRemovalBlock) -> Self {
        Self::ToolRemoval(value)
    }
}

impl TryFrom<Value> for BetaCompactionBlockParamToolChange {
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

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<BetaCompactionBlockToolChange> for BetaCompactionBlockParamToolChange {
    #[inline]
    fn from(value: BetaCompactionBlockToolChange) -> Self {
        match value {
            BetaCompactionBlockToolChange::ToolAddition(value) => Self::ToolAddition(value.into()),
            BetaCompactionBlockToolChange::ToolRemoval(value) => Self::ToolRemoval(value.into()),
            BetaCompactionBlockToolChange::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// The `compaction` parameter of [`MessageCreateParams`] and [`MessageCountTokensParams`].
///
/// Also the type of the [`BatchCreateRequestParams::compaction`] field.
///
/// [`MessageCreateParams`]: crate::types::beta::messages::MessageCreateParams
/// [`MessageCountTokensParams`]: crate::types::beta::messages::MessageCountTokensParams
/// [`BatchCreateRequestParams::compaction`]: field@crate::types::beta::messages::batches::BatchCreateRequestParams::compaction
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaCompactionConfig {
    /// Compact the whole conversation and return a signed `compaction` block, alone, that a later request
    /// sends back first in `messages`, in place of the messages it summarizes. There is no trigger and
    /// no pause flag: sending the parameter compacts, and nothing is sampled after the block.
    ///
    /// `"type": "summarize"`
    #[wire("summarize")]
    Summarize(BetaSummarizeCompaction),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaCompactionConfig {
    /// Creates a value whose `type` field is `summarize`.
    ///
    /// Compact the whole conversation and return a signed `compaction` block, alone, that a later request
    /// sends back first in `messages`, in place of the messages it summarizes. There is no trigger and
    /// no pause flag: sending the parameter compacts, and nothing is sampled after the block.
    #[must_use]
    #[inline]
    pub fn summarize() -> Self {
        Self::Summarize(BetaSummarizeCompaction::new())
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
            Self::Summarize(_) => "summarize",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaSummarizeCompaction> for BetaCompactionConfig {
    #[inline]
    fn from(value: BetaSummarizeCompaction) -> Self {
        Self::Summarize(value)
    }
}

impl TryFrom<Value> for BetaCompactionConfig {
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

impl<T: Into<BetaCompactionConfig>> From<T> for Nullable<BetaCompactionConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Carried by the [`BetaContentBlockDelta::Compaction`] variant.
///
/// On the wire: a JSON object with `"type": "compaction_delta"`.
///
/// [`BetaContentBlockDelta::Compaction`]: variant@crate::types::beta::messages::BetaContentBlockDelta::Compaction
#[derive(Clone, Object)]
#[wire(reply, tag = "compaction_delta")]
#[non_exhaustive]
pub struct BetaCompactionContentBlockDelta {
    /// The `content` field.
    #[wire(required)]
    pub content: Option<String>,
    /// Opaque metadata from prior compaction, to be round-tripped verbatim
    #[wire(required)]
    pub encrypted_content: Option<String>,
    pub(crate) rest: Rest,
}

/// Token usage for a compaction iteration.
///
/// On the wire: a JSON object with `"type": "compaction"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "compaction")]
#[non_exhaustive]
pub struct BetaCompactionIterationUsage {
    /// Breakdown of cached tokens by TTL
    #[wire(required, lazy)]
    pub cache_creation: Option<BetaCacheCreation>,
    /// The number of input tokens used to create the cache entry.
    #[wire(default = "0")]
    pub cache_creation_input_tokens: i64,
    /// The number of input tokens read from the cache.
    #[wire(default = "0")]
    pub cache_read_input_tokens: i64,
    /// The number of input tokens which were used.
    pub input_tokens: i64,
    /// The number of output tokens which were used.
    pub output_tokens: i64,
    pub(crate) rest: Rest,
}

/// The server compacted the conversation.
///
/// On the wire: a JSON object with `"type": "compaction"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "compaction")]
#[non_exhaustive]
pub struct BetaCompactionStopDetails {
    pub(crate) rest: Rest,
}
