// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The type of the [`BetaMessage::stop_details`] and [`BetaMessageDeltaEventDelta::stop_details`] fields.
///
/// [`BetaMessage::stop_details`]: field@crate::types::beta::messages::BetaMessage::stop_details
/// [`BetaMessageDeltaEventDelta::stop_details`]: field@crate::types::beta::messages::BetaMessageDeltaEventDelta::stop_details
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaStopDetails {
    /// Structured information about a refusal.
    ///
    /// `"type": "refusal"`
    #[wire("refusal")]
    Refusal(BetaRefusalStopDetails),
    /// The server paused the turn. The caller continues it by sending the request again with the response's
    /// content at the end of `messages` in an `assistant` message. That request also sends the token,
    /// or disables `resumption`.
    ///
    /// `"type": "pause_turn"`
    #[wire("pause_turn")]
    PauseTurn(BetaPauseStopDetails),
    /// The response reached `max_tokens`.
    ///
    /// `"type": "max_tokens"`
    #[wire("max_tokens")]
    MaxTokens(BetaMaxTokensStopDetails),
    /// The response reached the server timeout.
    ///
    /// `"type": "server_timeout"`
    #[wire("server_timeout")]
    ServerTimeout(BetaServerTimeoutStopDetails),
    /// The model reached a natural stopping point.
    ///
    /// `"type": "end_turn"`
    #[wire("end_turn")]
    EndTurn(BetaEndTurnStopDetails),
    /// The model called one or more tools.
    ///
    /// `"type": "tool_use"`
    #[wire("tool_use")]
    ToolUse(BetaToolUseStopDetails),
    /// The model wrote a stop sequence.
    ///
    /// `"type": "stop_sequence"`
    #[wire("stop_sequence")]
    StopSequence(BetaStopSequenceStopDetails),
    /// The server compacted the conversation.
    ///
    /// `"type": "compaction"`
    #[wire("compaction")]
    Compaction(BetaCompactionStopDetails),
    /// The turn filled the model's context window.
    ///
    /// `"type": "model_context_window_exceeded"`
    #[wire("model_context_window_exceeded")]
    ModelContextWindowExceeded(BetaModelContextWindowExceededStopDetails),
    /// The model's output didn't match your schema.
    ///
    /// `"type": "schema_enforcement_failed"`
    #[wire("schema_enforcement_failed")]
    SchemaEnforcementFailed(BetaSchemaEnforcementFailedStopDetails),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaStopDetails {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Refusal(_) => "refusal",
            Self::PauseTurn(_) => "pause_turn",
            Self::MaxTokens(_) => "max_tokens",
            Self::ServerTimeout(_) => "server_timeout",
            Self::EndTurn(_) => "end_turn",
            Self::ToolUse(_) => "tool_use",
            Self::StopSequence(_) => "stop_sequence",
            Self::Compaction(_) => "compaction",
            Self::ModelContextWindowExceeded(_) => "model_context_window_exceeded",
            Self::SchemaEnforcementFailed(_) => "schema_enforcement_failed",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `resumption` field, or `None` if there is none or the field has a different type.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn resumption(&self) -> Option<Cow<'_, BetaStopDetailsResumption>> {
        match self {
            Self::PauseTurn(value) => Some(Cow::Borrowed(&value.resumption)),
            Self::MaxTokens(value) => Some(Cow::Borrowed(&value.resumption)),
            Self::ServerTimeout(value) => Some(Cow::Borrowed(&value.resumption)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["resumption"]).map(Cow::Owned)
            }
            _ => None,
        }
    }
}

impl From<BetaRefusalStopDetails> for BetaStopDetails {
    #[inline]
    fn from(value: BetaRefusalStopDetails) -> Self {
        Self::Refusal(value)
    }
}

impl From<BetaPauseStopDetails> for BetaStopDetails {
    #[inline]
    fn from(value: BetaPauseStopDetails) -> Self {
        Self::PauseTurn(value)
    }
}

impl From<BetaMaxTokensStopDetails> for BetaStopDetails {
    #[inline]
    fn from(value: BetaMaxTokensStopDetails) -> Self {
        Self::MaxTokens(value)
    }
}

impl From<BetaServerTimeoutStopDetails> for BetaStopDetails {
    #[inline]
    fn from(value: BetaServerTimeoutStopDetails) -> Self {
        Self::ServerTimeout(value)
    }
}

impl From<BetaEndTurnStopDetails> for BetaStopDetails {
    #[inline]
    fn from(value: BetaEndTurnStopDetails) -> Self {
        Self::EndTurn(value)
    }
}

impl From<BetaToolUseStopDetails> for BetaStopDetails {
    #[inline]
    fn from(value: BetaToolUseStopDetails) -> Self {
        Self::ToolUse(value)
    }
}

impl From<BetaStopSequenceStopDetails> for BetaStopDetails {
    #[inline]
    fn from(value: BetaStopSequenceStopDetails) -> Self {
        Self::StopSequence(value)
    }
}

impl From<BetaCompactionStopDetails> for BetaStopDetails {
    #[inline]
    fn from(value: BetaCompactionStopDetails) -> Self {
        Self::Compaction(value)
    }
}

