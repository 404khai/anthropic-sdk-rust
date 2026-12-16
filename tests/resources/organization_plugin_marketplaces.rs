// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::{
    plugin_marketplaces::{
        PluginMarketplaceListParams, PluginMarketplaceRetrieveParams, PluginMarketplaceSource,
        PluginMarketplaceUpdateParams, PluginMarketplaceValidateArchiveParams,
        PluginMarketplaceValidateRepositoryParams,
    },
    plugins::{PluginInstallationPreference, PluginOwnerType},
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugin_marketplaces()
        .retrieve(PluginMarketplaceRetrieveParams::new("marketplace_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugin_marketplaces()
        .retrieve(
            PluginMarketplaceRetrieveParams::new("marketplace_id")
                .organization_id("organization_id"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_marketplace_id() {
    let client = test_client();
    let result = client
        .organization()
        .plugin_marketplaces()
        .retrieve("")
        .await;
    assert_refuses_empty("marketplace_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugin_marketplaces()
        .update(
            PluginMarketplaceUpdateParams::builder()
                .marketplace_id("marketplace_id")
                .default_installation_preference(PluginInstallationPreference::Available)
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_marketplace_id() {
    let client = test_client();
    let result = client
        .organization()
        .plugin_marketplaces()
        .update(
            PluginMarketplaceUpdateParams::builder()
                .marketplace_id("")
                .default_installation_preference(PluginInstallationPreference::Available)
                .build(),
        )
        .await;
    assert_refuses_empty("marketplace_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugin_marketplaces()
        .list(PluginMarketplaceListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugin_marketplaces()
        .list(
            PluginMarketplaceListParams::new()
                .limit(1)
                .organization_id("organization_id")
                .owner_type(PluginOwnerType::Organization)
                .page("page")
                .source(PluginMarketplaceSource::Directory),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn validate_archive() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugin_marketplaces()
        .validate_archive(PluginMarketplaceValidateArchiveParams::new(
            anthropic::Upload::from_bytes("Example data", "file.txt"),
        ))
        .await
        .unwrap();
}

#[tokio::test]
async fn validate_repository() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugin_marketplaces()
        .validate_repository(PluginMarketplaceValidateRepositoryParams::new(
            "https://github.com/example-org/example-marketplace",
        ))
        .await
        .unwrap();
}

#[tokio::test]
async fn validate_repository_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .plugin_marketplaces()
        .validate_repository(
            PluginMarketplaceValidateRepositoryParams::new(
                "https://github.com/example-org/example-marketplace",
            )
            .git_ref("main"),
        )
        .await
        .unwrap();
}
