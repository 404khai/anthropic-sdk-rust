// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::api_keys::{
    ApiKeyDeleteParams, ApiKeyListParams, ApiKeyListStatus, ApiKeyRetrieveParams, ApiKeyType,
    ApiKeyUpdateParams, ApiKeyUpdateStatus,
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .api_keys()
        .retrieve(ApiKeyRetrieveParams::new("api_key_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_api_key_id() {
    let client = test_client();
    let result = client.organization().api_keys().retrieve("").await;
    assert_refuses_empty("api_key_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .api_keys()
        .update(ApiKeyUpdateParams::new("api_key_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .api_keys()
        .update(
            ApiKeyUpdateParams::new("api_key_id")
                .name("x")
                .status(ApiKeyUpdateStatus::Active),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_api_key_id() {
    let client = test_client();
    let result = client.organization().api_keys().update("").await;
    assert_refuses_empty("api_key_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .api_keys()
        .list(ApiKeyListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .api_keys()
        .list(
            ApiKeyListParams::new()
                .after_id("after_id")
                .before_id("before_id")
                .created_by_user_id("created_by_user_id")
                .key_types([ApiKeyType::User])
                .limit(1)
                .principal_ids(["string"])
                .status(ApiKeyListStatus::Active)
                .workspace_id("workspace_id"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .api_keys()
        .delete(ApiKeyDeleteParams::new("api_key_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_api_key_id() {
    let client = test_client();
    let result = client.organization().api_keys().delete("").await;
    assert_refuses_empty("api_key_id", result);
}
