// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    resources::beta::bedrock::Bedrock,
    types::beta::{
        AnthropicBeta, BetaCurrency, BetaMonetaryAmount,
        agents::{
            BetaManagedAgentsAgentToolConfigParams, BetaManagedAgentsAgentToolset20260401Params,
            BetaManagedAgentsAgentToolsetDefaultConfigParams,
            BetaManagedAgentsBashToolConfigParams, BetaManagedAgentsPermissionPolicy,
        },
        bedrock::{
            agents::{
                BetaManagedAgentsAwsAgentCoreGatewayMcpServerParams,
                BetaManagedAgentsBedrockAgentToolParams,
                BetaManagedAgentsBedrockExecutionIdentityParams,
                BetaManagedAgentsGatewayMcpServerParams,
            },
            sessions::{
                BedrockSessionArchiveParams, BedrockSessionCreateParams,
                BedrockSessionDeleteParams, BedrockSessionListParams, BedrockSessionRetrieveParams,
                BedrockSessionUpdateParams, BetaManagedAgentsBedrockSessionAgentUpdate,
                BetaManagedAgentsBedrockSessionInitialEventParams,
                BetaManagedAgentsBedrockSessionResourceParams,
                BetaManagedAgentsS3MountResourceParams,
                BetaManagedAgentsS3MountResourceParamsMountAs,
                events::BetaManagedAgentsBedrockUserContentBlock,
            },
        },
        sessions::{
            BetaManagedAgentsBudget, BetaManagedAgentsListOrder, BetaManagedAgentsSessionStatus,
        },
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone()).sessions().create(
        BedrockSessionCreateParams::builder()
            .agent("agent_011CZkYpogX7uDKUyvBTophP")
            .environment_id(
                "arn:aws:bedrock-agentcore:us-east-1:111122223333:runtime/example-sandbox-a1b2c3d4e5",
            )
            .build(),
    ).options(route(&[("beta", "true"), ("bedrock", "true")])).await.unwrap();
}

#[tokio::test]
async fn create_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(Bedrock::new(client.clone()).sessions().create(
        BedrockSessionCreateParams::builder()
            .agent("agent_011CZkYpogX7uDKUyvBTophP")
            .environment_id(
                "arn:aws:bedrock-agentcore:us-east-1:111122223333:runtime/example-sandbox-a1b2c3d4e5",
            )
            .build(),
    ).options(route(&[("beta", "true"), ("bedrock", "true")]))).await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone()).sessions().create(
        BedrockSessionCreateParams::builder()
            .agent("agent_011CZkYpogX7uDKUyvBTophP")
            .environment_id(
                "arn:aws:bedrock-agentcore:us-east-1:111122223333:runtime/example-sandbox-a1b2c3d4e5",
            )
            .budget(
                BetaManagedAgentsBudget::limit(
                    BetaMonetaryAmount::builder()
                        .currency(BetaCurrency::Usd)
                        .amount("2500")
                        .build(),
                ),
            )
            .execution_identity(
                BetaManagedAgentsBedrockExecutionIdentityParams::aws_role(
                    "arn:aws:iam::111122223333:role/ExampleRole",
                ),
            )
            .initial_events(
                [BetaManagedAgentsBedrockSessionInitialEventParams::user_message(
                    [BetaManagedAgentsBedrockUserContentBlock::text("Summarize claim 2291.")],
                )],
            )
            .metadata([("foo".to_string(), "string".to_string())])
            .resources(
                [BetaManagedAgentsBedrockSessionResourceParams::S3Mount(
                    BetaManagedAgentsS3MountResourceParams::builder()
                        .s3_uri("s3://acme-agents/outputs/{session_id}/")
                        .region("us-east-1")
                        .mount_path("/mnt/outputs")
                        .mount_as(BetaManagedAgentsS3MountResourceParamsMountAs::ReadWrite)
                        .description("The finished claim report")
                        .instructions("Cite the file and page for every fact you take from these.")
                        .is_output(true)
                        .build(),
                )],
            )
            .role_arn("arn:y:iam::i:role/y")
            .title("Claim 2291")
            .working_directory("/")
            .betas([AnthropicBeta::ComputerUse2024_10_22])
            .build(),
    ).options(route(&[("beta", "true"), ("bedrock", "true")])).await.unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone())
        .sessions()
        .retrieve(BedrockSessionRetrieveParams::new(
            "sesn_011CZkZAtmR3yMPDzynEDxu7",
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
            .sessions()
            .retrieve(BedrockSessionRetrieveParams::new(
                "sesn_011CZkZAtmR3yMPDzynEDxu7",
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
        .sessions()
        .retrieve(
            BedrockSessionRetrieveParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_session_id() {
    let client = test_client();
    let result = Bedrock::new(client.clone())
        .sessions()
        .retrieve("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone())
        .sessions()
        .update(BedrockSessionUpdateParams::new(
            "sesn_011CZkZAtmR3yMPDzynEDxu7",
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
            .sessions()
            .update(BedrockSessionUpdateParams::new(
                "sesn_011CZkZAtmR3yMPDzynEDxu7",
            ))
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone()).sessions().update(
        BedrockSessionUpdateParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7")
            .agent(
                BetaManagedAgentsBedrockSessionAgentUpdate::new()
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
                    ),
            )
            .budget(
                BetaManagedAgentsBudget::limit(
                    BetaMonetaryAmount::builder()
                        .currency(BetaCurrency::Usd)
                        .amount("2500")
                        .build(),
                ),
            )
            .metadata([("foo".to_string(), Some("string".to_string()))])
            .title("Claim 2291")
            .betas([AnthropicBeta::ComputerUse2024_10_22]),
    ).options(route(&[("beta", "true"), ("bedrock", "true")])).await.unwrap();
}

#[tokio::test]
async fn update_rejects_empty_session_id() {
    let client = test_client();
    let result = Bedrock::new(client.clone())
        .sessions()
        .update("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone())
        .sessions()
        .list(BedrockSessionListParams::new())
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        Bedrock::new(client.clone())
            .sessions()
            .list(BedrockSessionListParams::new())
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone())
        .sessions()
        .list(
            BedrockSessionListParams::new()
                .agent_id("agent_id")
                .agent_version(0)
                .created_at_gt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_gte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_by_me(true)
                .include_archived(true)
                .limit(0)
                .memory_store_id("memory_store_id")
                .order(BetaManagedAgentsListOrder::Asc)
                .page("page")
                .statuses([BetaManagedAgentsSessionStatus::Rescheduling])
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone())
        .sessions()
        .delete(BedrockSessionDeleteParams::new(
            "sesn_011CZkZAtmR3yMPDzynEDxu7",
        ))
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        Bedrock::new(client.clone())
            .sessions()
            .delete(BedrockSessionDeleteParams::new(
                "sesn_011CZkZAtmR3yMPDzynEDxu7",
            ))
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone())
        .sessions()
        .delete(
            BedrockSessionDeleteParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_session_id() {
    let client = test_client();
    let result = Bedrock::new(client.clone())
        .sessions()
        .delete("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    Bedrock::new(client.clone())
        .sessions()
        .archive(BedrockSessionArchiveParams::new(
            "sesn_011CZkZAtmR3yMPDzynEDxu7",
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
            .sessions()
            .archive(BedrockSessionArchiveParams::new(
                "sesn_011CZkZAtmR3yMPDzynEDxu7",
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
        .sessions()
        .archive(
            BedrockSessionArchiveParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_session_id() {
    let client = test_client();
    let result = Bedrock::new(client.clone())
        .sessions()
        .archive("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}
