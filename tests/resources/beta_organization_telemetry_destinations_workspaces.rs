// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::telemetry_destinations::workspaces::{
        WorkspaceAddParams, WorkspaceListParams, WorkspaceRemoveParams,
    },
};

use crate::support::*;

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .workspaces()
        .list(WorkspaceListParams::new("destination_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .telemetry_destinations()
            .workspaces()
            .list(WorkspaceListParams::new("destination_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "telemetry-destinations-2026-08-11"
    );
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .workspaces()
        .list(
            WorkspaceListParams::new("destination_id")
                .limit(0)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_destination_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .telemetry_destinations()
        .workspaces()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("destination_id", result);
}

#[tokio::test]
async fn add() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .workspaces()
        .add(
            WorkspaceAddParams::builder()
                .destination_id("destination_id")
                .workspace_id("workspace_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn add_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .telemetry_destinations()
            .workspaces()
            .add(
                WorkspaceAddParams::builder()
                    .destination_id("destination_id")
                    .workspace_id("workspace_id")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "telemetry-destinations-2026-08-11"
    );
}

#[tokio::test]
async fn add_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .workspaces()
        .add(
            WorkspaceAddParams::builder()
                .destination_id("destination_id")
                .workspace_id("workspace_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn add_rejects_empty_destination_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .telemetry_destinations()
        .workspaces()
        .add(
            WorkspaceAddParams::builder()
                .destination_id("")
                .workspace_id("workspace_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("destination_id", result);
}

#[tokio::test]
async fn add_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .telemetry_destinations()
        .workspaces()
        .add(
            WorkspaceAddParams::builder()
                .destination_id("destination_id")
                .workspace_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn remove() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .workspaces()
        .remove(
            WorkspaceRemoveParams::builder()
                .destination_id("destination_id")
                .workspace_id("workspace_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn remove_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .telemetry_destinations()
            .workspaces()
            .remove(
                WorkspaceRemoveParams::builder()
                    .destination_id("destination_id")
                    .workspace_id("workspace_id")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "telemetry-destinations-2026-08-11"
    );
}

#[tokio::test]
async fn remove_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .workspaces()
        .remove(
            WorkspaceRemoveParams::builder()
                .destination_id("destination_id")
                .workspace_id("workspace_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn remove_rejects_empty_destination_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .telemetry_destinations()
        .workspaces()
        .remove(
            WorkspaceRemoveParams::builder()
                .destination_id("")
                .workspace_id("workspace_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("destination_id", result);
}

#[tokio::test]
async fn remove_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .telemetry_destinations()
        .workspaces()
        .remove(
            WorkspaceRemoveParams::builder()
                .destination_id("destination_id")
                .workspace_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}
