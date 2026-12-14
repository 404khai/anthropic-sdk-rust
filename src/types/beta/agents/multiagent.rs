// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Whether the session's primary thread can consult an advisor model.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMultiagentAdvisor {
    /// The session's primary thread can consult `model` mid-turn.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaManagedAgentsMultiagentAdvisorEnabled),
    /// The agent has no advisor.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaManagedAgentsMultiagentAdvisorDisabled),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMultiagentAdvisor {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsMultiagentAdvisorEnabled> for BetaManagedAgentsMultiagentAdvisor {
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentAdvisorEnabled) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaManagedAgentsMultiagentAdvisorDisabled> for BetaManagedAgentsMultiagentAdvisor {
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentAdvisorDisabled) -> Self {
        Self::Disabled(value)
    }
}

/// The agent has no advisor.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "disabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentAdvisorDisabled {
    pub(crate) rest: Rest,
}

/// The agent has no advisor.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "disabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentAdvisorDisabledParams {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMultiagentAdvisorDisabledParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The session's primary thread can consult `model` mid-turn.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "enabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentAdvisorEnabled {
    /// The advisor model id.
    pub model: String,
    pub(crate) rest: Rest,
}

/// The session's primary thread can consult `model` mid-turn.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Object)]
#[wire(request, tag = "enabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentAdvisorEnabledParams {
    /// A Claude model id. The model must be permitted as an advisor for this agent's model.
    pub model: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMultiagentAdvisorEnabledParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(model: impl Into<String>) -> Self {
        Self {
            model: model.into(),
            rest: Rest::NONE,
        }
    }
}

/// Whether the session's primary thread can consult an advisor model.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMultiagentAdvisorParams {
    /// The session's primary thread can consult `model` mid-turn.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaManagedAgentsMultiagentAdvisorEnabledParams),
    /// The agent has no advisor.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaManagedAgentsMultiagentAdvisorDisabledParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMultiagentAdvisorParams {
    /// Creates a value whose `type` field is `enabled`.
    ///
    /// The session's primary thread can consult `model` mid-turn.
    #[must_use]
    pub fn enabled(model: impl Into<String>) -> Self {
        Self::Enabled(BetaManagedAgentsMultiagentAdvisorEnabledParams::new(model))
    }

    /// Creates a value whose `type` field is `disabled`.
    ///
    /// The agent has no advisor.
    #[must_use]
    #[inline]
    pub fn disabled() -> Self {
        Self::Disabled(BetaManagedAgentsMultiagentAdvisorDisabledParams::new())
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
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsMultiagentAdvisorEnabledParams>
    for BetaManagedAgentsMultiagentAdvisorParams
{
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentAdvisorEnabledParams) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaManagedAgentsMultiagentAdvisorDisabledParams>
    for BetaManagedAgentsMultiagentAdvisorParams
{
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentAdvisorDisabledParams) -> Self {
        Self::Disabled(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsMultiagentAdvisorParams {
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

impl<T: Into<BetaManagedAgentsMultiagentAdvisorParams>> From<T>
    for Nullable<BetaManagedAgentsMultiagentAdvisorParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Resolved coordinator topology with a concrete agent roster.
///
/// On the wire: a JSON object with `"type": "coordinator"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "coordinator")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentCoordinator {
    /// Agents the coordinator may spawn as session threads, each resolved to a specific version.
    #[wire(lazy)]
    pub agents: Vec<BetaManagedAgentsMultiagentRosterEntry>,
    pub(crate) rest: Rest,
}

/// Recommendation: use `multiagent_20261001` instead of `coordinator`. A coordinator topology: the session's
/// primary thread orchestrates work by spawning session threads, each running an agent drawn from the
/// `agents` roster.
///
/// On the wire: a JSON object with `"type": "coordinator"`.
#[derive(Clone, Object)]
#[wire(request, tag = "coordinator")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentCoordinatorParams {
    /// Agents the coordinator may spawn as session threads. 1–20 entries. Each entry is an agent ID
    /// string, a versioned `{"type":"agent","id","version"}` reference, or `{"type":"self"}` to allow
    /// recursive self-invocation. Entries must reference distinct agents (after resolving `self` and
    /// string forms); at most one `self`. Referenced agents must exist, must not be archived, and must
    /// not themselves have `multiagent` set (depth limit 1).
    pub agents: Vec<BetaManagedAgentsMultiagentRosterEntryParams>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMultiagentCoordinatorParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        agents: impl IntoIterator<Item = impl Into<BetaManagedAgentsMultiagentRosterEntryParams>>,
    ) -> Self {
        Self {
            agents: agents.into_iter().map(Into::into).collect(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`agents`](field@Self::agents).
    #[must_use]
    pub fn add_agent(
        mut self,
        value: impl Into<BetaManagedAgentsMultiagentRosterEntryParams>,
    ) -> Self {
        self.agents.push(value.into());
        self
    }
}

/// Whether the agent can define inline agents. The agent defines an inline agent itself, in a workflow
/// run's plan or when it spawns a session thread, and the inline agent is not saved.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMultiagentInlineAgents {
    /// The agent can define inline agents.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaManagedAgentsMultiagentInlineAgentsEnabled),
    /// The agent cannot define inline agents.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaManagedAgentsMultiagentInlineAgentsDisabled),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMultiagentInlineAgents {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsMultiagentInlineAgentsEnabled>
    for BetaManagedAgentsMultiagentInlineAgents
{
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentInlineAgentsEnabled) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaManagedAgentsMultiagentInlineAgentsDisabled>
    for BetaManagedAgentsMultiagentInlineAgents
{
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentInlineAgentsDisabled) -> Self {
        Self::Disabled(value)
    }
}

/// The agent cannot define inline agents.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "disabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentInlineAgentsDisabled {
    pub(crate) rest: Rest,
}

/// The agent cannot define inline agents.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "disabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentInlineAgentsDisabledParams {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMultiagentInlineAgentsDisabledParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The agent can define inline agents.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "enabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentInlineAgentsEnabled {
    pub(crate) rest: Rest,
}

