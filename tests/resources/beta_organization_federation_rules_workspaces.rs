// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::federation::rules::workspaces::{
        WorkspaceAddParams, WorkspaceListParams, WorkspaceRemoveParams,
    },
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .federation()
        .rules()
        .workspaces()
        .list(WorkspaceListParams::new("federation_rule_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .federation()
        .rules()
        .workspaces()
        .list(
            WorkspaceListParams::new("federation_rule_id")
                .limit(1)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_federation_rule_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .federation()
        .rules()
        .workspaces()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("federation_rule_id", result);
}

#[tokio::test]
async fn add() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .federation()
        .rules()
        .workspaces()
        .add(
            WorkspaceAddParams::builder()
                .federation_rule_id("federation_rule_id")
                .workspace_id("wrkspc_01AbCdEfGhJkLmNpQrStUvWx")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn add_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .federation()
        .rules()
        .workspaces()
        .add(
            WorkspaceAddParams::builder()
                .federation_rule_id("federation_rule_id")
                .workspace_id("wrkspc_01AbCdEfGhJkLmNpQrStUvWx")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn add_rejects_empty_federation_rule_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .federation()
        .rules()
        .workspaces()
        .add(
            WorkspaceAddParams::builder()
                .federation_rule_id("")
                .workspace_id("wrkspc_01AbCdEfGhJkLmNpQrStUvWx")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("federation_rule_id", result);
}

#[tokio::test]
async fn remove() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .federation()
        .rules()
        .workspaces()
        .remove(
            WorkspaceRemoveParams::builder()
                .federation_rule_id("federation_rule_id")
                .workspace_id("workspace_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn remove_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .federation()
        .rules()
        .workspaces()
        .remove(
            WorkspaceRemoveParams::builder()
                .federation_rule_id("federation_rule_id")
                .workspace_id("workspace_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn remove_rejects_empty_federation_rule_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .federation()
        .rules()
        .workspaces()
        .remove(
            WorkspaceRemoveParams::builder()
                .federation_rule_id("")
                .workspace_id("workspace_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("federation_rule_id", result);
}

#[tokio::test]
async fn remove_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .federation()
        .rules()
        .workspaces()
        .remove(
            WorkspaceRemoveParams::builder()
                .federation_rule_id("federation_rule_id")
                .workspace_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}
