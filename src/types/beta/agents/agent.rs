// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// A Managed Agents `agent`.
///
/// On the wire: a JSON object with `"type": "agent"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "agent")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgent {
    /// The `id` field.
    pub id: String,
    /// When the agent was archived. Null if not archived.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// A timestamp in RFC 3339 format
    pub created_at: Timestamp,
    /// The `description` field.
    #[wire(required)]
    pub description: Option<String>,
    /// Execution principal for runs of this agent. Always present; `{"type": "service_account"}` when
    /// runs carry no customer-named principal.
    #[wire(lazy)]
    pub execution_identity: Option<BetaManagedAgentsExecutionIdentity>,
    /// The `mcp_servers` field.
    #[wire(lazy)]
    pub mcp_servers: Vec<BetaManagedAgentsMcpServer>,
    /// The `metadata` field.
    pub metadata: BTreeMap<String, String>,
    /// Model identifier and configuration.
    #[wire(lazy)]
    pub model: BetaManagedAgentsModelConfig,
    /// Multiagent orchestration configuration. Null when the agent is single-threaded.
    #[wire(required, lazy)]
    pub multiagent: Option<BetaManagedAgentsMultiagent>,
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
    /// A timestamp in RFC 3339 format
    pub updated_at: Timestamp,
    /// The agent's current version. Starts at 1 and increments when the agent is modified.
    pub version: i32,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsAgent {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// A resolved agent reference with a concrete version.
///
/// On the wire: a JSON object with `"type": "agent"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentReference {
    /// The `id` field.
    pub id: String,
    /// The `version` field.
    pub version: i32,
    pub(crate) rest: Rest,
}

/// Union type for tool configurations returned in API responses.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsAgentTool {
    /// `"type": "agent_toolset_20260401"`
    #[wire("agent_toolset_20260401", getter_name = "as_agent_toolset_20260401")]
    AgentToolset20260401(BetaManagedAgentsAgentToolset20260401),
    /// `"type": "mcp_toolset"`
    #[wire("mcp_toolset")]
    McpToolset(BetaManagedAgentsMcpToolset),
    /// A custom tool as returned in API responses.
    ///
    /// `"type": "custom"`
    #[wire("custom")]
    Custom(BetaManagedAgentsCustomTool),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsAgentTool {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::AgentToolset20260401(_) => "agent_toolset_20260401",
            Self::McpToolset(_) => "mcp_toolset",
            Self::Custom(_) => "custom",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsAgentToolset20260401> for BetaManagedAgentsAgentTool {
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolset20260401) -> Self {
        Self::AgentToolset20260401(value)
    }
}

impl From<BetaManagedAgentsMcpToolset> for BetaManagedAgentsAgentTool {
    #[inline]
    fn from(value: BetaManagedAgentsMcpToolset) -> Self {
        Self::McpToolset(value)
    }
}

impl From<BetaManagedAgentsCustomTool> for BetaManagedAgentsAgentTool {
    #[inline]
    fn from(value: BetaManagedAgentsCustomTool) -> Self {
        Self::Custom(value)
    }
}

