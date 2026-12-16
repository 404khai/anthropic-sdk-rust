// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::plugins::versions::{
        VersionCreateParams, VersionDownloadParams, VersionListParams, VersionRetrieveParams,
    },
};

use crate::support::{assert_has_bytes, assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .versions()
        .create(
            VersionCreateParams::builder()
                .plugin_id("plugin_id")
                .files([anthropic::Upload::from_bytes("Example data", "file.txt")])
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
        .organization()
        .plugins()
        .versions()
        .create(
            VersionCreateParams::builder()
                .plugin_id("plugin_id")
                .files([anthropic::Upload::from_bytes("Example data", "file.txt")])
                .release_notes("release_notes")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_rejects_empty_plugin_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .plugins()
        .versions()
        .create(
            VersionCreateParams::builder()
                .plugin_id("")
                .files([anthropic::Upload::from_bytes("Example data", "file.txt")])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("plugin_id", result);
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .versions()
        .retrieve(
            VersionRetrieveParams::builder()
                .plugin_id("plugin_id")
                .version("version")
                .build(),
        )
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
        .versions()
        .retrieve(
            VersionRetrieveParams::builder()
                .plugin_id("plugin_id")
                .version("version")
                .organization_id("organization_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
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
        .versions()
        .retrieve(
            VersionRetrieveParams::builder()
                .plugin_id("")
                .version("version")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("plugin_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_version() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .plugins()
        .versions()
        .retrieve(
            VersionRetrieveParams::builder()
                .plugin_id("plugin_id")
                .version("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("version", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .plugins()
        .versions()
        .list(VersionListParams::new("plugin_id"))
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
        .versions()
        .list(
            VersionListParams::new("plugin_id")
                .limit(1)
                .organization_id("organization_id")
                .page("page")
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
        .versions()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("plugin_id", result);
}

#[tokio::test]
async fn download() {
    let Some(client) = mock_client() else { return };
    let reply = client
        .beta()
        .organization()
        .plugins()
        .versions()
        .download(
            VersionDownloadParams::builder()
                .plugin_id("plugin_id")
                .version("version")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
    assert_has_bytes(reply).await;
}

#[tokio::test]
async fn download_with_all_params() {
    let Some(client) = mock_client() else { return };
    let reply = client
        .beta()
        .organization()
        .plugins()
        .versions()
        .download(
            VersionDownloadParams::builder()
                .plugin_id("plugin_id")
                .version("version")
                .organization_id("organization_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
    assert_has_bytes(reply).await;
}

#[tokio::test]
async fn download_rejects_empty_plugin_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .plugins()
        .versions()
        .download(
            VersionDownloadParams::builder()
                .plugin_id("")
                .version("version")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("plugin_id", result);
}

#[tokio::test]
async fn download_rejects_empty_version() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .plugins()
        .versions()
        .download(
            VersionDownloadParams::builder()
                .plugin_id("plugin_id")
                .version("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("version", result);
}
