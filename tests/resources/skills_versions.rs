// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::skills::versions::{
    VersionCreateParams, VersionDeleteParams, VersionListParams, VersionRetrieveParams,
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .skills()
        .versions()
        .create(
            VersionCreateParams::builder()
                .skill_id("skill_id")
                .files([anthropic::Upload::from_bytes("Example data", "file.txt")])
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .skills()
        .versions()
        .create(
            VersionCreateParams::builder()
                .skill_id("skill_id")
                .files([anthropic::Upload::from_bytes("Example data", "file.txt")])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn create_rejects_empty_skill_id() {
    let client = test_client();
    let result = client
        .skills()
        .versions()
        .create(
            VersionCreateParams::builder()
                .skill_id("")
                .files([anthropic::Upload::from_bytes("Example data", "file.txt")])
                .build(),
        )
        .await;
    assert_refuses_empty("skill_id", result);
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .skills()
        .versions()
        .retrieve(
            VersionRetrieveParams::builder()
                .skill_id("skill_id")
                .version("version")
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .skills()
        .versions()
        .retrieve(
            VersionRetrieveParams::builder()
                .skill_id("skill_id")
                .version("version")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_skill_id() {
    let client = test_client();
    let result = client
        .skills()
        .versions()
        .retrieve(
            VersionRetrieveParams::builder()
                .skill_id("")
                .version("version")
                .build(),
        )
        .await;
    assert_refuses_empty("skill_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_version() {
    let client = test_client();
    let result = client
        .skills()
        .versions()
        .retrieve(
            VersionRetrieveParams::builder()
                .skill_id("skill_id")
                .version("")
                .build(),
        )
        .await;
    assert_refuses_empty("version", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .skills()
        .versions()
        .list(VersionListParams::new("skill_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .skills()
        .versions()
        .list(
            VersionListParams::new("skill_id")
                .limit(1)
                .page("page")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_skill_id() {
    let client = test_client();
    let result = client.skills().versions().list("").await;
    assert_refuses_empty("skill_id", result);
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .skills()
        .versions()
        .delete(
            VersionDeleteParams::builder()
                .skill_id("skill_id")
                .version("version")
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .skills()
        .versions()
        .delete(
            VersionDeleteParams::builder()
                .skill_id("skill_id")
                .version("version")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_skill_id() {
    let client = test_client();
    let result = client
        .skills()
        .versions()
        .delete(
            VersionDeleteParams::builder()
                .skill_id("")
                .version("version")
                .build(),
        )
        .await;
    assert_refuses_empty("skill_id", result);
}

#[tokio::test]
async fn delete_rejects_empty_version() {
    let client = test_client();
    let result = client
        .skills()
        .versions()
        .delete(
            VersionDeleteParams::builder()
                .skill_id("skill_id")
                .version("")
                .build(),
        )
        .await;
    assert_refuses_empty("version", result);
}
