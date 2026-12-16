// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::users::{
        UserListParams, UserRemoveParams, UserRetrieveParams, UserSignOutParams, UserUpdateParams,
        UserUpdateRole,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .users()
        .retrieve(UserRetrieveParams::new("user_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_user_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .users()
        .retrieve("")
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
        .users()
        .update(
            UserUpdateParams::builder()
                .user_id("user_id")
                .role(UserUpdateRole::User)
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_user_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .users()
        .update(
            UserUpdateParams::builder()
                .user_id("")
                .role(UserUpdateRole::User)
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
        .users()
        .list(UserListParams::new())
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
        .users()
        .list(
            UserListParams::new()
                .after_id("after_id")
                .before_id("before_id")
                .email("dev@stainless.com")
                .limit(1)
                .roles(["string"]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn remove() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .users()
        .remove(UserRemoveParams::new("user_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn remove_rejects_empty_user_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .users()
        .remove("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("user_id", result);
}

#[tokio::test]
async fn sign_out() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .users()
        .sign_out(UserSignOutParams::new("user_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn sign_out_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .users()
            .sign_out(UserSignOutParams::new("user_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "admin-user-sign-out-2026-10-08");
}

#[tokio::test]
async fn sign_out_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .users()
        .sign_out(UserSignOutParams::new("user_id").betas([AnthropicBeta::ComputerUse2024_10_22]))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn sign_out_rejects_empty_user_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .users()
        .sign_out("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("user_id", result);
}
