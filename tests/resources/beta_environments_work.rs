// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    environments::work::{
        WorkAckParams, WorkHeartbeatParams, WorkListParams, WorkPollParams, WorkRetrieveParams,
        WorkStatsParams, WorkStopParams, WorkUpdateParams,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .work()
        .retrieve(
            WorkRetrieveParams::builder()
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .work_id("work_id")
                .build(),
        )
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
            .environments()
            .work()
            .retrieve(
                WorkRetrieveParams::builder()
                    .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                    .work_id("work_id")
                    .build(),
            )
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
        .environments()
        .work()
        .retrieve(
            WorkRetrieveParams::builder()
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .work_id("work_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_environment_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .work()
        .retrieve(
            WorkRetrieveParams::builder()
                .environment_id("")
                .work_id("work_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("environment_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_work_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .work()
        .retrieve(
            WorkRetrieveParams::builder()
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .work_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("work_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .work()
        .update(
            WorkUpdateParams::builder()
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .work_id("work_id")
                .metadata([("foo".to_string(), Some("string".to_string()))])
                .build(),
        )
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
            .environments()
            .work()
            .update(
                WorkUpdateParams::builder()
                    .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                    .work_id("work_id")
                    .metadata([("foo".to_string(), Some("string".to_string()))])
                    .build(),
            )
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
        .environments()
        .work()
        .update(
            WorkUpdateParams::builder()
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .work_id("work_id")
                .metadata([("foo".to_string(), Some("string".to_string()))])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_environment_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .work()
        .update(
            WorkUpdateParams::builder()
                .environment_id("")
                .work_id("work_id")
                .metadata([("foo".to_string(), Some("string".to_string()))])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("environment_id", result);
}

#[tokio::test]
async fn update_rejects_empty_work_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .work()
        .update(
            WorkUpdateParams::builder()
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .work_id("")
                .metadata([("foo".to_string(), Some("string".to_string()))])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("work_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .work()
        .list(WorkListParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW"))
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
            .environments()
            .work()
            .list(WorkListParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW"))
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
        .environments()
        .work()
        .list(
            WorkListParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .limit(1)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_environment_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .work()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("environment_id", result);
}

#[tokio::test]
async fn ack() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .work()
        .ack(
            WorkAckParams::builder()
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .work_id("work_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn ack_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .environments()
            .work()
            .ack(
                WorkAckParams::builder()
                    .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                    .work_id("work_id")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn ack_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .work()
        .ack(
            WorkAckParams::builder()
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .work_id("work_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn ack_rejects_empty_environment_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .work()
        .ack(
            WorkAckParams::builder()
                .environment_id("")
                .work_id("work_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("environment_id", result);
}

#[tokio::test]
async fn ack_rejects_empty_work_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .work()
        .ack(
            WorkAckParams::builder()
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .work_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("work_id", result);
}

#[tokio::test]
async fn heartbeat() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .work()
        .heartbeat(
            WorkHeartbeatParams::builder()
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .work_id("work_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn heartbeat_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .environments()
            .work()
            .heartbeat(
                WorkHeartbeatParams::builder()
                    .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                    .work_id("work_id")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn heartbeat_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .work()
        .heartbeat(
            WorkHeartbeatParams::builder()
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .work_id("work_id")
                .desired_ttl_seconds(0)
                .expected_last_heartbeat("expected_last_heartbeat")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn heartbeat_rejects_empty_environment_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .work()
        .heartbeat(
            WorkHeartbeatParams::builder()
                .environment_id("")
                .work_id("work_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("environment_id", result);
}

#[tokio::test]
async fn heartbeat_rejects_empty_work_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .work()
        .heartbeat(
            WorkHeartbeatParams::builder()
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .work_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("work_id", result);
}

#[tokio::test]
async fn poll() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .work()
        .poll(WorkPollParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn poll_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .environments()
            .work()
            .poll(WorkPollParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn poll_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .work()
        .poll(
            WorkPollParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .block_ms(1)
                .reclaim_older_than_ms(1)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .anthropic_worker_id("Anthropic-Worker-ID"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn poll_rejects_empty_environment_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .work()
        .poll("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("environment_id", result);
}

#[tokio::test]
async fn stats() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .work()
        .stats(WorkStatsParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn stats_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .environments()
            .work()
            .stats(WorkStatsParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn stats_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .work()
        .stats(
            WorkStatsParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn stats_rejects_empty_environment_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .work()
        .stats("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("environment_id", result);
}

#[tokio::test]
async fn stop() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .work()
        .stop(
            WorkStopParams::builder()
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .work_id("work_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn stop_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .environments()
            .work()
            .stop(
                WorkStopParams::builder()
                    .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                    .work_id("work_id")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn stop_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .work()
        .stop(
            WorkStopParams::builder()
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .work_id("work_id")
                .force(true)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn stop_rejects_empty_environment_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .work()
        .stop(
            WorkStopParams::builder()
                .environment_id("")
                .work_id("work_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("environment_id", result);
}

#[tokio::test]
async fn stop_rejects_empty_work_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .work()
        .stop(
            WorkStopParams::builder()
                .environment_id("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .work_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("work_id", result);
}
