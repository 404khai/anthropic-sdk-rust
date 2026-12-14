// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Parameters for [`Agents::create`](crate::resources::beta::bedrock::agents::Agents::create).
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BedrockAgentCreateParams {
    /// Human-readable name for the agent.
    pub name: String,
    /// Model identifier. Amazon Bedrock takes an inference profile ID, such as `us.anthropic.claude-sonnet-5-5`.
    /// The prefix of the ID, such as `us.`, `eu.` or `global.`, decides where the model runs. Amazon
    /// Bedrock refuses these with a 400 error: a Claude model name (`claude-sonnet-5-5`), an ID with
    /// no geography prefix (`anthropic.claude-sonnet-5-5`) and an inference profile ARN. Send the inference
    /// profile ID as a string, or as `id` in an object.
    pub model: BetaManagedAgentsBedrockModelParams,
    /// The IAM role, in your account, that a session of this agent can take when its create-session request
    /// names no role (see the text of `execution_identity` on create session), as an object: `{"type": "aws_role", "role_arn": "<role ARN>"}`.
    /// This field is required: if a create-agent request names no role, or an empty one, Amazon Bedrock
    /// refuses it with a 400 error. The role cannot be set, changed or removed after the agent is created:
    /// a different role needs a new agent. This field does not limit the roles of the agent's sessions:
    /// a create-session request can name another role. It is not the execution role of the session's
    /// sandbox. Only a caller that signs in as an IAM role can send a role, so only such a caller can
    /// create an agent.
    pub execution_identity: BetaManagedAgentsBedrockExecutionIdentityParams,
    /// Description of what the agent does.
    pub description: Nullable<String>,
    /// MCP servers this agent connects to. Maximum 20\. Names must be unique within the array. Every
    /// server must be referenced by an `mcp_toolset` in `tools`; unreferenced servers are rejected. Null
    /// is treated as an empty array.
    pub mcp_servers: Nullable<Vec<BetaManagedAgentsGatewayMcpServerParams>>,
    /// Arbitrary key-value metadata. Maximum 16 pairs, keys up to 64 chars, values up to 512 chars.
    pub metadata: Option<BTreeMap<String, String>>,
    /// Multiagent orchestration configuration. Amazon Bedrock supports only the `coordinator` type:
    /// a request with any other type fails with a 400 error.
    pub multiagent: Nullable<BetaManagedAgentsBedrockMultiagentParams>,
    /// Folders of skills available to the agent. Maximum 20\. Null is treated as an empty array.
    pub skills: Nullable<Vec<BetaManagedAgentsSandboxSkillParams>>,
    /// System prompt for the agent.
    pub system: Nullable<String>,
    /// Tool configurations available to the agent. Maximum 128\. Null is treated as an empty array. `web_fetch`
    /// and `web_search` are not supported on Amazon Bedrock: a `configs` entry that names either fails
    /// with a 400 error.
    pub tools: Nullable<Vec<BetaManagedAgentsBedrockAgentToolParams>>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl BedrockAgentCreateParams {
    /// Human-readable name for the agent.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self.rest.reset(Self::SHAPE, "name");
        self
    }

    /// Model identifier. Amazon Bedrock takes an inference profile ID, such as `us.anthropic.claude-sonnet-5-5`.
    /// The prefix of the ID, such as `us.`, `eu.` or `global.`, decides where the model runs. Amazon
    /// Bedrock refuses these with a 400 error: a Claude model name (`claude-sonnet-5-5`), an ID with
    /// no geography prefix (`anthropic.claude-sonnet-5-5`) and an inference profile ARN. Send the inference
    /// profile ID as a string, or as `id` in an object.
    #[must_use]
    pub fn model(mut self, value: impl Into<BetaManagedAgentsBedrockModelParams>) -> Self {
        self.model = value.into();
        self.rest.reset(Self::SHAPE, "model");
        self
    }

    /// The IAM role, in your account, that a session of this agent can take when its create-session request
    /// names no role (see the text of `execution_identity` on create session), as an object: `{"type": "aws_role", "role_arn": "<role ARN>"}`.
    /// This field is required: if a create-agent request names no role, or an empty one, Amazon Bedrock
    /// refuses it with a 400 error. The role cannot be set, changed or removed after the agent is created:
    /// a different role needs a new agent. This field does not limit the roles of the agent's sessions:
    /// a create-session request can name another role. It is not the execution role of the session's
    /// sandbox. Only a caller that signs in as an IAM role can send a role, so only such a caller can
    /// create an agent.
    #[must_use]
    pub fn execution_identity(
        mut self,
        value: impl Into<BetaManagedAgentsBedrockExecutionIdentityParams>,
    ) -> Self {
        self.execution_identity = value.into();
        self.rest.reset(Self::SHAPE, "execution_identity");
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

    /// MCP servers this agent connects to. Maximum 20\. Names must be unique within the array. Every
    /// server must be referenced by an `mcp_toolset` in `tools`; unreferenced servers are rejected. Null
    /// is treated as an empty array.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn mcp_servers(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsGatewayMcpServerParams>>,
    ) -> Self {
        self.mcp_servers = value.into();
        self
    }

    /// Arbitrary key-value metadata. Maximum 16 pairs, keys up to 64 chars, values up to 512 chars.
    #[must_use]
    pub fn metadata(mut self, value: impl crate::IntoOption<BTreeMap<String, String>>) -> Self {
        self.metadata = value.into_option();
        self
    }

    /// Multiagent orchestration configuration. Amazon Bedrock supports only the `coordinator` type:
    /// a request with any other type fails with a 400 error.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn multiagent(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsBedrockMultiagentParams>,
    ) -> Self {
        self.multiagent = value.into();
        self
    }

    /// Folders of skills available to the agent. Maximum 20\. Null is treated as an empty array.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn skills(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsSandboxSkillParams>>,
    ) -> Self {
        self.skills = value.into();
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

    /// Tool configurations available to the agent. Maximum 128\. Null is treated as an empty array. `web_fetch`
    /// and `web_search` are not supported on Amazon Bedrock: a `configs` entry that names either fails
    /// with a 400 error.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn tools(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsBedrockAgentToolParams>>,
    ) -> Self {
        self.tools = value.into();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`mcp_servers`](field@Self::mcp_servers).
    #[must_use]
    pub fn add_mcp_server(
        mut self,
        value: impl Into<BetaManagedAgentsGatewayMcpServerParams>,
    ) -> Self {
        self.mcp_servers.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`skills`](field@Self::skills).
    #[must_use]
    pub fn add_skill(mut self, value: impl Into<BetaManagedAgentsSandboxSkillParams>) -> Self {
        self.skills.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`tools`](field@Self::tools).
    #[must_use]
    pub fn add_tool(mut self, value: impl Into<BetaManagedAgentsBedrockAgentToolParams>) -> Self {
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

/// A builder for [`BedrockAgentCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `name`
/// - `model`
/// - `execution_identity`
#[must_use]
pub struct BedrockAgentCreateParamsBuilder<_S>(BedrockAgentCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum name {}

    #[derive(Debug)]
    pub enum model {}

    #[derive(Debug)]
    pub enum execution_identity {}

    impl BedrockAgentCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BedrockAgentCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BedrockAgentCreateParamsBuilder<(Unset<name>, Unset<model>, Unset<execution_identity>)>
        {
            let blank = Self {
                name: Wire::empty(),
                model: Wire::empty(),
                execution_identity: Wire::empty(),
                description: Wire::empty(),
                mcp_servers: Wire::empty(),
                metadata: Wire::empty(),
                multiagent: Wire::empty(),
                skills: Wire::empty(),
                system: Wire::empty(),
                tools: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            BedrockAgentCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> BedrockAgentCreateParamsBuilder<(_S1, _S2, _S3)> {
    /// Human-readable name for the agent.
    #[inline]
    pub fn name(
        mut self,
        value: impl Into<String>,
    ) -> BedrockAgentCreateParamsBuilder<(Set, _S2, _S3)> {
        self.0 = self.0.name(value);
        BedrockAgentCreateParamsBuilder(self.0, PhantomData)
    }

    /// Model identifier. Amazon Bedrock takes an inference profile ID, such as `us.anthropic.claude-sonnet-5-5`.
    /// The prefix of the ID, such as `us.`, `eu.` or `global.`, decides where the model runs. Amazon
    /// Bedrock refuses these with a 400 error: a Claude model name (`claude-sonnet-5-5`), an ID with
    /// no geography prefix (`anthropic.claude-sonnet-5-5`) and an inference profile ARN. Send the inference
    /// profile ID as a string, or as `id` in an object.
    #[inline]
    pub fn model(
        mut self,
        value: impl Into<BetaManagedAgentsBedrockModelParams>,
    ) -> BedrockAgentCreateParamsBuilder<(_S1, Set, _S3)> {
        self.0 = self.0.model(value);
        BedrockAgentCreateParamsBuilder(self.0, PhantomData)
    }

    /// The IAM role, in your account, that a session of this agent can take when its create-session request
    /// names no role (see the text of `execution_identity` on create session), as an object: `{"type": "aws_role", "role_arn": "<role ARN>"}`.
    /// This field is required: if a create-agent request names no role, or an empty one, Amazon Bedrock
    /// refuses it with a 400 error. The role cannot be set, changed or removed after the agent is created:
    /// a different role needs a new agent. This field does not limit the roles of the agent's sessions:
    /// a create-session request can name another role. It is not the execution role of the session's
    /// sandbox. Only a caller that signs in as an IAM role can send a role, so only such a caller can
    /// create an agent.
    #[inline]
    pub fn execution_identity(
        mut self,
        value: impl Into<BetaManagedAgentsBedrockExecutionIdentityParams>,
    ) -> BedrockAgentCreateParamsBuilder<(_S1, _S2, Set)> {
        self.0 = self.0.execution_identity(value);
        BedrockAgentCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BedrockAgentCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> BedrockAgentCreateParamsBuilder<_S> {
    /// Description of what the agent does.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.description(value);
        self
    }

    /// MCP servers this agent connects to. Maximum 20\. Names must be unique within the array. Every
    /// server must be referenced by an `mcp_toolset` in `tools`; unreferenced servers are rejected. Null
    /// is treated as an empty array.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn mcp_servers(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsGatewayMcpServerParams>>,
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

    /// Multiagent orchestration configuration. Amazon Bedrock supports only the `coordinator` type:
    /// a request with any other type fails with a 400 error.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn multiagent(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsBedrockMultiagentParams>,
    ) -> Self {
        self.0 = self.0.multiagent(value);
        self
    }

    /// Folders of skills available to the agent. Maximum 20\. Null is treated as an empty array.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn skills(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsSandboxSkillParams>>,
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

    /// Tool configurations available to the agent. Maximum 128\. Null is treated as an empty array. `web_fetch`
    /// and `web_search` are not supported on Amazon Bedrock: a `configs` entry that names either fails
    /// with a 400 error.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn tools(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsBedrockAgentToolParams>>,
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

    /// Appends to [`mcp_servers`](field@BedrockAgentCreateParams::mcp_servers).
    #[inline]
    pub fn add_mcp_server(
        mut self,
        value: impl Into<BetaManagedAgentsGatewayMcpServerParams>,
    ) -> Self {
        self.0 = self.0.add_mcp_server(value);
        self
    }

    /// Appends to [`skills`](field@BedrockAgentCreateParams::skills).
    #[inline]
    pub fn add_skill(mut self, value: impl Into<BetaManagedAgentsSandboxSkillParams>) -> Self {
        self.0 = self.0.add_skill(value);
        self
    }

    /// Appends to [`tools`](field@BedrockAgentCreateParams::tools).
    #[inline]
    pub fn add_tool(mut self, value: impl Into<BetaManagedAgentsBedrockAgentToolParams>) -> Self {
        self.0 = self.0.add_tool(value);
        self
    }

    /// Appends to [`betas`](field@BedrockAgentCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`BedrockAgentCreateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BedrockAgentCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BedrockAgentCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BedrockAgentCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Agents::retrieve`](crate::resources::beta::bedrock::agents::Agents::retrieve).
///
/// `agent_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockAgentRetrieveParams {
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
}

impl BedrockAgentRetrieveParams {
    /// Creates the params from the required `agent_id`.
    #[must_use]
    pub fn new(agent_id: impl Into<String>) -> Self {
        Self {
            agent_id: agent_id.into(),
            version: None,
            betas: None,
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

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<BedrockAgentRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockAgentRetrieveParams> {
        BedrockAgentRetrieveParams::new(self)
    }
}

impl IntoParams<BedrockAgentRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockAgentRetrieveParams> {
        BedrockAgentRetrieveParams::new(self)
    }
}

impl IntoParams<BedrockAgentRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockAgentRetrieveParams> {
        BedrockAgentRetrieveParams::new(self)
    }
}

/// Parameters for [`Agents::update`](crate::resources::beta::bedrock::agents::Agents::update).
///
/// `agent_id` is the only required value, so the method also accepts it alone: `update("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct BedrockAgentUpdateParams {
    /// Unique identifier of the agent to update.
    #[wire(beside)]
    pub agent_id: String,
    /// Description. Omit to preserve; send null to clear.
    pub description: Nullable<String>,
    /// MCP servers. Full replacement. Omit to preserve; send empty array or `null` to clear. Names must
    /// be unique. Maximum 20\. Every server must be referenced by an `mcp_toolset` in the agent's resulting
    /// `tools`; unreferenced servers are rejected.
    pub mcp_servers: Nullable<Vec<BetaManagedAgentsGatewayMcpServerParams>>,
    /// Changes to the metadata. Set a key to a string to add or replace it, or to null to delete it.
    /// Omit this field to keep the metadata as it is. Do not set the whole field to null. It does not
    /// clear the metadata: the service either ignores the null or fails the request with a 400 error
    /// and saves nothing. To clear the metadata, set each key to null. The stored metadata is limited
    /// to 16 keys (up to 64 characters each) with values up to 512 characters.
    pub metadata: Nullable<BTreeMap<String, Option<String>>>,
    /// Model identifier. Amazon Bedrock takes an inference profile ID, such as `us.anthropic.claude-sonnet-5-5`.
    /// The prefix of the ID, such as `us.`, `eu.` or `global.`, decides where the model runs. Amazon
    /// Bedrock refuses these with a 400 error: a Claude model name (`claude-sonnet-5-5`), an ID with
    /// no geography prefix (`anthropic.claude-sonnet-5-5`) and an inference profile ARN. Send the inference
    /// profile ID as a string, or as `id` in an object. Full replacement. Omit to preserve. Cannot be cleared.
    pub model: Option<BetaManagedAgentsBedrockModelParams>,
    /// Multiagent orchestration configuration. Amazon Bedrock supports only the `coordinator` type:
    /// a request with any other type fails with a 400 error. Full replacement. Omit to preserve; send
    /// null to clear.
    pub multiagent: Nullable<BetaManagedAgentsBedrockMultiagentParams>,
    /// Human-readable name. Must be non-empty. Omit to preserve. Cannot be cleared.
    pub name: Option<String>,
    /// Folders of skills. Full replacement. Omit to preserve; send empty array or null to clear. Maximum 20\.
    pub skills: Nullable<Vec<BetaManagedAgentsSandboxSkillParams>>,
    /// System prompt. Omit to preserve; send null to clear.
    pub system: Nullable<String>,
    /// Tool configurations available to the agent. Full replacement. Omit to preserve; send empty array
    /// or null to clear. Maximum 128\. `web_fetch` and `web_search` are not supported on Amazon Bedrock:
    /// a `configs` entry that names either fails with a 400 error.
    pub tools: Nullable<Vec<BetaManagedAgentsBedrockAgentToolParams>>,
    /// The agent's current version, used to prevent concurrent overwrites. Obtain this value from a
    /// create or retrieve response. Must be at least 1 if specified. When supplied, the request fails
    /// if it does not match the server's current version; omit, or send null, to apply the update unconditionally.
    pub version: Nullable<i32>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl BedrockAgentUpdateParams {
    /// Creates the params from the required `agent_id`.
    #[must_use]
    pub fn new(agent_id: impl Into<String>) -> Self {
        Self {
            agent_id: agent_id.into(),
            description: Nullable::Unset,
            mcp_servers: Nullable::Unset,
            metadata: Nullable::Unset,
            model: None,
            multiagent: Nullable::Unset,
            name: None,
            skills: Nullable::Unset,
            system: Nullable::Unset,
            tools: Nullable::Unset,
            version: Nullable::Unset,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// Description. Omit to preserve; send null to clear.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn description(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.description = value.into();
        self
    }

    /// MCP servers. Full replacement. Omit to preserve; send empty array or `null` to clear. Names must
    /// be unique. Maximum 20\. Every server must be referenced by an `mcp_toolset` in the agent's resulting
    /// `tools`; unreferenced servers are rejected.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn mcp_servers(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsGatewayMcpServerParams>>,
    ) -> Self {
        self.mcp_servers = value.into();
        self
    }

    /// Changes to the metadata. Set a key to a string to add or replace it, or to null to delete it.
    /// Omit this field to keep the metadata as it is. Do not set the whole field to null. It does not
    /// clear the metadata: the service either ignores the null or fails the request with a 400 error
    /// and saves nothing. To clear the metadata, set each key to null. The stored metadata is limited
    /// to 16 keys (up to 64 characters each) with values up to 512 characters.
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

    /// Model identifier. Amazon Bedrock takes an inference profile ID, such as `us.anthropic.claude-sonnet-5-5`.
    /// The prefix of the ID, such as `us.`, `eu.` or `global.`, decides where the model runs. Amazon
    /// Bedrock refuses these with a 400 error: a Claude model name (`claude-sonnet-5-5`), an ID with
    /// no geography prefix (`anthropic.claude-sonnet-5-5`) and an inference profile ARN. Send the inference
    /// profile ID as a string, or as `id` in an object. Full replacement. Omit to preserve. Cannot be cleared.
    #[must_use]
    pub fn model(
        mut self,
        value: impl crate::IntoOption<BetaManagedAgentsBedrockModelParams>,
    ) -> Self {
        self.model = value.into_option();
        self
    }

    /// Multiagent orchestration configuration. Amazon Bedrock supports only the `coordinator` type:
    /// a request with any other type fails with a 400 error. Full replacement. Omit to preserve; send
    /// null to clear.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn multiagent(
        mut self,
        value: impl crate::IntoNullable<BetaManagedAgentsBedrockMultiagentParams>,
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

    /// Folders of skills. Full replacement. Omit to preserve; send empty array or null to clear. Maximum 20\.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn skills(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsSandboxSkillParams>>,
    ) -> Self {
        self.skills = value.into();
        self
    }

    /// System prompt. Omit to preserve; send null to clear.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn system(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.system = value.into();
        self
    }

    /// Tool configurations available to the agent. Full replacement. Omit to preserve; send empty array
    /// or null to clear. Maximum 128\. `web_fetch` and `web_search` are not supported on Amazon Bedrock:
    /// a `configs` entry that names either fails with a 400 error.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn tools(
        mut self,
        value: impl crate::IntoNullable<Vec<BetaManagedAgentsBedrockAgentToolParams>>,
    ) -> Self {
        self.tools = value.into();
        self
    }

    /// The agent's current version, used to prevent concurrent overwrites. Obtain this value from a
    /// create or retrieve response. Must be at least 1 if specified. When supplied, the request fails
    /// if it does not match the server's current version; omit, or send null, to apply the update unconditionally.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn version(mut self, value: impl crate::IntoNullable<i32>) -> Self {
        self.version = value.into();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`mcp_servers`](field@Self::mcp_servers) in this request.
    ///
    /// MCP servers. Full replacement. Omit to preserve; send empty array or `null` to clear. Names must
    /// be unique. Maximum 20\. Every server must be referenced by an `mcp_toolset` in the agent's resulting
    /// `tools`; unreferenced servers are rejected.
    #[must_use]
    pub fn add_mcp_server(
        mut self,
        value: impl Into<BetaManagedAgentsGatewayMcpServerParams>,
    ) -> Self {
        self.mcp_servers.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`skills`](field@Self::skills) in this request.
    ///
    /// Folders of skills. Full replacement. Omit to preserve; send empty array or null to clear. Maximum 20\.
    #[must_use]
    pub fn add_skill(mut self, value: impl Into<BetaManagedAgentsSandboxSkillParams>) -> Self {
        self.skills.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`tools`](field@Self::tools) in this request.
    ///
    /// Tool configurations available to the agent. Full replacement. Omit to preserve; send empty array
    /// or null to clear. Maximum 128\. `web_fetch` and `web_search` are not supported on Amazon Bedrock:
    /// a `configs` entry that names either fails with a 400 error.
    #[must_use]
    pub fn add_tool(mut self, value: impl Into<BetaManagedAgentsBedrockAgentToolParams>) -> Self {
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

impl IntoParams<BedrockAgentUpdateParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockAgentUpdateParams> {
        BedrockAgentUpdateParams::new(self)
    }
}

impl IntoParams<BedrockAgentUpdateParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockAgentUpdateParams> {
        BedrockAgentUpdateParams::new(self)
    }
}

