// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta, BetaCurrency, BetaMonetaryAmount,
        agents::{
            BetaManagedAgentsAgentToolConfigParams, BetaManagedAgentsAgentToolParams,
            BetaManagedAgentsAgentToolset20260401Params,
            BetaManagedAgentsAgentToolsetDefaultConfigParams,
            BetaManagedAgentsBashToolConfigParams, BetaManagedAgentsMcpServerParams,
            BetaManagedAgentsMcpSkillPermissionPolicy,
            BetaManagedAgentsMcpSkillsDefaultConfigParams, BetaManagedAgentsMcpSkillsEnabledParams,
            BetaManagedAgentsPermissionPolicy, BetaManagedAgentsUrlMcpServerParams,
        },
        sessions::{
            BetaManagedAgentsBudget, BetaManagedAgentsFileResourceParams,
            BetaManagedAgentsListOrder, BetaManagedAgentsSessionAgentUpdate,
            BetaManagedAgentsSessionAsyncToolsParams, BetaManagedAgentsSessionInitialEventParams,
            BetaManagedAgentsSessionResourceParams, BetaManagedAgentsSessionStatus,
            SessionArchiveParams, SessionCreateParams, SessionDeleteParams, SessionListParams,
            SessionRetrieveParams, SessionUpdateParams, events::BetaManagedAgentsUserContentBlock,
        },
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .create(
            SessionCreateParams::builder()
                .agent("agent_011CZkYpogX7uDKUyvBTophP")
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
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
            .sessions()
            .create(
                SessionCreateParams::builder()
                    .agent("agent_011CZkYpogX7uDKUyvBTophP")
                    .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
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
    client
        .beta()
        .sessions()
        .create(
            SessionCreateParams::builder()
                .agent("agent_011CZkYpogX7uDKUyvBTophP")
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .async_tools(BetaManagedAgentsSessionAsyncToolsParams::enabled())
                .budget(BetaManagedAgentsBudget::limit(
                    BetaMonetaryAmount::builder()
                        .currency(BetaCurrency::Usd)
                        .amount("2500")
                        .build(),
                ))
                .initial_events([BetaManagedAgentsSessionInitialEventParams::user_message([
                    BetaManagedAgentsUserContentBlock::text("Where is my order #1234?"),
                ])])
                .metadata([("foo".to_string(), "string".to_string())])
                .resources([BetaManagedAgentsSessionResourceParams::File(
                    BetaManagedAgentsFileResourceParams::new("file_011CNha8iCJcU1wXNR6q4V8w")
                        .mount_path("/uploads/receipt.pdf"),
                )])
                .title("Order #1234 inquiry")
                .vault_ids(["string"])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .retrieve(SessionRetrieveParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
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
            .sessions()
            .retrieve(SessionRetrieveParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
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
        .sessions()
        .retrieve(
            SessionRetrieveParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_session_id() {
    let client = test_client();
    let result = client
        .beta()
        .sessions()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .update(SessionUpdateParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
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
            .sessions()
            .update(SessionUpdateParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .update(
            SessionUpdateParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .agent(
                    BetaManagedAgentsSessionAgentUpdate::new()
                        .mcp_servers([BetaManagedAgentsMcpServerParams::Url(
                            BetaManagedAgentsUrlMcpServerParams::builder()
                                .name("example-mcp")
                                .url("https://example-server.modelcontextprotocol.io/sse")
                                .skills(
                                    BetaManagedAgentsMcpSkillsEnabledParams::new().default_config(
                                        BetaManagedAgentsMcpSkillsDefaultConfigParams::new()
                                            .permission_policy(
                                            BetaManagedAgentsMcpSkillPermissionPolicy::always_allow(
                                            ),
                                        ),
                                    ),
                                )
                                .build(),
                        )])
                        .tools([BetaManagedAgentsAgentToolParams::AgentToolset20260401(
                            BetaManagedAgentsAgentToolset20260401Params::new()
                                .configs([BetaManagedAgentsAgentToolConfigParams::Bash(
                                    BetaManagedAgentsBashToolConfigParams::new()
                                        .enabled(true)
                                        .permission_policy(
                                            BetaManagedAgentsPermissionPolicy::always_allow(),
                                        ),
                                )])
                                .default_config(
                                    BetaManagedAgentsAgentToolsetDefaultConfigParams::new()
                                        .enabled(true)
                                        .permission_policy(
                                            BetaManagedAgentsPermissionPolicy::always_allow(),
                                        ),
                                ),
                        )]),
                )
                .budget(BetaManagedAgentsBudget::limit(
                    BetaMonetaryAmount::builder()
                        .currency(BetaCurrency::Usd)
                        .amount("2500")
                        .build(),
                ))
                .metadata([("foo".to_string(), Some("string".to_string()))])
                .title("Order #1234 inquiry")
                .vault_ids(["string"])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_session_id() {
    let client = test_client();
    let result = client
        .beta()
        .sessions()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .list(SessionListParams::new())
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
            .sessions()
            .list(SessionListParams::new())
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
        .sessions()
        .list(
            SessionListParams::new()
                .agent_id("agent_id")
                .agent_version(0)
                .created_at_gt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_gte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .deployment_id("deployment_id")
                .include_archived(true)
                .limit(0)
                .memory_store_id("memory_store_id")
                .order(BetaManagedAgentsListOrder::Asc)
                .page("page")
                .statuses([BetaManagedAgentsSessionStatus::Rescheduling])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .delete(SessionDeleteParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .sessions()
            .delete(SessionDeleteParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .delete(
            SessionDeleteParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_session_id() {
    let client = test_client();
    let result = client
        .beta()
        .sessions()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .archive(SessionArchiveParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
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
            .sessions()
            .archive(SessionArchiveParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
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
        .sessions()
        .archive(
            SessionArchiveParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_session_id() {
    let client = test_client();
    let result = client
        .beta()
        .sessions()
        .archive("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}
