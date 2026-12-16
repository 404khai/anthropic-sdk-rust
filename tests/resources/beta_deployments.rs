// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta, BetaCurrency, BetaMonetaryAmount,
        deployments::{
            BetaManagedAgentsCronScheduleParams, BetaManagedAgentsDeploymentInitialEventParams,
            BetaManagedAgentsDeploymentStatus, DeploymentArchiveParams, DeploymentCreateParams,
            DeploymentListParams, DeploymentPauseParams, DeploymentRetrieveParams,
            DeploymentRunParams, DeploymentUnpauseParams, DeploymentUpdateParams,
        },
        sessions::{
            BetaManagedAgentsAgentParams, BetaManagedAgentsBudget,
            BetaManagedAgentsFileResourceParams, BetaManagedAgentsSessionAsyncToolsParams,
            BetaManagedAgentsSessionResourceParams, events::BetaManagedAgentsUserContentBlock,
        },
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .deployments()
        .create(
            DeploymentCreateParams::builder()
                .name("Daily order report")
                .agent(BetaManagedAgentsAgentParams::new(
                    "agent_011CZkYpogX7uDKUyvBTophP",
                ))
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .initial_events(
                    [BetaManagedAgentsDeploymentInitialEventParams::user_message(
                        [BetaManagedAgentsUserContentBlock::text(
                            "Compile yesterday's orders into report.md.",
                        )],
                    )],
                )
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
            .deployments()
            .create(
                DeploymentCreateParams::builder()
                    .name("Daily order report")
                    .agent(BetaManagedAgentsAgentParams::new(
                        "agent_011CZkYpogX7uDKUyvBTophP",
                    ))
                    .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                    .initial_events(
                        [BetaManagedAgentsDeploymentInitialEventParams::user_message(
                            [BetaManagedAgentsUserContentBlock::text(
                                "Compile yesterday's orders into report.md.",
                            )],
                        )],
                    )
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
        .deployments()
        .create(
            DeploymentCreateParams::builder()
                .name("Daily order report")
                .agent(
                    BetaManagedAgentsAgentParams::new("agent_011CZkYpogX7uDKUyvBTophP").version(0),
                )
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .initial_events(
                    [BetaManagedAgentsDeploymentInitialEventParams::user_message(
                        [BetaManagedAgentsUserContentBlock::text(
                            "Compile yesterday's orders into report.md.",
                        )],
                    )],
                )
                .async_tools(BetaManagedAgentsSessionAsyncToolsParams::enabled())
                .budget(BetaManagedAgentsBudget::limit(
                    BetaMonetaryAmount::builder()
                        .currency(BetaCurrency::Usd)
                        .amount("2500")
                        .build(),
                ))
                .description("description")
                .metadata([("foo".to_string(), "string".to_string())])
                .resources([BetaManagedAgentsSessionResourceParams::File(
                    BetaManagedAgentsFileResourceParams::new("file_011CNha8iCJcU1wXNR6q4V8w")
                        .mount_path("/uploads/receipt.pdf"),
                )])
                .schedule(
                    BetaManagedAgentsCronScheduleParams::builder()
                        .expression("0 9 * * 1-5")
                        .timezone("America/Los_Angeles")
                        .build(),
                )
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
        .deployments()
        .retrieve(DeploymentRetrieveParams::new(
            "depl_011CZkZcDH3vPqd7xnEfwTai",
        ))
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
            .deployments()
            .retrieve(DeploymentRetrieveParams::new(
                "depl_011CZkZcDH3vPqd7xnEfwTai",
            ))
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
        .deployments()
        .retrieve(
            DeploymentRetrieveParams::new("depl_011CZkZcDH3vPqd7xnEfwTai")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_deployment_id() {
    let client = test_client();
    let result = client
        .beta()
        .deployments()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("deployment_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .deployments()
        .update(DeploymentUpdateParams::new("depl_011CZkZcDH3vPqd7xnEfwTai"))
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
            .deployments()
            .update(DeploymentUpdateParams::new("depl_011CZkZcDH3vPqd7xnEfwTai"))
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
        .deployments()
        .update(
            DeploymentUpdateParams::new("depl_011CZkZcDH3vPqd7xnEfwTai")
                .agent("string")
                .async_tools(BetaManagedAgentsSessionAsyncToolsParams::enabled())
                .budget(BetaManagedAgentsBudget::limit(
                    BetaMonetaryAmount::builder()
                        .currency(BetaCurrency::Usd)
                        .amount("2500")
                        .build(),
                ))
                .description("description")
                .environment_id("environment_id")
                .initial_events(
                    [BetaManagedAgentsDeploymentInitialEventParams::user_message(
                        [BetaManagedAgentsUserContentBlock::text(
                            "Where is my order #1234?",
                        )],
                    )],
                )
                .metadata([("foo".to_string(), Some("string".to_string()))])
                .name("name")
                .resources([BetaManagedAgentsSessionResourceParams::File(
                    BetaManagedAgentsFileResourceParams::new("file_011CNha8iCJcU1wXNR6q4V8w")
                        .mount_path("/uploads/receipt.pdf"),
                )])
                .schedule(
                    BetaManagedAgentsCronScheduleParams::builder()
                        .expression("0 9 * * 1-5")
                        .timezone("America/Los_Angeles")
                        .build(),
                )
                .vault_ids(["string"])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_deployment_id() {
    let client = test_client();
    let result = client
        .beta()
        .deployments()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("deployment_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .deployments()
        .list(DeploymentListParams::new())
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
            .deployments()
            .list(DeploymentListParams::new())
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
        .deployments()
        .list(
            DeploymentListParams::new()
                .agent_id("agent_id")
                .created_at_gte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .include_archived(true)
                .limit(0)
                .page("page")
                .status(BetaManagedAgentsDeploymentStatus::Active)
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
        .deployments()
        .archive(DeploymentArchiveParams::new(
            "depl_011CZkZcDH3vPqd7xnEfwTai",
        ))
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
            .deployments()
            .archive(DeploymentArchiveParams::new(
                "depl_011CZkZcDH3vPqd7xnEfwTai",
            ))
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
        .deployments()
        .archive(
            DeploymentArchiveParams::new("depl_011CZkZcDH3vPqd7xnEfwTai")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_deployment_id() {
    let client = test_client();
    let result = client
        .beta()
        .deployments()
        .archive("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("deployment_id", result);
}

#[tokio::test]
async fn pause() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .deployments()
        .pause(DeploymentPauseParams::new("depl_011CZkZcDH3vPqd7xnEfwTai"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn pause_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .deployments()
            .pause(DeploymentPauseParams::new("depl_011CZkZcDH3vPqd7xnEfwTai"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn pause_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .deployments()
        .pause(
            DeploymentPauseParams::new("depl_011CZkZcDH3vPqd7xnEfwTai")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn pause_rejects_empty_deployment_id() {
    let client = test_client();
    let result = client
        .beta()
        .deployments()
        .pause("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("deployment_id", result);
}

#[tokio::test]
async fn run() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .deployments()
        .run(DeploymentRunParams::new("depl_011CZkZcDH3vPqd7xnEfwTai"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn run_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .deployments()
            .run(DeploymentRunParams::new("depl_011CZkZcDH3vPqd7xnEfwTai"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn run_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .deployments()
        .run(
            DeploymentRunParams::new("depl_011CZkZcDH3vPqd7xnEfwTai")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn run_rejects_empty_deployment_id() {
    let client = test_client();
    let result = client
        .beta()
        .deployments()
        .run("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("deployment_id", result);
}

#[tokio::test]
async fn unpause() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .deployments()
        .unpause(DeploymentUnpauseParams::new(
            "depl_011CZkZcDH3vPqd7xnEfwTai",
        ))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn unpause_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .deployments()
            .unpause(DeploymentUnpauseParams::new(
                "depl_011CZkZcDH3vPqd7xnEfwTai",
            ))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn unpause_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .deployments()
        .unpause(
            DeploymentUnpauseParams::new("depl_011CZkZcDH3vPqd7xnEfwTai")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn unpause_rejects_empty_deployment_id() {
    let client = test_client();
    let result = client
        .beta()
        .deployments()
        .unpause("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("deployment_id", result);
}