impl From<BetaModelContextWindowExceededStopDetails> for BetaStopDetails {
    #[inline]
    fn from(value: BetaModelContextWindowExceededStopDetails) -> Self {
        Self::ModelContextWindowExceeded(value)
    }
}

impl From<BetaSchemaEnforcementFailedStopDetails> for BetaStopDetails {
    #[inline]
    fn from(value: BetaSchemaEnforcementFailedStopDetails) -> Self {
        Self::SchemaEnforcementFailed(value)
    }
}

/// The type of the [`BetaPauseStopDetails::resumption`], [`BetaMaxTokensStopDetails::resumption`], and
/// [`BetaServerTimeoutStopDetails::resumption`] fields.
///
/// [`BetaPauseStopDetails::resumption`]: field@crate::types::beta::messages::BetaPauseStopDetails::resumption
/// [`BetaMaxTokensStopDetails::resumption`]: field@crate::types::beta::messages::BetaMaxTokensStopDetails::resumption
/// [`BetaServerTimeoutStopDetails::resumption`]: field@crate::types::beta::messages::BetaServerTimeoutStopDetails::resumption
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaStopDetailsResumption {
    /// This stop has a token.
    ///
    /// `"type": "available"`
    #[wire("available")]
    Available(BetaResumptionAvailable),
    /// This stop has no token.
    ///
    /// `"type": "unavailable"`
    #[wire("unavailable")]
    Unavailable(BetaResumptionUnavailable),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaStopDetailsResumption {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Available(_) => "available",
            Self::Unavailable(_) => "unavailable",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaResumptionAvailable> for BetaStopDetailsResumption {
    #[inline]
    fn from(value: BetaResumptionAvailable) -> Self {
        Self::Available(value)
    }
}

impl From<BetaResumptionUnavailable> for BetaStopDetailsResumption {
    #[inline]
    fn from(value: BetaResumptionUnavailable) -> Self {
        Self::Unavailable(value)
    }
}

/// The type of the [`BetaMessage::stop_reason`] and [`BetaMessageDeltaEventDelta::stop_reason`] fields.
///
/// [`BetaMessage::stop_reason`]: field@crate::types::beta::messages::BetaMessage::stop_reason
/// [`BetaMessageDeltaEventDelta::stop_reason`]: field@crate::types::beta::messages::BetaMessageDeltaEventDelta::stop_reason
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaStopReason {
    /// The model reached a natural stopping point.
    ///
    /// Wire value: `end_turn`.
    EndTurn,
    /// The response reached your `max_tokens` limit or the model's maximum.
    ///
    /// Wire value: `max_tokens`.
    MaxTokens,
    /// The model generated one of your `stop_sequences`.
    ///
    /// Wire value: `stop_sequence`.
    StopSequence,
    /// The model called one or more tools.
    ///
    /// Wire value: `tool_use`.
    ToolUse,
    /// The API paused a long-running turn. To continue, send the response back as-is in another request.
    ///
    /// Wire value: `pause_turn`.
    PauseTurn,
    /// Wire value: `server_timeout`.
    ServerTimeout,
    /// Wire value: `compaction`.
    Compaction,
    /// Streaming classifiers intervened to handle a possible policy violation.
    ///
    /// Wire value: `refusal`.
    Refusal,
    /// The model reached its context window limit.
    ///
    /// Wire value: `model_context_window_exceeded`.
    ModelContextWindowExceeded,
    /// The model's output didn't match the schema of your output format or strict tool. Discard the
    /// response, and don't run its tool calls.
    ///
    /// Wire value: `schema_enforcement_failed`.
    SchemaEnforcementFailed,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaStopReason {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::EndTurn => "end_turn",
            Self::MaxTokens => "max_tokens",
            Self::StopSequence => "stop_sequence",
            Self::ToolUse => "tool_use",
            Self::PauseTurn => "pause_turn",
            Self::ServerTimeout => "server_timeout",
            Self::Compaction => "compaction",
            Self::Refusal => "refusal",
            Self::ModelContextWindowExceeded => "model_context_window_exceeded",
            Self::SchemaEnforcementFailed => "schema_enforcement_failed",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "end_turn",
            "max_tokens",
            "stop_sequence",
            "tool_use",
            "pause_turn",
            "server_timeout",
            "compaction",
            "refusal",
            "model_context_window_exceeded",
            "schema_enforcement_failed",
        ]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "end_turn" => Some(Self::EndTurn),
            "max_tokens" => Some(Self::MaxTokens),
            "stop_sequence" => Some(Self::StopSequence),
            "tool_use" => Some(Self::ToolUse),
            "pause_turn" => Some(Self::PauseTurn),
            "server_timeout" => Some(Self::ServerTimeout),
            "compaction" => Some(Self::Compaction),
            "refusal" => Some(Self::Refusal),
            "model_context_window_exceeded" => Some(Self::ModelContextWindowExceeded),
            "schema_enforcement_failed" => Some(Self::SchemaEnforcementFailed),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaStopReason {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaStopReason {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaStopReason {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaStopReason {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaStopReason {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaStopReason {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The model wrote a stop sequence.
///
/// On the wire: a JSON object with `"type": "stop_sequence"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "stop_sequence")]
#[non_exhaustive]
pub struct BetaStopSequenceStopDetails {
    pub(crate) rest: Rest,
}
