// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::providers::google::projects::data_controls::{
        BetaGoogleManagedProjectCmekControlParams, BetaGoogleManagedProjectStorageControlParams,
        DataControlRetrieveParams, DataControlUpdateParams,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .providers()
        .google()
        .projects()
        .data_controls()
        .retrieve(DataControlRetrieveParams::new("123456789012"))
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
            .providers()
            .google()
            .projects()
            .data_controls()
            .retrieve(DataControlRetrieveParams::new("123456789012"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "google-managed-data-controls-2026-09-01"
    );
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .providers()
        .google()
        .projects()
        .data_controls()
        .retrieve(
            DataControlRetrieveParams::new("123456789012")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_project_number() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .providers()
        .google()
        .projects()
        .data_controls()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("project_number", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .providers()
        .google()
        .projects()
        .data_controls()
        .update(DataControlUpdateParams::new("123456789012"))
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
            .providers()
            .google()
            .projects()
            .data_controls()
            .update(DataControlUpdateParams::new("123456789012"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "google-managed-data-controls-2026-09-01"
    );
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .providers()
        .google()
        .projects()
        .data_controls()
        .update(
            DataControlUpdateParams::new("123456789012")
                .cmek(BetaGoogleManagedProjectCmekControlParams::disabled())
                .storage(BetaGoogleManagedProjectStorageControlParams::disabled())
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_project_number() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .providers()
        .google()
        .projects()
        .data_controls()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("project_number", result);
}
