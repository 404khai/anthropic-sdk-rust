// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::service_accounts::{
        ServiceAccountArchiveParams, ServiceAccountCreateOrganizationRole,
        ServiceAccountCreateParams, ServiceAccountListParams, ServiceAccountRetrieveParams,
        ServiceAccountUpdateOrganizationRole, ServiceAccountUpdateParams,
    },
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .service_accounts()
        .create(ServiceAccountCreateParams::new("ci-deploy-bot"))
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
        .service_accounts()
        .create(
            ServiceAccountCreateParams::new("ci-deploy-bot")
                .description("description")
                .organization_role(ServiceAccountCreateOrganizationRole::Admin)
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
        .service_accounts()
        .retrieve(ServiceAccountRetrieveParams::new("service_account_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .service_accounts()
        .retrieve(
            ServiceAccountRetrieveParams::new("service_account_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_service_account_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .service_accounts()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("service_account_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .service_accounts()
        .update(ServiceAccountUpdateParams::new("service_account_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .service_accounts()
        .update(
            ServiceAccountUpdateParams::new("service_account_id")
                .description("description")
                .organization_role(ServiceAccountUpdateOrganizationRole::Admin)
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_service_account_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .service_accounts()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("service_account_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .service_accounts()
        .list(ServiceAccountListParams::new())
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
        .service_accounts()
        .list(
            ServiceAccountListParams::new()
                .include_archived(true)
                .limit(1)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .service_accounts()
        .archive(ServiceAccountArchiveParams::new("service_account_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .service_accounts()
        .archive(
            ServiceAccountArchiveParams::new("service_account_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_service_account_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .service_accounts()
        .archive("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("service_account_id", result);
}
