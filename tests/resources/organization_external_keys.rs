// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::external_keys::{
    AwsExternalKeyConfig, ExternalKeyCreateParams, ExternalKeyCreateProviderConfig,
    ExternalKeyDeleteParams, ExternalKeyListParams, ExternalKeyRetrieveParams,
    ExternalKeyUpdateParams, ExternalKeyValidateParams,
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .external_keys()
        .create(ExternalKeyCreateParams::new(
            ExternalKeyCreateProviderConfig::aws(
                "arn:aws:kms:us-east-1:111122223333:key/abcd1234-5678-90ab-cdef-000011112222",
            ),
        ))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .external_keys()
        .create(
            ExternalKeyCreateParams::new(
                AwsExternalKeyConfig::new(
                    "arn:aws:kms:us-east-1:111122223333:key/abcd1234-5678-90ab-cdef-000011112222",
                )
                .region("us-east-1"),
            )
            .display_name("x")
            .geo("us")
            .user_profile_id("uprof_01SDCCSbTxrXDpWc1phhtcfK"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .external_keys()
        .retrieve(ExternalKeyRetrieveParams::new("external_key_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_external_key_id() {
    let client = test_client();
    let result = client.organization().external_keys().retrieve("").await;
    assert_refuses_empty("external_key_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .external_keys()
        .update(ExternalKeyUpdateParams::new("external_key_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client.organization().external_keys().update(
        ExternalKeyUpdateParams::new("external_key_id")
            .display_name("x")
            .geo("us")
            .provider_config(
                AwsExternalKeyConfig::new(
                    "arn:aws:kms:us-east-1:111122223333:key/abcd1234-5678-90ab-cdef-000011112222",
                )
                    .region("us-east-1"),
            ),
    ).await.unwrap();
}

#[tokio::test]
async fn update_rejects_empty_external_key_id() {
    let client = test_client();
    let result = client.organization().external_keys().update("").await;
    assert_refuses_empty("external_key_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .external_keys()
        .list(ExternalKeyListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .external_keys()
        .list(ExternalKeyListParams::new().limit(1).page("page"))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .external_keys()
        .delete(ExternalKeyDeleteParams::new("external_key_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_external_key_id() {
    let client = test_client();
    let result = client.organization().external_keys().delete("").await;
    assert_refuses_empty("external_key_id", result);
}

#[tokio::test]
async fn validate() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .external_keys()
        .validate(ExternalKeyValidateParams::new("external_key_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn validate_rejects_empty_external_key_id() {
    let client = test_client();
    let result = client.organization().external_keys().validate("").await;
    assert_refuses_empty("external_key_id", result);
}
