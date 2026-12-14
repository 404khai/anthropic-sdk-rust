// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The policy category that triggered a refusal.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum RefusalCategory {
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
    /// The request could assist the development of competing AI models, which is restricted under [Anthropic's
    /// commercial terms](https://www.anthropic.com/legal/commercial-terms). Benign machine learning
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

impl RefusalCategory {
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

impl TryFrom<&str> for RefusalCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for RefusalCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for RefusalCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for RefusalCategory {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for RefusalCategory {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for RefusalCategory {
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
pub struct RefusalStopDetails {
    /// The policy category that triggered the refusal.
    ///
    /// `null` when the refusal doesn't map to a named category.
    #[wire(required)]
    pub category: Option<RefusalCategory>,
    /// Human-readable explanation of the refusal.
    ///
    /// This text is not guaranteed to be stable. `null` when no explanation is available for the category.
    #[wire(required)]
    pub explanation: Option<String>,
    pub(crate) rest: Rest,
}
