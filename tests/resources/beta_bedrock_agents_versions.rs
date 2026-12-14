// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{AnthropicBeta, bedrock::agents::versions::BedrockVersionListParams};

use crate::support::*;

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .agents()
        .versions()
        .list(BedrockVersionListParams::new(
            "agent_011CZkYpogX7uDKUyvBTophP",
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
            .agents()
            .versions()
            .list(BedrockVersionListParams::new(
                "agent_011CZkYpogX7uDKUyvBTophP",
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
        .agents()
        .versions()
        .list(
            BedrockVersionListParams::new("agent_011CZkYpogX7uDKUyvBTophP")
                .limit(0)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_agent_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .agents()
        .versions()
        .list("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("agent_id", result);
}
