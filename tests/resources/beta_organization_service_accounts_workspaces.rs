// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::{
        service_accounts::workspaces::{
            WorkspaceAddParams, WorkspaceListParams, WorkspaceRemoveParams,
        },
        workspaces::BetaNoBillingWorkspaceRole,
    },
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .service_accounts()
        .workspaces()
        .list(WorkspaceListParams::new("service_account_id"))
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
        .service_accounts()
        .workspaces()
        .list(
            WorkspaceListParams::new("service_account_id")
                .limit(1)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_service_account_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .service_accounts()
        .workspaces()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("service_account_id", result);
}

#[tokio::test]
async fn add() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .service_accounts()
        .workspaces()
        .add(
            WorkspaceAddParams::builder()
                .service_account_id("service_account_id")
                .workspace_id("workspace_id")
                .workspace_role(BetaNoBillingWorkspaceRole::WorkspaceAdmin)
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
        .service_accounts()
        .workspaces()
        .add(
            WorkspaceAddParams::builder()
                .service_account_id("service_account_id")
                .workspace_id("workspace_id")
                .workspace_role(BetaNoBillingWorkspaceRole::WorkspaceAdmin)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn add_rejects_empty_service_account_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .service_accounts()
        .workspaces()
        .add(
            WorkspaceAddParams::builder()
                .service_account_id("")
                .workspace_id("workspace_id")
                .workspace_role(BetaNoBillingWorkspaceRole::WorkspaceAdmin)
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("service_account_id", result);
}

#[tokio::test]
async fn remove() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .service_accounts()
        .workspaces()
        .remove(
            WorkspaceRemoveParams::builder()
                .service_account_id("service_account_id")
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
        .service_accounts()
        .workspaces()
        .remove(
            WorkspaceRemoveParams::builder()
                .service_account_id("service_account_id")
                .workspace_id("workspace_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn remove_rejects_empty_service_account_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .service_accounts()
        .workspaces()
        .remove(
            WorkspaceRemoveParams::builder()
                .service_account_id("")
                .workspace_id("workspace_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("service_account_id", result);
}

#[tokio::test]
async fn remove_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .service_accounts()
        .workspaces()
        .remove(
            WorkspaceRemoveParams::builder()
                .service_account_id("service_account_id")
                .workspace_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}
