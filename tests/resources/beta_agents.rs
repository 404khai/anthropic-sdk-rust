// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta,
        agents::{
            AgentArchiveParams, AgentCreateParams, AgentListParams, AgentRetrieveParams,
            AgentUpdateParams, BetaManagedAgentsAgentToolConfigParams,
            BetaManagedAgentsAgentToolParams, BetaManagedAgentsAgentToolset20260401Params,
            BetaManagedAgentsAgentToolsetDefaultConfigParams,
            BetaManagedAgentsAnthropicSkillParams, BetaManagedAgentsBashToolConfigParams,
            BetaManagedAgentsEffortLevel, BetaManagedAgentsExecutionIdentityParams,
            BetaManagedAgentsMcpServerParams, BetaManagedAgentsMcpSkillPermissionPolicy,
            BetaManagedAgentsMcpSkillsDefaultConfigParams, BetaManagedAgentsMcpSkillsEnabledParams,
            BetaManagedAgentsModel, BetaManagedAgentsModelConfigParams,
            BetaManagedAgentsMultiagent20261001Params, BetaManagedAgentsMultiagentAdvisorParams,
            BetaManagedAgentsMultiagentInlineAgentsParams,
            BetaManagedAgentsMultiagentPredefinedAgentParams,
            BetaManagedAgentsMultiagentSelfParams,
            BetaManagedAgentsMultiagentSubagentsEnabledParams,
            BetaManagedAgentsMultiagentWorkflowsEnabledParams, BetaManagedAgentsPermissionPolicy,
            BetaManagedAgentsSkillParams, BetaManagedAgentsSpeed,
            BetaManagedAgentsUrlMcpServerParams,
        },
        sessions::{
            BetaManagedAgentsAgentParams, BetaManagedAgentsMultiagentParams,
            BetaManagedAgentsMultiagentRosterEntryParams,
        },
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .agents()
        .create(
            AgentCreateParams::builder()
                .name("My First Agent")
                .model(BetaManagedAgentsModelConfigParams::new(
                    BetaManagedAgentsModel::ClaudeOpus5_5,
                ))
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .agents()
            .create(
                AgentCreateParams::builder()
                    .name("My First Agent")
                    .model(BetaManagedAgentsModelConfigParams::new(
                        BetaManagedAgentsModel::ClaudeOpus5_5,
                    ))
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client.beta().agents().create(
        AgentCreateParams::builder()
            .name("My First Agent")
            .model(
                BetaManagedAgentsModelConfigParams::new(BetaManagedAgentsModel::ClaudeOpus5_5)
                    .effort(BetaManagedAgentsEffortLevel::High)
                    .inference_geo("inference_geo")
                    .speed(BetaManagedAgentsSpeed::Standard),
            )
            .description("A general-purpose starter agent.")
            .execution_identity(
                BetaManagedAgentsExecutionIdentityParams::aws_role(
                    "arn:aws:iam::228601553692:role/T",
                ),
            )
            .mcp_servers(
                [BetaManagedAgentsMcpServerParams::Url(
                    BetaManagedAgentsUrlMcpServerParams::builder()
                        .name("example-mcp")
                        .url("https://example-server.modelcontextprotocol.io/sse")
                        .skills(
                            BetaManagedAgentsMcpSkillsEnabledParams::new()
                                .default_config(
                                    BetaManagedAgentsMcpSkillsDefaultConfigParams::new()
                                        .permission_policy(
                                            BetaManagedAgentsMcpSkillPermissionPolicy::always_allow(),
                                        ),
                                ),
                        )
                        .build(),
                )],
            )
            .metadata([("foo".to_string(), "bar".to_string())])
            .multiagent(
                BetaManagedAgentsMultiagent20261001Params::new()
                    .advisor(BetaManagedAgentsMultiagentAdvisorParams::disabled())
                    .subagents(
                        BetaManagedAgentsMultiagentSubagentsEnabledParams::new()
                            .inline_agents(
                                BetaManagedAgentsMultiagentInlineAgentsParams::disabled(),
                            )
                            .predefined_agents(
                                [BetaManagedAgentsMultiagentPredefinedAgentParams::String(
                                    "agent_011CZkYqphY8vELVzwCUpqiQ".to_string(),
                                )],
                            ),
                    )
                    .workflows(
                        BetaManagedAgentsMultiagentWorkflowsEnabledParams::new()
                            .inline_agents(
                                BetaManagedAgentsMultiagentInlineAgentsParams::disabled(),
                            )
                            .predefined_agents(
                                [BetaManagedAgentsMultiagentPredefinedAgentParams::Agent(
                                    BetaManagedAgentsAgentParams::new(
                                        "agent_011CZkYqphY8vELVzwCUpqiQ",
                                    )
                                        .version(1),
                                )],
                            ),
                    ),
            )
            .skills(
                [BetaManagedAgentsSkillParams::Anthropic(
                    BetaManagedAgentsAnthropicSkillParams::new("xlsx").version("1"),
                )],
            )
            .system(
                "You are a general-purpose agent that can research, write code, run commands, and use connected tools to complete the user's task end to end.",
            )
            .tools(
                [BetaManagedAgentsAgentToolParams::AgentToolset20260401(
                    BetaManagedAgentsAgentToolset20260401Params::new()
                        .configs(
                            [BetaManagedAgentsAgentToolConfigParams::Bash(
                                BetaManagedAgentsBashToolConfigParams::new()
                                    .enabled(true)
                                    .permission_policy(
                                        BetaManagedAgentsPermissionPolicy::always_allow(),
                                    ),
                            )],
                        )
                        .default_config(
                            BetaManagedAgentsAgentToolsetDefaultConfigParams::new()
                                .enabled(true)
                                .permission_policy(
                                    BetaManagedAgentsPermissionPolicy::always_allow(),
                                ),
                        ),
                )],
            )
            .betas([AnthropicBeta::ComputerUse2024_10_22])
            .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
            .build(),
    ).options(route(&[("beta", "true")])).await.unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .agents()
        .retrieve(AgentRetrieveParams::new("agent_011CZkYpogX7uDKUyvBTophP"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .agents()
            .retrieve(AgentRetrieveParams::new("agent_011CZkYpogX7uDKUyvBTophP"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .agents()
        .retrieve(
            AgentRetrieveParams::new("agent_011CZkYpogX7uDKUyvBTophP")
                .version(0)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_agent_id() {
    let client = test_client();
    let result = client
        .beta()
        .agents()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("agent_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .agents()
        .update(AgentUpdateParams::new("agent_011CZkYpogX7uDKUyvBTophP"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .agents()
            .update(AgentUpdateParams::new("agent_011CZkYpogX7uDKUyvBTophP"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client.beta().agents().update(
        AgentUpdateParams::new("agent_011CZkYpogX7uDKUyvBTophP")
            .description("updated")
            .execution_identity(
                BetaManagedAgentsExecutionIdentityParams::aws_role(
                    "arn:aws:iam::228601553692:role/T",
                ),
            )
            .mcp_servers(
                [BetaManagedAgentsMcpServerParams::Url(
                    BetaManagedAgentsUrlMcpServerParams::builder()
                        .name("example-mcp")
                        .url("https://example-server.modelcontextprotocol.io/sse")
                        .skills(
                            BetaManagedAgentsMcpSkillsEnabledParams::new()
                                .default_config(
                                    BetaManagedAgentsMcpSkillsDefaultConfigParams::new()
                                        .permission_policy(
                                            BetaManagedAgentsMcpSkillPermissionPolicy::always_allow(),
                                        ),
                                ),
                        )
                        .build(),
                )],
            )
            .metadata([("foo".to_string(), Some("string".to_string()))])
            .model(
                BetaManagedAgentsModelConfigParams::new(BetaManagedAgentsModel::ClaudeOpus5_5)
                    .effort(BetaManagedAgentsEffortLevel::Low)
                    .inference_geo("inference_geo")
                    .speed(BetaManagedAgentsSpeed::Standard),
            )
            .multiagent(
                BetaManagedAgentsMultiagentParams::coordinator(
                    [BetaManagedAgentsMultiagentRosterEntryParams::String(
                        "agent_011CZkYqphY8vELVzwCUpqiQ".to_string(),
                    ), BetaManagedAgentsMultiagentRosterEntryParams::Self_(
                        BetaManagedAgentsMultiagentSelfParams::new(),
                    )],
                ),
            )
            .name("name")
            .skills(
                [BetaManagedAgentsSkillParams::Anthropic(
                    BetaManagedAgentsAnthropicSkillParams::new("xlsx").version("1"),
                )],
            )
            .system(
                "You are a general-purpose agent that can research, write code, run commands, and use connected tools to complete the user's task end to end.",
            )
            .tools(
                [BetaManagedAgentsAgentToolParams::AgentToolset20260401(
                    BetaManagedAgentsAgentToolset20260401Params::new()
                        .configs(
                            [BetaManagedAgentsAgentToolConfigParams::Bash(
                                BetaManagedAgentsBashToolConfigParams::new()
                                    .enabled(true)
                                    .permission_policy(
                                        BetaManagedAgentsPermissionPolicy::always_allow(),
                                    ),
                            )],
                        )
                        .default_config(
                            BetaManagedAgentsAgentToolsetDefaultConfigParams::new()
                                .enabled(true)
                                .permission_policy(
                                    BetaManagedAgentsPermissionPolicy::always_allow(),
                                ),
                        ),
                )],
            )
            .version(1)
            .betas([AnthropicBeta::ComputerUse2024_10_22])
            .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
    ).options(route(&[("beta", "true")])).await.unwrap();
}

#[tokio::test]
async fn update_rejects_empty_agent_id() {
    let client = test_client();
    let result = client
        .beta()
        .agents()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("agent_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .agents()
        .list(AgentListParams::new())
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .agents()
            .list(AgentListParams::new())
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .agents()
        .list(
            AgentListParams::new()
                .created_at_gte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .include_archived(true)
                .limit(0)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .agents()
        .archive(AgentArchiveParams::new("agent_011CZkYpogX7uDKUyvBTophP"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .agents()
            .archive(AgentArchiveParams::new("agent_011CZkYpogX7uDKUyvBTophP"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn archive_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .agents()
        .archive(
            AgentArchiveParams::new("agent_011CZkYpogX7uDKUyvBTophP")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_agent_id() {
    let client = test_client();
    let result = client
        .beta()
        .agents()
        .archive("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("agent_id", result);
}
