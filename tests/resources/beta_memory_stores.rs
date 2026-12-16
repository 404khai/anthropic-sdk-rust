// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta,
        memory_stores::{
            MemoryStoreArchiveParams, MemoryStoreCreateParams, MemoryStoreDeleteParams,
            MemoryStoreListParams, MemoryStoreRetrieveParams, MemoryStoreUpdateParams,
        },
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .create(MemoryStoreCreateParams::new("x"))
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
            .create(MemoryStoreCreateParams::new("x"))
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
        .create(
            MemoryStoreCreateParams::new("x")
                .description("description")
                .metadata([("foo".to_string(), "string".to_string())])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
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
        .memory_stores()
        .retrieve(MemoryStoreRetrieveParams::new("memory_store_id"))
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
            .retrieve(MemoryStoreRetrieveParams::new("memory_store_id"))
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
        .retrieve(
            MemoryStoreRetrieveParams::new("memory_store_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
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
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .update(MemoryStoreUpdateParams::new("memory_store_id"))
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
            .update(MemoryStoreUpdateParams::new("memory_store_id"))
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
        .update(
            MemoryStoreUpdateParams::new("memory_store_id")
                .description("description")
                .metadata([("foo".to_string(), Some("string".to_string()))])
                .name("x")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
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
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .list(MemoryStoreListParams::new())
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
            .list(MemoryStoreListParams::new())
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
        .list(
            MemoryStoreListParams::new()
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
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .delete(MemoryStoreDeleteParams::new("memory_store_id"))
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
            .delete(MemoryStoreDeleteParams::new("memory_store_id"))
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
        .delete(
            MemoryStoreDeleteParams::new("memory_store_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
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
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .archive(MemoryStoreArchiveParams::new("memory_store_id"))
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
            .memory_stores()
            .archive(MemoryStoreArchiveParams::new("memory_store_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "agent-memory-2026-07-22");
}

#[tokio::test]
async fn archive_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .memory_stores()
        .archive(
            MemoryStoreArchiveParams::new("memory_store_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_memory_store_id() {
    let client = test_client();
    let result = client
        .beta()
        .memory_stores()
        .archive("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}
