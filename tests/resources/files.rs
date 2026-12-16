// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::files::{
    FileDeleteParams, FileDownloadParams, FileListParams, FileRetrieveMetadataParams,
    FileUploadParams,
};

use crate::support::{assert_has_bytes, assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client.files().list(FileListParams::new()).await.unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .files()
        .list(
            FileListParams::new()
                .ids(["string"])
                .limit(1)
                .page("page")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .files()
        .delete(FileDeleteParams::new("file_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .files()
        .delete(FileDeleteParams::new("file_id").workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_file_id() {
    let client = test_client();
    let result = client.files().delete("").await;
    assert_refuses_empty("file_id", result);
}

#[tokio::test]
async fn download() {
    let Some(client) = mock_client() else { return };
    let reply = client
        .files()
        .download(FileDownloadParams::new("file_id"))
        .await
        .unwrap();
    assert_has_bytes(reply).await;
}

#[tokio::test]
async fn download_with_all_params() {
    let Some(client) = mock_client() else { return };
    let reply = client
        .files()
        .download(
            FileDownloadParams::new("file_id").workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
    assert_has_bytes(reply).await;
}

#[tokio::test]
async fn download_rejects_empty_file_id() {
    let client = test_client();
    let result = client.files().download("").await;
    assert_refuses_empty("file_id", result);
}

#[tokio::test]
async fn retrieve_metadata() {
    let Some(client) = mock_client() else { return };
    client
        .files()
        .retrieve_metadata(FileRetrieveMetadataParams::new("file_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_metadata_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .files()
        .retrieve_metadata(
            FileRetrieveMetadataParams::new("file_id")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_metadata_rejects_empty_file_id() {
    let client = test_client();
    let result = client.files().retrieve_metadata("").await;
    assert_refuses_empty("file_id", result);
}

#[tokio::test]
async fn upload() {
    let Some(client) = mock_client() else { return };
    client
        .files()
        .upload(FileUploadParams::new(anthropic::Upload::from_bytes(
            "Example data",
            "file.txt",
        )))
        .await
        .unwrap();
}

#[tokio::test]
async fn upload_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .files()
        .upload(
            FileUploadParams::new(anthropic::Upload::from_bytes("Example data", "file.txt"))
                .expires_in_seconds(3600)
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}
