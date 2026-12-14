// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaManagedAgentsEventDelta::Content`] variant.
///
/// On the wire: a JSON object with `"type": "content_delta"`.
///
/// [`BetaManagedAgentsEventDelta::Content`]: variant@crate::types::beta::sessions::BetaManagedAgentsEventDelta::Content
#[derive(Clone, Object)]
#[wire(reply, tag = "content_delta")]
#[non_exhaustive]
pub struct BetaManagedAgentsDeltaContent {
    /// A partial element of the content array at index, typed like the element itself — the same shape
    /// the buffered agent.message carries in content.
    #[wire(lazy)]
    pub content: BetaManagedAgentsTextBlock,
    /// Which entry in the previewed event's content array this fragment lands in. Insert content as that
    /// entry when the index is new; append to the existing entry otherwise.
    pub index: Option<i64>,
    pub(crate) rest: Rest,
}

/// An incremental update to an event that is still being streamed. Deltas are best-effort and may stop
/// early; when the buffered event with id \== event_id is produced it carries the complete content. A
/// model request that ends early (an error or interrupt) produces no buffered event — its terminal span.model_request_end
/// closes the preview. Only sent on stream connections that opt in via event_deltas; never appears in
/// event history.
///
/// On the wire: a JSON object with `"type": "event_delta"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "event_delta")]
#[non_exhaustive]
pub struct BetaManagedAgentsDeltaEvent {
    /// One fragment of the previewed event. The delta type is named for the previewed event's field
    /// it streams into: agent.message events stream content_delta fragments, each a partial element
    /// of the content array.
    #[wire(lazy)]
    pub delta: BetaManagedAgentsEventDelta,
    /// The id of the event being previewed. Matches event.id on the corresponding event_start and the
    /// buffered event that reconciles the preview.
    pub event_id: String,
    pub(crate) rest: Rest,
}

/// The element type of the `event_deltas` parameter of [`EventStreamParams`] and [`beta::sessions::threads::events::EventStreamParams`].
///
/// [`EventStreamParams`]: crate::types::beta::sessions::events::EventStreamParams
/// [`beta::sessions::threads::events::EventStreamParams`]: crate::types::beta::sessions::threads::events::EventStreamParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsDeltaType {
    /// Wire value: `agent.message`.
    AgentMessage,
    /// Wire value: `agent.thinking`.
    AgentThinking,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsDeltaType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::AgentMessage => "agent.message",
            Self::AgentThinking => "agent.thinking",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["agent.message", "agent.thinking"]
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
            "agent.message" => Some(Self::AgentMessage),
            "agent.thinking" => Some(Self::AgentThinking),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsDeltaType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsDeltaType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsDeltaType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsDeltaType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsDeltaType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsDeltaType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
