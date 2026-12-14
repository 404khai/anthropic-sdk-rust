// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The `context_management` parameter of [`MessageCreateParams`] and [`MessageCountTokensParams`].
///
/// Also the type of the [`BatchCreateRequestParams::context_management`] field.
///
/// [`MessageCreateParams`]: crate::types::beta::messages::MessageCreateParams
/// [`MessageCountTokensParams`]: crate::types::beta::messages::MessageCountTokensParams
/// [`BatchCreateRequestParams::context_management`]: field@crate::types::beta::messages::batches::BatchCreateRequestParams::context_management
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaContextManagementConfig {
    /// List of context management edits to apply
    pub edits: Option<Vec<BetaContextManagementConfigEdit>>,
    pub(crate) rest: Rest,
}

impl BetaContextManagementConfig {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends to [`edits`](field@Self::edits).
    #[must_use]
    pub fn add_edit(mut self, value: impl Into<BetaContextManagementConfigEdit>) -> Self {
        self.edits.get_or_insert_default().push(value.into());
        self
    }

    /// List of context management edits to apply
    #[must_use]
    pub fn edits(
        mut self,
        value: impl crate::IntoOption<Vec<BetaContextManagementConfigEdit>>,
    ) -> Self {
        self.edits = value.into_option();
        self
    }
}

impl<T: Into<BetaContextManagementConfig>> From<T> for Nullable<BetaContextManagementConfig> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The element type of the [`BetaContextManagementConfig::edits`] field.
///
/// [`BetaContextManagementConfig::edits`]: field@crate::types::beta::messages::BetaContextManagementConfig::edits
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaContextManagementConfigEdit {
    /// `"type": "clear_tool_uses_20250919"`
    #[wire("clear_tool_uses_20250919")]
    ClearToolUses20250919(BetaClearToolUses20250919Edit),
    /// `"type": "clear_thinking_20251015"`
    #[wire("clear_thinking_20251015")]
    ClearThinking20251015(BetaClearThinking20251015Edit),
    /// Automatically compact older context when reaching the configured trigger threshold.
    ///
    /// `"type": "compact_20260112"`
    #[wire("compact_20260112")]
    Compact20260112(BetaCompact20260112Edit),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaContextManagementConfigEdit {
    /// Creates a value whose `type` field is `clear_tool_uses_20250919`.
    #[must_use]
    #[inline]
    pub fn clear_tool_uses_20250919() -> Self {
        Self::ClearToolUses20250919(BetaClearToolUses20250919Edit::new())
    }

    /// Creates a value whose `type` field is `clear_thinking_20251015`.
    #[must_use]
    #[inline]
    pub fn clear_thinking_20251015() -> Self {
        Self::ClearThinking20251015(BetaClearThinking20251015Edit::new())
    }

    /// Creates a value whose `type` field is `compact_20260112`.
    ///
    /// Automatically compact older context when reaching the configured trigger threshold.
    #[must_use]
    #[inline]
    pub fn compact_20260112() -> Self {
        Self::Compact20260112(BetaCompact20260112Edit::new())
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
            Self::ClearToolUses20250919(_) => "clear_tool_uses_20250919",
            Self::ClearThinking20251015(_) => "clear_thinking_20251015",
            Self::Compact20260112(_) => "compact_20260112",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaClearToolUses20250919Edit> for BetaContextManagementConfigEdit {
    #[inline]
    fn from(value: BetaClearToolUses20250919Edit) -> Self {
        Self::ClearToolUses20250919(value)
    }
}

impl From<BetaClearThinking20251015Edit> for BetaContextManagementConfigEdit {
    #[inline]
    fn from(value: BetaClearThinking20251015Edit) -> Self {
        Self::ClearThinking20251015(value)
    }
}

impl From<BetaCompact20260112Edit> for BetaContextManagementConfigEdit {
    #[inline]
    fn from(value: BetaCompact20260112Edit) -> Self {
        Self::Compact20260112(value)
    }
}

impl TryFrom<serde_json::Value> for BetaContextManagementConfigEdit {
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

/// The type of the [`BetaMessage::context_management`] and [`BetaMessageDeltaEvent::context_management`] fields.
///
/// [`BetaMessage::context_management`]: field@crate::types::beta::messages::BetaMessage::context_management
/// [`BetaMessageDeltaEvent::context_management`]: field@crate::types::beta::messages::BetaMessageDeltaEvent::context_management
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaContextManagementResponse {
    /// List of context management edits that were applied.
    #[wire(lazy)]
    pub applied_edits: Vec<BetaContextManagementResponseAppliedEdit>,
    pub(crate) rest: Rest,
}

/// The element type of the [`BetaContextManagementResponse::applied_edits`] field.
///
/// [`BetaContextManagementResponse::applied_edits`]: field@crate::types::beta::messages::BetaContextManagementResponse::applied_edits
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaContextManagementResponseAppliedEdit {
    /// `"type": "clear_tool_uses_20250919"`
    #[wire(
        "clear_tool_uses_20250919",
        getter_name = "as_clear_tool_uses_20250919"
    )]
    ClearToolUses20250919(BetaClearToolUses20250919EditResponse),
    /// `"type": "clear_thinking_20251015"`
    #[wire("clear_thinking_20251015", getter_name = "as_clear_thinking_20251015")]
    ClearThinking20251015(BetaClearThinking20251015EditResponse),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaContextManagementResponseAppliedEdit {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::ClearToolUses20250919(_) => "clear_tool_uses_20250919",
            Self::ClearThinking20251015(_) => "clear_thinking_20251015",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `cleared_input_tokens` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn cleared_input_tokens(&self) -> Option<i64> {
        match self {
            Self::ClearToolUses20250919(value) => Some(value.cleared_input_tokens),
            Self::ClearThinking20251015(value) => Some(value.cleared_input_tokens),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["cleared_input_tokens"])
            }
        }
    }
}

impl From<BetaClearToolUses20250919EditResponse> for BetaContextManagementResponseAppliedEdit {
    #[inline]
    fn from(value: BetaClearToolUses20250919EditResponse) -> Self {
        Self::ClearToolUses20250919(value)
    }
}

impl From<BetaClearThinking20251015EditResponse> for BetaContextManagementResponseAppliedEdit {
    #[inline]
    fn from(value: BetaClearThinking20251015EditResponse) -> Self {
        Self::ClearThinking20251015(value)
    }
}
