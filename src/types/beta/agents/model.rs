// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The model that will power your agent.
///
/// See [models](https://docs.anthropic.com/en/docs/models-overview) for additional details and options.
///
/// Any string converts into this type, so you can send values that are newer than this version of the SDK.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsModel {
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
    /// Fastest model for high-volume, real-time tasks
    ///
    /// Wire value: `claude-haiku-5-5`.
    ClaudeHaiku5_5,
    /// Efficient model for coding and agents
    ///
    /// Wire value: `claude-sonnet-5-5`.
    ClaudeSonnet5_5,
    /// Powerful intelligence for coding, knowledge work, and long-running agents
    ///
    /// Wire value: `claude-opus-5-5`.
    ClaudeOpus5_5,
    /// Frontier intelligence for ambitious tasks across coding, scientific discovery, and enterprise workflows
    ///
    /// Wire value: `claude-fable-5-1`.
    ClaudeFable5_1,
    /// Efficient model for coding and agents
    ///
    /// Wire value: `claude-sonnet-5`.
    ClaudeSonnet5,
    /// Next generation of intelligence for the hardest knowledge work and coding problems
    ///
    /// Wire value: `claude-fable-5`.
    ClaudeFable5,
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
        note = "Will reach end-of-life on January 22, 2027. Please migrate to `BetaManagedAgentsModel::ClaudeOpus5_5`. Visit <https://docs.anthropic.com/en/docs/resources/model-deprecations> for more information."
    )]
    ClaudeOpus4_5,
    /// Powerful intelligence for long-running agents and coding
    ///
    /// Wire value: `claude-opus-4-5-20251101`.
    #[deprecated(
        note = "Will reach end-of-life on January 22, 2027. Please migrate to `BetaManagedAgentsModel::ClaudeOpus5_5`. Visit <https://docs.anthropic.com/en/docs/resources/model-deprecations> for more information."
    )]
    ClaudeOpus4_5_20251101,
    /// A value that this type does not list. Make one with `from`. In a `match`, use `_`
    /// instead of `Other`, because a later version may add a variant for the value.
    Other(OtherValue),
}

impl BetaManagedAgentsModel {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ClaudeOpus5_6 => "claude-opus-5-6",
            Self::ClaudeSonnet5_6 => "claude-sonnet-5-6",
            Self::ClaudeFable5_2 => "claude-fable-5-2",
            Self::ClaudeHaiku5_5 => "claude-haiku-5-5",
            Self::ClaudeSonnet5_5 => "claude-sonnet-5-5",
            Self::ClaudeOpus5_5 => "claude-opus-5-5",
            Self::ClaudeFable5_1 => "claude-fable-5-1",
            Self::ClaudeSonnet5 => "claude-sonnet-5",
            Self::ClaudeFable5 => "claude-fable-5",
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
            "claude-haiku-5-5",
            "claude-sonnet-5-5",
            "claude-opus-5-5",
            "claude-fable-5-1",
            "claude-sonnet-5",
            "claude-fable-5",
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
            "claude-haiku-5-5" => Some(Self::ClaudeHaiku5_5),
            "claude-sonnet-5-5" => Some(Self::ClaudeSonnet5_5),
            "claude-opus-5-5" => Some(Self::ClaudeOpus5_5),
            "claude-fable-5-1" => Some(Self::ClaudeFable5_1),
            "claude-sonnet-5" => Some(Self::ClaudeSonnet5),
            "claude-fable-5" => Some(Self::ClaudeFable5),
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

impl From<&str> for BetaManagedAgentsModel {
    #[inline]
    fn from(text: &str) -> Self {
        Self::known(text)
            .unwrap_or_else(|| Self::Other(OtherValue(UnknownValue::new(text.to_owned()))))
    }
}

impl From<String> for BetaManagedAgentsModel {
    #[inline]
    fn from(text: String) -> Self {
        Self::known(&text).unwrap_or_else(|| Self::Other(OtherValue(UnknownValue::new(text))))
    }
}

impl From<&String> for BetaManagedAgentsModel {
    #[inline]
    fn from(text: &String) -> Self {
        text.as_str().into()
    }
}

impl From<&Self> for BetaManagedAgentsModel {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsModel {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsModel {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Model identifier and configuration.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsModelConfig {
    /// The model that will power your agent.
    ///
    /// See [models](https://docs.anthropic.com/en/docs/models-overview) for additional details and options.
    pub id: BetaManagedAgentsModel,
    /// How hard Claude works on each inference call. One of `low`, `medium`, `high`, `xhigh`, `max`.
    /// Always present; resolved to the per-model default at save time when not supplied.
    #[wire(lazy)]
    pub effort: Option<BetaManagedAgentsEffort>,
    /// Geographic region for model inference. When unset, requests fall through to the workspace's default_inference_geo.
    pub inference_geo: Option<String>,
    /// Inference speed mode. `fast` provides significantly faster output token generation at premium
    /// pricing. Defaults to `standard`. Not all models support `fast`; invalid combinations are rejected
    /// at create time.
    pub speed: Option<BetaManagedAgentsSpeed>,
    pub(crate) rest: Rest,
}

/// An object that defines additional configuration control over model use
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaManagedAgentsModelConfigParams {
    /// The model that will power your agent.
    ///
    /// See [models](https://docs.anthropic.com/en/docs/models-overview) for additional details and options.
    pub id: BetaManagedAgentsModel,
    /// How hard Claude works on each inference call. Accepts a bare level string (`"high"`) or `{"type": "high"}`.
    /// On create, omitting it resolves the per-model default; on update, omitting it leaves the stored
    /// value unchanged.
    pub effort: Nullable<BetaManagedAgentsEffortParams>,
    /// Geographic region for model inference. When unset, requests fall through to the workspace's default_inference_geo.
    /// On update, `model` is whole-object replacement — omitting inference_geo clears it.
    pub inference_geo: Nullable<String>,
    /// Inference speed mode. `fast` provides significantly faster output token generation at premium
    /// pricing. Defaults to `standard`. Not all models support `fast`; invalid combinations are rejected
    /// at create time.
    pub speed: Nullable<BetaManagedAgentsSpeed>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsModelConfigParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<BetaManagedAgentsModel>) -> Self {
        Self {
            id: id.into(),
            effort: Nullable::Unset,
            inference_geo: Nullable::Unset,
            speed: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// How hard Claude works on each inference call. Accepts a bare level string (`"high"`) or `{"type": "high"}`.
    /// On create, omitting it resolves the per-model default; on update, omitting it leaves the stored
    /// value unchanged.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn effort(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsEffortParams>,
    ) -> Self {
        self.effort = value.into();
        self
    }

    /// Geographic region for model inference. When unset, requests fall through to the workspace's default_inference_geo.
    /// On update, `model` is whole-object replacement — omitting inference_geo clears it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn inference_geo(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.inference_geo = value.into();
        self
    }

