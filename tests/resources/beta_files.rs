// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    files::{
        FileDeleteParams, FileDownloadParams, FileListParams, FileRetrieveMetadataParams,
        FileUploadParams,
    },
};

use crate::support::{assert_has_bytes, assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .files()
        .list(FileListParams::new())
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .files()
        .list(
            FileListParams::new()
                .ids(["string"])
                .limit(1)
                .page("page")
                .scope_id("scope_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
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
        .files()
        .delete(FileDeleteParams::new("file_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .files()
        .delete(
            FileDeleteParams::new("file_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_file_id() {
    let client = test_client();
    let result = client
        .beta()
        .files()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("file_id", result);
}

#[tokio::test]
async fn download() {
    let Some(client) = mock_client() else { return };
    let reply = client
        .beta()
        .files()
        .download(FileDownloadParams::new("file_id"))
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
        .files()
        .download(
            FileDownloadParams::new("file_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
    assert_has_bytes(reply).await;
}

#[tokio::test]
async fn download_rejects_empty_file_id() {
    let client = test_client();
    let result = client
        .beta()
        .files()
        .download("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("file_id", result);
}

#[tokio::test]
async fn retrieve_metadata() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .files()
        .retrieve_metadata(FileRetrieveMetadataParams::new("file_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_metadata_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .files()
        .retrieve_metadata(
            FileRetrieveMetadataParams::new("file_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_metadata_rejects_empty_file_id() {
    let client = test_client();
    let result = client
        .beta()
        .files()
        .retrieve_metadata("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("file_id", result);
}

#[tokio::test]
async fn upload() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .files()
        .upload(FileUploadParams::new(anthropic::Upload::from_bytes(
            "Example data",
            "file.txt",
        )))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn upload_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .files()
        .upload(
            FileUploadParams::new(anthropic::Upload::from_bytes("Example data", "file.txt"))
                .expires_in_seconds(3600)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}