/// Configuration for a specific agent tool.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsAgentToolConfig {
    /// Configuration for the bash tool.
    ///
    /// `"type": "bash"`
    #[wire("bash")]
    Bash(BetaManagedAgentsBashToolConfig),
    /// Configuration for the edit tool.
    ///
    /// `"type": "edit"`
    #[wire("edit")]
    Edit(BetaManagedAgentsEditToolConfig),
    /// Configuration for the read tool.
    ///
    /// `"type": "read"`
    #[wire("read")]
    Read(BetaManagedAgentsReadToolConfig),
    /// Configuration for the write tool.
    ///
    /// `"type": "write"`
    #[wire("write")]
    Write(BetaManagedAgentsWriteToolConfig),
    /// Configuration for the glob tool.
    ///
    /// `"type": "glob"`
    #[wire("glob")]
    Glob(BetaManagedAgentsGlobToolConfig),
    /// Configuration for the grep tool.
    ///
    /// `"type": "grep"`
    #[wire("grep")]
    Grep(BetaManagedAgentsGrepToolConfig),
    /// Configuration for the web_fetch tool.
    ///
    /// `"type": "web_fetch"`
    #[wire("web_fetch")]
    WebFetch(BetaManagedAgentsWebFetchToolConfig),
    /// Configuration for the web_search tool.
    ///
    /// `"type": "web_search"`
    #[wire("web_search")]
    WebSearch(BetaManagedAgentsWebSearchToolConfig),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsAgentToolConfig {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Bash(_) => "bash",
            Self::Edit(_) => "edit",
            Self::Read(_) => "read",
            Self::Write(_) => "write",
            Self::Glob(_) => "glob",
            Self::Grep(_) => "grep",
            Self::WebFetch(_) => "web_fetch",
            Self::WebSearch(_) => "web_search",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `enabled` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn enabled(&self) -> Option<bool> {
        match self {
            Self::Bash(value) => Some(value.enabled),
            Self::Edit(value) => Some(value.enabled),
            Self::Read(value) => Some(value.enabled),
            Self::Write(value) => Some(value.enabled),
            Self::Glob(value) => Some(value.enabled),
            Self::Grep(value) => Some(value.enabled),
            Self::WebFetch(value) => Some(value.enabled),
            Self::WebSearch(value) => Some(value.enabled),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["enabled"]),
        }
    }

    /// Returns the variant's `permission_policy` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    #[must_use]
    #[inline]
    pub fn permission_policy(&self) -> Option<Cow<'_, BetaManagedAgentsPermissionPolicy>> {
        match self {
            Self::Bash(value) => Some(Cow::Borrowed(&value.permission_policy)),
            Self::Edit(value) => Some(Cow::Borrowed(&value.permission_policy)),
            Self::Read(value) => Some(Cow::Borrowed(&value.permission_policy)),
            Self::Write(value) => Some(Cow::Borrowed(&value.permission_policy)),
            Self::Glob(value) => Some(Cow::Borrowed(&value.permission_policy)),
            Self::Grep(value) => Some(Cow::Borrowed(&value.permission_policy)),
            Self::WebFetch(value) => Some(Cow::Borrowed(&value.permission_policy)),
            Self::WebSearch(value) => Some(Cow::Borrowed(&value.permission_policy)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["permission_policy"]).map(Cow::Owned)
            }
        }
    }

    /// Returns the variant's `allowed_domains` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    #[must_use]
    #[inline]
    pub fn allowed_domains(&self) -> Option<Cow<'_, [String]>> {
        match self {
            Self::WebFetch(value) => value.allowed_domains.as_deref().map(Cow::Borrowed),
            Self::WebSearch(value) => value.allowed_domains.as_deref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["allowed_domains"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `blocked_domains` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    #[must_use]
    #[inline]
    pub fn blocked_domains(&self) -> Option<Cow<'_, [String]>> {
        match self {
            Self::WebFetch(value) => value.blocked_domains.as_deref().map(Cow::Borrowed),
            Self::WebSearch(value) => value.blocked_domains.as_deref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["blocked_domains"]).map(Cow::Owned)
            }
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsBashToolConfig> for BetaManagedAgentsAgentToolConfig {
    #[inline]
    fn from(value: BetaManagedAgentsBashToolConfig) -> Self {
        Self::Bash(value)
    }
}

impl From<BetaManagedAgentsEditToolConfig> for BetaManagedAgentsAgentToolConfig {
    #[inline]
    fn from(value: BetaManagedAgentsEditToolConfig) -> Self {
        Self::Edit(value)
    }
}

impl From<BetaManagedAgentsReadToolConfig> for BetaManagedAgentsAgentToolConfig {
    #[inline]
    fn from(value: BetaManagedAgentsReadToolConfig) -> Self {
        Self::Read(value)
    }
}

impl From<BetaManagedAgentsWriteToolConfig> for BetaManagedAgentsAgentToolConfig {
    #[inline]
    fn from(value: BetaManagedAgentsWriteToolConfig) -> Self {
        Self::Write(value)
    }
}

impl From<BetaManagedAgentsGlobToolConfig> for BetaManagedAgentsAgentToolConfig {
    #[inline]
    fn from(value: BetaManagedAgentsGlobToolConfig) -> Self {
        Self::Glob(value)
    }
}

impl From<BetaManagedAgentsGrepToolConfig> for BetaManagedAgentsAgentToolConfig {
    #[inline]
    fn from(value: BetaManagedAgentsGrepToolConfig) -> Self {
        Self::Grep(value)
    }
}

impl From<BetaManagedAgentsWebFetchToolConfig> for BetaManagedAgentsAgentToolConfig {
    #[inline]
    fn from(value: BetaManagedAgentsWebFetchToolConfig) -> Self {
        Self::WebFetch(value)
    }
}

impl From<BetaManagedAgentsWebSearchToolConfig> for BetaManagedAgentsAgentToolConfig {
    #[inline]
    fn from(value: BetaManagedAgentsWebSearchToolConfig) -> Self {
        Self::WebSearch(value)
    }
}

/// Configuration override for a specific tool within a toolset.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsAgentToolConfigParams {
    /// Configuration override for the bash tool.
    ///
    /// `"type": "bash"`
    #[wire("bash")]
    Bash(BetaManagedAgentsBashToolConfigParams),
    /// Configuration override for the edit tool.
    ///
    /// `"type": "edit"`
    #[wire("edit")]
    Edit(BetaManagedAgentsEditToolConfigParams),
    /// Configuration override for the read tool.
    ///
    /// `"type": "read"`
    #[wire("read")]
    Read(BetaManagedAgentsReadToolConfigParams),
    /// Configuration override for the write tool.
    ///
    /// `"type": "write"`
    #[wire("write")]
    Write(BetaManagedAgentsWriteToolConfigParams),
    /// Configuration override for the glob tool.
    ///
    /// `"type": "glob"`
    #[wire("glob")]
    Glob(BetaManagedAgentsGlobToolConfigParams),
    /// Configuration override for the grep tool.
    ///
    /// `"type": "grep"`
    #[wire("grep")]
    Grep(BetaManagedAgentsGrepToolConfigParams),
    /// Configuration override for the web_fetch tool.
    ///
    /// `"type": "web_fetch"`
    #[wire("web_fetch")]
    WebFetch(BetaManagedAgentsWebFetchToolConfigParams),
    /// Configuration override for the web_search tool.
    ///
    /// `"type": "web_search"`
    #[wire("web_search")]
    WebSearch(BetaManagedAgentsWebSearchToolConfigParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsAgentToolConfigParams {
    /// Creates a value whose `type` field is `bash`.
    ///
    /// Configuration override for the bash tool.
    #[must_use]
    #[inline]
    pub fn bash() -> Self {
        Self::Bash(BetaManagedAgentsBashToolConfigParams::new())
    }

    /// Creates a value whose `type` field is `edit`.
    ///
    /// Configuration override for the edit tool.
    #[must_use]
    #[inline]
    pub fn edit() -> Self {
        Self::Edit(BetaManagedAgentsEditToolConfigParams::new())
    }

    /// Creates a value whose `type` field is `read`.
    ///
    /// Configuration override for the read tool.
    #[must_use]
    #[inline]
    pub fn read() -> Self {
        Self::Read(BetaManagedAgentsReadToolConfigParams::new())
    }

    /// Creates a value whose `type` field is `write`.
    ///
    /// Configuration override for the write tool.
    #[must_use]
    #[inline]
    pub fn write() -> Self {
        Self::Write(BetaManagedAgentsWriteToolConfigParams::new())
    }

    /// Creates a value whose `type` field is `glob`.
    ///
    /// Configuration override for the glob tool.
    #[must_use]
    #[inline]
    pub fn glob() -> Self {
        Self::Glob(BetaManagedAgentsGlobToolConfigParams::new())
    }

    /// Creates a value whose `type` field is `grep`.
    ///
    /// Configuration override for the grep tool.
    #[must_use]
    #[inline]
    pub fn grep() -> Self {
        Self::Grep(BetaManagedAgentsGrepToolConfigParams::new())
    }

    /// Creates a value whose `type` field is `web_fetch`.
    ///
    /// Configuration override for the web_fetch tool.
    #[must_use]
    #[inline]
    pub fn web_fetch() -> Self {
        Self::WebFetch(BetaManagedAgentsWebFetchToolConfigParams::new())
    }

    /// Creates a value whose `type` field is `web_search`.
    ///
    /// Configuration override for the web_search tool.
    #[must_use]
    #[inline]
    pub fn web_search() -> Self {
        Self::WebSearch(BetaManagedAgentsWebSearchToolConfigParams::new())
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
            Self::Bash(_) => "bash",
            Self::Edit(_) => "edit",
            Self::Read(_) => "read",
            Self::Write(_) => "write",
            Self::Glob(_) => "glob",
            Self::Grep(_) => "grep",
            Self::WebFetch(_) => "web_fetch",
            Self::WebSearch(_) => "web_search",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `enabled` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn enabled(&self) -> Option<bool> {
        match self {
            Self::Bash(value) => value.enabled.into_option(),
            Self::Edit(value) => value.enabled.into_option(),
            Self::Read(value) => value.enabled.into_option(),
            Self::Write(value) => value.enabled.into_option(),
            Self::Glob(value) => value.enabled.into_option(),
            Self::Grep(value) => value.enabled.into_option(),
            Self::WebFetch(value) => value.enabled.into_option(),
            Self::WebSearch(value) => value.enabled.into_option(),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["enabled"]),
        }
    }

    /// Returns the variant's `permission_policy` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn permission_policy(&self) -> Option<Cow<'_, BetaManagedAgentsPermissionPolicy>> {
        match self {
            Self::Bash(value) => value.permission_policy.as_option().map(Cow::Borrowed),
            Self::Edit(value) => value.permission_policy.as_option().map(Cow::Borrowed),
            Self::Read(value) => value.permission_policy.as_option().map(Cow::Borrowed),
            Self::Write(value) => value.permission_policy.as_option().map(Cow::Borrowed),
            Self::Glob(value) => value.permission_policy.as_option().map(Cow::Borrowed),
            Self::Grep(value) => value.permission_policy.as_option().map(Cow::Borrowed),
            Self::WebFetch(value) => value.permission_policy.as_option().map(Cow::Borrowed),
            Self::WebSearch(value) => value.permission_policy.as_option().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["permission_policy"]).map(Cow::Owned)
            }
        }
    }

    /// Returns the variant's `allowed_domains` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn allowed_domains(&self) -> Option<Cow<'_, [String]>> {
        match self {
            Self::WebFetch(value) => value.allowed_domains.as_deref().map(Cow::Borrowed),
            Self::WebSearch(value) => value.allowed_domains.as_deref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["allowed_domains"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `blocked_domains` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn blocked_domains(&self) -> Option<Cow<'_, [String]>> {
        match self {
            Self::WebFetch(value) => value.blocked_domains.as_deref().map(Cow::Borrowed),
            Self::WebSearch(value) => value.blocked_domains.as_deref().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["blocked_domains"]).map(Cow::Owned)
            }
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsBashToolConfigParams> for BetaManagedAgentsAgentToolConfigParams {
    #[inline]
    fn from(value: BetaManagedAgentsBashToolConfigParams) -> Self {
        Self::Bash(value)
    }
}

impl From<BetaManagedAgentsEditToolConfigParams> for BetaManagedAgentsAgentToolConfigParams {
    #[inline]
    fn from(value: BetaManagedAgentsEditToolConfigParams) -> Self {
        Self::Edit(value)
    }
}

impl From<BetaManagedAgentsReadToolConfigParams> for BetaManagedAgentsAgentToolConfigParams {
    #[inline]
    fn from(value: BetaManagedAgentsReadToolConfigParams) -> Self {
        Self::Read(value)
    }
}

impl From<BetaManagedAgentsWriteToolConfigParams> for BetaManagedAgentsAgentToolConfigParams {
    #[inline]
    fn from(value: BetaManagedAgentsWriteToolConfigParams) -> Self {
        Self::Write(value)
    }
}

impl From<BetaManagedAgentsGlobToolConfigParams> for BetaManagedAgentsAgentToolConfigParams {
    #[inline]
    fn from(value: BetaManagedAgentsGlobToolConfigParams) -> Self {
        Self::Glob(value)
    }
}

impl From<BetaManagedAgentsGrepToolConfigParams> for BetaManagedAgentsAgentToolConfigParams {
    #[inline]
    fn from(value: BetaManagedAgentsGrepToolConfigParams) -> Self {
        Self::Grep(value)
    }
}

impl From<BetaManagedAgentsWebFetchToolConfigParams> for BetaManagedAgentsAgentToolConfigParams {
    #[inline]
    fn from(value: BetaManagedAgentsWebFetchToolConfigParams) -> Self {
        Self::WebFetch(value)
    }
}

impl From<BetaManagedAgentsWebSearchToolConfigParams> for BetaManagedAgentsAgentToolConfigParams {
    #[inline]
    fn from(value: BetaManagedAgentsWebSearchToolConfigParams) -> Self {
        Self::WebSearch(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsAgentToolConfigParams {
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

/// Union type for tool configurations in the tools array.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsAgentToolParams {
    /// Configuration for built-in agent tools. Use this to enable or disable groups of tools available
    /// to the agent.
    ///
    /// `"type": "agent_toolset_20260401"`
    #[wire("agent_toolset_20260401")]
    AgentToolset20260401(BetaManagedAgentsAgentToolset20260401Params),
    /// Configuration for tools from an MCP server defined in `mcp_servers`.
    ///
    /// `"type": "mcp_toolset"`
    #[wire("mcp_toolset")]
    McpToolset(BetaManagedAgentsMcpToolsetParams),
    /// A custom tool that the API client runs rather than the agent. Calls reach the client as `agent.custom_tool_use`
    /// events, and each event says what the client does next. The tool's `permission_policy` sets how
    /// the server decides each call: it allows the call (`always_allow`), asks for a `user.tool_confirmation`
    /// first (`always_ask`), or judges each call and can allow it, ask or refuse it (`auto`).
    ///
    /// `"type": "custom"`
    #[wire("custom")]
    Custom(BetaManagedAgentsCustomToolParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsAgentToolParams {
    /// Creates a value whose `type` field is `agent_toolset_20260401`.
    ///
    /// Configuration for built-in agent tools. Use this to enable or disable groups of tools available
    /// to the agent.
    #[must_use]
    #[inline]
    pub fn agent_toolset_20260401() -> Self {
        Self::AgentToolset20260401(BetaManagedAgentsAgentToolset20260401Params::new())
    }

    /// Creates a value whose `type` field is `mcp_toolset`.
    ///
    /// Configuration for tools from an MCP server defined in `mcp_servers`.
    #[must_use]
    pub fn mcp_toolset(mcp_server_name: impl Into<String>) -> Self {
        Self::McpToolset(BetaManagedAgentsMcpToolsetParams::new(mcp_server_name))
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
            Self::AgentToolset20260401(_) => "agent_toolset_20260401",
            Self::McpToolset(_) => "mcp_toolset",
            Self::Custom(_) => "custom",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsAgentToolset20260401Params> for BetaManagedAgentsAgentToolParams {
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolset20260401Params) -> Self {
        Self::AgentToolset20260401(value)
    }
}

impl From<BetaManagedAgentsMcpToolsetParams> for BetaManagedAgentsAgentToolParams {
    #[inline]
    fn from(value: BetaManagedAgentsMcpToolsetParams) -> Self {
        Self::McpToolset(value)
    }
}

impl From<BetaManagedAgentsCustomToolParams> for BetaManagedAgentsAgentToolParams {
    #[inline]
    fn from(value: BetaManagedAgentsCustomToolParams) -> Self {
        Self::Custom(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsAgentToolParams {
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

/// Resolved default configuration for agent tools.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolsetDefaultConfig {
    /// The `enabled` field.
    pub enabled: bool,
    /// Permission policy for tool execution.
    #[wire(lazy)]
    pub permission_policy: BetaManagedAgentsPermissionPolicy,
    pub(crate) rest: Rest,
}

/// Default configuration for all tools in a toolset.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolsetDefaultConfigParams {
    /// Whether tools are enabled and available to Claude by default. Defaults to true if not specified.
    pub enabled: Nullable<bool>,
    /// Default permission policy for tools. Controls whether tool calls are auto-approved or require confirmation.
    pub permission_policy: Nullable<BetaManagedAgentsPermissionPolicy>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsAgentToolsetDefaultConfigParams {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether tools are enabled and available to Claude by default. Defaults to true if not specified.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }

    /// Default permission policy for tools. Controls whether tool calls are auto-approved or require confirmation.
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

impl<T: Into<BetaManagedAgentsAgentToolsetDefaultConfigParams>> From<T>
    for Nullable<BetaManagedAgentsAgentToolsetDefaultConfigParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Carried by the [`BetaManagedAgentsAgentTool::AgentToolset20260401`] and [`BetaManagedAgentsBedrockAgentTool::AgentToolset20260401`] variants.
///
/// On the wire: a JSON object with `"type": "agent_toolset_20260401"`.
///
/// [`BetaManagedAgentsAgentTool::AgentToolset20260401`]: variant@crate::types::beta::agents::BetaManagedAgentsAgentTool::AgentToolset20260401
/// [`BetaManagedAgentsBedrockAgentTool::AgentToolset20260401`]: variant@crate::types::beta::bedrock::agents::BetaManagedAgentsBedrockAgentTool::AgentToolset20260401
#[derive(Clone, Object)]
#[wire(reply, tag = "agent_toolset_20260401")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolset20260401 {
    /// The `configs` field.
    #[wire(lazy)]
    pub configs: Vec<BetaManagedAgentsAgentToolConfig>,
    /// Resolved default configuration for agent tools.
    #[wire(lazy)]
    pub default_config: BetaManagedAgentsAgentToolsetDefaultConfig,
    pub(crate) rest: Rest,
}

/// Input payload for the `bash` tool of the `agent_toolset_20260401` toolset. All fields are optional;
/// a normal invocation supplies `command`, while `restart=true` (with no `command`) reboots the runner-side
/// bash session.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolset20260401BashInput {
    /// Shell command to execute. Omit only when `restart` is true.
    pub command: Option<String>,
    /// When true, restart the persistent bash session instead of running a command. Subsequent calls
    /// without `restart` will run against the fresh session.
    pub restart: Option<bool>,
    /// Per-call timeout in milliseconds. Defaults to the runner-wide tool timeout when omitted or zero.
    pub timeout_ms: Option<i64>,
    pub(crate) rest: Rest,
}

/// Input payload for the `edit` tool. Performs a string replacement in the named file; by default `old_string`
/// must occur exactly once.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolset20260401EditInput {
    /// Path of the file to edit.
    pub file_path: String,
    /// Replacement text.
    pub new_string: String,
    /// Substring to find and replace.
    pub old_string: String,
    /// When true, replace every occurrence of `old_string` instead of requiring a unique match.
    pub replace_all: Option<bool>,
    pub(crate) rest: Rest,
}

/// Input payload for the `glob` tool. Returns paths matching a doublestar glob pattern, newest first.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolset20260401GlobInput {
    /// Doublestar glob pattern (e.g. `**/*.go`). Absolute patterns are only permitted when the runner
    /// is configured to allow them.
    pub pattern: String,
    /// Optional directory root to search under. Defaults to the runner's working directory.
    pub path: Option<String>,
    pub(crate) rest: Rest,
}

/// Input payload for the `grep` tool. Searches file contents for a regular expression, returning matching lines.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolset20260401GrepInput {
    /// Regular expression to search for.
    pub pattern: String,
    /// Optional directory root to search under. Defaults to the runner's working directory.
    pub path: Option<String>,
    pub(crate) rest: Rest,
}

/// Configuration for built-in agent tools. Use this to enable or disable groups of tools available to
/// the agent.
///
/// On the wire: a JSON object with `"type": "agent_toolset_20260401"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "agent_toolset_20260401")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolset20260401Params {
    /// Per-tool configuration overrides.
    pub configs: Option<Vec<BetaManagedAgentsAgentToolConfigParams>>,
    /// Default configuration applied to all tools in this set.
    pub default_config: Nullable<BetaManagedAgentsAgentToolsetDefaultConfigParams>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsAgentToolset20260401Params {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends to [`configs`](field@Self::configs).
    #[must_use]
    pub fn add_config(mut self, value: impl Into<BetaManagedAgentsAgentToolConfigParams>) -> Self {
        self.configs.get_or_insert_default().push(value.into());
        self
    }

    /// Per-tool configuration overrides.
    #[must_use]
    pub fn configs(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsAgentToolConfigParams>>,
    ) -> Self {
        self.configs = value.into_option();
        self
    }

    /// Default configuration applied to all tools in this set.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn default_config(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsAgentToolsetDefaultConfigParams>,
    ) -> Self {
        self.default_config = value.into();
        self
    }
}

/// Input payload for the `read` tool. Reads file contents relative to the runner's working directory
/// (or absolute when the runner permits).
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolset20260401ReadInput {
    /// Path of the file to read.
    pub file_path: String,
    /// Optional `[start_line, end_line]` 1-indexed inclusive range. When omitted the entire file is returned.
    /// `end_line` of 0 or negative means "to end of file".
    pub view_range: Option<Vec<i64>>,
    pub(crate) rest: Rest,
}

/// Input payload for the `write` tool. Writes (overwriting) the entire file contents.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentToolset20260401WriteInput {
    /// Full file contents to write.
    pub content: String,
    /// Path of the file to write.
    pub file_path: String,
    pub(crate) rest: Rest,
}

/// Parameters for [`Agents::create`](crate::resources::beta::agents::Agents::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct AgentCreateParams {
    /// Human-readable name for the agent.
    pub name: String,
    /// Model identifier. Accepts the [model string](https://platform.claude.com/docs/en/about-claude/models/overview#latest-models-comparison),
    /// e.g. `claude-opus-5-5`, or a `model_config` object for additional configuration control
    pub model: BetaManagedAgentsModelParams,
    /// Description of what the agent does.
    pub description: Nullable<String>,
    /// Execution principal for runs of this agent. Omitting it, sending null, or sending `{"type": "service_account"}`
    /// stores the default.
    pub execution_identity: Nullable<BetaManagedAgentsExecutionIdentityParams>,
    /// MCP servers this agent connects to. Maximum 20\. Names must be unique within the array. Every
    /// server must be referenced by an `mcp_toolset` in `tools`; unreferenced servers are rejected. See
    /// the [MCP connector guide](https://platform.claude.com/docs/en/managed-agents/mcp-connector).
    pub mcp_servers: Option<Vec<BetaManagedAgentsMcpServerParams>>,
    /// Arbitrary key-value metadata. Maximum 16 pairs, keys up to 64 chars, values up to 512 chars.
    pub metadata: Option<BTreeMap<String, String>>,
    /// Multiagent orchestration configuration.
    pub multiagent: Nullable<BetaManagedAgentsMultiagentParams>,
    /// Skills available to the agent.
    pub skills: Option<Vec<BetaManagedAgentsSkillParams>>,
    /// System prompt for the agent.
    pub system: Nullable<String>,
    /// Tool configurations available to the agent. Maximum of 256 tools across all toolsets allowed.
    pub tools: Option<Vec<BetaManagedAgentsAgentToolParams>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    #[wire(beside)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl AgentCreateParams {
    /// Human-readable name for the agent.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self.rest.reset(Self::SHAPE, "name");
        self
    }

    /// Model identifier. Accepts the [model string](https://platform.claude.com/docs/en/about-claude/models/overview#latest-models-comparison),
    /// e.g. `claude-opus-5-5`, or a `model_config` object for additional configuration control
    #[must_use]
    pub fn model(mut self, value: impl Into<BetaManagedAgentsModelParams>) -> Self {
        self.model = value.into();
        self.rest.reset(Self::SHAPE, "model");
        self
    }

    /// Description of what the agent does.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }

    /// Execution principal for runs of this agent. Omitting it, sending null, or sending `{"type": "service_account"}`
    /// stores the default.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn execution_identity(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsExecutionIdentityParams>,
    ) -> Self {
        self.execution_identity = value.into();
        self
    }

    /// MCP servers this agent connects to. Maximum 20\. Names must be unique within the array. Every
    /// server must be referenced by an `mcp_toolset` in `tools`; unreferenced servers are rejected. See
    /// the [MCP connector guide](https://platform.claude.com/docs/en/managed-agents/mcp-connector).
    #[must_use]
    pub fn mcp_servers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsMcpServerParams>>,
    ) -> Self {
        self.mcp_servers = value.into_option();
        self
    }

    /// Arbitrary key-value metadata. Maximum 16 pairs, keys up to 64 chars, values up to 512 chars.
    #[must_use]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.metadata = value.into_option();
        self
    }

    /// Multiagent orchestration configuration.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn multiagent(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMultiagentParams>,
    ) -> Self {
        self.multiagent = value.into();
        self
    }

    /// Skills available to the agent.
    #[must_use]
    pub fn skills(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsSkillParams>>,
    ) -> Self {
        self.skills = value.into_option();
        self
    }

    /// System prompt for the agent.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn system(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.system = value.into();
        self
    }

    /// Tool configurations available to the agent. Maximum of 256 tools across all toolsets allowed.
    #[must_use]
    pub fn tools(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsAgentToolParams>>,
    ) -> Self {
        self.tools = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`mcp_servers`](field@Self::mcp_servers).
    #[must_use]
    pub fn add_mcp_server(mut self, value: impl Into<BetaManagedAgentsMcpServerParams>) -> Self {
        self.mcp_servers.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`skills`](field@Self::skills).
    #[must_use]
    pub fn add_skill(mut self, value: impl Into<BetaManagedAgentsSkillParams>) -> Self {
        self.skills.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`tools`](field@Self::tools).
    #[must_use]
    pub fn add_tool(mut self, value: impl Into<BetaManagedAgentsAgentToolParams>) -> Self {
        self.tools.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`AgentCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `name`
/// - `model`
#[must_use]
pub struct AgentCreateParamsBuilder<_S>(AgentCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum name {}

    #[derive(Debug)]
    pub enum model {}

    impl AgentCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](AgentCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> AgentCreateParamsBuilder<(Unset<name>, Unset<model>)> {
            let blank = Self {
                name: Wire::empty(),
                model: Wire::empty(),
                description: Wire::empty(),
                execution_identity: Wire::empty(),
                mcp_servers: Wire::empty(),
                metadata: Wire::empty(),
                multiagent: Wire::empty(),
                skills: Wire::empty(),
                system: Wire::empty(),
                tools: Wire::empty(),
                betas: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            AgentCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> AgentCreateParamsBuilder<(_S1, _S2)> {
    /// Human-readable name for the agent.
    #[inline]
    pub fn name(mut self, value: impl Into<String>) -> AgentCreateParamsBuilder<(Set, _S2)> {
        self.0 = self.0.name(value);
        AgentCreateParamsBuilder(self.0, PhantomData)
    }

    /// Model identifier. Accepts the [model string](https://platform.claude.com/docs/en/about-claude/models/overview#latest-models-comparison),
    /// e.g. `claude-opus-5-5`, or a `model_config` object for additional configuration control
    #[inline]
    pub fn model(
        mut self,
        value: impl Into<BetaManagedAgentsModelParams>,
    ) -> AgentCreateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.model(value);
        AgentCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> AgentCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> AgentCreateParamsBuilder<_S> {
    /// Description of what the agent does.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.description(value);
        self
    }

    /// Execution principal for runs of this agent. Omitting it, sending null, or sending `{"type": "service_account"}`
    /// stores the default.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn execution_identity(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsExecutionIdentityParams>,
    ) -> Self {
        self.0 = self.0.execution_identity(value);
        self
    }

    /// MCP servers this agent connects to. Maximum 20\. Names must be unique within the array. Every
    /// server must be referenced by an `mcp_toolset` in `tools`; unreferenced servers are rejected. See
    /// the [MCP connector guide](https://platform.claude.com/docs/en/managed-agents/mcp-connector).
    #[inline]
    pub fn mcp_servers(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsMcpServerParams>>,
    ) -> Self {
        self.0 = self.0.mcp_servers(value);
        self
    }

    /// Arbitrary key-value metadata. Maximum 16 pairs, keys up to 64 chars, values up to 512 chars.
    #[inline]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.0 = self.0.metadata(value);
        self
    }

    /// Multiagent orchestration configuration.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn multiagent(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMultiagentParams>,
    ) -> Self {
        self.0 = self.0.multiagent(value);
        self
    }

    /// Skills available to the agent.
    #[inline]
    pub fn skills(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsSkillParams>>,
    ) -> Self {
        self.0 = self.0.skills(value);
        self
    }

    /// System prompt for the agent.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn system(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.system(value);
        self
    }

    /// Tool configurations available to the agent. Maximum of 256 tools across all toolsets allowed.
    #[inline]
    pub fn tools(
        mut self,
        value: impl crate::IntoOption<Vec<BetaManagedAgentsAgentToolParams>>,
    ) -> Self {
        self.0 = self.0.tools(value);
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    #[inline]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.workspace_id(value);
        self
    }

    /// Appends to [`mcp_servers`](field@AgentCreateParams::mcp_servers).
    #[inline]
    pub fn add_mcp_server(mut self, value: impl Into<BetaManagedAgentsMcpServerParams>) -> Self {
        self.0 = self.0.add_mcp_server(value);
        self
    }

    /// Appends to [`skills`](field@AgentCreateParams::skills).
    #[inline]
    pub fn add_skill(mut self, value: impl Into<BetaManagedAgentsSkillParams>) -> Self {
        self.0 = self.0.add_skill(value);
        self
    }

    /// Appends to [`tools`](field@AgentCreateParams::tools).
    #[inline]
    pub fn add_tool(mut self, value: impl Into<BetaManagedAgentsAgentToolParams>) -> Self {
        self.0 = self.0.add_tool(value);
        self
    }

    /// Appends to [`betas`](field@AgentCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`AgentCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for AgentCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for AgentCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("AgentCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Agents::retrieve`](crate::resources::beta::agents::Agents::retrieve).
///
/// `agent_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AgentRetrieveParams {
    /// Unique identifier of the agent to retrieve.
    pub agent_id: String,
    /// Agent version. Omit for the most recent version. Must be at least 1 if specified.
    ///
    /// Sent as the `version` query parameter.
    pub version: Option<i32>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl AgentRetrieveParams {
    /// Creates the params from the required `agent_id`.
    #[must_use]
    pub fn new(agent_id: impl Into<String>) -> Self {
        Self {
            agent_id: agent_id.into(),
            version: None,
            betas: None,
            workspace_id: None,
        }
    }

    /// Agent version. Omit for the most recent version. Must be at least 1 if specified.
    #[must_use]
    pub fn version(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.version = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<AgentRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<AgentRetrieveParams> {
        AgentRetrieveParams::new(self)
    }
}

impl IntoParams<AgentRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<AgentRetrieveParams> {
        AgentRetrieveParams::new(self)
    }
}

impl IntoParams<AgentRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<AgentRetrieveParams> {
        AgentRetrieveParams::new(self)
    }
}

/// Parameters for [`Agents::update`](crate::resources::beta::agents::Agents::update).
///
/// `agent_id` is the only required value, so the method also accepts it alone: `update("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct AgentUpdateParams {
    /// Unique identifier of the agent to update.
    #[wire(beside)]
    pub agent_id: String,
    /// Description. Omit to preserve; send empty string or null to clear.
    pub description: Nullable<String>,
    /// Execution principal for runs of this agent. Full replacement. Omit to preserve; send null or `{"type": "service_account"}`
    /// to restore the default.
    pub execution_identity: Nullable<BetaManagedAgentsExecutionIdentityParams>,
    /// MCP servers. Full replacement. Omit to preserve; send empty array or `null` to clear. Names must
    /// be unique. Maximum 20\. Every server must be referenced by an `mcp_toolset` in the agent's resulting
    /// `tools`; unreferenced servers are rejected. See the [MCP connector guide](https://platform.claude.com/docs/en/managed-agents/mcp-connector).
    pub mcp_servers: Nullable<Vec<BetaManagedAgentsMcpServerParams>>,
    /// Metadata patch. Set a key to a string to upsert it, or to null to delete it. Omit the field to
    /// preserve. The stored bag is limited to 16 keys (up to 64 chars each) with values up to 512 chars.
    pub metadata: Nullable<BTreeMap<String, Option<String>>>,
    /// Model identifier. Accepts the [model string](https://platform.claude.com/docs/en/about-claude/models/overview#latest-models-comparison),
    /// e.g. `claude-opus-5-5`, or a `model_config` object for additional configuration control. Omit
    /// to preserve. Cannot be cleared.
    pub model: Option<BetaManagedAgentsModelParams>,
    /// Multiagent orchestration configuration. Full replacement. Omit to preserve; send null to clear.
    pub multiagent: Nullable<BetaManagedAgentsMultiagentParams>,
    /// Human-readable name. Must be non-empty. Omit to preserve. Cannot be cleared.
    pub name: Option<String>,
    /// Skills. Full replacement. Omit to preserve; send empty array or null to clear.
    pub skills: Nullable<Vec<BetaManagedAgentsSkillParams>>,
    /// System prompt. Omit to preserve; send empty string or null to clear.
    pub system: Nullable<String>,
    /// Tool configurations available to the agent. Full replacement. Omit to preserve; send empty array
    /// or null to clear. Maximum of 256 tools across all toolsets allowed.
    pub tools: Nullable<Vec<BetaManagedAgentsAgentToolParams>>,
    /// The agent's current version, used to prevent concurrent overwrites. Obtain this value from a
    /// create or retrieve response. Must be at least 1 if specified. When supplied, the request fails
    /// if it does not match the server's current version; omit to apply the update unconditionally.
    pub version: Option<i32>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    #[wire(beside)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl AgentUpdateParams {
    /// Creates the params from the required `agent_id`.
    #[must_use]
    pub fn new(agent_id: impl Into<String>) -> Self {
        Self {
            agent_id: agent_id.into(),
            description: Nullable::Unset,
            execution_identity: Nullable::Unset,
            mcp_servers: Nullable::Unset,
            metadata: Nullable::Unset,
            model: None,
            multiagent: Nullable::Unset,
            name: None,
            skills: Nullable::Unset,
            system: Nullable::Unset,
            tools: Nullable::Unset,
            version: None,
            betas: None,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// Description. Omit to preserve; send empty string or null to clear.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }

    /// Execution principal for runs of this agent. Full replacement. Omit to preserve; send null or `{"type": "service_account"}`
    /// to restore the default.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn execution_identity(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsExecutionIdentityParams>,
    ) -> Self {
        self.execution_identity = value.into();
        self
    }

    /// MCP servers. Full replacement. Omit to preserve; send empty array or `null` to clear. Names must
    /// be unique. Maximum 20\. Every server must be referenced by an `mcp_toolset` in the agent's resulting
    /// `tools`; unreferenced servers are rejected. See the [MCP connector guide](https://platform.claude.com/docs/en/managed-agents/mcp-connector).
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn mcp_servers(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsMcpServerParams>>,
    ) -> Self {
        self.mcp_servers = value.into();
        self
    }

    /// Metadata patch. Set a key to a string to upsert it, or to null to delete it. Omit the field to
    /// preserve. The stored bag is limited to 16 keys (up to 64 chars each) with values up to 512 chars.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn metadata(
        mut self,
        value: impl crate::IntoNullable<BTreeMap<String, Option<String>>>,
    ) -> Self {
        self.metadata = value.into();
        self
    }

    /// Model identifier. Accepts the [model string](https://platform.claude.com/docs/en/about-claude/models/overview#latest-models-comparison),
    /// e.g. `claude-opus-5-5`, or a `model_config` object for additional configuration control. Omit
    /// to preserve. Cannot be cleared.
    #[must_use]
    pub fn model(mut self, value: impl crate::IntoOption<BetaManagedAgentsModelParams>) -> Self {
        self.model = value.into_option();
        self
    }

    /// Multiagent orchestration configuration. Full replacement. Omit to preserve; send null to clear.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn multiagent(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsMultiagentParams>,
    ) -> Self {
        self.multiagent = value.into();
        self
    }

    /// Human-readable name. Must be non-empty. Omit to preserve. Cannot be cleared.
    #[must_use]
    pub fn name(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.name = value.into_option();
        self
    }

    /// Skills. Full replacement. Omit to preserve; send empty array or null to clear.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn skills(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsSkillParams>>,
    ) -> Self {
        self.skills = value.into();
        self
    }

    /// System prompt. Omit to preserve; send empty string or null to clear.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn system(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.system = value.into();
        self
    }

    /// Tool configurations available to the agent. Full replacement. Omit to preserve; send empty array
    /// or null to clear. Maximum of 256 tools across all toolsets allowed.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn tools(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsAgentToolParams>>,
    ) -> Self {
        self.tools = value.into();
        self
    }

    /// The agent's current version, used to prevent concurrent overwrites. Obtain this value from a
    /// create or retrieve response. Must be at least 1 if specified. When supplied, the request fails
    /// if it does not match the server's current version; omit to apply the update unconditionally.
    #[must_use]
    pub fn version(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.version = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`mcp_servers`](field@Self::mcp_servers) in this request.
    ///
    /// MCP servers. Full replacement. Omit to preserve; send empty array or `null` to clear. Names must
    /// be unique. Maximum 20\. Every server must be referenced by an `mcp_toolset` in the agent's resulting
    /// `tools`; unreferenced servers are rejected. See the [MCP connector guide](https://platform.claude.com/docs/en/managed-agents/mcp-connector).
    #[must_use]
    pub fn add_mcp_server(mut self, value: impl Into<BetaManagedAgentsMcpServerParams>) -> Self {
        self.mcp_servers.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`skills`](field@Self::skills) in this request.
    ///
    /// Skills. Full replacement. Omit to preserve; send empty array or null to clear.
    #[must_use]
    pub fn add_skill(mut self, value: impl Into<BetaManagedAgentsSkillParams>) -> Self {
        self.skills.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`tools`](field@Self::tools) in this request.
    ///
    /// Tool configurations available to the agent. Full replacement. Omit to preserve; send empty array
    /// or null to clear. Maximum of 256 tools across all toolsets allowed.
    #[must_use]
    pub fn add_tool(mut self, value: impl Into<BetaManagedAgentsAgentToolParams>) -> Self {
        self.tools.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<AgentUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<AgentUpdateParams> {
        AgentUpdateParams::new(self)
    }
}

