// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::organization::external_keys::{
    BetaAwsExternalKeyConfig, ExternalKeyCreateParams, ExternalKeyCreateProviderConfig,
    ExternalKeyDeleteParams, ExternalKeyListParams, ExternalKeyRetrieveParams,
    ExternalKeyUpdateParams, ExternalKeyValidateParams,
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .external_keys()
        .create(ExternalKeyCreateParams::new(
            ExternalKeyCreateProviderConfig::aws(
                "arn:aws:kms:us-east-1:111122223333:key/abcd1234-5678-90ab-cdef-000011112222",
            ),
        ))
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
        .external_keys()
        .create(
            ExternalKeyCreateParams::new(
                BetaAwsExternalKeyConfig::new(
                    "arn:aws:kms:us-east-1:111122223333:key/abcd1234-5678-90ab-cdef-000011112222",
                )
                .region("us-east-1")
                .role_arn("arn:aws:iam::111122223333:role/anthropic-cmek"),
            )
            .display_name("x")
            .geo("us")
            .user_profile_id("uprof_01SDCCSbTxrXDpWc1phhtcfK"),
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
        .external_keys()
        .retrieve(ExternalKeyRetrieveParams::new("external_key_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_external_key_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .external_keys()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("external_key_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .external_keys()
        .update(ExternalKeyUpdateParams::new("external_key_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client.beta().organization().external_keys().update(
        ExternalKeyUpdateParams::new("external_key_id")
            .display_name("x")
            .geo("us")
            .provider_config(
                BetaAwsExternalKeyConfig::new(
                    "arn:aws:kms:us-east-1:111122223333:key/abcd1234-5678-90ab-cdef-000011112222",
                )
                    .region("us-east-1")
                    .role_arn("arn:aws:iam::111122223333:role/anthropic-cmek"),
            ),
    ).options(route(&[("beta", "true")])).await.unwrap();
}

#[tokio::test]
async fn update_rejects_empty_external_key_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .external_keys()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("external_key_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .external_keys()
        .list(ExternalKeyListParams::new())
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
        .external_keys()
        .list(ExternalKeyListParams::new().limit(1).page("page"))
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
        .external_keys()
        .delete(ExternalKeyDeleteParams::new("external_key_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_external_key_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .external_keys()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("external_key_id", result);
}

#[tokio::test]
async fn validate() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .external_keys()
        .validate(ExternalKeyValidateParams::new("external_key_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn validate_rejects_empty_external_key_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .external_keys()
        .validate("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("external_key_id", result);
}