impl IntoParams<BedrockAgentUpdateParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockAgentUpdateParams> {
        BedrockAgentUpdateParams::new(self)
    }
}

/// Parameters for [`Agents::list`](crate::resources::beta::bedrock::agents::Agents::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct BedrockAgentListParams {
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
}

impl BedrockAgentListParams {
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

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`Agents::archive`](crate::resources::beta::bedrock::agents::Agents::archive).
///
/// `agent_id` is the only required value, so the method also accepts it alone: `archive("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BedrockAgentArchiveParams {
    /// Unique identifier of the agent to archive.
    pub agent_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl BedrockAgentArchiveParams {
    /// Creates the params from the required `agent_id`.
    #[must_use]
    pub fn new(agent_id: impl Into<String>) -> Self {
        Self {
            agent_id: agent_id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `managed-agents-2026-04-01`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<BedrockAgentArchiveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockAgentArchiveParams> {
        BedrockAgentArchiveParams::new(self)
    }
}

impl IntoParams<BedrockAgentArchiveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockAgentArchiveParams> {
        BedrockAgentArchiveParams::new(self)
    }
}

impl IntoParams<BedrockAgentArchiveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<BedrockAgentArchiveParams> {
        BedrockAgentArchiveParams::new(self)
    }
}

impl BedrockAgentCreateParams {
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
        .qualifiers(&[("beta", "true"), ("bedrock", "true")])
        .non_idempotent()
        .json(self)
    }
}

impl BedrockAgentRetrieveParams {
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
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}

impl BedrockAgentUpdateParams {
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
        .qualifiers(&[("beta", "true"), ("bedrock", "true")])
        .json(self))
    }
}

impl BedrockAgentListParams {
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
        .qualifiers(&[("beta", "true"), ("bedrock", "true")])
    }
}

impl BedrockAgentArchiveParams {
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
        .qualifiers(&[("beta", "true"), ("bedrock", "true")]))
    }
}
