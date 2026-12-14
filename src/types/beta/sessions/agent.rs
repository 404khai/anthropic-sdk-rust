// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaManagedAgentsStartEventPreview::AgentMessage`] variant.
///
/// On the wire: a JSON object with `"type": "agent.message"`.
///
/// [`BetaManagedAgentsStartEventPreview::AgentMessage`]: variant@crate::types::beta::sessions::BetaManagedAgentsStartEventPreview::AgentMessage
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.message")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentMessagePreview {
    /// The id the buffered agent.message will carry if it is emitted. Matches the event_id on this preview's
    /// event_delta events.
    pub id: String,
    pub(crate) rest: Rest,
}

/// Specification for an Agent. Provide a specific `version` or use the short-form `agent="agent_id"`
/// for the most recent version
///
/// On the wire: a JSON object with `"type": "agent"`.
#[derive(Clone, Object)]
#[wire(request, tag = "agent")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentParams {
    /// The `agent` ID.
    pub id: String,
    /// The specific `agent` version to use. Omit to use the latest version. Must be at least 1 if specified.
    pub version: Option<i32>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsAgentParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            version: None,
            rest: Rest::NONE,
        }
    }

    /// The specific `agent` version to use. Omit to use the latest version. Must be at least 1 if specified.
    #[must_use]
    pub fn version(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.version = value.into_option();
        self
    }
}

/// Carried by the [`BetaManagedAgentsStartEventPreview::AgentThinking`] variant.
///
/// On the wire: a JSON object with `"type": "agent.thinking"`.
///
/// [`BetaManagedAgentsStartEventPreview::AgentThinking`]: variant@crate::types::beta::sessions::BetaManagedAgentsStartEventPreview::AgentThinking
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.thinking")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentThinkingPreview {
    /// The id the buffered agent.thinking will carry if it is emitted. Start-only — no event_delta events follow.
    pub id: String,
    pub(crate) rest: Rest,
}

/// Reference to an `agent` plus optional configuration overrides. Each provided field replaces the agent's
/// value for the caller's use; the agent resource is unchanged.
///
/// On the wire: a JSON object with `"type": "agent_with_overrides"`.
#[derive(Clone, Object)]
#[wire(request, tag = "agent_with_overrides")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentWithOverridesParams {
    /// The `agent` ID.
    pub id: String,
    /// Replacement MCP server list. Full replacement: the provided array becomes the MCP servers. Send
    /// an empty array to clear; omit to preserve the agent's servers.
    pub mcp_servers: Option<Vec<BetaManagedAgentsMcpServerParams>>,
    /// Replacement model. Accepts the model string, e.g. `claude-opus-5-5`, or a `model_config` object.
    /// Omit to use the agent's model.
    pub model: Option<BetaManagedAgentsModelParams>,
    /// Replacement skill list. Full replacement: the provided array becomes the skills. Send an empty
    /// array to clear; omit to preserve the agent's skills.
    pub skills: Option<Vec<BetaManagedAgentsSkillParams>>,
    /// Replacement system prompt. Up to 100,000 characters. Set to null to clear the agent's system prompt;
    /// omit to preserve it.
    pub system: Nullable<String>,
    /// Replacement tool list. Full replacement: the provided array becomes the tool configuration. Send
    /// an empty array to clear; omit to preserve the agent's tools.
    pub tools: Option<Vec<BetaManagedAgentsAgentToolParams>>,
    /// The specific `agent` version to use. Omit to use the latest version.
    pub version: Option<i32>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsAgentWithOverridesParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            mcp_servers: None,
            model: None,
            skills: None,
            system: Nullable::Unset,
            tools: None,
            version: None,
            rest: Rest::NONE,
        }
    }

    /// Appends to [`mcp_servers`](field@Self::mcp_servers) in this request.
    ///
    /// Replacement MCP server list. Full replacement: the provided array becomes the MCP servers. Send
    /// an empty array to clear; omit to preserve the agent's servers.
    #[must_use]
    pub fn add_mcp_server(mut self, value: impl Into<BetaManagedAgentsMcpServerParams>) -> Self {
        self.mcp_servers.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`skills`](field@Self::skills) in this request.
    ///
    /// Replacement skill list. Full replacement: the provided array becomes the skills. Send an empty
    /// array to clear; omit to preserve the agent's skills.
    #[must_use]
    pub fn add_skill(mut self, value: impl Into<BetaManagedAgentsSkillParams>) -> Self {
        self.skills.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`tools`](field@Self::tools) in this request.
    ///
    /// Replacement tool list. Full replacement: the provided array becomes the tool configuration. Send
    /// an empty array to clear; omit to preserve the agent's tools.
    #[must_use]
    pub fn add_tool(mut self, value: impl Into<BetaManagedAgentsAgentToolParams>) -> Self {
        self.tools.get_or_insert_default().push(value.into());
        self
    }

    /// Replacement MCP server list. Full replacement: the provided array becomes the MCP servers. Send
    /// an empty array to clear; omit to preserve the agent's servers.
    #[must_use]
    pub fn mcp_servers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsMcpServerParams>>,
    ) -> Self {
        self.mcp_servers = value.into_option();
        self
    }

    /// Replacement model. Accepts the model string, e.g. `claude-opus-5-5`, or a `model_config` object.
    /// Omit to use the agent's model.
    #[must_use]
    pub fn model(mut self, value: impl crate::IntoOption<BetaManagedAgentsModelParams>) -> Self {
        self.model = value.into_option();
        self
    }

    /// Replacement skill list. Full replacement: the provided array becomes the skills. Send an empty
    /// array to clear; omit to preserve the agent's skills.
    #[must_use]
    pub fn skills(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsSkillParams>>,
    ) -> Self {
        self.skills = value.into_option();
        self
    }

    /// Replacement system prompt. Up to 100,000 characters. Set to null to clear the agent's system prompt;
    /// omit to preserve it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn system(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.system = value.into();
        self
    }

    /// Replacement tool list. Full replacement: the provided array becomes the tool configuration. Send
    /// an empty array to clear; omit to preserve the agent's tools.
    #[must_use]
    pub fn tools(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsAgentToolParams>>,
    ) -> Self {
        self.tools = value.into_option();
        self
    }

    /// The specific `agent` version to use. Omit to use the latest version.
    #[must_use]
    pub fn version(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.version = value.into_option();
        self
    }
}
