// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::invites::{
    InviteCreateParams, InviteCreateRole, InviteDeleteParams, InviteListParams, InviteListStatus,
    InviteRetrieveParams,
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .invites()
        .create(
            InviteCreateParams::builder()
                .email("user@example.com")
                .role(InviteCreateRole::User)
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .invites()
        .create(
            InviteCreateParams::builder()
                .email("user@example.com")
                .role(InviteCreateRole::User)
                .rbac_group_ids(["string"])
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .invites()
        .retrieve(InviteRetrieveParams::new("invite_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_invite_id() {
    let client = test_client();
    let result = client.organization().invites().retrieve("").await;
    assert_refuses_empty("invite_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .invites()
        .list(InviteListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .invites()
        .list(
            InviteListParams::new()
                .after_id("after_id")
                .before_id("before_id")
                .email("dev@stainless.com")
                .limit(1)
                .roles(["string"])
                .statuses([InviteListStatus::Accepted]),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .invites()
        .delete(InviteDeleteParams::new("invite_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_invite_id() {
    let client = test_client();
    let result = client.organization().invites().delete("").await;
    assert_refuses_empty("invite_id", result);
}
