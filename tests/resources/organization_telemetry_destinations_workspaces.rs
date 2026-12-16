// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::telemetry_destinations::workspaces::{
    WorkspaceAddParams, WorkspaceListParams, WorkspaceRemoveParams,
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .telemetry_destinations()
        .workspaces()
        .list(WorkspaceListParams::new("destination_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .telemetry_destinations()
        .workspaces()
        .list(
            WorkspaceListParams::new("destination_id")
                .limit(0)
                .page("page"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_destination_id() {
    let client = test_client();
    let result = client
        .organization()
        .telemetry_destinations()
        .workspaces()
        .list("")
        .await;
    assert_refuses_empty("destination_id", result);
}

#[tokio::test]
async fn add() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .telemetry_destinations()
        .workspaces()
        .add(
            WorkspaceAddParams::builder()
                .destination_id("destination_id")
                .workspace_id("workspace_id")
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn add_rejects_empty_destination_id() {
    let client = test_client();
    let result = client
        .organization()
        .telemetry_destinations()
        .workspaces()
        .add(
            WorkspaceAddParams::builder()
                .destination_id("")
                .workspace_id("workspace_id")
                .build(),
        )
        .await;
    assert_refuses_empty("destination_id", result);
}

#[tokio::test]
async fn add_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .organization()
        .telemetry_destinations()
        .workspaces()
        .add(
            WorkspaceAddParams::builder()
                .destination_id("destination_id")
                .workspace_id("")
                .build(),
        )
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn remove() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .telemetry_destinations()
        .workspaces()
        .remove(
            WorkspaceRemoveParams::builder()
                .destination_id("destination_id")
                .workspace_id("workspace_id")
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn remove_rejects_empty_destination_id() {
    let client = test_client();
    let result = client
        .organization()
        .telemetry_destinations()
        .workspaces()
        .remove(
            WorkspaceRemoveParams::builder()
                .destination_id("")
                .workspace_id("workspace_id")
                .build(),
        )
        .await;
    assert_refuses_empty("destination_id", result);
}

#[tokio::test]
async fn remove_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .organization()
        .telemetry_destinations()
        .workspaces()
        .remove(
            WorkspaceRemoveParams::builder()
                .destination_id("destination_id")
                .workspace_id("")
                .build(),
        )
        .await;
    assert_refuses_empty("workspace_id", result);
}
