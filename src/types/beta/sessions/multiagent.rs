// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Resolved multiagent orchestration configuration as returned in API responses.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMultiagent {
    /// Resolved coordinator topology with a concrete agent roster.
    ///
    /// `"type": "coordinator"`
    #[wire("coordinator")]
    Coordinator(BetaManagedAgentsMultiagentCoordinator),
    /// Resolved multiagent configuration with three members, each enabled or disabled on its own.
    ///
    /// `"type": "multiagent_20261001"`
    #[wire("multiagent_20261001", getter_name = "as_multiagent_20261001")]
    Multiagent20261001(BetaManagedAgentsMultiagent20261001),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMultiagent {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Coordinator(_) => "coordinator",
            Self::Multiagent20261001(_) => "multiagent_20261001",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsMultiagentCoordinator> for BetaManagedAgentsMultiagent {
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentCoordinator) -> Self {
        Self::Coordinator(value)
    }
}

impl From<BetaManagedAgentsMultiagent20261001> for BetaManagedAgentsMultiagent {
    #[inline]
    fn from(value: BetaManagedAgentsMultiagent20261001) -> Self {
        Self::Multiagent20261001(value)
    }
}

/// Multiagent orchestration configuration.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMultiagentParams {
    /// Recommendation: use `multiagent_20261001` instead of `coordinator`. A coordinator topology: the
    /// session's primary thread orchestrates work by spawning session threads, each running an agent
    /// drawn from the `agents` roster.
    ///
    /// `"type": "coordinator"`
    #[wire("coordinator")]
    Coordinator(BetaManagedAgentsMultiagentCoordinatorParams),
    /// Multiagent configuration with three members, each enabled or disabled on its own. On an update,
    /// if the agent's stored `multiagent` also has type `multiagent_20261001`, this configuration is
    /// merged into the stored one, level by level, instead of replacing it. A key that the update omits
    /// keeps its stored value. A key sent as null takes its default, on create as well, so `"workflows": null`
    /// enables workflows. An object sent with a `type` other than the stored one replaces the stored
    /// object, and the keys that it omits take their defaults. A `predefined_agents` list that is sent
    /// replaces the stored list. Every object that is sent needs its `type`, and an enabled `advisor`
    /// needs its `model`. Other validation applies to the merged result.
    ///
    /// `"type": "multiagent_20261001"`
    #[wire("multiagent_20261001")]
    Multiagent20261001(BetaManagedAgentsMultiagent20261001Params),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMultiagentParams {
    /// Creates a value whose `type` field is `coordinator`.
    ///
    /// Recommendation: use `multiagent_20261001` instead of `coordinator`. A coordinator topology: the
    /// session's primary thread orchestrates work by spawning session threads, each running an agent
    /// drawn from the `agents` roster.
    #[must_use]
    pub fn coordinator(
        agents: impl IntoIterator<Item = impl Into<BetaManagedAgentsMultiagentRosterEntryParams>>,
    ) -> Self {
        Self::Coordinator(BetaManagedAgentsMultiagentCoordinatorParams::new(agents))
    }

    /// Creates a value whose `type` field is `multiagent_20261001`.
    ///
    /// Multiagent configuration with three members, each enabled or disabled on its own. On an update,
    /// if the agent's stored `multiagent` also has type `multiagent_20261001`, this configuration is
    /// merged into the stored one, level by level, instead of replacing it. A key that the update omits
    /// keeps its stored value. A key sent as null takes its default, on create as well, so `"workflows": null`
    /// enables workflows. An object sent with a `type` other than the stored one replaces the stored
    /// object, and the keys that it omits take their defaults. A `predefined_agents` list that is sent
    /// replaces the stored list. Every object that is sent needs its `type`, and an enabled `advisor`
    /// needs its `model`. Other validation applies to the merged result.
    #[must_use]
    #[inline]
    pub fn multiagent_20261001() -> Self {
        Self::Multiagent20261001(BetaManagedAgentsMultiagent20261001Params::new())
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
            Self::Coordinator(_) => "coordinator",
            Self::Multiagent20261001(_) => "multiagent_20261001",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsMultiagentCoordinatorParams> for BetaManagedAgentsMultiagentParams {
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentCoordinatorParams) -> Self {
        Self::Coordinator(value)
    }
}

impl From<BetaManagedAgentsMultiagent20261001Params> for BetaManagedAgentsMultiagentParams {
    #[inline]
    fn from(value: BetaManagedAgentsMultiagent20261001Params) -> Self {
        Self::Multiagent20261001(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsMultiagentParams {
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

impl<T: Into<BetaManagedAgentsMultiagentParams>> From<T>
    for Nullable<BetaManagedAgentsMultiagentParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// An entry in a multiagent roster: an agent ID string, a versioned agent reference, or `self`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaManagedAgentsMultiagentRosterEntryParams {
    /// A JSON string.
    String(String),
    /// Specification for an Agent. Provide a specific `version` or use the short-form `agent="agent_id"`
    /// for the most recent version
    Agent(BetaManagedAgentsAgentParams),
    /// Sentinel roster entry meaning "the agent that owns this configuration". Resolved server-side
    /// to a concrete agent reference.
    Self_(BetaManagedAgentsMultiagentSelfParams),
    /// Platform advisor roster entry: a model the session's primary thread may consult mid-turn. At
    /// most one per roster; the entry occupies the roster name `anthropic.advisor`.
    Advisor(BetaManagedAgentsAdvisorParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMultiagentRosterEntryParams {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant, or `""` if it has none (for example, if the value is not
    /// a JSON object). For `Unknown`, returns the `type` field of the JSON.
    #[must_use]
    #[inline]
    pub fn kind(&self) -> &str {
        match self {
            Self::String(_) => "",
            Self::Agent(_) => "agent",
            Self::Self_(_) => "self",
            Self::Advisor(_) => "advisor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<String> for BetaManagedAgentsMultiagentRosterEntryParams {
    #[inline]
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for BetaManagedAgentsMultiagentRosterEntryParams {
    #[inline]
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}

impl From<&String> for BetaManagedAgentsMultiagentRosterEntryParams {
    #[inline]
    fn from(value: &String) -> Self {
        Self::String(value.into())
    }
}

impl From<BetaManagedAgentsAgentParams> for BetaManagedAgentsMultiagentRosterEntryParams {
    #[inline]
    fn from(value: BetaManagedAgentsAgentParams) -> Self {
        Self::Agent(value)
    }
}

impl From<BetaManagedAgentsMultiagentSelfParams> for BetaManagedAgentsMultiagentRosterEntryParams {
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentSelfParams) -> Self {
        Self::Self_(value)
    }
}

impl From<BetaManagedAgentsAdvisorParams> for BetaManagedAgentsMultiagentRosterEntryParams {
    #[inline]
    fn from(value: BetaManagedAgentsAdvisorParams) -> Self {
        Self::Advisor(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsMultiagentRosterEntryParams {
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
