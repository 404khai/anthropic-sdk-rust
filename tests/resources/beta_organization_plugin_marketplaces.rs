// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::{
        plugin_marketplaces::{
            BetaPluginMarketplaceSource, PluginMarketplaceListParams,
            PluginMarketplaceRetrieveParams, PluginMarketplaceUpdateParams,
            PluginMarketplaceValidateArchiveParams, PluginMarketplaceValidateRepositoryParams,
        },
        plugins::{BetaPluginInstallationPreference, BetaPluginOwnerType},
    },
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugin_marketplaces()
        .retrieve(PluginMarketplaceRetrieveParams::new("marketplace_id"))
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
        .plugin_marketplaces()
        .retrieve(
            PluginMarketplaceRetrieveParams::new("marketplace_id")
                .organization_id("organization_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_marketplace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .plugin_marketplaces()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("marketplace_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugin_marketplaces()
        .update(
            PluginMarketplaceUpdateParams::builder()
                .marketplace_id("marketplace_id")
                .default_installation_preference(BetaPluginInstallationPreference::Available)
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
        .plugin_marketplaces()
        .update(
            PluginMarketplaceUpdateParams::builder()
                .marketplace_id("marketplace_id")
                .default_installation_preference(BetaPluginInstallationPreference::Available)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_marketplace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .plugin_marketplaces()
        .update(
            PluginMarketplaceUpdateParams::builder()
                .marketplace_id("")
                .default_installation_preference(BetaPluginInstallationPreference::Available)
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("marketplace_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugin_marketplaces()
        .list(PluginMarketplaceListParams::new())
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
        .plugin_marketplaces()
        .list(
            PluginMarketplaceListParams::new()
                .limit(1)
                .organization_id("organization_id")
                .owner_type(BetaPluginOwnerType::Organization)
                .page("page")
                .source(BetaPluginMarketplaceSource::Directory)
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn validate_archive() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugin_marketplaces()
        .validate_archive(PluginMarketplaceValidateArchiveParams::new(
            anthropic::Upload::from_bytes("Example data", "file.txt"),
        ))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn validate_archive_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugin_marketplaces()
        .validate_archive(
            PluginMarketplaceValidateArchiveParams::new(anthropic::Upload::from_bytes(
                "Example data",
                "file.txt",
            ))
            .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn validate_repository() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugin_marketplaces()
        .validate_repository(PluginMarketplaceValidateRepositoryParams::new(
            "https://github.com/example-org/example-marketplace",
        ))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn validate_repository_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugin_marketplaces()
        .validate_repository(
            PluginMarketplaceValidateRepositoryParams::new(
                "https://github.com/example-org/example-marketplace",
            )
            .git_ref("main")
            .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}
