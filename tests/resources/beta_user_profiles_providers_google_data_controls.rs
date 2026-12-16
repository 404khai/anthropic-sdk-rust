// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    user_profiles::providers::google::data_controls::{
        BetaGoogleManagedCmekEnabledParams, BetaGoogleManagedStorageControlParams,
        DataControlRetrieveParams, DataControlUpdateParams,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .providers()
        .google()
        .data_controls()
        .retrieve(DataControlRetrieveParams::new(
            "uprof_011CZkZCu8hGbp5mYRQgUmz9",
        ))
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
            .user_profiles()
            .providers()
            .google()
            .data_controls()
            .retrieve(DataControlRetrieveParams::new(
                "uprof_011CZkZCu8hGbp5mYRQgUmz9",
            ))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "user-profiles-2026-09-04,google-managed-data-controls-2026-09-01"
    );
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .providers()
        .google()
        .data_controls()
        .retrieve(
            DataControlRetrieveParams::new("uprof_011CZkZCu8hGbp5mYRQgUmz9")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_user_profile_id() {
    let client = test_client();
    let result = client
        .beta()
        .user_profiles()
        .providers()
        .google()
        .data_controls()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("user_profile_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .providers()
        .google()
        .data_controls()
        .update(DataControlUpdateParams::new(
            "uprof_011CZkZCu8hGbp5mYRQgUmz9",
        ))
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
            .user_profiles()
            .providers()
            .google()
            .data_controls()
            .update(DataControlUpdateParams::new(
                "uprof_011CZkZCu8hGbp5mYRQgUmz9",
            ))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "user-profiles-2026-09-04,google-managed-data-controls-2026-09-01"
    );
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .providers()
        .google()
        .data_controls()
        .update(
            DataControlUpdateParams::new("uprof_011CZkZCu8hGbp5mYRQgUmz9")
                .cmek(
                    BetaGoogleManagedCmekEnabledParams::new().external_key_ids([(
                        "us".to_string(),
                        Some("ekey_01SDCCSbTxrXDpWc1phhtcfK".to_string()),
                    )]),
                )
                .storage(BetaGoogleManagedStorageControlParams::disabled())
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_user_profile_id() {
    let client = test_client();
    let result = client
        .beta()
        .user_profiles()
        .providers()
        .google()
        .data_controls()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("user_profile_id", result);
}
