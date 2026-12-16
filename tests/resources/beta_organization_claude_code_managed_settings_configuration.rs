// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::claude_code::managed_settings::configuration::{
        BetaClaudeCodeManagedSettingsModeParam, ConfigurationRetrieveParams,
        ConfigurationUpdateParams,
    },
};

use crate::support::{headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_code()
        .managed_settings()
        .configuration()
        .retrieve(ConfigurationRetrieveParams::new())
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
            .claude_code()
            .managed_settings()
            .configuration()
            .retrieve(ConfigurationRetrieveParams::new())
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "ce-claude-code-managed-settings-2026-10-06"
    );
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_code()
        .managed_settings()
        .configuration()
        .retrieve(ConfigurationRetrieveParams::new().betas([AnthropicBeta::ComputerUse2024_10_22]))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_code()
        .managed_settings()
        .configuration()
        .update(ConfigurationUpdateParams::new())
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
            .claude_code()
            .managed_settings()
            .configuration()
            .update(ConfigurationUpdateParams::new())
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "ce-claude-code-managed-settings-2026-10-06"
    );
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_code()
        .managed_settings()
        .configuration()
        .update(
            ConfigurationUpdateParams::new()
                .mode(BetaClaudeCodeManagedSettingsModeParam::organization())
                .rbac_group_order(["string"])
                .rbac_group_order_version("rbac_group_order_version")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}
