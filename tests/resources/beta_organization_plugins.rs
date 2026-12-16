// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta,
        organization::plugins::{
            BetaPluginOwnerType, PluginCreateParams, PluginDeleteParams, PluginListParams,
            PluginRetrieveParams, PluginUpdateParams,
        },
    },
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .create(PluginCreateParams::new([anthropic::Upload::from_bytes(
            "Example data",
            "file.txt",
        )]))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .create(
            PluginCreateParams::new([anthropic::Upload::from_bytes("Example data", "file.txt")])
                .marketplace_id("marketplace_id")
                .release_notes("release_notes")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .retrieve(PluginRetrieveParams::new("plugin_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .retrieve(
            PluginRetrieveParams::new("plugin_id")
                .organization_id("organization_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_plugin_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .plugins()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("plugin_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .update(
            PluginUpdateParams::builder()
                .plugin_id("plugin_id")
                .served_version_id("pluginver_01KaZmQpRsTuVwXyZ2b4c6d8")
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
        .update(
            PluginUpdateParams::builder()
                .plugin_id("plugin_id")
                .served_version_id("pluginver_01KaZmQpRsTuVwXyZ2b4c6d8")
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
        .update(
            PluginUpdateParams::builder()
                .plugin_id("")
                .served_version_id("pluginver_01KaZmQpRsTuVwXyZ2b4c6d8")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("plugin_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .list(PluginListParams::new())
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
        .list(
            PluginListParams::new()
                .created_at_gt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_gte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .limit(1)
                .marketplace_id("marketplace_id")
                .organization_id("organization_id")
                .owner_type(BetaPluginOwnerType::Organization)
                .owner_user_id("owner_user_id")
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .delete(PluginDeleteParams::new("plugin_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .delete(PluginDeleteParams::new("plugin_id").betas([AnthropicBeta::ComputerUse2024_10_22]))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_plugin_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .plugins()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("plugin_id", result);
}
