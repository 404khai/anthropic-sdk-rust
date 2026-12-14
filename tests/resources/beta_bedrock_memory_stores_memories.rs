// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    bedrock::memory_stores::memories::{
        BedrockMemoryCreateParams, BedrockMemoryDeleteParams, BedrockMemoryListParams,
        BedrockMemoryRetrieveParams, BedrockMemoryUpdateParams,
    },
    memory_stores::memories::{BetaManagedAgentsMemoryView, BetaManagedAgentsPrecondition},
};

use crate::support::*;

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .create(
            BedrockMemoryCreateParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .path("/P")
                .content("content")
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
        anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
            .memory_stores()
            .memories()
            .create(
                BedrockMemoryCreateParams::builder()
                    .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                    .path("/P")
                    .content("content")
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
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .create(
            BedrockMemoryCreateParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .path("/P")
                .content("content")
                .view(BetaManagedAgentsMemoryView::Basic)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_rejects_empty_memory_store_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .create(
            BedrockMemoryCreateParams::builder()
                .memory_store_id("")
                .path("/P")
                .content("content")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .retrieve(
            BedrockMemoryRetrieveParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .memory_id("mem_011CZkZ9X2dpNyB6YbtxvB6e")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
            .memory_stores()
            .memories()
            .retrieve(
                BedrockMemoryRetrieveParams::builder()
                    .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                    .memory_id("mem_011CZkZ9X2dpNyB6YbtxvB6e")
                    .build(),
            )
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .retrieve(
            BedrockMemoryRetrieveParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .memory_id("mem_011CZkZ9X2dpNyB6YbtxvB6e")
                .view(BetaManagedAgentsMemoryView::Basic)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_memory_store_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .retrieve(
            BedrockMemoryRetrieveParams::builder()
                .memory_store_id("")
                .memory_id("mem_011CZkZ9X2dpNyB6YbtxvB6e")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_memory_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .retrieve(
            BedrockMemoryRetrieveParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .memory_id("")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .update(
            BedrockMemoryUpdateParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .memory_id("mem_011CZkZ9X2dpNyB6YbtxvB6e")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
            .memory_stores()
            .memories()
            .update(
                BedrockMemoryUpdateParams::builder()
                    .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                    .memory_id("mem_011CZkZ9X2dpNyB6YbtxvB6e")
                    .build(),
            )
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .update(
            BedrockMemoryUpdateParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .memory_id("mem_011CZkZ9X2dpNyB6YbtxvB6e")
                .view(BetaManagedAgentsMemoryView::Basic)
                .content("content")
                .path("/P")
                .precondition(BetaManagedAgentsPrecondition::content_sha256(
                    "210b9798eb53baa4e69d31c1071cf03d212b8ad0ca30cf321e0ea82e120aac26",
                ))
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_memory_store_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .update(
            BedrockMemoryUpdateParams::builder()
                .memory_store_id("")
                .memory_id("mem_011CZkZ9X2dpNyB6YbtxvB6e")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn update_rejects_empty_memory_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .update(
            BedrockMemoryUpdateParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .memory_id("")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .list(BedrockMemoryListParams::new(
            "memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd",
        ))
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
            .memory_stores()
            .memories()
            .list(BedrockMemoryListParams::new(
                "memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd",
            ))
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .list(
            BedrockMemoryListParams::new("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .depth(0)
                .limit(0)
                .page("page")
                .path_prefix("path_prefix")
                .view(BetaManagedAgentsMemoryView::Basic)
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_memory_store_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .list("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .delete(
            BedrockMemoryDeleteParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .memory_id("mem_011CZkZ9X2dpNyB6YbtxvB6e")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
            .memory_stores()
            .memories()
            .delete(
                BedrockMemoryDeleteParams::builder()
                    .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                    .memory_id("mem_011CZkZ9X2dpNyB6YbtxvB6e")
                    .build(),
            )
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .delete(
            BedrockMemoryDeleteParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .memory_id("mem_011CZkZ9X2dpNyB6YbtxvB6e")
                .expected_content_sha256("expected_content_sha256")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_memory_store_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .delete(
            BedrockMemoryDeleteParams::builder()
                .memory_store_id("")
                .memory_id("mem_011CZkZ9X2dpNyB6YbtxvB6e")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn delete_rejects_empty_memory_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memories()
        .delete(
            BedrockMemoryDeleteParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .memory_id("")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_id", result);
}
