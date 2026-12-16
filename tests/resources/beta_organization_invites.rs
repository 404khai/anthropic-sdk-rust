// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::organization::invites::{
    InviteCreateParams, InviteCreateRole, InviteDeleteParams, InviteListParams, InviteListStatus,
    InviteRetrieveParams,
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .invites()
        .create(
            InviteCreateParams::builder()
                .email("user@example.com")
                .role(InviteCreateRole::User)
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .invites()
        .create(
            InviteCreateParams::builder()
                .email("user@example.com")
                .role(InviteCreateRole::User)
                .rbac_group_ids(["string"])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .invites()
        .retrieve(InviteRetrieveParams::new("invite_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_invite_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .invites()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("invite_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .invites()
        .list(InviteListParams::new())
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
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .invites()
        .delete(InviteDeleteParams::new("invite_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_invite_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .invites()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("invite_id", result);
}
