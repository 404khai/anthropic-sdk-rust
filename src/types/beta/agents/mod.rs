// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    borrow::{Borrow, Cow},
    collections::BTreeMap,
    marker::PhantomData,
};

use serde_json::{Map, Value};
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        OtherValue, UnknownValue, UnknownVariant,
        beta::{
            AnthropicBeta,
            sessions::{
                BetaManagedAgentsAgentParams, BetaManagedAgentsMultiagent,
                BetaManagedAgentsMultiagentParams, BetaManagedAgentsMultiagentRosterEntryParams,
            },
        },
    },
    wire::{Rest, Wire},
};

/// Params and responses of `client.beta().agents().versions()`.
///
/// - [`list`](crate::resources::beta::agents::versions::Versions::list) takes [`VersionListParams`](crate::types::beta::agents::versions::VersionListParams) and returns pages of [`BetaManagedAgentsAgent`](crate::types::beta::agents::BetaManagedAgentsAgent).
pub mod versions;

mod agent;
mod custom;
mod effort;
mod mcp;
mod model;
mod multiagent;
mod skill;
mod web;

pub use agent::*;
pub use custom::*;
pub use effort::*;
pub use mcp::*;
pub use model::*;
pub use multiagent::*;
pub use skill::*;
pub use web::*;

/// Platform advisor roster entry: a model the session's primary thread may consult mid-turn.
///
/// On the wire: a JSON object with `"type": "advisor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "advisor")]
#[non_exhaustive]
pub struct BetaManagedAgentsAdvisor {
    /// The advisor model id.
    pub model: String,
    pub(crate) rest: Rest,
}

