// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    memory_stores::memories::{
        BetaManagedAgentsMemoryView, BetaManagedAgentsPrecondition, MemoryCreateParams,
        MemoryDeleteParams, MemoryListParams, MemoryRetrieveParams, MemoryUpdateParams,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .memories()
        .create(
            MemoryCreateParams::builder()
                .memory_store_id("memory_store_id")
                .path("/P")
                .content("content")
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
            .memory_stores()
            .memories()
            .create(
                MemoryCreateParams::builder()
                    .memory_store_id("memory_store_id")
                    .path("/P")
                    .content("content")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "agent-memory-2026-07-22");
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .memories()
        .create(
            MemoryCreateParams::builder()
                .memory_store_id("memory_store_id")
                .path("/P")
                .content("content")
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
async fn create_rejects_empty_memory_store_id() {
    let client = test_client();
    let result = client
        .beta()
        .memory_stores()
        .memories()
        .create(
            MemoryCreateParams::builder()
                .memory_store_id("")
                .path("/P")
                .content("content")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .memories()
        .retrieve(
            MemoryRetrieveParams::builder()
                .memory_store_id("memory_store_id")
                .memory_id("memory_id")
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
            .memories()
            .retrieve(
                MemoryRetrieveParams::builder()
                    .memory_store_id("memory_store_id")
                    .memory_id("memory_id")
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
        .memories()
        .retrieve(
            MemoryRetrieveParams::builder()
                .memory_store_id("memory_store_id")
                .memory_id("memory_id")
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
        .memories()
        .retrieve(
            MemoryRetrieveParams::builder()
                .memory_store_id("")
                .memory_id("memory_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_memory_id() {
    let client = test_client();
    let result = client
        .beta()
        .memory_stores()
        .memories()
        .retrieve(
            MemoryRetrieveParams::builder()
                .memory_store_id("memory_store_id")
                .memory_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .memories()
        .update(
            MemoryUpdateParams::builder()
                .memory_store_id("memory_store_id")
                .memory_id("memory_id")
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
            .memory_stores()
            .memories()
            .update(
                MemoryUpdateParams::builder()
                    .memory_store_id("memory_store_id")
                    .memory_id("memory_id")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "agent-memory-2026-07-22");
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .memories()
        .update(
            MemoryUpdateParams::builder()
                .memory_store_id("memory_store_id")
                .memory_id("memory_id")
                .view(BetaManagedAgentsMemoryView::Basic)
                .content("content")
                .path("/P")
                .precondition(BetaManagedAgentsPrecondition::content_sha256(
                    "210b9798eb53baa4e69d31c1071cf03d212b8ad0ca30cf321e0ea82e120aac26",
                ))
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_memory_store_id() {
    let client = test_client();
    let result = client
        .beta()
        .memory_stores()
        .memories()
        .update(
            MemoryUpdateParams::builder()
                .memory_store_id("")
                .memory_id("memory_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn update_rejects_empty_memory_id() {
    let client = test_client();
    let result = client
        .beta()
        .memory_stores()
        .memories()
        .update(
            MemoryUpdateParams::builder()
                .memory_store_id("memory_store_id")
                .memory_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .memories()
        .list(MemoryListParams::new("memory_store_id"))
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
            .memories()
            .list(MemoryListParams::new("memory_store_id"))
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
        .memories()
        .list(
            MemoryListParams::new("memory_store_id")
                .depth(0)
                .limit(0)
                .page("page")
                .path_prefix("path_prefix")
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
        .memories()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .memories()
        .delete(
            MemoryDeleteParams::builder()
                .memory_store_id("memory_store_id")
                .memory_id("memory_id")
                .build(),
        )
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
            .memory_stores()
            .memories()
            .delete(
                MemoryDeleteParams::builder()
                    .memory_store_id("memory_store_id")
                    .memory_id("memory_id")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "agent-memory-2026-07-22");
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .memories()
        .delete(
            MemoryDeleteParams::builder()
                .memory_store_id("memory_store_id")
                .memory_id("memory_id")
                .expected_content_sha256("expected_content_sha256")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_memory_store_id() {
    let client = test_client();
    let result = client
        .beta()
        .memory_stores()
        .memories()
        .delete(
            MemoryDeleteParams::builder()
                .memory_store_id("")
                .memory_id("memory_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn delete_rejects_empty_memory_id() {
    let client = test_client();
    let result = client
        .beta()
        .memory_stores()
        .memories()
        .delete(
            MemoryDeleteParams::builder()
                .memory_store_id("memory_store_id")
                .memory_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_id", result);
}