impl IntoParams<AgentUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<AgentUpdateParams> {
        AgentUpdateParams::new(self)
    }
}

impl IntoParams<AgentUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<AgentUpdateParams> {
        AgentUpdateParams::new(self)
    }
}

/// Parameters for [`Agents::list`](crate::resources::beta::agents::Agents::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct AgentListParams {
    /// Return agents created at or after this time (inclusive).
    ///
    /// Sent as the `created_at[gte]` query parameter.
    pub created_at_gte: Option<Timestamp>,
    /// Return agents created at or before this time (inclusive).
    ///
    /// Sent as the `created_at[lte]` query parameter.
    pub created_at_lte: Option<Timestamp>,
    /// Include archived agents in results. Defaults to false.
    ///
    /// Sent as the `include_archived` query parameter.
    pub include_archived: Option<bool>,
    /// Maximum results per page. Default 20, maximum 100\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque pagination cursor from a previous response.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl AgentListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return agents created at or after this time (inclusive).
    #[must_use]
    pub fn created_at_gte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gte = value.into_option();
        self
    }

    /// Return agents created at or before this time (inclusive).
    #[must_use]
    pub fn created_at_lte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lte = value.into_option();
        self
    }

    /// Include archived agents in results. Defaults to false.
    #[must_use]
    pub fn include_archived(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_archived = value.into_option();
        self
    }

    /// Maximum results per page. Default 20, maximum 100\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque pagination cursor from a previous response.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`Agents::archive`](crate::resources::beta::agents::Agents::archive).
