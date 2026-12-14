// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Resolved skill as returned in API responses.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSkill {
    /// A resolved Anthropic-managed skill.
    ///
    /// `"type": "anthropic"`
    #[wire("anthropic")]
    Anthropic(BetaManagedAgentsAnthropicSkill),
    /// A resolved user-created custom skill.
    ///
    /// `"type": "custom"`
    #[wire("custom")]
    Custom(BetaManagedAgentsCustomSkill),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSkill {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Anthropic(_) => "anthropic",
            Self::Custom(_) => "custom",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `skill_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn skill_id(&self) -> Option<&str> {
        match self {
            Self::Anthropic(value) => Some(value.skill_id.as_str()),
            Self::Custom(value) => Some(value.skill_id.as_str()),
            Self::Unknown(value) => value.as_json()["skill_id"].as_str(),
        }
    }

    /// Returns the variant's `version` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn version(&self) -> Option<&str> {
        match self {
            Self::Anthropic(value) => Some(value.version.as_str()),
            Self::Custom(value) => Some(value.version.as_str()),
            Self::Unknown(value) => value.as_json()["version"].as_str(),
        }
    }
}

impl From<BetaManagedAgentsAnthropicSkill> for BetaManagedAgentsSkill {
    #[inline]
    fn from(value: BetaManagedAgentsAnthropicSkill) -> Self {
        Self::Anthropic(value)
    }
}

impl From<BetaManagedAgentsCustomSkill> for BetaManagedAgentsSkill {
    #[inline]
    fn from(value: BetaManagedAgentsCustomSkill) -> Self {
        Self::Custom(value)
    }
}

/// Skill to load in the session container.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSkillParams {
    /// An Anthropic-managed skill.
    ///
    /// `"type": "anthropic"`
    #[wire("anthropic")]
    Anthropic(BetaManagedAgentsAnthropicSkillParams),
    /// A user-created custom skill.
    ///
    /// `"type": "custom"`
    #[wire("custom")]
    Custom(BetaManagedAgentsCustomSkillParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSkillParams {
    /// Creates a value whose `type` field is `anthropic`.
    ///
    /// An Anthropic-managed skill.
    #[must_use]
    pub fn anthropic(skill_id: impl Into<String>) -> Self {
        Self::Anthropic(BetaManagedAgentsAnthropicSkillParams::new(skill_id))
    }

    /// Creates a value whose `type` field is `custom`.
    ///
    /// A user-created custom skill.
    #[must_use]
    pub fn custom(skill_id: impl Into<String>) -> Self {
        Self::Custom(BetaManagedAgentsCustomSkillParams::new(skill_id))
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
            Self::Anthropic(_) => "anthropic",
            Self::Custom(_) => "custom",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `skill_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn skill_id(&self) -> Option<&str> {
        match self {
            Self::Anthropic(value) => Some(value.skill_id.as_str()),
            Self::Custom(value) => Some(value.skill_id.as_str()),
            Self::Unknown(value) => value.as_json()["skill_id"].as_str(),
        }
    }

    /// Returns the variant's `version` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn version(&self) -> Option<&str> {
        match self {
            Self::Anthropic(value) => value.version.as_deref().into_option(),
            Self::Custom(value) => value.version.as_deref().into_option(),
            Self::Unknown(value) => value.as_json()["version"].as_str(),
        }
    }
}

impl From<BetaManagedAgentsAnthropicSkillParams> for BetaManagedAgentsSkillParams {
    #[inline]
    fn from(value: BetaManagedAgentsAnthropicSkillParams) -> Self {
        Self::Anthropic(value)
    }
}

impl From<BetaManagedAgentsCustomSkillParams> for BetaManagedAgentsSkillParams {
    #[inline]
    fn from(value: BetaManagedAgentsCustomSkillParams) -> Self {
        Self::Custom(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsSkillParams {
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
