// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    skills::versions::{
        VersionCreateParams, VersionDeleteParams, VersionDownloadParams, VersionListParams,
        VersionRetrieveParams,
    },
};

use crate::support::{assert_has_bytes, assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .skills()
        .versions()
        .create(
            VersionCreateParams::builder()
                .skill_id("skill_id")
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
        .skills()
        .versions()
        .create(
            VersionCreateParams::builder()
                .skill_id("skill_id")
                .files([anthropic::Upload::from_bytes("Example data", "file.txt")])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_rejects_empty_skill_id() {
    let client = test_client();
    let result = client
        .beta()
        .skills()
        .versions()
        .create(
            VersionCreateParams::builder()
                .skill_id("")
                .files([anthropic::Upload::from_bytes("Example data", "file.txt")])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("skill_id", result);
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .skills()
        .versions()
        .retrieve(
            VersionRetrieveParams::builder()
                .skill_id("skill_id")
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
        .skills()
        .versions()
        .retrieve(
            VersionRetrieveParams::builder()
                .skill_id("skill_id")
                .version("version")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_skill_id() {
    let client = test_client();
    let result = client
        .beta()
        .skills()
        .versions()
        .retrieve(
            VersionRetrieveParams::builder()
                .skill_id("")
                .version("version")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("skill_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_version() {
    let client = test_client();
    let result = client
        .beta()
        .skills()
        .versions()
        .retrieve(
            VersionRetrieveParams::builder()
                .skill_id("skill_id")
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
        .skills()
        .versions()
        .list(VersionListParams::new("skill_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .skills()
        .versions()
        .list(
            VersionListParams::new("skill_id")
                .limit(1)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_skill_id() {
    let client = test_client();
    let result = client
        .beta()
        .skills()
        .versions()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("skill_id", result);
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .skills()
        .versions()
        .delete(
            VersionDeleteParams::builder()
                .skill_id("skill_id")
                .version("version")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .skills()
        .versions()
        .delete(
            VersionDeleteParams::builder()
                .skill_id("skill_id")
                .version("version")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_skill_id() {
    let client = test_client();
    let result = client
        .beta()
        .skills()
        .versions()
        .delete(
            VersionDeleteParams::builder()
                .skill_id("")
                .version("version")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("skill_id", result);
}

#[tokio::test]
async fn delete_rejects_empty_version() {
    let client = test_client();
    let result = client
        .beta()
        .skills()
        .versions()
        .delete(
            VersionDeleteParams::builder()
                .skill_id("skill_id")
                .version("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("version", result);
}

#[tokio::test]
async fn download() {
    let Some(client) = mock_client() else { return };
    let reply = client
        .beta()
        .skills()
        .versions()
        .download(
            VersionDownloadParams::builder()
                .skill_id("skill_id")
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
        .skills()
        .versions()
        .download(
            VersionDownloadParams::builder()
                .skill_id("skill_id")
                .version("version")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
    assert_has_bytes(reply).await;
}

#[tokio::test]
async fn download_rejects_empty_skill_id() {
    let client = test_client();
    let result = client
        .beta()
        .skills()
        .versions()
        .download(
            VersionDownloadParams::builder()
                .skill_id("")
                .version("version")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("skill_id", result);
}

#[tokio::test]
async fn download_rejects_empty_version() {
    let client = test_client();
    let result = client
        .beta()
        .skills()
        .versions()
        .download(
            VersionDownloadParams::builder()
                .skill_id("skill_id")
                .version("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("version", result);
}
