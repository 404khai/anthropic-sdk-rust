// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    resources::beta::bedrock::Bedrock,
    types::beta::{
        AnthropicBeta,
        agents::{
            BetaManagedAgentsAgentToolConfigParams, BetaManagedAgentsAgentToolset20260401Params,
            BetaManagedAgentsAgentToolsetDefaultConfigParams,
            BetaManagedAgentsBashToolConfigParams, BetaManagedAgentsEffortLevel,
            BetaManagedAgentsMultiagentSelfParams, BetaManagedAgentsPermissionPolicy,
        },
        bedrock::agents::{
            BedrockAgentArchiveParams, BedrockAgentCreateParams, BedrockAgentListParams,
            BedrockAgentRetrieveParams, BedrockAgentUpdateParams,
            BetaManagedAgentsAwsAgentCoreGatewayMcpServerParams,
            BetaManagedAgentsBedrockAgentToolParams,
            BetaManagedAgentsBedrockExecutionIdentityParams,
            BetaManagedAgentsBedrockModelConfigParams, BetaManagedAgentsBedrockMultiagentParams,
            BetaManagedAgentsBedrockMultiagentRosterEntryParams,
            BetaManagedAgentsGatewayMcpServerParams, BetaManagedAgentsSandboxSkillParams,
        },
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone())
        .agents()
        .create(
            BedrockAgentCreateParams::builder()
                .name("My First Agent")
                .model("us.anthropic.claude-sonnet-5-5")
                .execution_identity(BetaManagedAgentsBedrockExecutionIdentityParams::aws_role(
                    "arn:aws:iam::111122223333:role/ExampleAgentRole",
                ))
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        Bedrock::new(client.clone())
            .agents()
            .create(
                BedrockAgentCreateParams::builder()
                    .name("My First Agent")
                    .model("us.anthropic.claude-sonnet-5-5")
                    .execution_identity(BetaManagedAgentsBedrockExecutionIdentityParams::aws_role(
                        "arn:aws:iam::111122223333:role/ExampleAgentRole",
                    ))
                    .build(),
            )
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone()).agents().create(
        BedrockAgentCreateParams::builder()
            .name("My First Agent")
            .model("us.anthropic.claude-sonnet-5-5")
            .execution_identity(
                BetaManagedAgentsBedrockExecutionIdentityParams::aws_role(
                    "arn:aws:iam::111122223333:role/ExampleAgentRole",
                ),
            )
            .description("A general-purpose starter agent.")
            .mcp_servers(
                [BetaManagedAgentsGatewayMcpServerParams::AwsAgentCoreGateway(
                    BetaManagedAgentsAwsAgentCoreGatewayMcpServerParams::builder()
                        .name("example-mcp")
                        .gateway_arn(
                            "arn:aws:bedrock-agentcore:us-east-1:111122223333:gateway/example-gateway-a1b2c3d4e5",
                        )
                        .build(),
                )],
            )
            .metadata([("foo".to_string(), "bar".to_string())])
            .multiagent(
                BetaManagedAgentsBedrockMultiagentParams::coordinator(
                    [BetaManagedAgentsBedrockMultiagentRosterEntryParams::String(
                        "agent_011CZkYqphY8vELVzwCUpqiQ".to_string(),
                    ), BetaManagedAgentsBedrockMultiagentRosterEntryParams::Self_(
                        BetaManagedAgentsMultiagentSelfParams::new(),
                    )],
                ),
            )
            .skills([BetaManagedAgentsSandboxSkillParams::sandbox_path("/workspace/skills")])
            .system(
                "You are a general-purpose agent that can research, write code, run commands, and use connected tools to complete the user's task end to end.",
            )
            .tools(
                [BetaManagedAgentsBedrockAgentToolParams::AgentToolset20260401(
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
            .build(),
    ).options(route(&[("beta", "true"), ("bedrock", "true")])).await.unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone())
        .agents()
        .retrieve(BedrockAgentRetrieveParams::new(
            "agent_011CZkYpogX7uDKUyvBTophP",
        ))
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        Bedrock::new(client.clone())
            .agents()
            .retrieve(BedrockAgentRetrieveParams::new(
                "agent_011CZkYpogX7uDKUyvBTophP",
            ))
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone())
        .agents()
        .retrieve(
            BedrockAgentRetrieveParams::new("agent_011CZkYpogX7uDKUyvBTophP")
                .version(0)
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_agent_id() {
    let client = test_client();
    let result = Bedrock::new(client.clone())
        .agents()
        .retrieve("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("agent_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone())
        .agents()
        .update(BedrockAgentUpdateParams::new(
            "agent_011CZkYpogX7uDKUyvBTophP",
        ))
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        Bedrock::new(client.clone())
            .agents()
            .update(BedrockAgentUpdateParams::new(
                "agent_011CZkYpogX7uDKUyvBTophP",
            ))
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone()).agents().update(
        BedrockAgentUpdateParams::new("agent_011CZkYpogX7uDKUyvBTophP")
            .description("description")
            .mcp_servers(
                [BetaManagedAgentsGatewayMcpServerParams::AwsAgentCoreGateway(
                    BetaManagedAgentsAwsAgentCoreGatewayMcpServerParams::builder()
                        .name("example-mcp")
                        .gateway_arn(
                            "arn:aws:bedrock-agentcore:us-east-1:111122223333:gateway/example-gateway-a1b2c3d4e5",
                        )
                        .build(),
                )],
            )
            .metadata([("foo".to_string(), Some("string".to_string()))])
            .model(
                BetaManagedAgentsBedrockModelConfigParams::new("us.anthropic.claude-sonnet-5-5")
                    .effort(BetaManagedAgentsEffortLevel::Low),
            )
            .multiagent(
                BetaManagedAgentsBedrockMultiagentParams::coordinator(
                    [BetaManagedAgentsBedrockMultiagentRosterEntryParams::String(
                        "agent_011CZkYqphY8vELVzwCUpqiQ".to_string(),
                    ), BetaManagedAgentsBedrockMultiagentRosterEntryParams::Self_(
                        BetaManagedAgentsMultiagentSelfParams::new(),
                    )],
                ),
            )
            .name("x")
            .skills([BetaManagedAgentsSandboxSkillParams::sandbox_path("/workspace/skills")])
            .system(
                "You are a general-purpose agent that can research, write code, run commands, and use connected tools to complete the user's task end to end.",
            )
            .tools(
                [BetaManagedAgentsBedrockAgentToolParams::AgentToolset20260401(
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
            .betas([AnthropicBeta::ComputerUse2024_10_22]),
    ).options(route(&[("beta", "true"), ("bedrock", "true")])).await.unwrap();
}

#[tokio::test]
async fn update_rejects_empty_agent_id() {
    let client = test_client();
    let result = Bedrock::new(client.clone())
        .agents()
        .update("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("agent_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone())
        .agents()
        .list(BedrockAgentListParams::new())
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        Bedrock::new(client.clone())
            .agents()
            .list(BedrockAgentListParams::new())
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone())
        .agents()
        .list(
            BedrockAgentListParams::new()
                .created_at_gte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .include_archived(true)
                .limit(0)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone())
        .agents()
        .archive(BedrockAgentArchiveParams::new(
            "agent_011CZkYpogX7uDKUyvBTophP",
        ))
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        Bedrock::new(client.clone())
            .agents()
            .archive(BedrockAgentArchiveParams::new(
                "agent_011CZkYpogX7uDKUyvBTophP",
            ))
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn archive_with_all_params() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone())
        .agents()
        .archive(
            BedrockAgentArchiveParams::new("agent_011CZkYpogX7uDKUyvBTophP")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_agent_id() {
    let client = test_client();
    let result = Bedrock::new(client.clone())
        .agents()
        .archive("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("agent_id", result);
}
