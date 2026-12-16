// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::plugins::{
    PluginInstallationPreference,
    installation_settings::{
        InstallationSettingListParams, InstallationSettingListTargetType,
        InstallationSettingRemoveParams, InstallationSettingUpdateParams,
    },
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugins()
        .installation_settings()
        .update(
            InstallationSettingUpdateParams::builder()
                .plugin_id("plugin_id")
                .target("target")
                .installation_preference(PluginInstallationPreference::Required)
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_plugin_id() {
    let client = test_client();
    let result = client
        .organization()
        .plugins()
        .installation_settings()
        .update(
            InstallationSettingUpdateParams::builder()
                .plugin_id("")
                .target("target")
                .installation_preference(PluginInstallationPreference::Required)
                .build(),
        )
        .await;
    assert_refuses_empty("plugin_id", result);
}

#[tokio::test]
async fn update_rejects_empty_target() {
    let client = test_client();
    let result = client
        .organization()
        .plugins()
        .installation_settings()
        .update(
            InstallationSettingUpdateParams::builder()
                .plugin_id("plugin_id")
                .target("")
                .installation_preference(PluginInstallationPreference::Required)
                .build(),
        )
        .await;
    assert_refuses_empty("target", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugins()
        .installation_settings()
        .list(InstallationSettingListParams::new("plugin_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugins()
        .installation_settings()
        .list(
            InstallationSettingListParams::new("plugin_id")
                .limit(1)
                .organization_id("organization_id")
                .page("page")
                .target_type(InstallationSettingListTargetType::Organization),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_plugin_id() {
    let client = test_client();
    let result = client
        .organization()
        .plugins()
        .installation_settings()
        .list("")
        .await;
    assert_refuses_empty("plugin_id", result);
}

#[tokio::test]
async fn remove() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugins()
        .installation_settings()
        .remove(
            InstallationSettingRemoveParams::builder()
                .plugin_id("plugin_id")
                .target("target")
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn remove_rejects_empty_plugin_id() {
    let client = test_client();
    let result = client
        .organization()
        .plugins()
        .installation_settings()
        .remove(
            InstallationSettingRemoveParams::builder()
                .plugin_id("")
                .target("target")
                .build(),
        )
        .await;
    assert_refuses_empty("plugin_id", result);
}

#[tokio::test]
async fn remove_rejects_empty_target() {
    let client = test_client();
    let result = client
        .organization()
        .plugins()
        .installation_settings()
        .remove(
            InstallationSettingRemoveParams::builder()
                .plugin_id("plugin_id")
                .target("")
                .build(),
        )
        .await;
    assert_refuses_empty("target", result);
}
