// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::organization::workspaces::{
    BetaNoBillingWorkspaceRole, BetaWorkspaceRole,
    members::{
        MemberAddParams, MemberListParams, MemberRemoveParams, MemberRetrieveParams,
        MemberUpdateParams,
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
        .members()
        .retrieve(
            MemberRetrieveParams::builder()
                .workspace_id("workspace_id")
                .user_id("user_id")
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
        .members()
        .retrieve(
            MemberRetrieveParams::builder()
                .workspace_id("")
                .user_id("user_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_user_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .members()
        .retrieve(
            MemberRetrieveParams::builder()
                .workspace_id("workspace_id")
                .user_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("user_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .members()
        .update(
            MemberUpdateParams::builder()
                .workspace_id("workspace_id")
                .user_id("user_id")
                .workspace_role(BetaWorkspaceRole::WorkspaceAdmin)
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
        .members()
        .update(
            MemberUpdateParams::builder()
                .workspace_id("")
                .user_id("user_id")
                .workspace_role(BetaWorkspaceRole::WorkspaceAdmin)
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn update_rejects_empty_user_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .members()
        .update(
            MemberUpdateParams::builder()
                .workspace_id("workspace_id")
                .user_id("")
                .workspace_role(BetaWorkspaceRole::WorkspaceAdmin)
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("user_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .members()
        .list(MemberListParams::new("workspace_id"))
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
        .members()
        .list(
            MemberListParams::new("workspace_id")
                .after_id("after_id")
                .before_id("before_id")
                .limit(1),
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
        .members()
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
        .members()
        .add(
            MemberAddParams::builder()
                .workspace_id("workspace_id")
                .user_id("user_01WxYzAbCdEfGhJkMnPqRsTu")
                .workspace_role(BetaNoBillingWorkspaceRole::WorkspaceAdmin)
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
        .members()
        .add(
            MemberAddParams::builder()
                .workspace_id("")
                .user_id("user_01WxYzAbCdEfGhJkMnPqRsTu")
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
        .members()
        .remove(
            MemberRemoveParams::builder()
                .workspace_id("workspace_id")
                .user_id("user_id")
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
        .members()
        .remove(
            MemberRemoveParams::builder()
                .workspace_id("")
                .user_id("user_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn remove_rejects_empty_user_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .members()
        .remove(
            MemberRemoveParams::builder()
                .workspace_id("workspace_id")
                .user_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("user_id", result);
}