/// Tool calls are automatically approved without user confirmation.
///
/// On the wire: a JSON object with `"type": "always_allow"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "always_allow")]
#[non_exhaustive]
pub struct BetaManagedAgentsAlwaysAllowPolicy {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsAlwaysAllowPolicy {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Tool calls require user confirmation before execution.
///
/// On the wire: a JSON object with `"type": "always_ask"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "always_ask")]
#[non_exhaustive]
pub struct BetaManagedAgentsAlwaysAskPolicy {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsAlwaysAskPolicy {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// A resolved Anthropic-managed skill.
///
/// On the wire: a JSON object with `"type": "anthropic"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "anthropic")]
#[non_exhaustive]
pub struct BetaManagedAgentsAnthropicSkill {
    /// The `skill_id` field.
    pub skill_id: String,
    /// The `version` field.
    pub version: String,
    pub(crate) rest: Rest,
}

/// An Anthropic-managed skill.
///
/// On the wire: a JSON object with `"type": "anthropic"`.
#[derive(Clone, Object)]
#[wire(request, tag = "anthropic")]
#[non_exhaustive]
pub struct BetaManagedAgentsAnthropicSkillParams {
    /// Identifier of the Anthropic skill (e.g., "xlsx").
    pub skill_id: String,
    /// Version to pin. Defaults to latest if omitted.
    pub version: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsAnthropicSkillParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(skill_id: impl Into<String>) -> Self {
        Self {
            skill_id: skill_id.into(),
            version: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Version to pin. Defaults to latest if omitted.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn version(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.version = value.into();
        self
    }
}

/// The agent asks for confirmation once for each version of a skill in a session.
///
/// On the wire: a JSON object with `"type": "ask_once"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "ask_once")]
#[non_exhaustive]
pub struct BetaManagedAgentsAskOncePolicy {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsAskOncePolicy {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The server decides each tool call individually: it judges, from the tool, its input, and the session
/// content so far, whether the call is safe to execute or high-risk, and evaluates it to allow when judged
/// safe and to deny when judged high-risk. A call the server cannot reach a judgement on evaluates to
/// ask, or for some causes to deny, for example when the organization is out of credits or has reached
/// a spend limit.
///
/// On the wire: a JSON object with `"type": "auto"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "auto")]
#[non_exhaustive]
pub struct BetaManagedAgentsAutoPolicy {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsAutoPolicy {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// An AWS IAM role principal as returned in API responses.
///
/// On the wire: a JSON object with `"type": "aws_role"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "aws_role")]
#[non_exhaustive]
pub struct BetaManagedAgentsAwsRoleExecutionIdentity {
    /// The IAM role's ARN.
    pub role_arn: String,
    pub(crate) rest: Rest,
}

/// An AWS IAM role principal.
///
/// On the wire: a JSON object with `"type": "aws_role"`.
#[derive(Clone, Object)]
#[wire(request, tag = "aws_role")]
#[non_exhaustive]
pub struct BetaManagedAgentsAwsRoleExecutionIdentityParams {
    /// The IAM role's ARN, e.g. "arn:aws:iam::123456789012:role/my-agent-runner". Maximum 2048 characters.
    pub role_arn: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsAwsRoleExecutionIdentityParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(role_arn: impl Into<String>) -> Self {
        Self {
            role_arn: role_arn.into(),
            rest: Rest::NONE,
        }
    }
}

/// Configuration for the bash tool.
///
/// On the wire: a JSON object with `"type": "bash"` and `"name": "bash"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "bash", constant("name" = "bash"))]
#[non_exhaustive]
pub struct BetaManagedAgentsBashToolConfig {
    /// The `enabled` field.
    pub enabled: bool,
    /// Permission policy for tool execution.
    #[wire(lazy)]
    pub permission_policy: BetaManagedAgentsPermissionPolicy,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBashToolConfig {
    /// Returns the `name` field. It is normally `bash`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Configuration override for the bash tool.
///
/// On the wire: a JSON object with `"type": "bash"` and `"name": "bash"`.
#[derive(Clone, Object)]
#[wire(request, optional_tag = "bash", constant("name" = "bash"))]
#[non_exhaustive]
pub struct BetaManagedAgentsBashToolConfigParams {
    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    pub enabled: Nullable<bool>,
    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    pub permission_policy: Nullable<BetaManagedAgentsPermissionPolicy>,
    pub(crate) rest: Rest,
}

impl Default for BetaManagedAgentsBashToolConfigParams {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl BetaManagedAgentsBashToolConfigParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self {
            enabled: Nullable::Unset,
            permission_policy: Nullable::Unset,
            rest: Rest::with_constant(Self::SHAPE, "type"),
        }
    }

    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }

    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn permission_policy(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsPermissionPolicy>,
    ) -> Self {
        self.permission_policy = value.into();
        self
    }
}

/// Configuration for the edit tool.
///
/// On the wire: a JSON object with `"type": "edit"` and `"name": "edit"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "edit", constant("name" = "edit"))]
#[non_exhaustive]
pub struct BetaManagedAgentsEditToolConfig {
    /// The `enabled` field.
    pub enabled: bool,
    /// Permission policy for tool execution.
    #[wire(lazy)]
    pub permission_policy: BetaManagedAgentsPermissionPolicy,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsEditToolConfig {
    /// Returns the `name` field. It is normally `edit`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Configuration override for the edit tool.
///
/// On the wire: a JSON object with `"type": "edit"` and `"name": "edit"`.
#[derive(Clone, Object)]
#[wire(request, optional_tag = "edit", constant("name" = "edit"))]
#[non_exhaustive]
pub struct BetaManagedAgentsEditToolConfigParams {
    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    pub enabled: Nullable<bool>,
    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    pub permission_policy: Nullable<BetaManagedAgentsPermissionPolicy>,
    pub(crate) rest: Rest,
}

impl Default for BetaManagedAgentsEditToolConfigParams {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl BetaManagedAgentsEditToolConfigParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self {
            enabled: Nullable::Unset,
            permission_policy: Nullable::Unset,
            rest: Rest::with_constant(Self::SHAPE, "type"),
        }
    }

    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }

    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn permission_policy(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsPermissionPolicy>,
    ) -> Self {
        self.permission_policy = value.into();
        self
    }
}

/// Execution principal for runs of this agent as returned in API responses.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsExecutionIdentity {
    /// An AWS IAM role principal as returned in API responses.
    ///
    /// `"type": "aws_role"`
    #[wire("aws_role")]
    AwsRole(BetaManagedAgentsAwsRoleExecutionIdentity),
    /// The Anthropic-managed service account as returned in API responses.
    ///
    /// `"type": "service_account"`
    #[wire("service_account")]
    ServiceAccount(BetaManagedAgentsServiceAccountExecutionIdentity),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsExecutionIdentity {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::AwsRole(_) => "aws_role",
            Self::ServiceAccount(_) => "service_account",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsAwsRoleExecutionIdentity> for BetaManagedAgentsExecutionIdentity {
    #[inline]
    fn from(value: BetaManagedAgentsAwsRoleExecutionIdentity) -> Self {
        Self::AwsRole(value)
    }
}

impl From<BetaManagedAgentsServiceAccountExecutionIdentity> for BetaManagedAgentsExecutionIdentity {
    #[inline]
    fn from(value: BetaManagedAgentsServiceAccountExecutionIdentity) -> Self {
        Self::ServiceAccount(value)
    }
}

/// Execution principal for runs of this agent: `service_account` (the default) or `aws_role`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsExecutionIdentityParams {
    /// An AWS IAM role principal.
    ///
    /// `"type": "aws_role"`
    #[wire("aws_role")]
    AwsRole(BetaManagedAgentsAwsRoleExecutionIdentityParams),
    /// The Anthropic-managed service account — the default execution principal. Carries no identifier.
    ///
    /// `"type": "service_account"`
    #[wire("service_account")]
    ServiceAccount(BetaManagedAgentsServiceAccountExecutionIdentityParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsExecutionIdentityParams {
    /// Creates a value whose `type` field is `aws_role`.
    ///
    /// An AWS IAM role principal.
    #[must_use]
    pub fn aws_role(role_arn: impl Into<String>) -> Self {
        Self::AwsRole(BetaManagedAgentsAwsRoleExecutionIdentityParams::new(
            role_arn,
        ))
    }

    /// Creates a value whose `type` field is `service_account`.
    ///
    /// The Anthropic-managed service account — the default execution principal. Carries no identifier.
    #[must_use]
    #[inline]
    pub fn service_account() -> Self {
        Self::ServiceAccount(BetaManagedAgentsServiceAccountExecutionIdentityParams::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::AwsRole(_) => "aws_role",
            Self::ServiceAccount(_) => "service_account",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsAwsRoleExecutionIdentityParams>
    for BetaManagedAgentsExecutionIdentityParams
{
    #[inline]
    fn from(value: BetaManagedAgentsAwsRoleExecutionIdentityParams) -> Self {
        Self::AwsRole(value)
    }
}

impl From<BetaManagedAgentsServiceAccountExecutionIdentityParams>
    for BetaManagedAgentsExecutionIdentityParams
{
    #[inline]
    fn from(value: BetaManagedAgentsServiceAccountExecutionIdentityParams) -> Self {
        Self::ServiceAccount(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsExecutionIdentityParams {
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

impl<T: Into<BetaManagedAgentsExecutionIdentityParams>> From<T>
    for Nullable<BetaManagedAgentsExecutionIdentityParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Configuration for the glob tool.
///
/// On the wire: a JSON object with `"type": "glob"` and `"name": "glob"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "glob", constant("name" = "glob"))]
#[non_exhaustive]
pub struct BetaManagedAgentsGlobToolConfig {
    /// The `enabled` field.
    pub enabled: bool,
    /// Permission policy for tool execution.
    #[wire(lazy)]
    pub permission_policy: BetaManagedAgentsPermissionPolicy,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsGlobToolConfig {
    /// Returns the `name` field. It is normally `glob`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Configuration override for the glob tool.
///
/// On the wire: a JSON object with `"type": "glob"` and `"name": "glob"`.
#[derive(Clone, Object)]
#[wire(request, optional_tag = "glob", constant("name" = "glob"))]
#[non_exhaustive]
pub struct BetaManagedAgentsGlobToolConfigParams {
    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    pub enabled: Nullable<bool>,
    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    pub permission_policy: Nullable<BetaManagedAgentsPermissionPolicy>,
    pub(crate) rest: Rest,
}

impl Default for BetaManagedAgentsGlobToolConfigParams {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl BetaManagedAgentsGlobToolConfigParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self {
            enabled: Nullable::Unset,
            permission_policy: Nullable::Unset,
            rest: Rest::with_constant(Self::SHAPE, "type"),
        }
    }

    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }

    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn permission_policy(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsPermissionPolicy>,
    ) -> Self {
        self.permission_policy = value.into();
        self
    }
}

/// Configuration for the grep tool.
///
/// On the wire: a JSON object with `"type": "grep"` and `"name": "grep"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "grep", constant("name" = "grep"))]
#[non_exhaustive]
pub struct BetaManagedAgentsGrepToolConfig {
    /// The `enabled` field.
    pub enabled: bool,
    /// Permission policy for tool execution.
    #[wire(lazy)]
    pub permission_policy: BetaManagedAgentsPermissionPolicy,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsGrepToolConfig {
    /// Returns the `name` field. It is normally `grep`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Configuration override for the grep tool.
///
/// On the wire: a JSON object with `"type": "grep"` and `"name": "grep"`.
#[derive(Clone, Object)]
#[wire(request, optional_tag = "grep", constant("name" = "grep"))]
#[non_exhaustive]
pub struct BetaManagedAgentsGrepToolConfigParams {
    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    pub enabled: Nullable<bool>,
    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    pub permission_policy: Nullable<BetaManagedAgentsPermissionPolicy>,
    pub(crate) rest: Rest,
}

impl Default for BetaManagedAgentsGrepToolConfigParams {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl BetaManagedAgentsGrepToolConfigParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self {
            enabled: Nullable::Unset,
            permission_policy: Nullable::Unset,
            rest: Rest::with_constant(Self::SHAPE, "type"),
        }
    }

    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }

    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn permission_policy(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsPermissionPolicy>,
    ) -> Self {
        self.permission_policy = value.into();
        self
    }
}

/// Resolved multiagent configuration with three members, each enabled or disabled on its own.
///
/// On the wire: a JSON object with `"type": "multiagent_20261001"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "multiagent_20261001")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagent20261001 {
    /// Whether the session's primary thread can consult an advisor model.
    #[wire(lazy)]
    pub advisor: BetaManagedAgentsMultiagentAdvisor,
    /// Whether the agent can spawn session threads.
    #[wire(lazy)]
    pub subagents: BetaManagedAgentsMultiagentSubagents,
    /// Whether the agent can start workflow runs.
    #[wire(lazy)]
    pub workflows: BetaManagedAgentsMultiagentWorkflows,
    pub(crate) rest: Rest,
}

/// Multiagent configuration with three members, each enabled or disabled on its own. On an update, if
/// the agent's stored `multiagent` also has type `multiagent_20261001`, this configuration is merged
/// into the stored one, level by level, instead of replacing it. A key that the update omits keeps its
/// stored value. A key sent as null takes its default, on create as well, so `"workflows": null` enables
/// workflows. An object sent with a `type` other than the stored one replaces the stored object, and
/// the keys that it omits take their defaults. A `predefined_agents` list that is sent replaces the stored
/// list. Every object that is sent needs its `type`, and an enabled `advisor` needs its `model`. Other
/// validation applies to the merged result.
///
/// On the wire: a JSON object with `"type": "multiagent_20261001"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "multiagent_20261001")]
#[non_exhaustive]
pub struct BetaManagedAgentsMultiagent20261001Params {
    /// Whether the session's primary thread can consult an advisor model. Defaults to disabled.
    pub advisor: Nullable<BetaManagedAgentsMultiagentAdvisorParams>,
    /// Whether the agent can spawn session threads. Defaults to enabled.
    pub subagents: Nullable<BetaManagedAgentsMultiagentSubagentsParams>,
    /// Whether the agent can start workflow runs. Defaults to enabled.
    pub workflows: Nullable<BetaManagedAgentsMultiagentWorkflowsParams>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMultiagent20261001Params {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the session's primary thread can consult an advisor model. Defaults to disabled.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn advisor(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMultiagentAdvisorParams>,
    ) -> Self {
        self.advisor = value.into();
        self
    }

    /// Whether the agent can spawn session threads. Defaults to enabled.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn subagents(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMultiagentSubagentsParams>,
    ) -> Self {
        self.subagents = value.into();
        self
    }

    /// Whether the agent can start workflow runs. Defaults to enabled.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn workflows(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMultiagentWorkflowsParams>,
    ) -> Self {
        self.workflows = value.into();
        self
    }
}

/// Permission policy for tool execution.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsPermissionPolicy {
    /// Tool calls are automatically approved without user confirmation.
    ///
    /// `"type": "always_allow"`
    #[wire("always_allow")]
    AlwaysAllow(BetaManagedAgentsAlwaysAllowPolicy),
    /// Tool calls require user confirmation before execution.
    ///
    /// `"type": "always_ask"`
    #[wire("always_ask")]
    AlwaysAsk(BetaManagedAgentsAlwaysAskPolicy),
    /// The server decides each tool call individually: it judges, from the tool, its input, and the
    /// session content so far, whether the call is safe to execute or high-risk, and evaluates it to
    /// allow when judged safe and to deny when judged high-risk. A call the server cannot reach a judgement
    /// on evaluates to ask, or for some causes to deny, for example when the organization is out of credits
    /// or has reached a spend limit.
    ///
    /// `"type": "auto"`
    #[wire("auto")]
    Auto(BetaManagedAgentsAutoPolicy),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsPermissionPolicy {
    /// Creates a value whose `type` field is `always_allow`.
    ///
    /// Tool calls are automatically approved without user confirmation.
    #[must_use]
    #[inline]
    pub fn always_allow() -> Self {
        Self::AlwaysAllow(BetaManagedAgentsAlwaysAllowPolicy::new())
    }

    /// Creates a value whose `type` field is `always_ask`.
    ///
    /// Tool calls require user confirmation before execution.
    #[must_use]
    #[inline]
    pub fn always_ask() -> Self {
        Self::AlwaysAsk(BetaManagedAgentsAlwaysAskPolicy::new())
    }

    /// Creates a value whose `type` field is `auto`.
    ///
    /// The server decides each tool call individually: it judges, from the tool, its input, and the
    /// session content so far, whether the call is safe to execute or high-risk, and evaluates it to
    /// allow when judged safe and to deny when judged high-risk. A call the server cannot reach a judgement
    /// on evaluates to ask, or for some causes to deny, for example when the organization is out of credits
    /// or has reached a spend limit.
    #[must_use]
    #[inline]
    pub fn auto() -> Self {
        Self::Auto(BetaManagedAgentsAutoPolicy::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::AlwaysAllow(_) => "always_allow",
            Self::AlwaysAsk(_) => "always_ask",
            Self::Auto(_) => "auto",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsAlwaysAllowPolicy> for BetaManagedAgentsPermissionPolicy {
    #[inline]
    fn from(value: BetaManagedAgentsAlwaysAllowPolicy) -> Self {
        Self::AlwaysAllow(value)
    }
}

impl From<BetaManagedAgentsAlwaysAskPolicy> for BetaManagedAgentsPermissionPolicy {
    #[inline]
    fn from(value: BetaManagedAgentsAlwaysAskPolicy) -> Self {
        Self::AlwaysAsk(value)
    }
}

impl From<BetaManagedAgentsAutoPolicy> for BetaManagedAgentsPermissionPolicy {
    #[inline]
    fn from(value: BetaManagedAgentsAutoPolicy) -> Self {
        Self::Auto(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsPermissionPolicy {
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

impl<T: Into<BetaManagedAgentsPermissionPolicy>> From<T>
    for Nullable<BetaManagedAgentsPermissionPolicy>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Configuration for the read tool.
///
/// On the wire: a JSON object with `"type": "read"` and `"name": "read"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "read", constant("name" = "read"))]
#[non_exhaustive]
pub struct BetaManagedAgentsReadToolConfig {
    /// The `enabled` field.
    pub enabled: bool,
    /// Permission policy for tool execution.
    #[wire(lazy)]
    pub permission_policy: BetaManagedAgentsPermissionPolicy,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsReadToolConfig {
    /// Returns the `name` field. It is normally `read`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Configuration override for the read tool.
///
/// On the wire: a JSON object with `"type": "read"` and `"name": "read"`.
#[derive(Clone, Object)]
#[wire(request, optional_tag = "read", constant("name" = "read"))]
#[non_exhaustive]
pub struct BetaManagedAgentsReadToolConfigParams {
    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    pub enabled: Nullable<bool>,
    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    pub permission_policy: Nullable<BetaManagedAgentsPermissionPolicy>,
    pub(crate) rest: Rest,
}

impl Default for BetaManagedAgentsReadToolConfigParams {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl BetaManagedAgentsReadToolConfigParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self {
            enabled: Nullable::Unset,
            permission_policy: Nullable::Unset,
            rest: Rest::with_constant(Self::SHAPE, "type"),
        }
    }

    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }

    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn permission_policy(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsPermissionPolicy>,
    ) -> Self {
        self.permission_policy = value.into();
        self
    }
}

/// The Anthropic-managed service account as returned in API responses.
///
/// On the wire: a JSON object with `"type": "service_account"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "service_account")]
#[non_exhaustive]
pub struct BetaManagedAgentsServiceAccountExecutionIdentity {
    pub(crate) rest: Rest,
}

/// The Anthropic-managed service account — the default execution principal. Carries no identifier.
///
/// On the wire: a JSON object with `"type": "service_account"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "service_account")]
#[non_exhaustive]
pub struct BetaManagedAgentsServiceAccountExecutionIdentityParams {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsServiceAccountExecutionIdentityParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Resolved `agent` definition for a single `session_thread`. Snapshot of the agent at thread creation
/// time. The multiagent roster is not repeated here; read it from `Session.agent`.
///
/// On the wire: a JSON object with `"type": "agent"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionThreadAgent {
    /// The `id` field.
    pub id: String,
    /// The `description` field.
    #[wire(required)]
    pub description: Option<String>,
    /// Execution principal snapshotted from the agent at session creation. Always present; `{"type": "service_account"}`
    /// when runs carry no customer-named principal.
    #[wire(lazy)]
    pub execution_identity: Option<BetaManagedAgentsExecutionIdentity>,
    /// The `mcp_servers` field.
    #[wire(lazy)]
    pub mcp_servers: Vec<BetaManagedAgentsMcpServer>,
    /// Model identifier and configuration.
    #[wire(lazy)]
    pub model: BetaManagedAgentsModelConfig,
    /// The `name` field.
    pub name: String,
    /// The `skills` field.
    #[wire(lazy)]
    pub skills: Vec<BetaManagedAgentsSkill>,
    /// The `system` field.
    #[wire(required)]
    pub system: Option<String>,
    /// The `tools` field.
    #[wire(lazy)]
    pub tools: Vec<BetaManagedAgentsAgentTool>,
    /// The `version` field.
    pub version: i32,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaManagedAgentsModelConfig::speed`], [`BetaManagedAgentsModelConfigParams::speed`],
/// and [`BetaManagedAgentsSpanModelUsage::speed`] fields.
///
/// [`BetaManagedAgentsModelConfigParams::speed`]: field@crate::types::beta::agents::BetaManagedAgentsModelConfigParams::speed
/// [`BetaManagedAgentsModelConfig::speed`]: field@crate::types::beta::agents::BetaManagedAgentsModelConfig::speed
/// [`BetaManagedAgentsSpanModelUsage::speed`]: field@crate::types::beta::sessions::events::BetaManagedAgentsSpanModelUsage::speed
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsSpeed {
    /// Wire value: `standard`.
    Standard,
    /// Wire value: `fast`.
    Fast,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsSpeed {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Standard => "standard",
            Self::Fast => "fast",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["standard", "fast"]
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
            "fast" => Some(Self::Fast),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsSpeed {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsSpeed {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsSpeed {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsSpeed {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<BetaManagedAgentsSpeed>> From<T> for Nullable<BetaManagedAgentsSpeed> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// URL-based MCP server connection.
///
/// On the wire: a JSON object with `"type": "url"`.
#[derive(Clone, Object)]
#[wire(request, tag = "url")]
#[non_exhaustive]
pub struct BetaManagedAgentsUrlMcpServerParams {
    /// Unique name for this server, referenced by mcp_toolset configurations. 1-255 characters.
    pub name: String,
    /// Endpoint URL for the MCP server.
    #[wire(secret)]
    pub url: String,
    /// Whether the agent can read this server's skills. Defaults to disabled.
    pub skills: Nullable<BetaManagedAgentsMcpSkillsParams>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsUrlMcpServerParams {
    /// Whether the agent can read this server's skills. Defaults to disabled.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn skills(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMcpSkillsParams>,
    ) -> Self {
        self.skills = value.into();
        self
    }
}

/// A builder for [`BetaManagedAgentsUrlMcpServerParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `name`
/// - `url`
#[must_use]
pub struct BetaManagedAgentsUrlMcpServerParamsBuilder<_S>(
    BetaManagedAgentsUrlMcpServerParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum name {}

    #[derive(Debug)]
    pub enum url {}

    impl BetaManagedAgentsUrlMcpServerParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsUrlMcpServerParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaManagedAgentsUrlMcpServerParamsBuilder<(Unset<name>, Unset<url>)> {
            let blank = Self {
                name: Wire::empty(),
                url: Wire::empty(),
                skills: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsUrlMcpServerParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaManagedAgentsUrlMcpServerParamsBuilder<(_S1, _S2)> {
    /// Unique name for this server, referenced by mcp_toolset configurations. 1-255 characters.
    #[inline]
    pub fn name(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsUrlMcpServerParamsBuilder<(Set, _S2)> {
        self.0.name = value.into();
        BetaManagedAgentsUrlMcpServerParamsBuilder(self.0, PhantomData)
    }

    /// Endpoint URL for the MCP server.
    #[inline]
    pub fn url(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsUrlMcpServerParamsBuilder<(_S1, Set)> {
        self.0.url = value.into();
        BetaManagedAgentsUrlMcpServerParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsUrlMcpServerParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsUrlMcpServerParamsBuilder<_S> {
    /// Whether the agent can read this server's skills. Defaults to disabled.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn skills(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMcpSkillsParams>,
    ) -> Self {
        self.0 = self.0.skills(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaManagedAgentsUrlMcpServerParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsUrlMcpServerParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsUrlMcpServerParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsUrlMcpServerParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Approximate user location for search result localization.
///
/// On the wire: a JSON object with `"type": "approximate"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "approximate")]
#[non_exhaustive]
pub struct BetaManagedAgentsUserLocation {
    /// City name.
    pub city: Nullable<String>,
    /// Two-letter ISO 3166-1 country code, uppercase.
    pub country: Nullable<String>,
    /// Region or state name.
    pub region: Nullable<String>,
    /// IANA timezone identifier, e.g. "America/Los_Angeles".
    pub timezone: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsUserLocation {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// City name.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn city(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.city = value.into();
        self
    }

    /// Two-letter ISO 3166-1 country code, uppercase.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn country(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.country = value.into();
        self
    }

    /// Region or state name.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn region(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.region = value.into();
        self
    }

    /// IANA timezone identifier, e.g. "America/Los_Angeles".
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn timezone(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.timezone = value.into();
        self
    }
}

impl<T: Into<BetaManagedAgentsUserLocation>> From<T> for Nullable<BetaManagedAgentsUserLocation> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Configuration for the write tool.
///
/// On the wire: a JSON object with `"type": "write"` and `"name": "write"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "write", constant("name" = "write"))]
#[non_exhaustive]
pub struct BetaManagedAgentsWriteToolConfig {
    /// The `enabled` field.
    pub enabled: bool,
    /// Permission policy for tool execution.
    #[wire(lazy)]
    pub permission_policy: BetaManagedAgentsPermissionPolicy,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsWriteToolConfig {
    /// Returns the `name` field. It is normally `write`, but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn name(&self) -> &str {
        self.rest.constant(Self::SHAPE, "name")
    }
}

/// Configuration override for the write tool.
///
/// On the wire: a JSON object with `"type": "write"` and `"name": "write"`.
#[derive(Clone, Object)]
#[wire(request, optional_tag = "write", constant("name" = "write"))]
#[non_exhaustive]
pub struct BetaManagedAgentsWriteToolConfigParams {
    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    pub enabled: Nullable<bool>,
    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    pub permission_policy: Nullable<BetaManagedAgentsPermissionPolicy>,
    pub(crate) rest: Rest,
}

impl Default for BetaManagedAgentsWriteToolConfigParams {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl BetaManagedAgentsWriteToolConfigParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self {
            enabled: Nullable::Unset,
            permission_policy: Nullable::Unset,
            rest: Rest::with_constant(Self::SHAPE, "type"),
        }
    }

    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }

    /// Permission policy for this tool. Controls whether tool calls are auto-approved or require confirmation.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn permission_policy(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsPermissionPolicy>,
    ) -> Self {
        self.permission_policy = value.into();
        self
    }
}