/// The agent can define inline agents.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "enabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentInlineAgentsEnabledParams {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMultiagentInlineAgentsEnabledParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Whether the agent can define inline agents. The agent defines an inline agent itself, in a workflow
/// run's plan or when it spawns a session thread, and the inline agent is not saved.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMultiagentInlineAgentsParams {
    /// The agent can define inline agents.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaManagedAgentsMultiagentInlineAgentsEnabledParams),
    /// The agent cannot define inline agents.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaManagedAgentsMultiagentInlineAgentsDisabledParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMultiagentInlineAgentsParams {
    /// Creates a value whose `type` field is `enabled`.
    ///
    /// The agent can define inline agents.
    #[must_use]
    #[inline]
    pub fn enabled() -> Self {
        Self::Enabled(BetaManagedAgentsMultiagentInlineAgentsEnabledParams::new())
    }

    /// Creates a value whose `type` field is `disabled`.
    ///
    /// The agent cannot define inline agents.
    #[must_use]
    #[inline]
    pub fn disabled() -> Self {
        Self::Disabled(BetaManagedAgentsMultiagentInlineAgentsDisabledParams::new())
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
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsMultiagentInlineAgentsEnabledParams>
    for BetaManagedAgentsMultiagentInlineAgentsParams
{
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentInlineAgentsEnabledParams) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaManagedAgentsMultiagentInlineAgentsDisabledParams>
    for BetaManagedAgentsMultiagentInlineAgentsParams
{
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentInlineAgentsDisabledParams) -> Self {
        Self::Disabled(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsMultiagentInlineAgentsParams {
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

impl<T: Into<BetaManagedAgentsMultiagentInlineAgentsParams>> From<T>
    for Nullable<BetaManagedAgentsMultiagentInlineAgentsParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// One agent in a `predefined_agents` list. It is an agent ID string, an `agent` reference with an optional
/// `version`, or `self` for the agent that owns this configuration.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaManagedAgentsMultiagentPredefinedAgentParams {
    /// A JSON string.
    String(String),
    /// Specification for an Agent. Provide a specific `version` or use the short-form `agent="agent_id"`
    /// for the most recent version
    Agent(BetaManagedAgentsAgentParams),
    /// Sentinel roster entry meaning "the agent that owns this configuration". Resolved server-side
    /// to a concrete agent reference.
    Self_(BetaManagedAgentsMultiagentSelfParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMultiagentPredefinedAgentParams {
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
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<String> for BetaManagedAgentsMultiagentPredefinedAgentParams {
    #[inline]
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for BetaManagedAgentsMultiagentPredefinedAgentParams {
    #[inline]
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}

impl From<&String> for BetaManagedAgentsMultiagentPredefinedAgentParams {
    #[inline]
    fn from(value: &String) -> Self {
        Self::String(value.into())
    }
}

impl From<BetaManagedAgentsAgentParams> for BetaManagedAgentsMultiagentPredefinedAgentParams {
    #[inline]
    fn from(value: BetaManagedAgentsAgentParams) -> Self {
        Self::Agent(value)
    }
}

impl From<BetaManagedAgentsMultiagentSelfParams>
    for BetaManagedAgentsMultiagentPredefinedAgentParams
{
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentSelfParams) -> Self {
        Self::Self_(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsMultiagentPredefinedAgentParams {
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

/// A resolved multiagent roster entry.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMultiagentRosterEntry {
    /// A resolved agent reference with a concrete version.
    ///
    /// `"type": "agent"`
    #[wire("agent")]
    Agent(BetaManagedAgentsAgentReference),
    /// Platform advisor roster entry: a model the session's primary thread may consult mid-turn.
    ///
    /// `"type": "advisor"`
    #[wire("advisor")]
    Advisor(BetaManagedAgentsAdvisor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMultiagentRosterEntry {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Agent(_) => "agent",
            Self::Advisor(_) => "advisor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsAgentReference> for BetaManagedAgentsMultiagentRosterEntry {
    #[inline]
    fn from(value: BetaManagedAgentsAgentReference) -> Self {
        Self::Agent(value)
    }
}

impl From<BetaManagedAgentsAdvisor> for BetaManagedAgentsMultiagentRosterEntry {
    #[inline]
    fn from(value: BetaManagedAgentsAdvisor) -> Self {
        Self::Advisor(value)
    }
}

/// Sentinel roster entry meaning "the agent that owns this configuration". Resolved server-side to a
/// concrete agent reference.
///
/// On the wire: a JSON object with `"type": "self"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "self")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentSelfParams {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMultiagentSelfParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Whether the agent can spawn session threads.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMultiagentSubagents {
    /// The agent can spawn session threads.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaManagedAgentsMultiagentSubagentsEnabled),
    /// The agent cannot spawn session threads.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaManagedAgentsMultiagentSubagentsDisabled),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMultiagentSubagents {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsMultiagentSubagentsEnabled> for BetaManagedAgentsMultiagentSubagents {
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentSubagentsEnabled) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaManagedAgentsMultiagentSubagentsDisabled> for BetaManagedAgentsMultiagentSubagents {
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentSubagentsDisabled) -> Self {
        Self::Disabled(value)
    }
}

/// The agent cannot spawn session threads.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "disabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentSubagentsDisabled {
    pub(crate) rest: Rest,
}

/// The agent cannot spawn session threads.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "disabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentSubagentsDisabledParams {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMultiagentSubagentsDisabledParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The agent can spawn session threads.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "enabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentSubagentsEnabled {
    /// Whether the agent can define inline agents, which are not saved, when it spawns session threads.
    #[wire(lazy)]
    pub inline_agents: BetaManagedAgentsMultiagentInlineAgents,
    /// Predefined agents, which are saved agents that this agent can spawn as session threads, each resolved
    /// to a specific version.
    #[wire(lazy)]
    pub predefined_agents: Vec<BetaManagedAgentsAgentReference>,
    pub(crate) rest: Rest,
}

/// The agent can spawn session threads. Each thread runs a predefined agent, which is a saved agent in
/// `predefined_agents`, or an inline agent, which the agent defines when it spawns the thread and which
/// is not saved. If `inline_agents` is disabled, `predefined_agents` must name at least one agent.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "enabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentSubagentsEnabledParams {
    /// Whether the agent can define inline agents when it spawns session threads. Defaults to enabled.
    pub inline_agents: Nullable<BetaManagedAgentsMultiagentInlineAgentsParams>,
    /// Predefined agents that this agent can spawn as session threads. At most 20\. Defaults to null.
    /// Null and an empty list both mean no predefined agents. This list is separate from `workflows.predefined_agents`,
    /// and an agent in one list is not added to the other.
    pub predefined_agents: Nullable<Vec<BetaManagedAgentsMultiagentPredefinedAgentParams>>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMultiagentSubagentsEnabledParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends to [`predefined_agents`](field@Self::predefined_agents).
    #[must_use]
    pub fn add_predefined_agent(
        mut self,
        value: impl Into<BetaManagedAgentsMultiagentPredefinedAgentParams>,
    ) -> Self {
        self.predefined_agents
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Whether the agent can define inline agents when it spawns session threads. Defaults to enabled.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn inline_agents(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMultiagentInlineAgentsParams>,
    ) -> Self {
        self.inline_agents = value.into();
        self
    }

    /// Predefined agents that this agent can spawn as session threads. At most 20\. Defaults to null.
    /// Null and an empty list both mean no predefined agents. This list is separate from `workflows.predefined_agents`,
    /// and an agent in one list is not added to the other.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn predefined_agents(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsMultiagentPredefinedAgentParams>>,
    ) -> Self {
        self.predefined_agents = value.into();
        self
    }
}

/// Whether the agent can spawn session threads.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMultiagentSubagentsParams {
    /// The agent can spawn session threads. Each thread runs a predefined agent, which is a saved agent
    /// in `predefined_agents`, or an inline agent, which the agent defines when it spawns the thread
    /// and which is not saved. If `inline_agents` is disabled, `predefined_agents` must name at least
    /// one agent.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaManagedAgentsMultiagentSubagentsEnabledParams),
    /// The agent cannot spawn session threads.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaManagedAgentsMultiagentSubagentsDisabledParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMultiagentSubagentsParams {
    /// Creates a value whose `type` field is `enabled`.
    ///
    /// The agent can spawn session threads. Each thread runs a predefined agent, which is a saved agent
    /// in `predefined_agents`, or an inline agent, which the agent defines when it spawns the thread
    /// and which is not saved. If `inline_agents` is disabled, `predefined_agents` must name at least
    /// one agent.
    #[must_use]
    #[inline]
    pub fn enabled() -> Self {
        Self::Enabled(BetaManagedAgentsMultiagentSubagentsEnabledParams::new())
    }

    /// Creates a value whose `type` field is `disabled`.
    ///
    /// The agent cannot spawn session threads.
    #[must_use]
    #[inline]
    pub fn disabled() -> Self {
        Self::Disabled(BetaManagedAgentsMultiagentSubagentsDisabledParams::new())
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
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsMultiagentSubagentsEnabledParams>
    for BetaManagedAgentsMultiagentSubagentsParams
{
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentSubagentsEnabledParams) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaManagedAgentsMultiagentSubagentsDisabledParams>
    for BetaManagedAgentsMultiagentSubagentsParams
{
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentSubagentsDisabledParams) -> Self {
        Self::Disabled(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsMultiagentSubagentsParams {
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

impl<T: Into<BetaManagedAgentsMultiagentSubagentsParams>> From<T>
    for Nullable<BetaManagedAgentsMultiagentSubagentsParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Whether the agent can start workflow runs.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMultiagentWorkflows {
    /// The agent can start workflow runs.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaManagedAgentsMultiagentWorkflowsEnabled),
    /// The agent cannot start workflow runs.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaManagedAgentsMultiagentWorkflowsDisabled),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMultiagentWorkflows {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsMultiagentWorkflowsEnabled> for BetaManagedAgentsMultiagentWorkflows {
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentWorkflowsEnabled) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaManagedAgentsMultiagentWorkflowsDisabled> for BetaManagedAgentsMultiagentWorkflows {
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentWorkflowsDisabled) -> Self {
        Self::Disabled(value)
    }
}

/// The agent cannot start workflow runs.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "disabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentWorkflowsDisabled {
    pub(crate) rest: Rest,
}

/// The agent cannot start workflow runs.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "disabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentWorkflowsDisabledParams {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMultiagentWorkflowsDisabledParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The agent can start workflow runs.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "enabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentWorkflowsEnabled {
    /// Whether a run's plan can define inline agents, which are not saved.
    #[wire(lazy)]
    pub inline_agents: BetaManagedAgentsMultiagentInlineAgents,
    /// Predefined agents, which are saved agents that a run's plan can use, each resolved to a specific version.
    #[wire(lazy)]
    pub predefined_agents: Vec<BetaManagedAgentsAgentReference>,
    pub(crate) rest: Rest,
}

/// The agent can start workflow runs. Each run follows a plan, a program that the agent writes. A plan
/// can use predefined agents, which are the saved agents in `predefined_agents`, and inline agents, which
/// it defines itself and which are not saved. If `inline_agents` is disabled, `predefined_agents` must
/// name at least one agent.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "enabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagentWorkflowsEnabledParams {
    /// Whether a run's plan can define inline agents. Defaults to enabled.
    pub inline_agents: Nullable<BetaManagedAgentsMultiagentInlineAgentsParams>,
    /// Predefined agents that a run's plan can use. At most 20\. Defaults to null. Null and an empty
    /// list both mean no predefined agents. This list is separate from `subagents.predefined_agents`,
    /// and an agent in one list is not added to the other.
    pub predefined_agents: Nullable<Vec<BetaManagedAgentsMultiagentPredefinedAgentParams>>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMultiagentWorkflowsEnabledParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends to [`predefined_agents`](field@Self::predefined_agents).
    #[must_use]
    pub fn add_predefined_agent(
        mut self,
        value: impl Into<BetaManagedAgentsMultiagentPredefinedAgentParams>,
    ) -> Self {
        self.predefined_agents
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Whether a run's plan can define inline agents. Defaults to enabled.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn inline_agents(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMultiagentInlineAgentsParams>,
    ) -> Self {
        self.inline_agents = value.into();
        self
    }

    /// Predefined agents that a run's plan can use. At most 20\. Defaults to null. Null and an empty
    /// list both mean no predefined agents. This list is separate from `subagents.predefined_agents`,
    /// and an agent in one list is not added to the other.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn predefined_agents(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsMultiagentPredefinedAgentParams>>,
    ) -> Self {
        self.predefined_agents = value.into();
        self
    }
}

/// Whether the agent can start workflow runs.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMultiagentWorkflowsParams {
    /// The agent can start workflow runs. Each run follows a plan, a program that the agent writes. A
    /// plan can use predefined agents, which are the saved agents in `predefined_agents`, and inline
    /// agents, which it defines itself and which are not saved. If `inline_agents` is disabled, `predefined_agents`
    /// must name at least one agent.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaManagedAgentsMultiagentWorkflowsEnabledParams),
    /// The agent cannot start workflow runs.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaManagedAgentsMultiagentWorkflowsDisabledParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMultiagentWorkflowsParams {
    /// Creates a value whose `type` field is `enabled`.
    ///
    /// The agent can start workflow runs. Each run follows a plan, a program that the agent writes. A
    /// plan can use predefined agents, which are the saved agents in `predefined_agents`, and inline
    /// agents, which it defines itself and which are not saved. If `inline_agents` is disabled, `predefined_agents`
    /// must name at least one agent.
    #[must_use]
    #[inline]
    pub fn enabled() -> Self {
        Self::Enabled(BetaManagedAgentsMultiagentWorkflowsEnabledParams::new())
    }

    /// Creates a value whose `type` field is `disabled`.
    ///
    /// The agent cannot start workflow runs.
    #[must_use]
    #[inline]
    pub fn disabled() -> Self {
        Self::Disabled(BetaManagedAgentsMultiagentWorkflowsDisabledParams::new())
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
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsMultiagentWorkflowsEnabledParams>
    for BetaManagedAgentsMultiagentWorkflowsParams
{
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentWorkflowsEnabledParams) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaManagedAgentsMultiagentWorkflowsDisabledParams>
    for BetaManagedAgentsMultiagentWorkflowsParams
{
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentWorkflowsDisabledParams) -> Self {
        Self::Disabled(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsMultiagentWorkflowsParams {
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

impl<T: Into<BetaManagedAgentsMultiagentWorkflowsParams>> From<T>
    for Nullable<BetaManagedAgentsMultiagentWorkflowsParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}
