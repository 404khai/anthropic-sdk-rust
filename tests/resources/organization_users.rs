// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::users::{
    UserListParams, UserRemoveParams, UserRetrieveParams, UserUpdateParams, UserUpdateRole,
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .users()
        .retrieve(UserRetrieveParams::new("user_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_user_id() {
    let client = test_client();
    let result = client.organization().users().retrieve("").await;
    assert_refuses_empty("user_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .users()
        .update(
            UserUpdateParams::builder()
                .user_id("user_id")
                .role(UserUpdateRole::User)
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_user_id() {
    let client = test_client();
    let result = client
        .organization()
        .users()
        .update(
            UserUpdateParams::builder()
                .user_id("")
                .role(UserUpdateRole::User)
                .build(),
        )
        .await;
    assert_refuses_empty("user_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .users()
        .list(UserListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .users()
        .list(
            UserListParams::new()
                .after_id("after_id")
                .before_id("before_id")
                .email("dev@stainless.com")
                .limit(1)
                .roles(["string"]),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn remove() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .users()
        .remove(UserRemoveParams::new("user_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn remove_rejects_empty_user_id() {
    let client = test_client();
    let result = client.organization().users().remove("").await;
    assert_refuses_empty("user_id", result);
}
