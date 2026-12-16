// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::service_accounts::{
    ServiceAccountArchiveParams, ServiceAccountCreateOrganizationRole, ServiceAccountCreateParams,
    ServiceAccountListParams, ServiceAccountRetrieveParams, ServiceAccountUpdateOrganizationRole,
    ServiceAccountUpdateParams,
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .service_accounts()
        .create(ServiceAccountCreateParams::new("ci-deploy-bot"))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .service_accounts()
        .create(
            ServiceAccountCreateParams::new("ci-deploy-bot")
                .description("description")
                .organization_role(ServiceAccountCreateOrganizationRole::Admin),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .service_accounts()
        .retrieve(ServiceAccountRetrieveParams::new("service_account_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_service_account_id() {
    let client = test_client();
    let result = client.organization().service_accounts().retrieve("").await;
    assert_refuses_empty("service_account_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .service_accounts()
        .update(ServiceAccountUpdateParams::new("service_account_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .service_accounts()
        .update(
            ServiceAccountUpdateParams::new("service_account_id")
                .description("description")
                .organization_role(ServiceAccountUpdateOrganizationRole::Admin),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_service_account_id() {
    let client = test_client();
    let result = client.organization().service_accounts().update("").await;
    assert_refuses_empty("service_account_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .service_accounts()
        .list(ServiceAccountListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .service_accounts()
        .list(
            ServiceAccountListParams::new()
                .include_archived(true)
                .limit(1)
                .page("page"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .service_accounts()
        .archive(ServiceAccountArchiveParams::new("service_account_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_service_account_id() {
    let client = test_client();
    let result = client.organization().service_accounts().archive("").await;
    assert_refuses_empty("service_account_id", result);
}