///
/// `agent_id` is the only required value, so the method also accepts it alone: `archive("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AgentArchiveParams {
    /// Unique identifier of the agent to archive.
    pub agent_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl AgentArchiveParams {
    /// Creates the params from the required `agent_id`.
    #[must_use]
    pub fn new(agent_id: impl Into<String>) -> Self {
        Self {
            agent_id: agent_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<AgentArchiveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<AgentArchiveParams> {
        AgentArchiveParams::new(self)
    }
}

impl IntoParams<AgentArchiveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<AgentArchiveParams> {
        AgentArchiveParams::new(self)
    }
}

impl IntoParams<AgentArchiveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<AgentArchiveParams> {
        AgentArchiveParams::new(self)
    }
}

impl AgentCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.agents.create", "/v1/agents")
                    .created_id("gen_ai.agent.id", "id")
            },
            http::Method::POST,
            "/v1/agents",
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .non_idempotent()
        .json(self)
    }
}

impl AgentRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/agents/{}",
            crate::dispatch::path_segment("agent_id", &self.agent_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.agents.retrieve",
                    "/v1/agents/{agent_id}",
                )
                .query(&["version"])
                .path_ids(&["gen_ai.agent.id"])
            },
            http::Method::GET,
            path,
        )
        .query("version", &self.version)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl AgentUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/agents/{}",
            crate::dispatch::path_segment("agent_id", &self.agent_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.agents.update", "/v1/agents/{agent_id}")
                    .path_ids(&["gen_ai.agent.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl AgentListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.agents.list", "/v1/agents").query(&[
                    "created_at[gte]",
                    "created_at[lte]",
                    "include_archived",
                    "limit",
                    "page",
                ])
            },
            http::Method::GET,
            "/v1/agents",
        )
        .query("created_at[gte]", &self.created_at_gte)
        .query("created_at[lte]", &self.created_at_lte)
        .query("include_archived", &self.include_archived)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
    }
}

impl AgentArchiveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/agents/{}/archive",
            crate::dispatch::path_segment("agent_id", &self.agent_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.agents.archive",
                    "/v1/agents/{agent_id}/archive",
                )
                .path_ids(&["gen_ai.agent.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header("anthropic-beta", &self.betas, "managed-agents-2026-04-01")
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}
