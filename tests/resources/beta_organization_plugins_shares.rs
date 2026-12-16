// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::plugins::shares::{ShareListParams, ShareListTargetType},
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .shares()
        .list(ShareListParams::new("plugin_id"))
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
        .plugins()
        .shares()
        .list(
            ShareListParams::new("plugin_id")
                .limit(1)
                .organization_id("organization_id")
                .page("page")
                .target_type(ShareListTargetType::Organization)
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_plugin_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .plugins()
        .shares()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("plugin_id", result);
}
