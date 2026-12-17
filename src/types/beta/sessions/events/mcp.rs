// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Authentication to an MCP server failed.
///
/// On the wire: a JSON object with `"type": "mcp_authentication_failed_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "mcp_authentication_failed_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpAuthenticationFailedErrorObject {
    /// Name of the MCP server that failed authentication.
    pub mcp_server_name: String,
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// Failed to connect to an MCP server.
///
/// On the wire: a JSON object with `"type": "mcp_connection_failed_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "mcp_connection_failed_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpConnectionFailedErrorObject {
    /// Name of the MCP server that failed to connect.
    pub mcp_server_name: String,
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}

/// The client's decision to allow or deny the agent's request to read an MCP skill.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMcpSkillDecision {
    /// The client allowed the agent to read the MCP skill.
    ///
    /// `"type": "allow"`
    #[wire("allow")]
    Allow(BetaManagedAgentsMcpSkillDecisionAllow),
    /// The client denied the agent's request to read the MCP skill.
    ///
    /// `"type": "deny"`
    #[wire("deny")]
    Deny(BetaManagedAgentsMcpSkillDecisionDeny),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMcpSkillDecision {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Allow(_) => "allow",
            Self::Deny(_) => "deny",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsMcpSkillDecisionAllow> for BetaManagedAgentsMcpSkillDecision {
    #[inline]
    fn from(value: BetaManagedAgentsMcpSkillDecisionAllow) -> Self {
        Self::Allow(value)
    }
}

impl From<BetaManagedAgentsMcpSkillDecisionDeny> for BetaManagedAgentsMcpSkillDecision {
    #[inline]
    fn from(value: BetaManagedAgentsMcpSkillDecisionDeny) -> Self {
        Self::Deny(value)
    }
}

/// The client allowed the agent to read the MCP skill.
///
/// On the wire: a JSON object with `"type": "allow"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "allow")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpSkillDecisionAllow {
    pub(crate) rest: Rest,
}

/// Allows the read.
///
/// On the wire: a JSON object with `"type": "allow"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "allow")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpSkillDecisionAllowParams {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMcpSkillDecisionAllowParams {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The client denied the agent's request to read the MCP skill.
///
/// On the wire: a JSON object with `"type": "deny"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "deny")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpSkillDecisionDeny {
    /// Why the read was denied. Null if no message was sent.
    #[wire(required)]
    pub message: Option<String>,
    pub(crate) rest: Rest,
}

/// Denies the read. The agent receives an error result instead.
///
/// On the wire: a JSON object with `"type": "deny"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "deny")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpSkillDecisionDenyParams {
    /// Optional text that tells the agent why the read was denied. Maximum 10,000 characters.
    pub message: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMcpSkillDecisionDenyParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Optional text that tells the agent why the read was denied. Maximum 10,000 characters.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn message(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.message = value.into();
        self
    }
}

/// Allows or denies the agent's request to read an MCP skill when that request needs confirmation.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsMcpSkillDecisionParams {
    /// Allows the read.
    ///
    /// `"type": "allow"`
    #[wire("allow")]
    Allow(BetaManagedAgentsMcpSkillDecisionAllowParams),
    /// Denies the read. The agent receives an error result instead.
    ///
    /// `"type": "deny"`
    #[wire("deny")]
    Deny(BetaManagedAgentsMcpSkillDecisionDenyParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsMcpSkillDecisionParams {
    /// Creates a value whose `type` field is `allow`.
    ///
    /// Allows the read.
    #[must_use]
    #[inline]
    pub fn allow() -> Self {
        Self::Allow(BetaManagedAgentsMcpSkillDecisionAllowParams::new())
    }

    /// Creates a value whose `type` field is `deny`.
    ///
    /// Denies the read. The agent receives an error result instead.
    #[must_use]
    #[inline]
    pub fn deny() -> Self {
        Self::Deny(BetaManagedAgentsMcpSkillDecisionDenyParams::new())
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
            Self::Allow(_) => "allow",
            Self::Deny(_) => "deny",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsMcpSkillDecisionAllowParams>
    for BetaManagedAgentsMcpSkillDecisionParams
{
    #[inline]
    fn from(value: BetaManagedAgentsMcpSkillDecisionAllowParams) -> Self {
        Self::Allow(value)
    }
}

impl From<BetaManagedAgentsMcpSkillDecisionDenyParams> for BetaManagedAgentsMcpSkillDecisionParams {
    #[inline]
    fn from(value: BetaManagedAgentsMcpSkillDecisionDenyParams) -> Self {
        Self::Deny(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsMcpSkillDecisionParams {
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

/// The agent is missing some or all of an MCP server's skills. The server's tools aren't affected.
///
/// On the wire: a JSON object with `"type": "mcp_skills_skipped_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "mcp_skills_skipped_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpSkillsSkippedErrorObject {
    /// Name of the MCP server whose skills were skipped.
    pub mcp_server_name: String,
    /// Human-readable error description.
    pub message: String,
    /// What the client should do next.
    #[wire(lazy)]
    pub retry_status: BetaManagedAgentsRetryStatus,
    pub(crate) rest: Rest,
}
