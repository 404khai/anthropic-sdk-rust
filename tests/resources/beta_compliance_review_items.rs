// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{AnthropicBeta, compliance::review::items::ItemRetrieveParams};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .compliance()
        .review()
        .items()
        .retrieve(ItemRetrieveParams::new("item_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .compliance()
        .review()
        .items()
        .retrieve(
            ItemRetrieveParams::new("item_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .user_profile_id("anthropic-user-profile-id"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_item_id() {
    let client = test_client();
    let result = client
        .beta()
        .compliance()
        .review()
        .items()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("item_id", result);
}
