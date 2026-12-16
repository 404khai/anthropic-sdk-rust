// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::workspaces::{
    NoBillingWorkspaceRole,
    service_accounts::{
        ServiceAccountAddParams, ServiceAccountListParams, ServiceAccountRemoveParams,
        ServiceAccountRetrieveParams, ServiceAccountUpdateParams,
    },
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .service_accounts()
        .retrieve(
            ServiceAccountRetrieveParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("service_account_id")
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .organization()
        .workspaces()
        .service_accounts()
        .retrieve(
            ServiceAccountRetrieveParams::builder()
                .workspace_id("")
                .service_account_id("service_account_id")
                .build(),
        )
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_service_account_id() {
    let client = test_client();
    let result = client
        .organization()
        .workspaces()
        .service_accounts()
        .retrieve(
            ServiceAccountRetrieveParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("")
                .build(),
        )
        .await;
    assert_refuses_empty("service_account_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .service_accounts()
        .update(
            ServiceAccountUpdateParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("service_account_id")
                .workspace_role(NoBillingWorkspaceRole::WorkspaceAdmin)
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .organization()
        .workspaces()
        .service_accounts()
        .update(
            ServiceAccountUpdateParams::builder()
                .workspace_id("")
                .service_account_id("service_account_id")
                .workspace_role(NoBillingWorkspaceRole::WorkspaceAdmin)
                .build(),
        )
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn update_rejects_empty_service_account_id() {
    let client = test_client();
    let result = client
        .organization()
        .workspaces()
        .service_accounts()
        .update(
            ServiceAccountUpdateParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("")
                .workspace_role(NoBillingWorkspaceRole::WorkspaceAdmin)
                .build(),
        )
        .await;
    assert_refuses_empty("service_account_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .service_accounts()
        .list(ServiceAccountListParams::new("workspace_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .service_accounts()
        .list(
            ServiceAccountListParams::new("workspace_id")
                .limit(1)
                .page("page"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .organization()
        .workspaces()
        .service_accounts()
        .list("")
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn add() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .service_accounts()
        .add(
            ServiceAccountAddParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("svac_01SDCCSbTxrXDpWc1phhtcfK")
                .workspace_role(NoBillingWorkspaceRole::WorkspaceAdmin)
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn add_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .organization()
        .workspaces()
        .service_accounts()
        .add(
            ServiceAccountAddParams::builder()
                .workspace_id("")
                .service_account_id("svac_01SDCCSbTxrXDpWc1phhtcfK")
                .workspace_role(NoBillingWorkspaceRole::WorkspaceAdmin)
                .build(),
        )
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn remove() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .service_accounts()
        .remove(
            ServiceAccountRemoveParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("service_account_id")
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn remove_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .organization()
        .workspaces()
        .service_accounts()
        .remove(
            ServiceAccountRemoveParams::builder()
                .workspace_id("")
                .service_account_id("service_account_id")
                .build(),
        )
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn remove_rejects_empty_service_account_id() {
    let client = test_client();
    let result = client
        .organization()
        .workspaces()
        .service_accounts()
        .remove(
            ServiceAccountRemoveParams::builder()
                .workspace_id("workspace_id")
                .service_account_id("")
                .build(),
        )
        .await;
    assert_refuses_empty("service_account_id", result);
}
