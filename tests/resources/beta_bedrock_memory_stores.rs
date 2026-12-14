// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta,
        bedrock::memory_stores::{
            BedrockMemoryStoreArchiveParams, BedrockMemoryStoreCreateParams,
            BedrockMemoryStoreDeleteParams, BedrockMemoryStoreListParams,
            BedrockMemoryStoreRetrieveParams, BedrockMemoryStoreUpdateParams,
            BetaManagedAgentsMemoryStoreBackend,
        },
    },
};

use crate::support::*;

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .create(BedrockMemoryStoreCreateParams::new("User Preferences"))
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
            .create(BedrockMemoryStoreCreateParams::new("User Preferences"))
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
        .create(
            BedrockMemoryStoreCreateParams::new("User Preferences")
                .backend(BetaManagedAgentsMemoryStoreBackend::managed())
                .description("Per-user preferences and project context.")
                .metadata([("foo".to_string(), "string".to_string())])
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .retrieve(BedrockMemoryStoreRetrieveParams::new(
            "memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd",
        ))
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
            .retrieve(BedrockMemoryStoreRetrieveParams::new(
                "memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd",
            ))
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
        .retrieve(
            BedrockMemoryStoreRetrieveParams::new("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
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
        .retrieve("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .update(BedrockMemoryStoreUpdateParams::new(
            "memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd",
        ))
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
            .update(BedrockMemoryStoreUpdateParams::new(
                "memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd",
            ))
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
        .update(
            BedrockMemoryStoreUpdateParams::new("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .description("description")
                .metadata([("foo".to_string(), Some("string".to_string()))])
                .name("x")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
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
        .update("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .list(BedrockMemoryStoreListParams::new())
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
            .list(BedrockMemoryStoreListParams::new())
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
        .list(
            BedrockMemoryStoreListParams::new()
                .created_at_gte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_by_me(true)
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
async fn delete() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .delete(BedrockMemoryStoreDeleteParams::new(
            "memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd",
        ))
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
            .delete(BedrockMemoryStoreDeleteParams::new(
                "memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd",
            ))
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
        .delete(
            BedrockMemoryStoreDeleteParams::new("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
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
        .delete("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .archive(BedrockMemoryStoreArchiveParams::new(
            "memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd",
        ))
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
            .memory_stores()
            .archive(BedrockMemoryStoreArchiveParams::new(
                "memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd",
            ))
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn archive_with_all_params() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .archive(
            BedrockMemoryStoreArchiveParams::new("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_memory_store_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .archive("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}
