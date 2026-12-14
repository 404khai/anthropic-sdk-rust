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
    pub fn from_raw(json: serde_json::Value) -> Self {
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

impl TryFrom<serde_json::Value> for BetaManagedAgentsMcpServerParams {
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

/// URL-based MCP server connection as returned in API responses.
///
/// On the wire: a JSON object with `"type": "url"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "url")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpServerUrlDefinition {
    /// The `name` field.
    pub name: String,
    /// The `url` field.
    #[wire(secret)]
    pub url: String,
    pub(crate) rest: Rest,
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
