// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Union type for MCP server connection definitions returned in API responses.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMcpServer {
    /// URL-based MCP server connection as returned in API responses.
    ///
    /// `"type": "url"`
    #[wire("url")]
    Url(BetaManagedAgentsMcpServerUrlDefinition),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMcpServer {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Url(_) => "url",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsMcpServerUrlDefinition> for BetaManagedAgentsMcpServer {
    #[inline]
    fn from(value: BetaManagedAgentsMcpServerUrlDefinition) -> Self {
        Self::Url(value)
    }
}

/// Union type for MCP server connection definitions.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMcpServerParams {
    /// URL-based MCP server connection.
    ///
    /// `"type": "url"`
    #[wire("url")]
    Url(BetaManagedAgentsUrlMcpServerParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMcpServerParams {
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
            Self::Url(_) => "url",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsUrlMcpServerParams> for BetaManagedAgentsMcpServerParams {
    #[inline]
    fn from(value: BetaManagedAgentsUrlMcpServerParams) -> Self {
        Self::Url(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsMcpServerParams {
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

/// URL-based MCP server connection as returned in API responses.
///
/// On the wire: a JSON object with `"type": "url"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "url")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpServerUrlDefinition {
    /// The `name` field.
    pub name: String,
    /// Whether the agent can read this server's skills.
    #[wire(lazy)]
    pub skills: Option<BetaManagedAgentsMcpSkills>,
    /// The `url` field.
    #[wire(secret)]
    pub url: String,
    pub(crate) rest: Rest,
}

/// Permission policy for reading a skill from an MCP server.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMcpSkillPermissionPolicy {
    /// Tool calls are automatically approved without user confirmation.
    ///
    /// `"type": "always_allow"`
    #[wire("always_allow")]
    AlwaysAllow(BetaManagedAgentsAlwaysAllowPolicy),
    /// The agent asks for confirmation once for each version of a skill in a session.
    ///
    /// `"type": "ask_once"`
    #[wire("ask_once")]
    AskOnce(BetaManagedAgentsAskOncePolicy),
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

impl BetaManagedAgentsMcpSkillPermissionPolicy {
    /// Creates a value whose `type` field is `always_allow`.
    ///
    /// Tool calls are automatically approved without user confirmation.
    #[must_use]
    #[inline]
    pub fn always_allow() -> Self {
        Self::AlwaysAllow(BetaManagedAgentsAlwaysAllowPolicy::new())
    }

    /// Creates a value whose `type` field is `ask_once`.
    ///
    /// The agent asks for confirmation once for each version of a skill in a session.
    #[must_use]
    #[inline]
    pub fn ask_once() -> Self {
        Self::AskOnce(BetaManagedAgentsAskOncePolicy::new())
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
            Self::AskOnce(_) => "ask_once",
            Self::Auto(_) => "auto",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsAlwaysAllowPolicy> for BetaManagedAgentsMcpSkillPermissionPolicy {
    #[inline]
    fn from(value: BetaManagedAgentsAlwaysAllowPolicy) -> Self {
        Self::AlwaysAllow(value)
    }
}

impl From<BetaManagedAgentsAskOncePolicy> for BetaManagedAgentsMcpSkillPermissionPolicy {
    #[inline]
    fn from(value: BetaManagedAgentsAskOncePolicy) -> Self {
        Self::AskOnce(value)
    }
}

impl From<BetaManagedAgentsAutoPolicy> for BetaManagedAgentsMcpSkillPermissionPolicy {
    #[inline]
    fn from(value: BetaManagedAgentsAutoPolicy) -> Self {
        Self::Auto(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsMcpSkillPermissionPolicy {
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

impl<T: Into<BetaManagedAgentsMcpSkillPermissionPolicy>> From<T>
    for Nullable<BetaManagedAgentsMcpSkillPermissionPolicy>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Whether the agent can read an MCP server's skills.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMcpSkills {
    /// The agent can read this server's skills.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaManagedAgentsMcpSkillsEnabled),
    /// The agent cannot read this server's skills.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaManagedAgentsMcpSkillsDisabled),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMcpSkills {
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

impl From<BetaManagedAgentsMcpSkillsEnabled> for BetaManagedAgentsMcpSkills {
    #[inline]
    fn from(value: BetaManagedAgentsMcpSkillsEnabled) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaManagedAgentsMcpSkillsDisabled> for BetaManagedAgentsMcpSkills {
    #[inline]
    fn from(value: BetaManagedAgentsMcpSkillsDisabled) -> Self {
        Self::Disabled(value)
    }
}

/// Resolved default configuration for all skills from an MCP server.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpSkillsDefaultConfig {
    /// Permission policy for reading a skill.
    #[wire(lazy)]
    pub permission_policy: BetaManagedAgentsMcpSkillPermissionPolicy,
    pub(crate) rest: Rest,
}

/// Default configuration for all skills from an MCP server.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpSkillsDefaultConfigParams {
    /// Permission policy for reading a skill. Defaults to `ask_once`.
    pub permission_policy: Nullable<BetaManagedAgentsMcpSkillPermissionPolicy>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMcpSkillsDefaultConfigParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Permission policy for reading a skill. Defaults to `ask_once`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn permission_policy(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMcpSkillPermissionPolicy>,
    ) -> Self {
        self.permission_policy = value.into();
        self
    }
}

impl<T: Into<BetaManagedAgentsMcpSkillsDefaultConfigParams>> From<T>
    for Nullable<BetaManagedAgentsMcpSkillsDefaultConfigParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The agent cannot read this server's skills.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "disabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpSkillsDisabled {
    pub(crate) rest: Rest,
}

/// The agent cannot read this server's skills.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "disabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpSkillsDisabledParams {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMcpSkillsDisabledParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The agent can read this server's skills.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "enabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpSkillsEnabled {
    /// Default configuration for all skills from this server.
    #[wire(lazy)]
    pub default_config: BetaManagedAgentsMcpSkillsDefaultConfig,
    pub(crate) rest: Rest,
}

/// The agent can read this server's skills.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "enabled")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpSkillsEnabledParams {
    /// Default configuration for all skills from this server.
    pub default_config: Nullable<BetaManagedAgentsMcpSkillsDefaultConfigParams>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMcpSkillsEnabledParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Default configuration for all skills from this server.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn default_config(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMcpSkillsDefaultConfigParams>,
    ) -> Self {
        self.default_config = value.into();
        self
    }
}

/// Whether the agent can read an MCP server's skills.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMcpSkillsParams {
    /// The agent can read this server's skills.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaManagedAgentsMcpSkillsEnabledParams),
    /// The agent cannot read this server's skills.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaManagedAgentsMcpSkillsDisabledParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMcpSkillsParams {
    /// Creates a value whose `type` field is `enabled`.
    ///
    /// The agent can read this server's skills.
    #[must_use]
    #[inline]
    pub fn enabled() -> Self {
        Self::Enabled(BetaManagedAgentsMcpSkillsEnabledParams::new())
    }

    /// Creates a value whose `type` field is `disabled`.
    ///
    /// The agent cannot read this server's skills.
    #[must_use]
    #[inline]
    pub fn disabled() -> Self {
        Self::Disabled(BetaManagedAgentsMcpSkillsDisabledParams::new())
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
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsMcpSkillsEnabledParams> for BetaManagedAgentsMcpSkillsParams {
    #[inline]
    fn from(value: BetaManagedAgentsMcpSkillsEnabledParams) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaManagedAgentsMcpSkillsDisabledParams> for BetaManagedAgentsMcpSkillsParams {
    #[inline]
    fn from(value: BetaManagedAgentsMcpSkillsDisabledParams) -> Self {
        Self::Disabled(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsMcpSkillsParams {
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

impl<T: Into<BetaManagedAgentsMcpSkillsParams>> From<T>
    for Nullable<BetaManagedAgentsMcpSkillsParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Resolved configuration for a specific MCP tool.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpToolConfig {
    /// The `enabled` field.
    pub enabled: bool,
    /// The `name` field.
    pub name: String,
    /// Permission policy for tool execution.
    #[wire(lazy)]
    pub permission_policy: BetaManagedAgentsPermissionPolicy,
    pub(crate) rest: Rest,
}

/// Configuration override for a specific MCP tool.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpToolConfigParams {
    /// Name of the MCP tool to configure. 1-128 characters.
    pub name: String,
    /// Whether this tool is enabled. Overrides the `default_config` setting.
    pub enabled: Nullable<bool>,
    /// Permission policy for this tool. Overrides the `default_config` setting.
    pub permission_policy: Nullable<BetaManagedAgentsPermissionPolicy>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMcpToolConfigParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            enabled: Nullable::Unset,
            permission_policy: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Whether this tool is enabled. Overrides the `default_config` setting.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }

    /// Permission policy for this tool. Overrides the `default_config` setting.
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

/// Carried by the [`BetaManagedAgentsAgentTool::McpToolset`] and [`BetaManagedAgentsBedrockAgentTool::McpToolset`] variants.
///
/// On the wire: a JSON object with `"type": "mcp_toolset"`.
///
/// [`BetaManagedAgentsAgentTool::McpToolset`]: variant@crate::types::beta::agents::BetaManagedAgentsAgentTool::McpToolset
/// [`BetaManagedAgentsBedrockAgentTool::McpToolset`]: variant@crate::types::beta::bedrock::agents::BetaManagedAgentsBedrockAgentTool::McpToolset
#[derive(Clone, Object)]
#[wire(reply, tag = "mcp_toolset")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpToolset {
    /// The `configs` field.
    #[wire(lazy)]
    pub configs: Vec<BetaManagedAgentsMcpToolConfig>,
    /// Resolved default configuration for all tools from an MCP server.
    #[wire(lazy)]
    pub default_config: BetaManagedAgentsMcpToolsetDefaultConfig,
    /// The `mcp_server_name` field.
    pub mcp_server_name: String,
    pub(crate) rest: Rest,
}

/// Resolved default configuration for all tools from an MCP server.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpToolsetDefaultConfig {
    /// The `enabled` field.
    pub enabled: bool,
    /// Permission policy for tool execution.
    #[wire(lazy)]
    pub permission_policy: BetaManagedAgentsPermissionPolicy,
    pub(crate) rest: Rest,
}

/// Default configuration for all tools from an MCP server.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpToolsetDefaultConfigParams {
    /// Whether tools are enabled by default. Defaults to true if not specified.
    pub enabled: Nullable<bool>,
    /// Default permission policy for tools from this server.
    pub permission_policy: Nullable<BetaManagedAgentsPermissionPolicy>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMcpToolsetDefaultConfigParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether tools are enabled by default. Defaults to true if not specified.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }

    /// Default permission policy for tools from this server.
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

impl<T: Into<BetaManagedAgentsMcpToolsetDefaultConfigParams>> From<T>
    for Nullable<BetaManagedAgentsMcpToolsetDefaultConfigParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Configuration for tools from an MCP server defined in `mcp_servers`.
///
/// On the wire: a JSON object with `"type": "mcp_toolset"`.
#[derive(Clone, Object)]
#[wire(request, tag = "mcp_toolset")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpToolsetParams {
    /// Name of the MCP server. Must match a server name from the mcp_servers array. 1-255 characters.
    pub mcp_server_name: String,
    /// Per-tool configuration overrides.
    pub configs: Option<Vec<BetaManagedAgentsMcpToolConfigParams>>,
    /// Default configuration for all tools from this server.
    pub default_config: Nullable<BetaManagedAgentsMcpToolsetDefaultConfigParams>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMcpToolsetParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(mcp_server_name: impl Into<String>) -> Self {
        Self {
            mcp_server_name: mcp_server_name.into(),
            configs: None,
            default_config: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Appends to [`configs`](field@Self::configs).
    #[must_use]
    pub fn add_config(mut self, value: impl Into<BetaManagedAgentsMcpToolConfigParams>) -> Self {
        self.configs.get_or_insert_default().push(value.into());
        self
    }

    /// Per-tool configuration overrides.
    #[must_use]
    pub fn configs(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsMcpToolConfigParams>>,
    ) -> Self {
        self.configs = value.into_option();
        self
    }

    /// Default configuration for all tools from this server.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn default_config(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMcpToolsetDefaultConfigParams>,
    ) -> Self {
        self.default_config = value.into();
        self
    }
}
