// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::rbac_groups::members::{
    MemberAddParams, MemberListParams, MemberRemoveParams,
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .rbac_groups()
        .members()
        .list(MemberListParams::new("rbac_group_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .rbac_groups()
        .members()
        .list(
            MemberListParams::new("rbac_group_id")
                .limit(1)
                .page("eyJjdXJzb3IiOiAicmJhY19ncm91cF8wMSJ9"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_rbac_group_id() {
    let client = test_client();
    let result = client.organization().rbac_groups().members().list("").await;
    assert_refuses_empty("rbac_group_id", result);
}

#[tokio::test]
async fn add() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .rbac_groups()
        .members()
        .add(
            MemberAddParams::builder()
                .rbac_group_id("rbac_group_id")
                .user_id("user_01WxYzAbCdEfGhJkMnPqRsTu")
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn add_rejects_empty_rbac_group_id() {
    let client = test_client();
    let result = client
        .organization()
        .rbac_groups()
        .members()
        .add(
            MemberAddParams::builder()
                .rbac_group_id("")
                .user_id("user_01WxYzAbCdEfGhJkMnPqRsTu")
                .build(),
        )
        .await;
    assert_refuses_empty("rbac_group_id", result);
}

#[tokio::test]
async fn remove() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .rbac_groups()
        .members()
        .remove(
            MemberRemoveParams::builder()
                .rbac_group_id("rbac_group_id")
                .user_id("user_id")
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn remove_rejects_empty_rbac_group_id() {
    let client = test_client();
    let result = client
        .organization()
        .rbac_groups()
        .members()
        .remove(
            MemberRemoveParams::builder()
                .rbac_group_id("")
                .user_id("user_id")
                .build(),
        )
        .await;
    assert_refuses_empty("rbac_group_id", result);
}

#[tokio::test]
async fn remove_rejects_empty_user_id() {
    let client = test_client();
    let result = client
        .organization()
        .rbac_groups()
        .members()
        .remove(
            MemberRemoveParams::builder()
                .rbac_group_id("rbac_group_id")
                .user_id("")
                .build(),
        )
        .await;
    assert_refuses_empty("user_id", result);
}
