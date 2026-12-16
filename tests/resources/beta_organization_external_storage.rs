// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::external_storage::{
        BetaAwsExternalStorageConfigParam, ExternalStorageActivateParams,
        ExternalStorageCreateParams, ExternalStorageDeleteParams, ExternalStorageListParams,
        ExternalStorageRetrieveParams, ExternalStorageUpdateParams,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .external_storage()
        .create(ExternalStorageCreateParams::new(
            BetaAwsExternalStorageConfigParam::builder()
                .account_id("111122223333")
                .bucket_name("acme-safety-retention")
                .region("us-east-1")
                .build(),
        ))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .external_storage()
            .create(ExternalStorageCreateParams::new(
                BetaAwsExternalStorageConfigParam::builder()
                    .account_id("111122223333")
                    .bucket_name("acme-safety-retention")
                    .region("us-east-1")
                    .build(),
            ))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "efs-2026-10-01");
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .external_storage()
        .create(
            ExternalStorageCreateParams::new(
                BetaAwsExternalStorageConfigParam::builder()
                    .account_id("111122223333")
                    .bucket_name("acme-safety-retention")
                    .region("us-east-1")
                    .build(),
            )
            .display_name("x")
            .user_profile_id("uprof_01SDCCSbTxrXDpWc1phhtcfK")
            .betas([AnthropicBeta::ComputerUse2024_10_22]),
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
        .external_storage()
        .retrieve(ExternalStorageRetrieveParams::new("external_storage_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .external_storage()
            .retrieve(ExternalStorageRetrieveParams::new("external_storage_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "efs-2026-10-01");
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .external_storage()
        .retrieve(
            ExternalStorageRetrieveParams::new("external_storage_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_external_storage_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .external_storage()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("external_storage_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .external_storage()
        .update(
            ExternalStorageUpdateParams::builder()
                .external_storage_id("external_storage_id")
                .display_name("x")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .external_storage()
            .update(
                ExternalStorageUpdateParams::builder()
                    .external_storage_id("external_storage_id")
                    .display_name("x")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "efs-2026-10-01");
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .external_storage()
        .update(
            ExternalStorageUpdateParams::builder()
                .external_storage_id("external_storage_id")
                .display_name("x")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_external_storage_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .external_storage()
        .update(
            ExternalStorageUpdateParams::builder()
                .external_storage_id("")
                .display_name("x")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("external_storage_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .external_storage()
        .list(ExternalStorageListParams::new())
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .external_storage()
            .list(ExternalStorageListParams::new())
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "efs-2026-10-01");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .external_storage()
        .list(
            ExternalStorageListParams::new()
                .limit(1)
                .page("page")
                .user_profile_ids(["string"])
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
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
        .external_storage()
        .delete(ExternalStorageDeleteParams::new("external_storage_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .external_storage()
            .delete(ExternalStorageDeleteParams::new("external_storage_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "efs-2026-10-01");
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .external_storage()
        .delete(
            ExternalStorageDeleteParams::new("external_storage_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_external_storage_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .external_storage()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("external_storage_id", result);
}

#[tokio::test]
async fn activate() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .external_storage()
        .activate(ExternalStorageActivateParams::new("external_storage_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn activate_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .external_storage()
            .activate(ExternalStorageActivateParams::new("external_storage_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "efs-2026-10-01");
}

#[tokio::test]
async fn activate_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .external_storage()
        .activate(
            ExternalStorageActivateParams::new("external_storage_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn activate_rejects_empty_external_storage_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .external_storage()
        .activate("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("external_storage_id", result);
}
