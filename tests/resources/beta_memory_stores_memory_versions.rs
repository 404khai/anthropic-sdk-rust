// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta,
        memory_stores::{
            memories::BetaManagedAgentsMemoryView,
            memory_versions::{
                BetaManagedAgentsMemoryVersionOperation, MemoryVersionListParams,
                MemoryVersionRedactParams, MemoryVersionRetrieveParams,
            },
        },
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .memory_versions()
        .retrieve(
            MemoryVersionRetrieveParams::builder()
                .memory_store_id("memory_store_id")
                .memory_version_id("memory_version_id")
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
            .memory_stores()
            .memory_versions()
            .retrieve(
                MemoryVersionRetrieveParams::builder()
                    .memory_store_id("memory_store_id")
                    .memory_version_id("memory_version_id")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "agent-memory-2026-07-22");
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .memory_versions()
        .retrieve(
            MemoryVersionRetrieveParams::builder()
                .memory_store_id("memory_store_id")
                .memory_version_id("memory_version_id")
                .view(BetaManagedAgentsMemoryView::Basic)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_memory_store_id() {
    let client = test_client();
    let result = client
        .beta()
        .memory_stores()
        .memory_versions()
        .retrieve(
            MemoryVersionRetrieveParams::builder()
                .memory_store_id("")
                .memory_version_id("memory_version_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_memory_version_id() {
    let client = test_client();
    let result = client
        .beta()
        .memory_stores()
        .memory_versions()
        .retrieve(
            MemoryVersionRetrieveParams::builder()
                .memory_store_id("memory_store_id")
                .memory_version_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_version_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .memory_versions()
        .list(MemoryVersionListParams::new("memory_store_id"))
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
            .memory_stores()
            .memory_versions()
            .list(MemoryVersionListParams::new("memory_store_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "agent-memory-2026-07-22");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .memory_versions()
        .list(
            MemoryVersionListParams::new("memory_store_id")
                .api_key_id("api_key_id")
                .created_at_gte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .limit(0)
                .memory_id("memory_id")
                .operation(BetaManagedAgentsMemoryVersionOperation::Created)
                .page("page")
                .service_account_id("service_account_id")
                .session_id("session_id")
                .view(BetaManagedAgentsMemoryView::Basic)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_memory_store_id() {
    let client = test_client();
    let result = client
        .beta()
        .memory_stores()
        .memory_versions()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn redact() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .memory_versions()
        .redact(
            MemoryVersionRedactParams::builder()
                .memory_store_id("memory_store_id")
                .memory_version_id("memory_version_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn redact_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .memory_stores()
            .memory_versions()
            .redact(
                MemoryVersionRedactParams::builder()
                    .memory_store_id("memory_store_id")
                    .memory_version_id("memory_version_id")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "agent-memory-2026-07-22");
}

#[tokio::test]
async fn redact_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .memory_versions()
        .redact(
            MemoryVersionRedactParams::builder()
                .memory_store_id("memory_store_id")
                .memory_version_id("memory_version_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn redact_rejects_empty_memory_store_id() {
    let client = test_client();
    let result = client
        .beta()
        .memory_stores()
        .memory_versions()
        .redact(
            MemoryVersionRedactParams::builder()
                .memory_store_id("")
                .memory_version_id("memory_version_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn redact_rejects_empty_memory_version_id() {
    let client = test_client();
    let result = client
        .beta()
        .memory_stores()
        .memory_versions()
        .redact(
            MemoryVersionRedactParams::builder()
                .memory_store_id("memory_store_id")
                .memory_version_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_version_id", result);
}
