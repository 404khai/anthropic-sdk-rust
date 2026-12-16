// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::organization::plugins::{
        PluginCreateParams, PluginDeleteParams, PluginListParams, PluginOwnerType,
        PluginRetrieveParams, PluginUpdateParams,
    },
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugins()
        .create(PluginCreateParams::new([anthropic::Upload::from_bytes(
            "Example data",
            "file.txt",
        )]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugins()
        .create(
            PluginCreateParams::new([anthropic::Upload::from_bytes("Example data", "file.txt")])
                .marketplace_id("marketplace_id")
                .release_notes("release_notes"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugins()
        .retrieve(PluginRetrieveParams::new("plugin_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugins()
        .retrieve(PluginRetrieveParams::new("plugin_id").organization_id("organization_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_plugin_id() {
    let client = test_client();
    let result = client.organization().plugins().retrieve("").await;
    assert_refuses_empty("plugin_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugins()
        .update(
            PluginUpdateParams::builder()
                .plugin_id("plugin_id")
                .served_version_id("pluginver_01KaZmQpRsTuVwXyZ2b4c6d8")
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
        .update(
            PluginUpdateParams::builder()
                .plugin_id("")
                .served_version_id("pluginver_01KaZmQpRsTuVwXyZ2b4c6d8")
                .build(),
        )
        .await;
    assert_refuses_empty("plugin_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugins()
        .list(PluginListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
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
                .owner_type(PluginOwnerType::Organization)
                .owner_user_id("owner_user_id")
                .page("page"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugins()
        .delete(PluginDeleteParams::new("plugin_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_plugin_id() {
    let client = test_client();
    let result = client.organization().plugins().delete("").await;
    assert_refuses_empty("plugin_id", result);
}
