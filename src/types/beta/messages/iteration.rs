// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Per-iteration token usage breakdown.
///
/// Each entry represents one sampling iteration, with its own input/output token counts and cache statistics, discriminated by `type`. For `message` entries (model sampling iterations, such as the turns of a server-side tool use loop), this allows you to:
/// - Calculate the context window size from the last `message` entry
/// - Understand token accumulation across server-side tool use loops
///
/// A `compaction` entry reports the token usage of the compaction operation itself — the server-side
/// request that summarizes the context being closed — NOT the size of the context that was compacted
/// away, and its token counts can be much smaller than that closed context (for example, a compaction
/// that closes a ~200k-token context can report only a few thousand tokens). Do not derive the context
/// window size from a `compaction` entry, even when it is the last entry. A `compaction` entry's tokens
/// are not included in the top-level `usage` fields. When an input-token trigger is in effect (the default
/// — 150,000 tokens unless configured otherwise), each `compaction` entry closes a context that had
/// reached at least that threshold, though the context can exceed it by the final iteration's output
/// and tool results.
pub type BetaIterationsUsage = Vec<BetaIterationsUsageItem>;

/// The element type of [`BetaIterationsUsage`].
///
/// [`BetaIterationsUsage`]: crate::types::beta::messages::BetaIterationsUsage
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaIterationsUsageItem {
    /// Token usage for a sampling iteration.
    ///
    /// `"type": "message"`
    #[wire("message")]
    Message(BetaMessageIterationUsage),
    /// Token usage for a compaction iteration.
    ///
    /// `"type": "compaction"`
    #[wire("compaction")]
    Compaction(BetaCompactionIterationUsage),
    /// Token usage for an advisor sub-inference iteration.
    ///
    /// `"type": "advisor_message"`
    #[wire("advisor_message")]
    AdvisorMessage(BetaAdvisorMessageIterationUsage),
    /// Token usage for the fallback-model attempt of a server-side fallback request.
    ///
    /// `"type": "fallback_message"`
    #[wire("fallback_message")]
    FallbackMessage(BetaFallbackMessageIterationUsage),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaIterationsUsageItem {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Message(_) => "message",
            Self::Compaction(_) => "compaction",
            Self::AdvisorMessage(_) => "advisor_message",
            Self::FallbackMessage(_) => "fallback_message",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `cache_creation` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn cache_creation(&self) -> Option<Cow<'_, BetaCacheCreation>> {
        match self {
            Self::Message(value) => value.cache_creation.as_ref().map(Cow::Borrowed),
            Self::Compaction(value) => value.cache_creation.as_ref().map(Cow::Borrowed),
            Self::AdvisorMessage(value) => value.cache_creation.as_ref().map(Cow::Borrowed),
            Self::FallbackMessage(value) => value.cache_creation.as_ref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["cache_creation"]).map(Cow::Owned)
            }
        }
    }

    /// Returns the variant's `cache_creation_input_tokens` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn cache_creation_input_tokens(&self) -> Option<i64> {
        match self {
            Self::Message(value) => Some(value.cache_creation_input_tokens),
            Self::Compaction(value) => Some(value.cache_creation_input_tokens),
            Self::AdvisorMessage(value) => Some(value.cache_creation_input_tokens),
            Self::FallbackMessage(value) => Some(value.cache_creation_input_tokens),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["cache_creation_input_tokens"])
            }
        }
    }

    /// Returns the variant's `cache_read_input_tokens` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn cache_read_input_tokens(&self) -> Option<i64> {
        match self {
            Self::Message(value) => Some(value.cache_read_input_tokens),
            Self::Compaction(value) => Some(value.cache_read_input_tokens),
            Self::AdvisorMessage(value) => Some(value.cache_read_input_tokens),
            Self::FallbackMessage(value) => Some(value.cache_read_input_tokens),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["cache_read_input_tokens"])
            }
        }
    }

    /// Returns the variant's `input_tokens` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn input_tokens(&self) -> Option<i64> {
        match self {
            Self::Message(value) => Some(value.input_tokens),
            Self::Compaction(value) => Some(value.input_tokens),
            Self::AdvisorMessage(value) => Some(value.input_tokens),
            Self::FallbackMessage(value) => Some(value.input_tokens),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["input_tokens"]),
        }
    }

    /// Returns the variant's `model` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn model(&self) -> Option<Cow<'_, Model>> {
        match self {
            Self::Message(value) => value.model.as_ref().map(Cow::Borrowed),
            Self::AdvisorMessage(value) => Some(Cow::Borrowed(&value.model)),
            Self::FallbackMessage(value) => Some(Cow::Borrowed(&value.model)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["model"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `output_tokens` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn output_tokens(&self) -> Option<i64> {
        match self {
            Self::Message(value) => Some(value.output_tokens),
            Self::Compaction(value) => Some(value.output_tokens),
            Self::AdvisorMessage(value) => Some(value.output_tokens),
            Self::FallbackMessage(value) => Some(value.output_tokens),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["output_tokens"]),
        }
    }
}

impl From<BetaMessageIterationUsage> for BetaIterationsUsageItem {
    #[inline]
    fn from(value: BetaMessageIterationUsage) -> Self {
        Self::Message(value)
    }
}

impl From<BetaCompactionIterationUsage> for BetaIterationsUsageItem {
    #[inline]
    fn from(value: BetaCompactionIterationUsage) -> Self {
        Self::Compaction(value)
    }
}

impl From<BetaAdvisorMessageIterationUsage> for BetaIterationsUsageItem {
    #[inline]
    fn from(value: BetaAdvisorMessageIterationUsage) -> Self {
        Self::AdvisorMessage(value)
    }
}

impl From<BetaFallbackMessageIterationUsage> for BetaIterationsUsageItem {
    #[inline]
    fn from(value: BetaFallbackMessageIterationUsage) -> Self {
        Self::FallbackMessage(value)
    }
}
