// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::workspaces::{
    DataResidencyCreateConfig, DataResidencyCreateConfigAllowedInferenceGeos,
    DataResidencyUpdateConfig, DataResidencyUpdateConfigAllowedInferenceGeos, InferenceGeo,
    WorkspaceArchiveParams, WorkspaceCreateParams, WorkspaceGeo, WorkspaceListParams,
    WorkspaceRetrieveParams, WorkspaceUpdateParams,
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .create(WorkspaceCreateParams::new("Workspace Name"))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .create(
            WorkspaceCreateParams::new("Workspace Name")
                .data_residency(
                    DataResidencyCreateConfig::new()
                        .allowed_inference_geos(
                            DataResidencyCreateConfigAllowedInferenceGeos::Unrestricted,
                        )
                        .default_inference_geo(InferenceGeo::Global)
                        .workspace_geo(WorkspaceGeo::Us),
                )
                .display_color("#6C5BB9")
                .external_key_id("ekey_01SDCCSbTxrXDpWc1phhtcfK")
                .tags([
                    ("env".to_string(), "prod".to_string()),
                    ("team".to_string(), "platform".to_string()),
                ])
                .user_profile_id("uprof_01SDCCSbTxrXDpWc1phhtcfK"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .retrieve(WorkspaceRetrieveParams::new("workspace_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client.organization().workspaces().retrieve("").await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .update(WorkspaceUpdateParams::new("workspace_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .update(
            WorkspaceUpdateParams::new("workspace_id")
                .data_residency(
                    DataResidencyUpdateConfig::new()
                        .allowed_inference_geos(
                            DataResidencyUpdateConfigAllowedInferenceGeos::Unrestricted,
                        )
                        .default_inference_geo(InferenceGeo::Global),
                )
                .display_color("#6C5BB9")
                .external_key_id("ekey_01SDCCSbTxrXDpWc1phhtcfK")
                .name("Workspace Name")
                .tags([
                    ("env".to_string(), Some("prod".to_string())),
                    ("team".to_string(), Some("platform".to_string())),
                ])
                .user_profile_id("uprof_01SDCCSbTxrXDpWc1phhtcfK"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client.organization().workspaces().update("").await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .list(WorkspaceListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .list(
            WorkspaceListParams::new()
                .after_id("after_id")
                .before_id("before_id")
                .ids(["string"])
                .include_archived(true)
                .include_default(true)
                .limit(1)
                .user_profile_ids(["string"]),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .archive(WorkspaceArchiveParams::new("workspace_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client.organization().workspaces().archive("").await;
    assert_refuses_empty("workspace_id", result);
}
