// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta,
        bedrock::memory_stores::memory_versions::{
            BedrockMemoryVersionListParams, BedrockMemoryVersionRedactParams,
            BedrockMemoryVersionRetrieveParams,
        },
        memory_stores::{
            memories::BetaManagedAgentsMemoryView,
            memory_versions::BetaManagedAgentsMemoryVersionOperation,
        },
    },
};

use crate::support::*;

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memory_versions()
        .retrieve(
            BedrockMemoryVersionRetrieveParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .memory_version_id("memver_011CZkZBJq5dWxk9fVLNcPht")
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
            .memory_versions()
            .retrieve(
                BedrockMemoryVersionRetrieveParams::builder()
                    .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                    .memory_version_id("memver_011CZkZBJq5dWxk9fVLNcPht")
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
        .memory_versions()
        .retrieve(
            BedrockMemoryVersionRetrieveParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .memory_version_id("memver_011CZkZBJq5dWxk9fVLNcPht")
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
        .memory_versions()
        .retrieve(
            BedrockMemoryVersionRetrieveParams::builder()
                .memory_store_id("")
                .memory_version_id("memver_011CZkZBJq5dWxk9fVLNcPht")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_memory_version_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memory_versions()
        .retrieve(
            BedrockMemoryVersionRetrieveParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .memory_version_id("")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_version_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memory_versions()
        .list(BedrockMemoryVersionListParams::new(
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
            .memory_versions()
            .list(BedrockMemoryVersionListParams::new(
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
        .memory_versions()
        .list(
            BedrockMemoryVersionListParams::new("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .created_at_gte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_by_me(true)
                .limit(0)
                .memory_id("memory_id")
                .operation(BetaManagedAgentsMemoryVersionOperation::Created)
                .page("page")
                .session_id("session_id")
                .session_thread_id("session_thread_id")
                .tool_use_id("tool_use_id")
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
        .memory_versions()
        .list("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn redact() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memory_versions()
        .redact(
            BedrockMemoryVersionRedactParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .memory_version_id("memver_011CZkZBJq5dWxk9fVLNcPht")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn redact_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
            .memory_stores()
            .memory_versions()
            .redact(
                BedrockMemoryVersionRedactParams::builder()
                    .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                    .memory_version_id("memver_011CZkZBJq5dWxk9fVLNcPht")
                    .build(),
            )
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn redact_with_all_params() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memory_versions()
        .redact(
            BedrockMemoryVersionRedactParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .memory_version_id("memver_011CZkZBJq5dWxk9fVLNcPht")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn redact_rejects_empty_memory_store_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memory_versions()
        .redact(
            BedrockMemoryVersionRedactParams::builder()
                .memory_store_id("")
                .memory_version_id("memver_011CZkZBJq5dWxk9fVLNcPht")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_store_id", result);
}

#[tokio::test]
async fn redact_rejects_empty_memory_version_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .memory_stores()
        .memory_versions()
        .redact(
            BedrockMemoryVersionRedactParams::builder()
                .memory_store_id("memstore_01Wf3kQ8tZxB2mVr7HcJ4aNd")
                .memory_version_id("")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("memory_version_id", result);
}
