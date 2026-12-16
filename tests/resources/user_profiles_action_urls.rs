// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::user_profiles::action_urls::{ActionUrlCreateParams, UserProfileAction};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .user_profiles()
        .action_urls()
        .create(
            ActionUrlCreateParams::builder()
                .user_profile_id("uprof_011CZkZCu8hGbp5mYRQgUmz9")
                .action(UserProfileAction::enroll_end_user())
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .user_profiles()
        .action_urls()
        .create(
            ActionUrlCreateParams::builder()
                .user_profile_id("uprof_011CZkZCu8hGbp5mYRQgUmz9")
                .action(UserProfileAction::enroll_end_user())
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn create_rejects_empty_user_profile_id() {
    let client = test_client();
    let result = client
        .user_profiles()
        .action_urls()
        .create(
            ActionUrlCreateParams::builder()
                .user_profile_id("")
                .action(UserProfileAction::enroll_end_user())
                .build(),
        )
        .await;
    assert_refuses_empty("user_profile_id", result);
}
