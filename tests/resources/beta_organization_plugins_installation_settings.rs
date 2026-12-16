// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::plugins::{
        BetaPluginInstallationPreference,
        installation_settings::{
            InstallationSettingListParams, InstallationSettingListTargetType,
            InstallationSettingRemoveParams, InstallationSettingUpdateParams,
        },
    },
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .installation_settings()
        .update(
            InstallationSettingUpdateParams::builder()
                .plugin_id("plugin_id")
                .target("target")
                .installation_preference(BetaPluginInstallationPreference::Required)
                .build(),
        )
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
        .plugins()
        .installation_settings()
        .update(
            InstallationSettingUpdateParams::builder()
                .plugin_id("plugin_id")
                .target("target")
                .installation_preference(BetaPluginInstallationPreference::Required)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_plugin_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .plugins()
        .installation_settings()
        .update(
            InstallationSettingUpdateParams::builder()
                .plugin_id("")
                .target("target")
                .installation_preference(BetaPluginInstallationPreference::Required)
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("plugin_id", result);
}

#[tokio::test]
async fn update_rejects_empty_target() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .plugins()
        .installation_settings()
        .update(
            InstallationSettingUpdateParams::builder()
                .plugin_id("plugin_id")
                .target("")
                .installation_preference(BetaPluginInstallationPreference::Required)
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("target", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .installation_settings()
        .list(InstallationSettingListParams::new("plugin_id"))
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
        .installation_settings()
        .list(
            InstallationSettingListParams::new("plugin_id")
                .limit(1)
                .organization_id("organization_id")
                .page("page")
                .target_type(InstallationSettingListTargetType::Organization)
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
        .installation_settings()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("plugin_id", result);
}

#[tokio::test]
async fn remove() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .installation_settings()
        .remove(
            InstallationSettingRemoveParams::builder()
                .plugin_id("plugin_id")
                .target("target")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn remove_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .installation_settings()
        .remove(
            InstallationSettingRemoveParams::builder()
                .plugin_id("plugin_id")
                .target("target")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn remove_rejects_empty_plugin_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .plugins()
        .installation_settings()
        .remove(
            InstallationSettingRemoveParams::builder()
                .plugin_id("")
                .target("target")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("plugin_id", result);
}

#[tokio::test]
async fn remove_rejects_empty_target() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .plugins()
        .installation_settings()
        .remove(
            InstallationSettingRemoveParams::builder()
                .plugin_id("plugin_id")
                .target("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("target", result);
}
