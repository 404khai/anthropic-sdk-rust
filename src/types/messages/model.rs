// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The model that will complete your prompt.
///
/// See [models](https://docs.anthropic.com/en/docs/models-overview) for additional details and options.
///
/// Any string converts into this type, so you can send values that are newer than this version of the SDK.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum Model {
    /// Powerful intelligence for coding, knowledge work, and long-running agents
    ///
    /// Wire value: `claude-opus-5-6`.
    ClaudeOpus5_6,
    /// Efficient model for coding and agents
    ///
    /// Wire value: `claude-sonnet-5-6`.
    ClaudeSonnet5_6,
    /// Built for the most ambitious work in coding, enterprise workflows, and the sciences
    ///
    /// Wire value: `claude-fable-5-2`.
    ClaudeFable5_2,
    /// Built for the most demanding cybersecurity and life sciences research, available through verification programs
    ///
    /// Wire value: `claude-mythos-5-2`.
    ClaudeMythos5_2,
    /// Fastest model for high-volume, real-time tasks
    ///
    /// Wire value: `claude-haiku-5-5`.
    ClaudeHaiku5_5,
    /// Efficient model for coding and agents
    ///
    /// Wire value: `claude-sonnet-5-5`.
    ClaudeSonnet5_5,
    /// Frontier intelligence for ambitious tasks across coding, scientific discovery, and enterprise workflows
    ///
    /// Wire value: `claude-fable-5-1`.
    ClaudeFable5_1,
    /// Powerful intelligence for coding, knowledge work, and long-running agents
    ///
    /// Wire value: `claude-opus-5-5`.
    ClaudeOpus5_5,
    /// Our most capable model for cybersecurity and biology research, available through trusted access programs
    ///
    /// Wire value: `claude-mythos-5-1`.
    ClaudeMythos5_1,
    /// Efficient model for coding and agents
    ///
    /// Wire value: `claude-sonnet-5`.
    ClaudeSonnet5,
    /// Next generation of intelligence for the hardest knowledge work and coding problems
    ///
    /// Wire value: `claude-fable-5`.
    ClaudeFable5,
    /// Most capable model for cybersecurity and biology research
    ///
    /// Wire value: `claude-mythos-5`.
    ClaudeMythos5,
    /// Powerful intelligence for long-running agents and coding
    ///
    /// Wire value: `claude-opus-5`.
    ClaudeOpus5,
    /// Powerful intelligence for long-running agents and coding
    ///
    /// Wire value: `claude-opus-4-8`.
    ClaudeOpus4_8,
    /// Powerful intelligence for long-running agents and coding
    ///
    /// Wire value: `claude-opus-4-7`.
    ClaudeOpus4_7,
    /// Powerful intelligence for long-running agents and coding
    ///
    /// Wire value: `claude-opus-4-6`.
    ClaudeOpus4_6,
    /// Best combination of speed and intelligence
    ///
    /// Wire value: `claude-sonnet-4-6`.
    ClaudeSonnet4_6,
    /// Wire value: `claude-haiku-4-5`.
    ClaudeHaiku4_5,
    /// Wire value: `claude-haiku-4-5-20251001`.
    ClaudeHaiku4_5_20251001,
    /// Powerful intelligence for long-running agents and coding
    ///
    /// Wire value: `claude-opus-4-5`.
    #[deprecated(
        note = "Will reach end-of-life on January 22, 2027. Please migrate to `Model::ClaudeOpus5_5`. Visit <https://docs.anthropic.com/en/docs/resources/model-deprecations> for more information."
    )]
    ClaudeOpus4_5,
    /// Powerful intelligence for long-running agents and coding
    ///
    /// Wire value: `claude-opus-4-5-20251101`.
    #[deprecated(
        note = "Will reach end-of-life on January 22, 2027. Please migrate to `Model::ClaudeOpus5_5`. Visit <https://docs.anthropic.com/en/docs/resources/model-deprecations> for more information."
    )]
    ClaudeOpus4_5_20251101,
    /// A value that this type does not list. Make one with `from`. In a `match`, use `_`
    /// instead of `Other`, because a later version may add a variant for the value.
    Other(OtherValue),
}

