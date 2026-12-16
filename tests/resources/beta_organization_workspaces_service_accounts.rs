// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::workspaces::{
        BetaNoBillingWorkspaceRole,
        service_accounts::{
            ServiceAccountAddParams, ServiceAccountListParams, ServiceAccountRemoveParams,
            ServiceAccountRetrieveParams, ServiceAccountUpdateParams,
        },
    },
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .service_accounts()
        .retrieve(
            ServiceAccountRetrieveParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("service_account_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .service_accounts()
        .retrieve(
            ServiceAccountRetrieveParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("service_account_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .service_accounts()
        .retrieve(
            ServiceAccountRetrieveParams::builder()
                .workspace_id("")
                .service_account_id("service_account_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_service_account_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .service_accounts()
        .retrieve(
            ServiceAccountRetrieveParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("service_account_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .service_accounts()
        .update(
            ServiceAccountUpdateParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("service_account_id")
                .workspace_role(BetaNoBillingWorkspaceRole::WorkspaceAdmin)
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .service_accounts()
        .update(
            ServiceAccountUpdateParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("service_account_id")
                .workspace_role(BetaNoBillingWorkspaceRole::WorkspaceAdmin)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .service_accounts()
        .update(
            ServiceAccountUpdateParams::builder()
                .workspace_id("")
                .service_account_id("service_account_id")
                .workspace_role(BetaNoBillingWorkspaceRole::WorkspaceAdmin)
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn update_rejects_empty_service_account_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .service_accounts()
        .update(
            ServiceAccountUpdateParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("")
                .workspace_role(BetaNoBillingWorkspaceRole::WorkspaceAdmin)
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("service_account_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .service_accounts()
        .list(ServiceAccountListParams::new("workspace_id"))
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
        .workspaces()
        .service_accounts()
        .list(
            ServiceAccountListParams::new("workspace_id")
                .limit(1)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .service_accounts()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn add() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .service_accounts()
        .add(
            ServiceAccountAddParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("svac_01SDCCSbTxrXDpWc1phhtcfK")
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
        .workspaces()
        .service_accounts()
        .add(
            ServiceAccountAddParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("svac_01SDCCSbTxrXDpWc1phhtcfK")
                .workspace_role(BetaNoBillingWorkspaceRole::WorkspaceAdmin)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn add_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .service_accounts()
        .add(
            ServiceAccountAddParams::builder()
                .workspace_id("")
                .service_account_id("svac_01SDCCSbTxrXDpWc1phhtcfK")
                .workspace_role(BetaNoBillingWorkspaceRole::WorkspaceAdmin)
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn remove() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .service_accounts()
        .remove(
            ServiceAccountRemoveParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("service_account_id")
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
        .workspaces()
        .service_accounts()
        .remove(
            ServiceAccountRemoveParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("service_account_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn remove_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .service_accounts()
        .remove(
            ServiceAccountRemoveParams::builder()
                .workspace_id("")
                .service_account_id("service_account_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn remove_rejects_empty_service_account_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .service_accounts()
        .remove(
            ServiceAccountRemoveParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("service_account_id", result);
}
