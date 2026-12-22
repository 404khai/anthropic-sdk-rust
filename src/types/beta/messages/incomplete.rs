// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The element type of the [`BetaMessage::incomplete_content`] field.
///
/// [`BetaMessage::incomplete_content`]: field@crate::types::beta::messages::BetaMessage::incomplete_content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaIncompleteContentBlock {
    /// `"type": "incomplete_text"`
    #[wire("incomplete_text")]
    IncompleteText(BetaIncompleteTextBlock),
    /// `"type": "incomplete_thinking"`
    #[wire("incomplete_thinking")]
    IncompleteThinking(BetaIncompleteThinkingBlock),
    /// `"type": "incomplete_tool_use"`
    #[wire("incomplete_tool_use")]
    IncompleteToolUse(BetaIncompleteToolUseBlock),
    /// `"type": "incomplete_server_tool_use"`
    #[wire("incomplete_server_tool_use")]
    IncompleteServerToolUse(BetaIncompleteServerToolUseBlock),
    /// `"type": "incomplete_mcp_tool_use"`
    #[wire("incomplete_mcp_tool_use")]
    IncompleteMcpToolUse(BetaIncompleteMcpToolUseBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaIncompleteContentBlock {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::IncompleteText(_) => "incomplete_text",
            Self::IncompleteThinking(_) => "incomplete_thinking",
            Self::IncompleteToolUse(_) => "incomplete_tool_use",
            Self::IncompleteServerToolUse(_) => "incomplete_server_tool_use",
            Self::IncompleteMcpToolUse(_) => "incomplete_mcp_tool_use",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `name` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::IncompleteToolUse(value) => Some(value.name.as_str()),
            Self::IncompleteServerToolUse(value) => Some(value.name.as_str()),
            Self::IncompleteMcpToolUse(value) => Some(value.name.as_str()),
            Self::Unknown(value) => value.as_json()["name"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `partial_json` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn partial_json(&self) -> Option<&str> {
        match self {
            Self::IncompleteToolUse(value) => Some(value.partial_json.as_str()),
            Self::IncompleteServerToolUse(value) => Some(value.partial_json.as_str()),
            Self::IncompleteMcpToolUse(value) => Some(value.partial_json.as_str()),
            Self::Unknown(value) => value.as_json()["partial_json"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `tool_use_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn tool_use_id(&self) -> Option<&str> {
        match self {
            Self::IncompleteToolUse(value) => Some(value.tool_use_id.as_str()),
            Self::IncompleteServerToolUse(value) => Some(value.tool_use_id.as_str()),
            Self::IncompleteMcpToolUse(value) => Some(value.tool_use_id.as_str()),
            Self::Unknown(value) => value.as_json()["tool_use_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `caller` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn caller(&self) -> Option<Cow<'_, BetaToolUseCaller>> {
        match self {
            Self::IncompleteToolUse(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::IncompleteServerToolUse(value) => value.caller.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["caller"]).map(Cow::Owned)
            }
            _ => None,
        }
    }
}

impl From<BetaIncompleteTextBlock> for BetaIncompleteContentBlock {
    #[inline]
    fn from(value: BetaIncompleteTextBlock) -> Self {
        Self::IncompleteText(value)
    }
}

impl From<BetaIncompleteThinkingBlock> for BetaIncompleteContentBlock {
    #[inline]
    fn from(value: BetaIncompleteThinkingBlock) -> Self {
        Self::IncompleteThinking(value)
    }
}

impl From<BetaIncompleteToolUseBlock> for BetaIncompleteContentBlock {
    #[inline]
    fn from(value: BetaIncompleteToolUseBlock) -> Self {
        Self::IncompleteToolUse(value)
    }
}

impl From<BetaIncompleteServerToolUseBlock> for BetaIncompleteContentBlock {
    #[inline]
    fn from(value: BetaIncompleteServerToolUseBlock) -> Self {
        Self::IncompleteServerToolUse(value)
    }
}

impl From<BetaIncompleteMcpToolUseBlock> for BetaIncompleteContentBlock {
    #[inline]
    fn from(value: BetaIncompleteMcpToolUseBlock) -> Self {
        Self::IncompleteMcpToolUse(value)
    }
}

/// Carried by the [`BetaIncompleteContentBlock::IncompleteMcpToolUse`] variant.
///
/// On the wire: a JSON object with `"type": "incomplete_mcp_tool_use"`.
///
/// [`BetaIncompleteContentBlock::IncompleteMcpToolUse`]: variant@crate::types::beta::messages::BetaIncompleteContentBlock::IncompleteMcpToolUse
#[derive(Clone, Object)]
#[wire(reply, tag = "incomplete_mcp_tool_use")]
#[non_exhaustive]
pub struct BetaIncompleteMcpToolUseBlock {
    /// The `name` field.
    pub name: String,
    /// The input so far. It can be empty, and it can be invalid JSON.
    pub partial_json: String,
    /// The `server_name` field.
    pub server_name: String,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaIncompleteContentBlock::IncompleteServerToolUse`] variant.
///
/// On the wire: a JSON object with `"type": "incomplete_server_tool_use"`.
///
/// [`BetaIncompleteContentBlock::IncompleteServerToolUse`]: variant@crate::types::beta::messages::BetaIncompleteContentBlock::IncompleteServerToolUse
#[derive(Clone, Object)]
#[wire(reply, tag = "incomplete_server_tool_use")]
#[non_exhaustive]
pub struct BetaIncompleteServerToolUseBlock {
    /// The `name` field.
    pub name: String,
    /// The input so far. It can be empty, and it can be invalid JSON.
    pub partial_json: String,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaIncompleteContentBlock::IncompleteText`] variant.
///
/// On the wire: a JSON object with `"type": "incomplete_text"`.
///
/// [`BetaIncompleteContentBlock::IncompleteText`]: variant@crate::types::beta::messages::BetaIncompleteContentBlock::IncompleteText
#[derive(Clone, Object)]
#[wire(reply, tag = "incomplete_text")]
#[non_exhaustive]
pub struct BetaIncompleteTextBlock {
    /// The `citations` field.
    #[wire(required, lazy)]
    pub citations: Option<Vec<BetaTextCitation>>,
    /// The `text` field.
    pub text: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaIncompleteContentBlock::IncompleteThinking`] variant.
///
/// On the wire: a JSON object with `"type": "incomplete_thinking"`.
///
/// [`BetaIncompleteContentBlock::IncompleteThinking`]: variant@crate::types::beta::messages::BetaIncompleteContentBlock::IncompleteThinking
#[derive(Clone, Object)]
#[wire(reply, tag = "incomplete_thinking")]
#[non_exhaustive]
pub struct BetaIncompleteThinkingBlock {
    /// The `thinking` field.
    pub thinking: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaIncompleteContentBlock::IncompleteToolUse`] variant.
///
/// On the wire: a JSON object with `"type": "incomplete_tool_use"`.
///
/// [`BetaIncompleteContentBlock::IncompleteToolUse`]: variant@crate::types::beta::messages::BetaIncompleteContentBlock::IncompleteToolUse
#[derive(Clone, Object)]
#[wire(reply, tag = "incomplete_tool_use")]
#[non_exhaustive]
pub struct BetaIncompleteToolUseBlock {
    /// The `name` field.
    pub name: String,
    /// The input so far. It can be empty, and it can be invalid JSON.
    pub partial_json: String,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    /// The `toolset_name` field.
    #[wire(required)]
    pub toolset_name: Option<String>,
    /// Which party invoked the tool call: the model directly, or a server tool on its behalf.
    #[wire(lazy)]
    pub caller: Option<BetaToolUseCaller>,
    pub(crate) rest: Rest,
}
