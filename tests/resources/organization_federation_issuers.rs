// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::federation::issuers::{
    IssuerArchiveParams, IssuerCreateParams, IssuerListParams, IssuerRetrieveParams,
    IssuerUpdateParams, JwksDiscovery,
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .federation()
        .issuers()
        .create(
            IssuerCreateParams::builder()
                .issuer_url("https://token.actions.githubusercontent.com")
                .name("github-actions")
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
        .federation()
        .issuers()
        .create(
            IssuerCreateParams::builder()
                .issuer_url("https://token.actions.githubusercontent.com")
                .name("github-actions")
                .check_jti(true)
                .jwks(
                    JwksDiscovery::new()
                        .ca_cert_pem("ca_cert_pem")
                        .discovery_base("discovery_base"),
                )
                .max_jwt_lifetime_seconds(1)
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
        .federation()
        .issuers()
        .retrieve(IssuerRetrieveParams::new("federation_issuer_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_federation_issuer_id() {
    let client = test_client();
    let result = client
        .organization()
        .federation()
        .issuers()
        .retrieve("")
        .await;
    assert_refuses_empty("federation_issuer_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .federation()
        .issuers()
        .update(IssuerUpdateParams::new("federation_issuer_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .federation()
        .issuers()
        .update(
            IssuerUpdateParams::new("federation_issuer_id")
                .check_jti(true)
                .issuer_url("x")
                .jwks(
                    JwksDiscovery::new()
                        .ca_cert_pem("ca_cert_pem")
                        .discovery_base("discovery_base"),
                )
                .jwks_polling_disabled(true)
                .max_jwt_lifetime_seconds(1)
                .name("x"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_federation_issuer_id() {
    let client = test_client();
    let result = client
        .organization()
        .federation()
        .issuers()
        .update("")
        .await;
    assert_refuses_empty("federation_issuer_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .federation()
        .issuers()
        .list(IssuerListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .federation()
        .issuers()
        .list(
            IssuerListParams::new()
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
        .federation()
        .issuers()
        .archive(IssuerArchiveParams::new("federation_issuer_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_federation_issuer_id() {
    let client = test_client();
    let result = client
        .organization()
        .federation()
        .issuers()
        .archive("")
        .await;
    assert_refuses_empty("federation_issuer_id", result);
}
