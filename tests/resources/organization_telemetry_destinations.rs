// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::telemetry_destinations::{
    TelemetryDestinationContentMode, TelemetryDestinationCreateParams,
    TelemetryDestinationDeleteParams, TelemetryDestinationListParams,
    TelemetryDestinationRetrieveParams, TelemetryDestinationStateParams,
    TelemetryDestinationTestParams, TelemetryDestinationTracesParams,
    TelemetryDestinationUpdateParams, TelemetryDestinationWorkspacesParams,
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .telemetry_destinations()
        .create(
            TelemetryDestinationCreateParams::builder()
                .endpoint_url("https://gateway.example.com")
                .workspaces(TelemetryDestinationWorkspacesParams::all())
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .telemetry_destinations()
        .create(
            TelemetryDestinationCreateParams::builder()
                .endpoint_url("https://gateway.example.com")
                .workspaces(TelemetryDestinationWorkspacesParams::all())
                .display_name("display_name")
                .headers([("foo".to_string(), "string".to_string())])
                .traces(
                    TelemetryDestinationTracesParams::new()
                        .content_mode(TelemetryDestinationContentMode::MetadataOnly)
                        .enabled(true)
                        .endpoint_url("endpoint_url")
                        .max_content_bytes(0),
                )
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .telemetry_destinations()
        .retrieve(TelemetryDestinationRetrieveParams::new("destination_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_destination_id() {
    let client = test_client();
    let result = client
        .organization()
        .telemetry_destinations()
        .retrieve("")
        .await;
    assert_refuses_empty("destination_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .telemetry_destinations()
        .update(TelemetryDestinationUpdateParams::new("destination_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .telemetry_destinations()
        .update(
            TelemetryDestinationUpdateParams::new("destination_id")
                .display_name("display_name")
                .endpoint_url("endpoint_url")
                .headers([("foo".to_string(), Some("string".to_string()))])
                .state(TelemetryDestinationStateParams::enabled())
                .traces(
                    TelemetryDestinationTracesParams::new()
                        .content_mode(TelemetryDestinationContentMode::MetadataOnly)
                        .enabled(true)
                        .endpoint_url("endpoint_url")
                        .max_content_bytes(0),
                )
                .workspaces(TelemetryDestinationWorkspacesParams::all()),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_destination_id() {
    let client = test_client();
    let result = client
        .organization()
        .telemetry_destinations()
        .update("")
        .await;
    assert_refuses_empty("destination_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .telemetry_destinations()
        .list(TelemetryDestinationListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .telemetry_destinations()
        .list(
            TelemetryDestinationListParams::new()
                .limit(0)
                .page("page")
                .workspace_ids(["string"]),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .telemetry_destinations()
        .delete(TelemetryDestinationDeleteParams::new("destination_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_destination_id() {
    let client = test_client();
    let result = client
        .organization()
        .telemetry_destinations()
        .delete("")
        .await;
    assert_refuses_empty("destination_id", result);
}

#[tokio::test]
async fn test() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .telemetry_destinations()
        .test(TelemetryDestinationTestParams::new("destination_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn test_rejects_empty_destination_id() {
    let client = test_client();
    let result = client
        .organization()
        .telemetry_destinations()
        .test("")
        .await;
    assert_refuses_empty("destination_id", result);
}
