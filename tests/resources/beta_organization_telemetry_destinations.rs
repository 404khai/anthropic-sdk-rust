// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::telemetry_destinations::{
        BetaTelemetryDestinationContentMode, BetaTelemetryDestinationStateParams,
        BetaTelemetryDestinationTracesParams, BetaTelemetryDestinationWorkspacesParams,
        TelemetryDestinationCreateParams, TelemetryDestinationDeleteParams,
        TelemetryDestinationListParams, TelemetryDestinationRetrieveParams,
        TelemetryDestinationTestParams, TelemetryDestinationUpdateParams,
    },
};

use crate::support::*;

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .create(
            TelemetryDestinationCreateParams::builder()
                .endpoint_url("https://gateway.example.com")
                .workspaces(BetaTelemetryDestinationWorkspacesParams::all())
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .telemetry_destinations()
            .create(
                TelemetryDestinationCreateParams::builder()
                    .endpoint_url("https://gateway.example.com")
                    .workspaces(BetaTelemetryDestinationWorkspacesParams::all())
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
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .create(
            TelemetryDestinationCreateParams::builder()
                .endpoint_url("https://gateway.example.com")
                .workspaces(BetaTelemetryDestinationWorkspacesParams::all())
                .display_name("display_name")
                .headers([("foo".to_string(), "string".to_string())])
                .traces(
                    BetaTelemetryDestinationTracesParams::new()
                        .content_mode(BetaTelemetryDestinationContentMode::MetadataOnly)
                        .enabled(true)
                        .endpoint_url("endpoint_url")
                        .max_content_bytes(0),
                )
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .retrieve(TelemetryDestinationRetrieveParams::new("destination_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .telemetry_destinations()
            .retrieve(TelemetryDestinationRetrieveParams::new("destination_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "telemetry-destinations-2026-08-11"
    );
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .retrieve(
            TelemetryDestinationRetrieveParams::new("destination_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_destination_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .telemetry_destinations()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("destination_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .update(TelemetryDestinationUpdateParams::new("destination_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .telemetry_destinations()
            .update(TelemetryDestinationUpdateParams::new("destination_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "telemetry-destinations-2026-08-11"
    );
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .update(
            TelemetryDestinationUpdateParams::new("destination_id")
                .display_name("display_name")
                .endpoint_url("endpoint_url")
                .headers([("foo".to_string(), Some("string".to_string()))])
                .state(BetaTelemetryDestinationStateParams::enabled())
                .traces(
                    BetaTelemetryDestinationTracesParams::new()
                        .content_mode(BetaTelemetryDestinationContentMode::MetadataOnly)
                        .enabled(true)
                        .endpoint_url("endpoint_url")
                        .max_content_bytes(0),
                )
                .workspaces(BetaTelemetryDestinationWorkspacesParams::all())
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_destination_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .telemetry_destinations()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("destination_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .list(TelemetryDestinationListParams::new())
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
            .list(TelemetryDestinationListParams::new())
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
        .list(
            TelemetryDestinationListParams::new()
                .limit(0)
                .page("page")
                .workspace_ids(["string"])
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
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
        .organization()
        .telemetry_destinations()
        .delete(TelemetryDestinationDeleteParams::new("destination_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .telemetry_destinations()
            .delete(TelemetryDestinationDeleteParams::new("destination_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "telemetry-destinations-2026-08-11"
    );
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .delete(
            TelemetryDestinationDeleteParams::new("destination_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_destination_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .telemetry_destinations()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("destination_id", result);
}

#[tokio::test]
async fn test() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .test(TelemetryDestinationTestParams::new("destination_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn test_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .telemetry_destinations()
            .test(TelemetryDestinationTestParams::new("destination_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "telemetry-destinations-2026-08-11"
    );
}

#[tokio::test]
async fn test_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .telemetry_destinations()
        .test(
            TelemetryDestinationTestParams::new("destination_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn test_rejects_empty_destination_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .telemetry_destinations()
        .test("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("destination_id", result);
}
