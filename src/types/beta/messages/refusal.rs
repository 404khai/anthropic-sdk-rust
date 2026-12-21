// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The policy category that triggered a refusal.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaRefusalCategory {
    /// The request could enable cyber harm, such as malware or exploit development. Benign cybersecurity
    /// work can also trigger this category.
    ///
    /// Wire value: `cyber`.
    Cyber,
    /// The request could enable biological harm, such as dangerous lab methods. Beneficial life sciences
    /// work can also trigger this category.
    ///
    /// Wire value: `bio`.
    Bio,
    /// The request may involve work that could speed up frontier AI development. Adjacent AI research
    /// work can also trigger this category.
    ///
    /// Wire value: `frontier_llm`.
    FrontierLlm,
    /// The request asks the model to reproduce its internal reasoning in the response text. To get reasoning
    /// in a structured form instead, use [adaptive thinking](https://platform.claude.com/docs/en/build-with-claude/adaptive-thinking).
    ///
    /// Wire value: `reasoning_extraction`.
    ReasoningExtraction,
    /// The request could be related to an area that was determined as harmful. Benign work might sometimes
    /// trigger this category.
    ///
    /// Wire value: `general_harms`.
    GeneralHarms,
    /// The request could help with research aimed at breaking widely used cryptography deployed in real-world
    /// systems, including legacy or deprecated schemes, or at solving the math problems that this cryptography
    /// relies on. Benign math and cybersecurity work can also trigger this category.
    ///
    /// Wire value: `cryptanalysis`.
    Cryptanalysis,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaRefusalCategory {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Cyber => "cyber",
            Self::Bio => "bio",
            Self::FrontierLlm => "frontier_llm",
            Self::ReasoningExtraction => "reasoning_extraction",
            Self::GeneralHarms => "general_harms",
            Self::Cryptanalysis => "cryptanalysis",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "cyber",
            "bio",
            "frontier_llm",
            "reasoning_extraction",
            "general_harms",
            "cryptanalysis",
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
            "cyber" => Some(Self::Cyber),
            "bio" => Some(Self::Bio),
            "frontier_llm" => Some(Self::FrontierLlm),
            "reasoning_extraction" => Some(Self::ReasoningExtraction),
            "general_harms" => Some(Self::GeneralHarms),
            "cryptanalysis" => Some(Self::Cryptanalysis),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaRefusalCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaRefusalCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaRefusalCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaRefusalCategory {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaRefusalCategory {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaRefusalCategory {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Structured information about a refusal.
///
/// On the wire: a JSON object with `"type": "refusal"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "refusal")]
#[non_exhaustive]
pub struct BetaRefusalStopDetails {
    /// The policy category that triggered the refusal.
    ///
    /// `null` when the refusal doesn't map to a named category.
    #[wire(required)]
    pub category: Option<BetaRefusalCategory>,
    /// Human-readable explanation of the refusal.
    ///
    /// This text is not guaranteed to be stable. `null` when no explanation is available for the category.
    #[wire(required)]
    pub explanation: Option<String>,
    /// Opaque code that refunds the cache-miss cost when retrying this refused request on the fallback
    /// model. Pass it as `fallback_credit_token` on the retry request. Expires 5 minutes after the refusal.
    ///
    /// The retry is sent either with the same request body (`system`, `messages`, `tools`, and other
    /// render-shaping fields), or with the same body plus one appended `assistant` message whose content
    /// is the partial text (with any trailing whitespace stripped from the final text block) and paired
    /// server-tool blocks from this refusal — which also authorizes that appended turn as an assistant-prefill
    /// continuation on models that otherwise disallow prefill. A token minted mid-server-tool-loop whose
    /// partial content was continuable may only be redeemed the second way — if a same-body retry is
    /// rejected with a 400 saying the token must be redeemed by continuing the partial response, retry
    /// the second way instead. Either way: same workspace, same platform; a mismatch is a 400\. Resending
    /// a token for an already-warm prefix is permitted but yields no additional credit.
    ///
    /// `null` when the refused model isn't eligible for a fallback credit.
    #[wire(required, secret)]
    pub fallback_credit_token: Option<String>,
    /// Whether the accompanying `fallback_credit_token` may be redeemed with the appended-assistant
    /// retry form. Only set when `fallback_credit_token` is present.
    ///
    /// `true`: retry by resending the same request body plus one appended `assistant` message whose
    /// content is this response's `content` with any trailing whitespace stripped from the final text
    /// block and unpaired `tool_use` blocks omitted (the same appended-turn shape described on `fallback_credit_token`),
    /// with the token attached. `false`: retry by resending the original request body unchanged, with
    /// the token attached — the appended-assistant form is not available for this refusal (no continuable
    /// partial content, or the request uses `output_format` or a `tool_choice` that forces tool use).
    /// One exception: when the request used `output_format` or a forced `tool_choice` and the refusal
    /// arrived after server tools (including MCP connector tools) had already executed, the token may
    /// not be redeemable by either retry form; if the exact-body retry is then rejected with a 400 saying
    /// the token must be redeemed by continuing the partial response, discard the token and retry without it.
    ///
    /// Advisory: if an appended-assistant retry is rejected with a 400 despite `true`, fall back to resending
    /// the original request body with the token.
    #[wire(required)]
    pub fallback_has_prefill_claim: Option<bool>,
    /// The server's suggested retry target for this refusal. Populated when a fallback attempt could
    /// not be made (the fallback model's rate limit was exhausted, or it was overloaded); names the
    /// fallback model the caller can retry directly. Null otherwise.
    #[wire(required)]
    pub recommended_model: Option<String>,
    /// Whether another model can take over the turn with a token. `null` when the request does not enable
    /// `resumption`. When it is set, `fallback_credit_token` and `fallback_has_prefill_claim` are `null`.
    #[wire(required, lazy)]
    pub resumption: Option<BetaRefusalStopDetailsResumption>,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaRefusalStopDetails::resumption`] field.
///
/// [`BetaRefusalStopDetails::resumption`]: field@crate::types::beta::messages::BetaRefusalStopDetails::resumption
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaRefusalStopDetailsResumption {
    /// This refusal has a token for another model.
    ///
    /// `"type": "available_on_other_model"`
    #[wire("available_on_other_model")]
    AvailableOnOtherModel(BetaResumptionAvailableOnOtherModel),
    /// This stop has no token.
    ///
    /// `"type": "unavailable"`
    #[wire("unavailable")]
    Unavailable(BetaResumptionUnavailable),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaRefusalStopDetailsResumption {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::AvailableOnOtherModel(_) => "available_on_other_model",
            Self::Unavailable(_) => "unavailable",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaResumptionAvailableOnOtherModel> for BetaRefusalStopDetailsResumption {
    #[inline]
    fn from(value: BetaResumptionAvailableOnOtherModel) -> Self {
        Self::AvailableOnOtherModel(value)
    }
}

impl From<BetaResumptionUnavailable> for BetaRefusalStopDetailsResumption {
    #[inline]
    fn from(value: BetaResumptionUnavailable) -> Self {
        Self::Unavailable(value)
    }
}
