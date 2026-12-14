// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The type of the [`BetaMessage::usage`] field.
///
/// [`BetaMessage::usage`]: field@crate::types::beta::messages::BetaMessage::usage
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaUsage {
    /// Breakdown of cached tokens by TTL
    #[wire(required, lazy)]
    pub cache_creation: Option<BetaCacheCreation>,
    /// The number of input tokens used to create the cache entry.
    #[wire(required)]
    pub cache_creation_input_tokens: Option<i64>,
    /// The number of input tokens read from the cache.
    #[wire(required)]
    pub cache_read_input_tokens: Option<i64>,
    /// Outcome of the `fallback_credit_token` presented on this request.
    ///
    /// Present on every response to a non-batch request that carried a `fallback_credit_token`, in either
    /// redemption mode; absent otherwise (batch items accept and ignore the token and carry no outcome object).
    #[wire(required, lazy)]
    pub fallback_credit: Option<BetaFallbackCreditUsage>,
    /// The geographic region where inference was performed for this request.
    #[wire(required)]
    pub inference_geo: Option<String>,
    /// The number of input tokens which were used.
    pub input_tokens: i64,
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
    /// window size from a `compaction` entry, even when it is the last entry. A `compaction` entry's
    /// tokens are not included in the top-level `usage` fields. When an input-token trigger is in effect
    /// (the default — 150,000 tokens unless configured otherwise), each `compaction` entry closes a context
    /// that had reached at least that threshold, though the context can exceed it by the final iteration's
    /// output and tool results.
    #[wire(required, getter(Option<Vec<Unvalidated<BetaIterationsUsageItem>>>))]
    pub iterations: Option<BetaIterationsUsage>,
    /// The number of output tokens which were used.
    pub output_tokens: i64,
    /// Breakdown of output tokens by category.
    ///
    /// `output_tokens` remains the inclusive, authoritative total used for billing. This object provides
    /// a read-only decomposition for observability — for example, how many of the billed output tokens
    /// were spent on internal reasoning that may have been summarized before being returned to you.
    #[wire(required, lazy)]
    pub output_tokens_details: Option<BetaOutputTokensDetails>,
    /// The number of server tool requests.
    #[wire(required, lazy)]
    pub server_tool_use: Option<BetaServerToolUsage>,
    /// If the request used the priority, standard, or batch tier.
    #[wire(required)]
    pub service_tier: Option<BetaUsageServiceTier>,
    /// The inference speed mode used for this request.
    #[wire(required)]
    pub speed: Option<BetaSpeed>,
    pub(crate) rest: Rest,
}

/// If the request used the priority, standard, or batch tier.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaUsageServiceTier {
    /// Wire value: `standard`.
    Standard,
    /// Wire value: `priority`.
    Priority,
    /// Wire value: `batch`.
    Batch,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaUsageServiceTier {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Standard => "standard",
            Self::Priority => "priority",
            Self::Batch => "batch",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["standard", "priority", "batch"]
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
            "standard" => Some(Self::Standard),
            "priority" => Some(Self::Priority),
            "batch" => Some(Self::Batch),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaUsageServiceTier {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaUsageServiceTier {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaUsageServiceTier {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaUsageServiceTier {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaUsageServiceTier {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaUsageServiceTier {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
