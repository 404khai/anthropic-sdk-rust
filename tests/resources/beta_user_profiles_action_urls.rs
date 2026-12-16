// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    user_profiles::action_urls::{ActionUrlCreateParams, BetaUserProfileAction},
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .action_urls()
        .create(
            ActionUrlCreateParams::builder()
                .user_profile_id("uprof_011CZkZCu8hGbp5mYRQgUmz9")
                .action(BetaUserProfileAction::enroll_end_user())
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .action_urls()
        .create(
            ActionUrlCreateParams::builder()
                .user_profile_id("uprof_011CZkZCu8hGbp5mYRQgUmz9")
                .action(BetaUserProfileAction::enroll_end_user())
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_rejects_empty_user_profile_id() {
    let client = test_client();
    let result = client
        .beta()
        .user_profiles()
        .action_urls()
        .create(
            ActionUrlCreateParams::builder()
                .user_profile_id("")
                .action(BetaUserProfileAction::enroll_end_user())
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("user_profile_id", result);
}
