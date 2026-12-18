// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// MCP server connection through an Amazon Bedrock AgentCore gateway as returned in API responses.
///
/// On the wire: a JSON object with `"type": "aws_agentcore_gateway"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "aws_agentcore_gateway")]
#[non_exhaustive]
pub struct BetaManagedAgentsAwsAgentCoreGatewayMcpServer {
    /// ARN of the gateway.
    pub gateway_arn: String,
    /// Unique name of this server, referenced by mcp_toolset configurations.
    pub name: String,
    pub(crate) rest: Rest,
}

/// MCP server connection through an Amazon Bedrock AgentCore gateway.
///
/// On the wire: a JSON object with `"type": "aws_agentcore_gateway"`.
#[derive(Clone, Object)]
#[wire(request, tag = "aws_agentcore_gateway")]
#[non_exhaustive]
pub struct BetaManagedAgentsAwsAgentCoreGatewayMcpServerParams {
    /// ARN of the gateway. Each server of an agent names a different gateway.
    pub gateway_arn: String,
    /// Unique name for this server, referenced by mcp_toolset configurations. 1-255 characters.
    pub name: String,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaManagedAgentsAwsAgentCoreGatewayMcpServerParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `name`
/// - `gateway_arn`
#[must_use]
pub struct BetaManagedAgentsAwsAgentCoreGatewayMcpServerParamsBuilder<_S>(
    BetaManagedAgentsAwsAgentCoreGatewayMcpServerParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum name {}

    #[derive(Debug)]
    pub enum gateway_arn {}

    impl BetaManagedAgentsAwsAgentCoreGatewayMcpServerParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsAwsAgentCoreGatewayMcpServerParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaManagedAgentsAwsAgentCoreGatewayMcpServerParamsBuilder<(
            Unset<name>,
            Unset<gateway_arn>,
        )> {
            let blank = Self {
                gateway_arn: Wire::empty(),
                name: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsAwsAgentCoreGatewayMcpServerParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaManagedAgentsAwsAgentCoreGatewayMcpServerParamsBuilder<(_S1, _S2)> {
    /// ARN of the gateway. Each server of an agent names a different gateway.
    #[inline]
    pub fn gateway_arn(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsAwsAgentCoreGatewayMcpServerParamsBuilder<(_S1, Set)> {
        self.0.gateway_arn = value.into();
        BetaManagedAgentsAwsAgentCoreGatewayMcpServerParamsBuilder(self.0, PhantomData)
    }

    /// Unique name for this server, referenced by mcp_toolset configurations. 1-255 characters.
    #[inline]
    pub fn name(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsAwsAgentCoreGatewayMcpServerParamsBuilder<(Set, _S2)> {
        self.0.name = value.into();
        BetaManagedAgentsAwsAgentCoreGatewayMcpServerParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsAwsAgentCoreGatewayMcpServerParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsAwsAgentCoreGatewayMcpServerParamsBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaManagedAgentsAwsAgentCoreGatewayMcpServerParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsAwsAgentCoreGatewayMcpServerParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsAwsAgentCoreGatewayMcpServerParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsAwsAgentCoreGatewayMcpServerParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// A Managed Agents `agent` on Amazon Bedrock.
///
/// On the wire: a JSON object with `"type": "agent"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "agent")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockAgent {
    /// Unique identifier of the agent.
    pub id: String,
    /// When the agent was archived. Null if not archived.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// When version 1 was created. The same on every version.
    pub created_at: Timestamp,
    /// The caller that created the agent. The same on every version. Null when no creator was recorded.
    #[wire(required, lazy)]
    pub created_by: Option<BetaManagedAgentsCallerIdentity>,
    /// Description of what the agent does. Null until set.
    #[wire(required)]
    pub description: Option<String>,
    /// MCP servers the agent connects to.
    #[wire(lazy)]
    pub mcp_servers: Vec<BetaManagedAgentsGatewayMcpServer>,
    /// Arbitrary key-value metadata.
    pub metadata: BTreeMap<String, String>,
    /// Model the agent uses.
    #[wire(lazy)]
    pub model: BetaManagedAgentsModelConfig,
    /// Multiagent orchestration configuration. Null when the agent is single-threaded.
    #[wire(required, lazy)]
    pub multiagent: Option<BetaManagedAgentsBedrockMultiagent>,
    /// Human-readable name of the agent.
    pub name: String,
    /// ARN of the agent itself, not of an IAM role. It never changes. Null for an agent that was created
    /// without one.
    #[wire(required)]
    pub resource_arn: Option<String>,
    /// Folders of skills available to the agent.
    #[wire(lazy)]
    pub skills: Vec<BetaManagedAgentsSandboxSkill>,
    /// System prompt. Null until set.
    #[wire(required)]
    pub system: Option<String>,
    /// Tool configurations available to the agent, with every default filled in.
    #[wire(lazy)]
    pub tools: Vec<BetaManagedAgentsBedrockAgentTool>,
    /// When this version was written.
    pub updated_at: Timestamp,
    /// The agent's current version. Starts at 1 and increments when an update changes the agent.
    pub version: i32,
    /// The IAM role that a session of this agent can take when its create-session request names no role
    /// (see the text of `execution_identity` on create session), as an object: `{"type": "aws_role", "role_arn": "<role ARN>"}`.
    /// This field does not limit the roles of the agent's sessions: a create-session request can name
    /// another role. It is not the execution role of the session's sandbox. This field is null only for
    /// an agent that was stored with no role, which no request can create.
    #[wire(lazy)]
    pub execution_identity: Option<BetaManagedAgentsBedrockExecutionIdentity>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBedrockAgent {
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

/// A Managed Agents `agent` on Amazon Bedrock, as a list returns it, with only these fields. To read
/// the other fields, such as `system`, `tools` and `metadata`, retrieve the agent by its `id`, with
/// `version` for a version that is not the current one.
///
/// On the wire: a JSON object with `"type": "agent"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "agent")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockAgentListItem {
    /// Unique identifier of the agent.
    pub id: String,
    /// When the agent was archived. Null if not archived.
    #[wire(required)]
    pub archived_at: Option<Timestamp>,
    /// When version 1 was created. The same on every version.
    pub created_at: Timestamp,
    /// Model the agent uses. A list returns only the model's `id`.
    #[wire(lazy)]
    pub model: BetaManagedAgentsBedrockAgentListItemModel,
    /// Human-readable name of the agent.
    pub name: String,
    /// ARN of the agent itself, not of an IAM role. It never changes. Null for an agent that was created
    /// without one.
    #[wire(required)]
    pub resource_arn: Option<String>,
    /// When this version was written.
    pub updated_at: Timestamp,
    /// The version of the agent that this item shows. In the list of agents, it is the agent's current
    /// version. In the list of an agent's versions, each item shows a different version. Starts at 1
    /// and increments when an update changes the agent.
    pub version: i32,
    pub(crate) rest: Rest,
}

/// The model of an `agent` in a list on Amazon Bedrock: its ID only. Retrieve the agent to read the
/// model's other settings.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockAgentListItemModel {
    /// The model that will power your agent.
    ///
    /// See [models](https://docs.anthropic.com/en/docs/models-overview) for additional details and options.
    pub id: BetaManagedAgentsModel,
    pub(crate) rest: Rest,
}

/// Union type for tool configurations returned in API responses on Amazon Bedrock.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockAgentTool {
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
    /// The memory toolset of an agent, with every default filled in.
    ///
    /// `"type": "memory_toolset_20261030"`
    #[wire("memory_toolset_20261030", getter_name = "as_memory_toolset_20261030")]
    MemoryToolset20261030(BetaManagedAgentsMemoryToolset20261030),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockAgentTool {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::AgentToolset20260401(_) => "agent_toolset_20260401",
            Self::McpToolset(_) => "mcp_toolset",
            Self::Custom(_) => "custom",
            Self::MemoryToolset20261030(_) => "memory_toolset_20261030",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `default_config` field, or `None` if there is none or the field has a different type.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn default_config(&self) -> Option<Cow<'_, BetaManagedAgentsAgentToolsetDefaultConfig>> {
        match self {
            Self::AgentToolset20260401(value) => Some(Cow::Borrowed(&value.default_config)),
            Self::MemoryToolset20261030(value) => Some(Cow::Borrowed(&value.default_config)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["default_config"]).map(Cow::Owned)
            }
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsAgentToolset20260401> for BetaManagedAgentsBedrockAgentTool {
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolset20260401) -> Self {
        Self::AgentToolset20260401(value)
    }
}

impl From<BetaManagedAgentsMcpToolset> for BetaManagedAgentsBedrockAgentTool {
    #[inline]
    fn from(value: BetaManagedAgentsMcpToolset) -> Self {
        Self::McpToolset(value)
    }
}

impl From<BetaManagedAgentsCustomTool> for BetaManagedAgentsBedrockAgentTool {
    #[inline]
    fn from(value: BetaManagedAgentsCustomTool) -> Self {
        Self::Custom(value)
    }
}

impl From<BetaManagedAgentsMemoryToolset20261030> for BetaManagedAgentsBedrockAgentTool {
    #[inline]
    fn from(value: BetaManagedAgentsMemoryToolset20261030) -> Self {
        Self::MemoryToolset20261030(value)
    }
}

/// Union type for tool configurations in the tools array of an agent on Amazon Bedrock.
///
/// Amazon Bedrock does not support the `web_fetch` and `web_search` tools, so `agent_toolset_20260401`
/// holds only `bash`, `read`, `write`, `edit`, `glob` and `grep`. A request fails with a 400 error if
/// a `configs` entry of an `agent_toolset_20260401` tool names `web_fetch` or `web_search`, even with `enabled: false`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockAgentToolParams {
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
    /// Gives an agent the memory tools, through which it reads and writes the memory stores attached
    /// to its session. An entry with `type` alone enables every memory tool with `always_allow`.
    ///
    /// `"type": "memory_toolset_20261030"`
    #[wire("memory_toolset_20261030")]
    MemoryToolset20261030(BetaManagedAgentsMemoryToolset20261030Params),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockAgentToolParams {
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

    /// Creates a value whose `type` field is `memory_toolset_20261030`.
    ///
    /// Gives an agent the memory tools, through which it reads and writes the memory stores attached
    /// to its session. An entry with `type` alone enables every memory tool with `always_allow`.
    #[must_use]
    #[inline]
    pub fn memory_toolset_20261030() -> Self {
        Self::MemoryToolset20261030(BetaManagedAgentsMemoryToolset20261030Params::new())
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
            Self::AgentToolset20260401(_) => "agent_toolset_20260401",
            Self::McpToolset(_) => "mcp_toolset",
            Self::Custom(_) => "custom",
            Self::MemoryToolset20261030(_) => "memory_toolset_20261030",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `default_config` field, or `None` if there is none or the field has a different type.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn default_config(
        &self,
    ) -> Option<Cow<'_, BetaManagedAgentsAgentToolsetDefaultConfigParams>> {
        match self {
            Self::AgentToolset20260401(value) => {
                value.default_config.as_option().map(Cow::Borrowed)
            }
            Self::MemoryToolset20261030(value) => {
                value.default_config.as_option().map(Cow::Borrowed)
            }
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["default_config"]).map(Cow::Owned)
            }
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsAgentToolset20260401Params> for BetaManagedAgentsBedrockAgentToolParams {
    #[inline]
    fn from(value: BetaManagedAgentsAgentToolset20260401Params) -> Self {
        Self::AgentToolset20260401(value)
    }
}

impl From<BetaManagedAgentsMcpToolsetParams> for BetaManagedAgentsBedrockAgentToolParams {
    #[inline]
    fn from(value: BetaManagedAgentsMcpToolsetParams) -> Self {
        Self::McpToolset(value)
    }
}

impl From<BetaManagedAgentsCustomToolParams> for BetaManagedAgentsBedrockAgentToolParams {
    #[inline]
    fn from(value: BetaManagedAgentsCustomToolParams) -> Self {
        Self::Custom(value)
    }
}

impl From<BetaManagedAgentsMemoryToolset20261030Params>
    for BetaManagedAgentsBedrockAgentToolParams
{
    #[inline]
    fn from(value: BetaManagedAgentsMemoryToolset20261030Params) -> Self {
        Self::MemoryToolset20261030(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsBedrockAgentToolParams {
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

/// An IAM role that a session runs as, as shown in API responses.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockExecutionIdentity {
    /// An AWS IAM role principal as returned in API responses.
    ///
    /// `"type": "aws_role"`
    #[wire("aws_role")]
    AwsRole(BetaManagedAgentsAwsRoleExecutionIdentity),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockExecutionIdentity {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::AwsRole(_) => "aws_role",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsAwsRoleExecutionIdentity> for BetaManagedAgentsBedrockExecutionIdentity {
    #[inline]
    fn from(value: BetaManagedAgentsAwsRoleExecutionIdentity) -> Self {
        Self::AwsRole(value)
    }
}

/// An IAM role that a session runs as on Amazon Bedrock.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockExecutionIdentityParams {
    /// An AWS IAM role principal.
    ///
    /// `"type": "aws_role"`
    #[wire("aws_role")]
    AwsRole(BetaManagedAgentsAwsRoleExecutionIdentityParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockExecutionIdentityParams {
    /// Creates a value whose `type` field is `aws_role`.
    ///
    /// An AWS IAM role principal.
    #[must_use]
    pub fn aws_role(role_arn: impl Into<String>) -> Self {
        Self::AwsRole(BetaManagedAgentsAwsRoleExecutionIdentityParams::new(
            role_arn,
        ))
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
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsAwsRoleExecutionIdentityParams>
    for BetaManagedAgentsBedrockExecutionIdentityParams
{
    #[inline]
    fn from(value: BetaManagedAgentsAwsRoleExecutionIdentityParams) -> Self {
        Self::AwsRole(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsBedrockExecutionIdentityParams {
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

crate::optional::values!(BetaManagedAgentsBedrockExecutionIdentityParams);

/// An object that defines additional configuration control over model use
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockModelConfigParams {
    /// The inference profile ID of the model, such as `us.anthropic.claude-sonnet-5-5`.
    pub id: String,
    /// How hard Claude works on each inference call. Accepts a bare level string (`"high"`) or `{"type": "high"}`.
    /// When omitted, the model's default level applies, if the model has one. An agent update that omits
    /// it and sends the stored model ID keeps the stored level, if the model still accepts that level.
    pub effort: Nullable<BetaManagedAgentsEffortParams>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBedrockModelConfigParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            effort: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// How hard Claude works on each inference call. Accepts a bare level string (`"high"`) or `{"type": "high"}`.
    /// When omitted, the model's default level applies, if the model has one. An agent update that omits
    /// it and sends the stored model ID keeps the stored level, if the model still accepts that level.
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
}

/// The `model` parameter of [`BedrockAgentCreateParams`] and [`BedrockAgentUpdateParams`].
///
/// Also the type of the [`BetaManagedAgentsBedrockAgentWithOverridesParams::model`] field.
///
/// [`BedrockAgentCreateParams`]: crate::types::beta::bedrock::agents::BedrockAgentCreateParams
/// [`BedrockAgentUpdateParams`]: crate::types::beta::bedrock::agents::BedrockAgentUpdateParams
/// [`BetaManagedAgentsBedrockAgentWithOverridesParams::model`]: field@crate::types::beta::bedrock::sessions::BetaManagedAgentsBedrockAgentWithOverridesParams::model
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockModelParams {
    /// A JSON string.
    String(String),
    /// An object that defines additional configuration control over model use
    Config(BetaManagedAgentsBedrockModelConfigParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockModelParams {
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

impl From<String> for BetaManagedAgentsBedrockModelParams {
    #[inline]
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for BetaManagedAgentsBedrockModelParams {
    #[inline]
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}

impl From<&String> for BetaManagedAgentsBedrockModelParams {
    #[inline]
    fn from(value: &String) -> Self {
        Self::String(value.into())
    }
}

impl From<BetaManagedAgentsBedrockModelConfigParams> for BetaManagedAgentsBedrockModelParams {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockModelConfigParams) -> Self {
        Self::Config(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsBedrockModelParams {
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

crate::optional::values!(BetaManagedAgentsBedrockModelParams);

/// Resolved multiagent orchestration configuration as returned on an `agent` on Amazon Bedrock.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockMultiagent {
    /// Resolved coordinator topology with a concrete agent roster.
    ///
    /// `"type": "coordinator"`
    #[wire("coordinator")]
    Coordinator(BetaManagedAgentsBedrockMultiagentCoordinator),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockMultiagent {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Coordinator(_) => "coordinator",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsBedrockMultiagentCoordinator> for BetaManagedAgentsBedrockMultiagent {
    #[inline]
    fn from(value: BetaManagedAgentsBedrockMultiagentCoordinator) -> Self {
        Self::Coordinator(value)
    }
}

/// Resolved coordinator topology with a concrete agent roster.
///
/// On the wire: a JSON object with `"type": "coordinator"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "coordinator")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockMultiagentCoordinator {
    /// Agents the coordinator may spawn as session threads, each resolved to a specific version.
    #[wire(lazy)]
    pub agents: Vec<BetaManagedAgentsBedrockMultiagentRosterEntry>,
    pub(crate) rest: Rest,
}

/// A coordinator topology: the session's primary thread orchestrates work by spawning session threads,
/// each running an agent drawn from the `agents` roster.
///
/// On the wire: a JSON object with `"type": "coordinator"`.
#[derive(Clone, Object)]
#[wire(request, tag = "coordinator")]
#[non_exhaustive]
pub struct BetaManagedAgentsBedrockMultiagentCoordinatorParams {
    /// Agents the coordinator may spawn as session threads. 1–20 entries. Each entry is an agent ID
    /// string, a versioned `{"type":"agent","id","version"}` reference, or `{"type":"self"}` to allow
    /// recursive self-invocation. Entries must reference distinct agents (after resolving `self` and
    /// string forms); at most one `self`. No two entries can name agents with the same name, in any
    /// letter case. Referenced agents must exist, must not be archived, and must not themselves have
    /// `multiagent` set (depth limit 1).
    pub agents: Vec<BetaManagedAgentsBedrockMultiagentRosterEntryParams>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsBedrockMultiagentCoordinatorParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        agents: impl IntoIterator<Item = impl Into<BetaManagedAgentsBedrockMultiagentRosterEntryParams>>,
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
        value: impl Into<BetaManagedAgentsBedrockMultiagentRosterEntryParams>,
    ) -> Self {
        self.agents.push(value.into());
        self
    }
}

/// Multiagent orchestration configuration for an `agent` on Amazon Bedrock.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockMultiagentParams {
    /// A coordinator topology: the session's primary thread orchestrates work by spawning session threads,
    /// each running an agent drawn from the `agents` roster.
    ///
    /// `"type": "coordinator"`
    #[wire("coordinator")]
    Coordinator(BetaManagedAgentsBedrockMultiagentCoordinatorParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockMultiagentParams {
    /// Creates a value whose `type` field is `coordinator`.
    ///
    /// A coordinator topology: the session's primary thread orchestrates work by spawning session threads,
    /// each running an agent drawn from the `agents` roster.
    #[must_use]
    pub fn coordinator(
        agents: impl IntoIterator<Item = impl Into<BetaManagedAgentsBedrockMultiagentRosterEntryParams>>,
    ) -> Self {
        Self::Coordinator(BetaManagedAgentsBedrockMultiagentCoordinatorParams::new(
            agents,
        ))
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
            Self::Coordinator(_) => "coordinator",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsBedrockMultiagentCoordinatorParams>
    for BetaManagedAgentsBedrockMultiagentParams
{
    #[inline]
    fn from(value: BetaManagedAgentsBedrockMultiagentCoordinatorParams) -> Self {
        Self::Coordinator(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsBedrockMultiagentParams {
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

impl<T: Into<BetaManagedAgentsBedrockMultiagentParams>> From<T>
    for Nullable<BetaManagedAgentsBedrockMultiagentParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// A resolved multiagent roster entry.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockMultiagentRosterEntry {
    /// A resolved agent reference with a concrete version.
    ///
    /// `"type": "agent"`
    #[wire("agent")]
    Agent(BetaManagedAgentsAgentReference),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsBedrockMultiagentRosterEntry {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Agent(_) => "agent",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsAgentReference> for BetaManagedAgentsBedrockMultiagentRosterEntry {
    #[inline]
    fn from(value: BetaManagedAgentsAgentReference) -> Self {
        Self::Agent(value)
    }
}

/// An entry in a multiagent roster: an agent ID string, a versioned agent reference, or `self`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaManagedAgentsBedrockMultiagentRosterEntryParams {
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

impl BetaManagedAgentsBedrockMultiagentRosterEntryParams {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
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

impl From<String> for BetaManagedAgentsBedrockMultiagentRosterEntryParams {
    #[inline]
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for BetaManagedAgentsBedrockMultiagentRosterEntryParams {
    #[inline]
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}

impl From<&String> for BetaManagedAgentsBedrockMultiagentRosterEntryParams {
    #[inline]
    fn from(value: &String) -> Self {
        Self::String(value.into())
    }
}

impl From<BetaManagedAgentsAgentParams> for BetaManagedAgentsBedrockMultiagentRosterEntryParams {
    #[inline]
    fn from(value: BetaManagedAgentsAgentParams) -> Self {
        Self::Agent(value)
    }
}

impl From<BetaManagedAgentsMultiagentSelfParams>
    for BetaManagedAgentsBedrockMultiagentRosterEntryParams
{
    #[inline]
    fn from(value: BetaManagedAgentsMultiagentSelfParams) -> Self {
        Self::Self_(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsBedrockMultiagentRosterEntryParams {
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

/// The caller that made a request: a person, an IAM role, an IAM user or an AWS account's root user.
/// Treat a `type` you don't know as an unknown caller.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsCallerIdentity {
    /// A person who signed in through an identity provider.
    ///
    /// `"type": "person_actor"`
    #[wire("person_actor")]
    PersonActor(BetaManagedAgentsPersonActor),
    /// An IAM role.
    ///
    /// `"type": "role_actor"`
    #[wire("role_actor")]
    RoleActor(BetaManagedAgentsRoleActor),
    /// An IAM user.
    ///
    /// `"type": "iam_user_actor"`
    #[wire("iam_user_actor")]
    IamUserActor(BetaManagedAgentsIamUserActor),
    /// The root user of an AWS account.
    ///
    /// `"type": "root_user_actor"`
    #[wire("root_user_actor")]
    RootUserActor(BetaManagedAgentsRootUserActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsCallerIdentity {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::PersonActor(_) => "person_actor",
            Self::RoleActor(_) => "role_actor",
            Self::IamUserActor(_) => "iam_user_actor",
            Self::RootUserActor(_) => "root_user_actor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `arn` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn arn(&self) -> Option<&str> {
        match self {
            Self::RoleActor(value) => Some(value.arn.as_str()),
            Self::IamUserActor(value) => Some(value.arn.as_str()),
            Self::RootUserActor(value) => Some(value.arn.as_str()),
            Self::Unknown(value) => value.as_json()["arn"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsPersonActor> for BetaManagedAgentsCallerIdentity {
    #[inline]
    fn from(value: BetaManagedAgentsPersonActor) -> Self {
        Self::PersonActor(value)
    }
}

impl From<BetaManagedAgentsRoleActor> for BetaManagedAgentsCallerIdentity {
    #[inline]
    fn from(value: BetaManagedAgentsRoleActor) -> Self {
        Self::RoleActor(value)
    }
}

impl From<BetaManagedAgentsIamUserActor> for BetaManagedAgentsCallerIdentity {
    #[inline]
    fn from(value: BetaManagedAgentsIamUserActor) -> Self {
        Self::IamUserActor(value)
    }
}

impl From<BetaManagedAgentsRootUserActor> for BetaManagedAgentsCallerIdentity {
    #[inline]
    fn from(value: BetaManagedAgentsRootUserActor) -> Self {
        Self::RootUserActor(value)
    }
}

/// MCP server connection through a gateway as returned in API responses.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsGatewayMcpServer {
    /// MCP server connection through an Amazon Bedrock AgentCore gateway as returned in API responses.
    ///
    /// `"type": "aws_agentcore_gateway"`
    #[wire("aws_agentcore_gateway", getter_name = "as_aws_agentcore_gateway")]
    AwsAgentCoreGateway(BetaManagedAgentsAwsAgentCoreGatewayMcpServer),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsGatewayMcpServer {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::AwsAgentCoreGateway(_) => "aws_agentcore_gateway",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsAwsAgentCoreGatewayMcpServer> for BetaManagedAgentsGatewayMcpServer {
    #[inline]
    fn from(value: BetaManagedAgentsAwsAgentCoreGatewayMcpServer) -> Self {
        Self::AwsAgentCoreGateway(value)
    }
}

/// MCP server connection through a gateway.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsGatewayMcpServerParams {
    /// MCP server connection through an Amazon Bedrock AgentCore gateway.
    ///
    /// `"type": "aws_agentcore_gateway"`
    #[wire("aws_agentcore_gateway")]
    AwsAgentCoreGateway(BetaManagedAgentsAwsAgentCoreGatewayMcpServerParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsGatewayMcpServerParams {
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
            Self::AwsAgentCoreGateway(_) => "aws_agentcore_gateway",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsAwsAgentCoreGatewayMcpServerParams>
    for BetaManagedAgentsGatewayMcpServerParams
{
    #[inline]
    fn from(value: BetaManagedAgentsAwsAgentCoreGatewayMcpServerParams) -> Self {
        Self::AwsAgentCoreGateway(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsGatewayMcpServerParams {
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

/// An IAM user.
///
/// On the wire: a JSON object with `"type": "iam_user_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "iam_user_actor")]
#[non_exhaustive]
pub struct BetaManagedAgentsIamUserActor {
    /// The IAM user's ARN at the time of the request. Renaming the user changes its ARN and not its ID.
    pub arn: String,
    /// The IAM user's unique ID.
    pub iam_user_id: String,
    pub(crate) rest: Rest,
}

/// Configuration for a specific memory tool, with every default filled in.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsMemoryToolConfig {
    /// The `enabled` field.
    pub enabled: bool,
    /// Memory tool identifier. `memory_list`, `memory_read` and `memory_search` read. `memory_write`,
    /// `memory_str_replace`, `memory_append` and `memory_delete` write.
    pub name: BetaManagedAgentsMemoryToolName,
    /// Permission policy for tool execution.
    #[wire(lazy)]
    pub permission_policy: BetaManagedAgentsPermissionPolicy,
    /// The same value as `name`.
    #[wire(rename = "type")]
    pub tool_type: BetaManagedAgentsMemoryToolName,
    pub(crate) rest: Rest,
}

/// Configuration override for a specific memory tool.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaManagedAgentsMemoryToolConfigParams {
    /// The memory tool this entry configures. At most one entry per tool.
    pub name: BetaManagedAgentsMemoryToolName,
    /// Whether this tool is enabled and available to Claude. Overrides the default_config setting.
    pub enabled: Nullable<bool>,
    /// Permission policy for this tool. Overrides the default_config setting.
    pub permission_policy: Nullable<BetaManagedAgentsPermissionPolicy>,
    /// Optional. Must equal `name`.
    #[wire(rename = "type")]
    pub tool_type: Option<BetaManagedAgentsMemoryToolName>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMemoryToolConfigParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<BetaManagedAgentsMemoryToolName>) -> Self {
        Self {
            name: name.into(),
            enabled: Nullable::Unset,
            permission_policy: Nullable::Unset,
            tool_type: None,
            rest: Rest::NONE,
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

    /// Permission policy for this tool. Overrides the default_config setting.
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

    /// Optional. Must equal `name`.
    #[must_use]
    pub fn tool_type(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsMemoryToolName>,
    ) -> Self {
        self.tool_type = value.into_option();
        self
    }
}

/// Memory tool identifier. `memory_list`, `memory_read` and `memory_search` read. `memory_write`, `memory_str_replace`,
/// `memory_append` and `memory_delete` write.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsMemoryToolName {
    /// Wire value: `memory_list`.
    MemoryList,
    /// Wire value: `memory_read`.
    MemoryRead,
    /// Wire value: `memory_search`.
    MemorySearch,
    /// Wire value: `memory_write`.
    MemoryWrite,
    /// Wire value: `memory_str_replace`.
    MemoryStrReplace,
    /// Wire value: `memory_append`.
    MemoryAppend,
    /// Wire value: `memory_delete`.
    MemoryDelete,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsMemoryToolName {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::MemoryList => "memory_list",
            Self::MemoryRead => "memory_read",
            Self::MemorySearch => "memory_search",
            Self::MemoryWrite => "memory_write",
            Self::MemoryStrReplace => "memory_str_replace",
            Self::MemoryAppend => "memory_append",
            Self::MemoryDelete => "memory_delete",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "memory_list",
            "memory_read",
            "memory_search",
            "memory_write",
            "memory_str_replace",
            "memory_append",
            "memory_delete",
        ]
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
            "memory_list" => Some(Self::MemoryList),
            "memory_read" => Some(Self::MemoryRead),
            "memory_search" => Some(Self::MemorySearch),
            "memory_write" => Some(Self::MemoryWrite),
            "memory_str_replace" => Some(Self::MemoryStrReplace),
            "memory_append" => Some(Self::MemoryAppend),
            "memory_delete" => Some(Self::MemoryDelete),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsMemoryToolName {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsMemoryToolName {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsMemoryToolName {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsMemoryToolName {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsMemoryToolName {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsMemoryToolName {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaManagedAgentsMemoryToolName);

/// The memory toolset of an agent, with every default filled in.
///
/// On the wire: a JSON object with `"type": "memory_toolset_20261030"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "memory_toolset_20261030")]
#[non_exhaustive]
pub struct BetaManagedAgentsMemoryToolset20261030 {
    /// The entries the request sent, in its order. Empty if it sent none.
    #[wire(lazy)]
    pub configs: Vec<BetaManagedAgentsMemoryToolConfig>,
    /// Resolved default configuration for agent tools.
    #[wire(lazy)]
    pub default_config: BetaManagedAgentsAgentToolsetDefaultConfig,
    pub(crate) rest: Rest,
}

/// Gives an agent the memory tools, through which it reads and writes the memory stores attached to its
/// session. An entry with `type` alone enables every memory tool with `always_allow`.
///
/// A thread is offered a memory tool only if its own agent's entry enables it and the session has a
/// `memory_store` resource. A writing tool also needs a store attached `read_write`.
///
/// On the wire: a JSON object with `"type": "memory_toolset_20261030"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "memory_toolset_20261030")]
#[non_exhaustive]
pub struct BetaManagedAgentsMemoryToolset20261030Params {
    /// Per-tool configuration overrides. Null is treated as an empty array.
    pub configs: Nullable<Vec<BetaManagedAgentsMemoryToolConfigParams>>,
    /// Default configuration applied to all tools in this set. Defaults: `enabled` true, `permission_policy` `always_allow`.
    pub default_config: Nullable<BetaManagedAgentsAgentToolsetDefaultConfigParams>,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsMemoryToolset20261030Params {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends to [`configs`](field@Self::configs).
    #[must_use]
    pub fn add_config(mut self, value: impl Into<BetaManagedAgentsMemoryToolConfigParams>) -> Self {
        self.configs.get_or_insert_default().push(value.into());
        self
    }

    /// Per-tool configuration overrides. Null is treated as an empty array.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn configs(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsMemoryToolConfigParams>>,
    ) -> Self {
        self.configs = value.into();
        self
    }

    /// Default configuration applied to all tools in this set. Defaults: `enabled` true, `permission_policy` `always_allow`.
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

/// A person who signed in through an identity provider.
///
/// On the wire: a JSON object with `"type": "person_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "person_actor")]
#[non_exhaustive]
pub struct BetaManagedAgentsPersonActor {
    /// The person's identity provider.
    pub issuer: String,
    /// The person's subject at that identity provider.
    pub subject: String,
    pub(crate) rest: Rest,
}

/// An IAM role.
///
/// On the wire: a JSON object with `"type": "role_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "role_actor")]
#[non_exhaustive]
pub struct BetaManagedAgentsRoleActor {
    /// The IAM role's ARN.
    pub arn: String,
    /// The IAM role's unique ID.
    pub role_id: String,
    pub(crate) rest: Rest,
}

/// The root user of an AWS account.
///
/// On the wire: a JSON object with `"type": "root_user_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "root_user_actor")]
#[non_exhaustive]
pub struct BetaManagedAgentsRootUserActor {
    /// The root user's ARN.
    pub arn: String,
    pub(crate) rest: Rest,
}

/// An S3 folder that contains skills, as returned in API responses.
///
/// On the wire: a JSON object with `"type": "s3_mount"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "s3_mount")]
#[non_exhaustive]
pub struct BetaManagedAgentsS3MountSkill {
    /// Where the folder is mounted in the sandbox.
    pub mount_path: String,
    /// AWS Region of the bucket.
    pub region: String,
    /// The S3 folder, with exactly one trailing `/`. `{session_id}` is returned as written.
    pub s3_uri: String,
    pub(crate) rest: Rest,
}

/// An S3 folder that contains skills. It is mounted read-only at `mount_path` each time the session's
/// sandbox starts. If S3 folders and files are not turned on for your account, any request that names
/// this entry fails with a 400 error: ask your AWS contact. The session's `environment_id` must name
/// an AgentCore Runtime on platform version V2, or an endpoint of one, and that runtime's image must
/// be able to mount S3 folders (the Claude Managed Agents for Amazon Bedrock guide shows how to build
/// one). Otherwise the create-session request fails with a 400 error, or every start of the sandbox fails
/// with `s3_mount_error`. The session's agent must have the `read` tool enabled. The sandbox's execution
/// role must be able to list and read the folder. That role is not the one in `execution_identity`.
///
/// On the wire: a JSON object with `"type": "s3_mount"`.
#[derive(Clone, Object)]
#[wire(request, tag = "s3_mount")]
#[non_exhaustive]
pub struct BetaManagedAgentsS3MountSkillParams {
    /// Where the folder is mounted in the sandbox: a path under `/mnt/` of letters, digits, `.`, `_`,
    /// `-` and `/`, with no empty, "." or ".." segment and no trailing `/`. Up to 1024 characters, and
    /// up to 255 characters in each segment. A segment is the text between two `/`, or the text after
    /// the last `/`. Not `/mnt/workspace`, `/mnt/memory`, or anything under either.
    pub mount_path: String,
    /// AWS Region of the bucket, such as `us-east-1`.
    pub region: String,
    /// The S3 folder, as `s3://bucket/folder/` with one or more folder names. Up to 1024 characters,
    /// with any `{session_id}` filled in. The bucket must be a general purpose bucket. Use the bucket's
    /// name, not an access point alias. A folder name can be the template variable `{session_id}`. Send
    /// those characters as written: the service replaces them with each session's own ID when that session
    /// is created.
    pub s3_uri: String,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaManagedAgentsS3MountSkillParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `s3_uri`
/// - `region`
/// - `mount_path`
#[must_use]
pub struct BetaManagedAgentsS3MountSkillParamsBuilder<_S>(
    BetaManagedAgentsS3MountSkillParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum s3_uri {}

    #[derive(Debug)]
    pub enum region {}

    #[derive(Debug)]
    pub enum mount_path {}

    impl BetaManagedAgentsS3MountSkillParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsS3MountSkillParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaManagedAgentsS3MountSkillParamsBuilder<(
            Unset<s3_uri>,
            Unset<region>,
            Unset<mount_path>,
        )> {
            let blank = Self {
                mount_path: Wire::empty(),
                region: Wire::empty(),
                s3_uri: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsS3MountSkillParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> BetaManagedAgentsS3MountSkillParamsBuilder<(_S1, _S2, _S3)> {
    /// Where the folder is mounted in the sandbox: a path under `/mnt/` of letters, digits, `.`, `_`,
    /// `-` and `/`, with no empty, "." or ".." segment and no trailing `/`. Up to 1024 characters, and
    /// up to 255 characters in each segment. A segment is the text between two `/`, or the text after
    /// the last `/`. Not `/mnt/workspace`, `/mnt/memory`, or anything under either.
    #[inline]
    pub fn mount_path(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsS3MountSkillParamsBuilder<(_S1, _S2, Set)> {
        self.0.mount_path = value.into();
        BetaManagedAgentsS3MountSkillParamsBuilder(self.0, PhantomData)
    }

    /// AWS Region of the bucket, such as `us-east-1`.
    #[inline]
    pub fn region(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsS3MountSkillParamsBuilder<(_S1, Set, _S3)> {
        self.0.region = value.into();
        BetaManagedAgentsS3MountSkillParamsBuilder(self.0, PhantomData)
    }

    /// The S3 folder, as `s3://bucket/folder/` with one or more folder names. Up to 1024 characters,
    /// with any `{session_id}` filled in. The bucket must be a general purpose bucket. Use the bucket's
    /// name, not an access point alias. A folder name can be the template variable `{session_id}`. Send
    /// those characters as written: the service replaces them with each session's own ID when that session
    /// is created.
    #[inline]
    pub fn s3_uri(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsS3MountSkillParamsBuilder<(Set, _S2, _S3)> {
        self.0.s3_uri = value.into();
        BetaManagedAgentsS3MountSkillParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsS3MountSkillParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsS3MountSkillParamsBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaManagedAgentsS3MountSkillParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsS3MountSkillParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsS3MountSkillParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsS3MountSkillParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// A folder in the session's sandbox that contains skills, as returned in API responses.
///
/// On the wire: a JSON object with `"type": "sandbox_path"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "sandbox_path")]
#[non_exhaustive]
pub struct BetaManagedAgentsSandboxPathSkill {
    /// Absolute path of the folder.
    pub path: String,
    pub(crate) rest: Rest,
}

/// A folder in the session's sandbox that contains skills. The session's agent must have the `read`
/// tool enabled.
///
/// On the wire: a JSON object with `"type": "sandbox_path"`.
#[derive(Clone, Object)]
#[wire(request, tag = "sandbox_path")]
#[non_exhaustive]
pub struct BetaManagedAgentsSandboxPathSkillParams {
    /// Absolute path of the folder. Up to 1024 printable ASCII characters, with no ".." segment and
    /// no template variable. Not `/mnt/memory` or anything under it, because sessions write there.
    pub path: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsSandboxPathSkillParams {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            rest: Rest::NONE,
        }
    }
}

/// A folder of skills for the session's sandbox, as returned in API responses.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSandboxSkill {
    /// A folder in the session's sandbox that contains skills, as returned in API responses.
    ///
    /// `"type": "sandbox_path"`
    #[wire("sandbox_path")]
    SandboxPath(BetaManagedAgentsSandboxPathSkill),
    /// An S3 folder that contains skills, as returned in API responses.
    ///
    /// `"type": "s3_mount"`
    #[wire("s3_mount")]
    S3Mount(BetaManagedAgentsS3MountSkill),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSandboxSkill {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::SandboxPath(_) => "sandbox_path",
            Self::S3Mount(_) => "s3_mount",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsSandboxPathSkill> for BetaManagedAgentsSandboxSkill {
    #[inline]
    fn from(value: BetaManagedAgentsSandboxPathSkill) -> Self {
        Self::SandboxPath(value)
    }
}

impl From<BetaManagedAgentsS3MountSkill> for BetaManagedAgentsSandboxSkill {
    #[inline]
    fn from(value: BetaManagedAgentsS3MountSkill) -> Self {
        Self::S3Mount(value)
    }
}

/// A folder of skills for the session's sandbox. If the folder holds a `SKILL.md` file, it is one skill.
/// Otherwise, each direct subfolder that holds a `SKILL.md` file is a skill. The model gets a list of
/// the skills only if the session's agent has the `bash` tool enabled. The service runs a fixed command
/// in the sandbox to make the list, and it never asks the client to confirm that command. Only the `bash`
/// settings on the session's agent count, and they apply to every agent in that agent's `multiagent`
/// roster. The list can be missing when the sandbox is slow to start, or when those settings change to
/// allow it only after the session's first model request. Without the list of skills, the model gets
/// only the folder's path, and it must find the skills itself.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSandboxSkillParams {
    /// A folder in the session's sandbox that contains skills. The session's agent must have the `read`
    /// tool enabled.
    ///
    /// `"type": "sandbox_path"`
    #[wire("sandbox_path")]
    SandboxPath(BetaManagedAgentsSandboxPathSkillParams),
    /// An S3 folder that contains skills. It is mounted read-only at `mount_path` each time the session's
    /// sandbox starts. If S3 folders and files are not turned on for your account, any request that names
    /// this entry fails with a 400 error: ask your AWS contact. The session's `environment_id` must name
    /// an AgentCore Runtime on platform version V2, or an endpoint of one, and that runtime's image
    /// must be able to mount S3 folders (the Claude Managed Agents for Amazon Bedrock guide shows how
    /// to build one). Otherwise the create-session request fails with a 400 error, or every start of
    /// the sandbox fails with `s3_mount_error`. The session's agent must have the `read` tool enabled.
    /// The sandbox's execution role must be able to list and read the folder. That role is not the one
    /// in `execution_identity`.
    ///
    /// `"type": "s3_mount"`
    #[wire("s3_mount")]
    S3Mount(BetaManagedAgentsS3MountSkillParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSandboxSkillParams {
    /// Creates a value whose `type` field is `sandbox_path`.
    ///
    /// A folder in the session's sandbox that contains skills. The session's agent must have the `read`
    /// tool enabled.
    #[must_use]
    pub fn sandbox_path(path: impl Into<String>) -> Self {
        Self::SandboxPath(BetaManagedAgentsSandboxPathSkillParams::new(path))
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
            Self::SandboxPath(_) => "sandbox_path",
            Self::S3Mount(_) => "s3_mount",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsSandboxPathSkillParams> for BetaManagedAgentsSandboxSkillParams {
    #[inline]
    fn from(value: BetaManagedAgentsSandboxPathSkillParams) -> Self {
        Self::SandboxPath(value)
    }
}

impl From<BetaManagedAgentsS3MountSkillParams> for BetaManagedAgentsSandboxSkillParams {
    #[inline]
    fn from(value: BetaManagedAgentsS3MountSkillParams) -> Self {
        Self::S3Mount(value)
    }
}

impl TryFrom<Value> for BetaManagedAgentsSandboxSkillParams {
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
