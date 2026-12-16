// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{AnthropicBeta, agents::versions::VersionListParams};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .agents()
        .versions()
        .list(VersionListParams::new("agent_011CZkYpogX7uDKUyvBTophP"))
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
            .agents()
            .versions()
            .list(VersionListParams::new("agent_011CZkYpogX7uDKUyvBTophP"))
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
        .agents()
        .versions()
        .list(
            VersionListParams::new("agent_011CZkYpogX7uDKUyvBTophP")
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
async fn list_rejects_empty_agent_id() {
    let client = test_client();
    let result = client
        .beta()
        .agents()
        .versions()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("agent_id", result);
}