impl Model {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ClaudeOpus5_6 => "claude-opus-5-6",
            Self::ClaudeSonnet5_6 => "claude-sonnet-5-6",
            Self::ClaudeFable5_2 => "claude-fable-5-2",
            Self::ClaudeMythos5_2 => "claude-mythos-5-2",
            Self::ClaudeHaiku5_5 => "claude-haiku-5-5",
            Self::ClaudeSonnet5_5 => "claude-sonnet-5-5",
            Self::ClaudeFable5_1 => "claude-fable-5-1",
            Self::ClaudeOpus5_5 => "claude-opus-5-5",
            Self::ClaudeMythos5_1 => "claude-mythos-5-1",
            Self::ClaudeSonnet5 => "claude-sonnet-5",
            Self::ClaudeFable5 => "claude-fable-5",
            Self::ClaudeMythos5 => "claude-mythos-5",
            Self::ClaudeOpus5 => "claude-opus-5",
            Self::ClaudeOpus4_8 => "claude-opus-4-8",
            Self::ClaudeOpus4_7 => "claude-opus-4-7",
            Self::ClaudeOpus4_6 => "claude-opus-4-6",
            Self::ClaudeSonnet4_6 => "claude-sonnet-4-6",
            Self::ClaudeHaiku4_5 => "claude-haiku-4-5",
            Self::ClaudeHaiku4_5_20251001 => "claude-haiku-4-5-20251001",
            Self::ClaudeOpus4_5 => "claude-opus-4-5",
            Self::ClaudeOpus4_5_20251101 => "claude-opus-4-5-20251101",
            Self::Other(value) => value.0.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "claude-opus-5-6",
            "claude-sonnet-5-6",
            "claude-fable-5-2",
            "claude-mythos-5-2",
            "claude-haiku-5-5",
            "claude-sonnet-5-5",
            "claude-fable-5-1",
            "claude-opus-5-5",
            "claude-mythos-5-1",
            "claude-sonnet-5",
            "claude-fable-5",
            "claude-mythos-5",
            "claude-opus-5",
            "claude-opus-4-8",
            "claude-opus-4-7",
            "claude-opus-4-6",
            "claude-sonnet-4-6",
            "claude-haiku-4-5",
            "claude-haiku-4-5-20251001",
            "claude-opus-4-5",
            "claude-opus-4-5-20251101",
        ]
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "claude-opus-5-6" => Some(Self::ClaudeOpus5_6),
            "claude-sonnet-5-6" => Some(Self::ClaudeSonnet5_6),
            "claude-fable-5-2" => Some(Self::ClaudeFable5_2),
            "claude-mythos-5-2" => Some(Self::ClaudeMythos5_2),
            "claude-haiku-5-5" => Some(Self::ClaudeHaiku5_5),
            "claude-sonnet-5-5" => Some(Self::ClaudeSonnet5_5),
            "claude-fable-5-1" => Some(Self::ClaudeFable5_1),
            "claude-opus-5-5" => Some(Self::ClaudeOpus5_5),
            "claude-mythos-5-1" => Some(Self::ClaudeMythos5_1),
            "claude-sonnet-5" => Some(Self::ClaudeSonnet5),
            "claude-fable-5" => Some(Self::ClaudeFable5),
            "claude-mythos-5" => Some(Self::ClaudeMythos5),
            "claude-opus-5" => Some(Self::ClaudeOpus5),
            "claude-opus-4-8" => Some(Self::ClaudeOpus4_8),
            "claude-opus-4-7" => Some(Self::ClaudeOpus4_7),
            "claude-opus-4-6" => Some(Self::ClaudeOpus4_6),
            "claude-sonnet-4-6" => Some(Self::ClaudeSonnet4_6),
            "claude-haiku-4-5" => Some(Self::ClaudeHaiku4_5),
            "claude-haiku-4-5-20251001" => Some(Self::ClaudeHaiku4_5_20251001),
            "claude-opus-4-5" => Some(Self::ClaudeOpus4_5),
            "claude-opus-4-5-20251101" => Some(Self::ClaudeOpus4_5_20251101),
            _ => None,
        }
    }
}

impl From<&str> for Model {
    #[inline]
    fn from(text: &str) -> Self {
        Self::known(text)
            .unwrap_or_else(|| Self::Other(OtherValue(UnknownValue::new(text.to_owned()))))
    }
}

impl From<String> for Model {
    #[inline]
    fn from(text: String) -> Self {
        Self::known(&text).unwrap_or_else(|| Self::Other(OtherValue(UnknownValue::new(text))))
    }
}

impl From<&String> for Model {
    #[inline]
    fn from(text: &String) -> Self {
        text.as_str().into()
    }
}

impl From<&Self> for Model {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for Model {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for Model {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