    /// Inference speed mode. `fast` provides significantly faster output token generation at premium
    /// pricing. Defaults to `standard`. Not all models support `fast`; invalid combinations are rejected
    /// at create time.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn speed(mut self, value: impl crate::IntoNullable<BetaManagedAgentsSpeed>) -> Self {
        self.speed = value.into();
        self
    }
}

/// The `model` parameter of [`AgentCreateParams`] and [`AgentUpdateParams`].
///
/// Also the type of the [`BetaManagedAgentsAgentWithOverridesParams::model`] field.
///
/// [`AgentCreateParams`]: crate::types::beta::agents::AgentCreateParams
/// [`AgentUpdateParams`]: crate::types::beta::agents::AgentUpdateParams
/// [`BetaManagedAgentsAgentWithOverridesParams::model`]: field@crate::types::beta::sessions::BetaManagedAgentsAgentWithOverridesParams::model
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaManagedAgentsModelParams {
    /// The model that will power your agent.
    Model(BetaManagedAgentsModel),
    /// An object that defines additional configuration control over model use
    Config(BetaManagedAgentsModelConfigParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsModelParams {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }
}

impl From<String> for BetaManagedAgentsModelParams {
    #[inline]
    fn from(value: String) -> Self {
        Self::Model(value.into())
    }
}

impl From<&str> for BetaManagedAgentsModelParams {
    #[inline]
    fn from(value: &str) -> Self {
        Self::Model(value.into())
    }
}

impl From<&String> for BetaManagedAgentsModelParams {
    #[inline]
    fn from(value: &String) -> Self {
        Self::Model(value.into())
    }
}

impl From<BetaManagedAgentsModel> for BetaManagedAgentsModelParams {
    #[inline]
    fn from(value: BetaManagedAgentsModel) -> Self {
        Self::Model(value)
    }
}

impl From<BetaManagedAgentsModelConfigParams> for BetaManagedAgentsModelParams {
    #[inline]
    fn from(value: BetaManagedAgentsModelConfigParams) -> Self {
        Self::Config(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsModelParams {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

crate::optional::values!(BetaManagedAgentsModelParams);
