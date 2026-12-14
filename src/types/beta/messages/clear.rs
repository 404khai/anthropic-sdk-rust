// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaContextManagementConfigEdit::ClearThinking20251015`] variant.
///
/// On the wire: a JSON object with `"type": "clear_thinking_20251015"`.
///
/// [`BetaContextManagementConfigEdit::ClearThinking20251015`]: variant@crate::types::beta::messages::BetaContextManagementConfigEdit::ClearThinking20251015
#[derive(Clone, Default, Object)]
#[wire(request, tag = "clear_thinking_20251015")]
#[non_exhaustive]
pub struct BetaClearThinking20251015Edit {
    /// Number of most recent assistant turns to keep thinking blocks for. Older turns will have their
    /// thinking blocks removed.
    pub keep: Option<BetaClearThinking20251015EditKeep>,
    pub(crate) rest: Rest,
}

impl BetaClearThinking20251015Edit {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of most recent assistant turns to keep thinking blocks for. Older turns will have their
    /// thinking blocks removed.
    #[must_use]
    pub fn keep(
        mut self,
        value: impl crate::IntoOption<BetaClearThinking20251015EditKeep>,
    ) -> Self {
        self.keep = value.into_option();
        self
    }
}

/// Number of most recent assistant turns to keep thinking blocks for. Older turns will have their thinking
/// blocks removed.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaClearThinking20251015EditKeep {
    /// A JSON object with `"type": "thinking_turns"`.
    ThinkingTurns(BetaThinkingTurns),
    /// A JSON object with `"type": "all"`.
    AllThinkingTurns(BetaAllThinkingTurns),
    /// Wire value: `all`.
    #[wire("all")]
    All,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClearThinking20251015EditKeep {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant, or `""` if it has none (for example, if the value is not
    /// a JSON object). For `Unknown`, returns the `type` field of the JSON.
    #[must_use]
    #[inline]
    pub fn kind(&self) -> &str {
        match self {
            Self::ThinkingTurns(_) => "thinking_turns",
            Self::AllThinkingTurns(_) => "all",
            Self::All => "",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaThinkingTurns> for BetaClearThinking20251015EditKeep {
    #[inline]
    fn from(value: BetaThinkingTurns) -> Self {
        Self::ThinkingTurns(value)
    }
}

impl From<BetaAllThinkingTurns> for BetaClearThinking20251015EditKeep {
    #[inline]
    fn from(value: BetaAllThinkingTurns) -> Self {
        Self::AllThinkingTurns(value)
    }
}

impl TryFrom<serde_json::Value> for BetaClearThinking20251015EditKeep {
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

crate::optional::values!(BetaClearThinking20251015EditKeep);

/// Carried by the [`BetaContextManagementResponseAppliedEdit::ClearThinking20251015`] variant.
///
/// On the wire: a JSON object with `"type": "clear_thinking_20251015"`.
///
/// [`BetaContextManagementResponseAppliedEdit::ClearThinking20251015`]: variant@crate::types::beta::messages::BetaContextManagementResponseAppliedEdit::ClearThinking20251015
#[derive(Clone, Object)]
#[wire(reply, tag = "clear_thinking_20251015")]
#[non_exhaustive]
pub struct BetaClearThinking20251015EditResponse {
    /// Number of input tokens cleared by this edit.
    pub cleared_input_tokens: i64,
    /// Number of thinking turns that were cleared.
    pub cleared_thinking_turns: i64,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaContextManagementConfigEdit::ClearToolUses20250919`] variant.
///
/// On the wire: a JSON object with `"type": "clear_tool_uses_20250919"`.
///
/// [`BetaContextManagementConfigEdit::ClearToolUses20250919`]: variant@crate::types::beta::messages::BetaContextManagementConfigEdit::ClearToolUses20250919
#[derive(Clone, Default, Object)]
#[wire(request, tag = "clear_tool_uses_20250919")]
#[non_exhaustive]
pub struct BetaClearToolUses20250919Edit {
    /// Minimum number of tokens that must be cleared when triggered. Context will only be modified if
    /// at least this many tokens can be removed.
    pub clear_at_least: Nullable<BetaInputTokensClearAtLeast>,
    /// Whether to clear all tool inputs (bool) or specific tool inputs to clear (list)
    pub clear_tool_inputs: Nullable<BetaClearToolUses20250919EditClearToolInputs>,
    /// Tool names whose uses are preserved from clearing
    pub exclude_tools: Nullable<Vec<String>>,
    /// Number of tool uses to retain in the conversation
    pub keep: Option<BetaClearToolUses20250919EditKeep>,
    /// Condition that triggers the context management strategy
    pub trigger: Option<BetaClearToolUses20250919EditTrigger>,
    pub(crate) rest: Rest,
}

impl BetaClearToolUses20250919Edit {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Minimum number of tokens that must be cleared when triggered. Context will only be modified if
    /// at least this many tokens can be removed.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn clear_at_least(
        mut self,
        value: impl crate::IntoNullable<BetaInputTokensClearAtLeast>,
    ) -> Self {
        self.clear_at_least = value.into();
        self
    }

    /// Whether to clear all tool inputs (bool) or specific tool inputs to clear (list)
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn clear_tool_inputs(
        mut self,
        value: impl crate::IntoNullable<BetaClearToolUses20250919EditClearToolInputs>,
    ) -> Self {
        self.clear_tool_inputs = value.into();
        self
    }

    /// Tool names whose uses are preserved from clearing
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn exclude_tools(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.exclude_tools = value.into();
        self
    }

    /// Number of tool uses to retain in the conversation
    #[must_use]
    pub fn keep(
        mut self,
        value: impl crate::IntoOption<BetaClearToolUses20250919EditKeep>,
    ) -> Self {
        self.keep = value.into_option();
        self
    }

    /// Condition that triggers the context management strategy
    #[must_use]
    pub fn trigger(
        mut self,
        value: impl crate::IntoOption<BetaClearToolUses20250919EditTrigger>,
    ) -> Self {
        self.trigger = value.into_option();
        self
    }
}

/// Whether to clear all tool inputs (bool) or specific tool inputs to clear (list)
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaClearToolUses20250919EditClearToolInputs {
    /// A JSON boolean.
    Bool(bool),
    /// A JSON array.
    StringList(Vec<String>),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClearToolUses20250919EditClearToolInputs {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }
}

impl From<bool> for BetaClearToolUses20250919EditClearToolInputs {
    #[inline]
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<Vec<String>> for BetaClearToolUses20250919EditClearToolInputs {
    #[inline]
    fn from(value: Vec<String>) -> Self {
        Self::StringList(value)
    }
}

impl TryFrom<serde_json::Value> for BetaClearToolUses20250919EditClearToolInputs {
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

impl<T: Into<String>, const N: usize> From<[T; N]>
    for BetaClearToolUses20250919EditClearToolInputs
{
    fn from(values: [T; N]) -> Self {
        Self::StringList(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaClearToolUses20250919EditClearToolInputs>> From<T>
    for Nullable<BetaClearToolUses20250919EditClearToolInputs>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Number of tool uses to retain in the conversation
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaClearToolUses20250919EditKeep {
    /// `"type": "tool_uses"`
    #[wire("tool_uses")]
    ToolUses(BetaToolUsesKeep),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClearToolUses20250919EditKeep {
    /// Creates a value whose `type` field is `tool_uses`.
    #[must_use]
    #[inline]
    pub fn tool_uses(value: i64) -> Self {
        Self::ToolUses(BetaToolUsesKeep::new(value))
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
            Self::ToolUses(_) => "tool_uses",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaToolUsesKeep> for BetaClearToolUses20250919EditKeep {
    #[inline]
    fn from(value: BetaToolUsesKeep) -> Self {
        Self::ToolUses(value)
    }
}

impl TryFrom<serde_json::Value> for BetaClearToolUses20250919EditKeep {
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

crate::optional::values!(BetaClearToolUses20250919EditKeep);

/// Condition that triggers the context management strategy
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaClearToolUses20250919EditTrigger {
    /// `"type": "input_tokens"`
    #[wire("input_tokens")]
    InputTokens(BetaInputTokensTrigger),
    /// `"type": "tool_uses"`
    #[wire("tool_uses")]
    ToolUses(BetaToolUsesTrigger),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClearToolUses20250919EditTrigger {
    /// Creates a value whose `type` field is `input_tokens`.
    #[must_use]
    #[inline]
    pub fn input_tokens(value: i64) -> Self {
        Self::InputTokens(BetaInputTokensTrigger::new(value))
    }

    /// Creates a value whose `type` field is `tool_uses`.
    #[must_use]
    #[inline]
    pub fn tool_uses(value: i64) -> Self {
        Self::ToolUses(BetaToolUsesTrigger::new(value))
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
            Self::InputTokens(_) => "input_tokens",
            Self::ToolUses(_) => "tool_uses",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `value` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn value(&self) -> Option<i64> {
        match self {
            Self::InputTokens(value) => Some(value.value),
            Self::ToolUses(value) => Some(value.value),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["value"]),
        }
    }
}

impl From<BetaInputTokensTrigger> for BetaClearToolUses20250919EditTrigger {
    #[inline]
    fn from(value: BetaInputTokensTrigger) -> Self {
        Self::InputTokens(value)
    }
}

impl From<BetaToolUsesTrigger> for BetaClearToolUses20250919EditTrigger {
    #[inline]
    fn from(value: BetaToolUsesTrigger) -> Self {
        Self::ToolUses(value)
    }
}

impl TryFrom<serde_json::Value> for BetaClearToolUses20250919EditTrigger {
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

crate::optional::values!(BetaClearToolUses20250919EditTrigger);

/// Carried by the [`BetaContextManagementResponseAppliedEdit::ClearToolUses20250919`] variant.
///
/// On the wire: a JSON object with `"type": "clear_tool_uses_20250919"`.
///
/// [`BetaContextManagementResponseAppliedEdit::ClearToolUses20250919`]: variant@crate::types::beta::messages::BetaContextManagementResponseAppliedEdit::ClearToolUses20250919
#[derive(Clone, Object)]
#[wire(reply, tag = "clear_tool_uses_20250919")]
#[non_exhaustive]
pub struct BetaClearToolUses20250919EditResponse {
    /// Number of input tokens cleared by this edit.
    pub cleared_input_tokens: i64,
    /// Number of tool uses that were cleared.
    pub cleared_tool_uses: i64,
    pub(crate) rest: Rest,
}
