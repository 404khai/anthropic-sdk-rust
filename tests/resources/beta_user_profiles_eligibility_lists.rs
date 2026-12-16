// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    user_profiles::eligibility_lists::{
        EligibilityListDownloadParams, EligibilityListListParams, EligibilityListRetrieveParams,
    },
};

use crate::support::{
    assert_has_bytes, assert_refuses_empty, headers_of, mock_client, route, test_client,
};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .eligibility_lists()
        .retrieve(EligibilityListRetrieveParams::new(
            "elst_011CZkZEw1jJdr7oATSiWoB2",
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
            .eligibility_lists()
            .retrieve(EligibilityListRetrieveParams::new(
                "elst_011CZkZEw1jJdr7oATSiWoB2",
            ))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "platform-efs-attestation-2026-11-05"
    );
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .eligibility_lists()
        .retrieve(
            EligibilityListRetrieveParams::new("elst_011CZkZEw1jJdr7oATSiWoB2")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_eligibility_list_id() {
    let client = test_client();
    let result = client
        .beta()
        .user_profiles()
        .eligibility_lists()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("eligibility_list_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .eligibility_lists()
        .list(EligibilityListListParams::new("policy"))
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
            .user_profiles()
            .eligibility_lists()
            .list(EligibilityListListParams::new("policy"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "platform-efs-attestation-2026-11-05"
    );
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .eligibility_lists()
        .list(
            EligibilityListListParams::new("policy")
                .limit(0)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn download() {
    let Some(client) = mock_client() else { return };
    let reply = client
        .beta()
        .user_profiles()
        .eligibility_lists()
        .download(EligibilityListDownloadParams::new(
            "elst_011CZkZEw1jJdr7oATSiWoB2",
        ))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
    assert_has_bytes(reply).await;
}

#[tokio::test]
async fn download_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .user_profiles()
            .eligibility_lists()
            .download(EligibilityListDownloadParams::new(
                "elst_011CZkZEw1jJdr7oATSiWoB2",
            ))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "platform-efs-attestation-2026-11-05"
    );
}

#[tokio::test]
async fn download_with_all_params() {
    let Some(client) = mock_client() else { return };
    let reply = client
        .beta()
        .user_profiles()
        .eligibility_lists()
        .download(
            EligibilityListDownloadParams::new("elst_011CZkZEw1jJdr7oATSiWoB2")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
    assert_has_bytes(reply).await;
}

#[tokio::test]
async fn download_rejects_empty_eligibility_list_id() {
    let client = test_client();
    let result = client
        .beta()
        .user_profiles()
        .eligibility_lists()
        .download("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("eligibility_list_id", result);
}
