// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::connector_requests::{
        BetaConnectorRequestStatus, ConnectorRequestApproveParams, ConnectorRequestDenyParams,
        ConnectorRequestListParams, ConnectorRequestRetrieveParams,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connector_requests()
        .retrieve(ConnectorRequestRetrieveParams::new(
            "directory_connector_id",
        ))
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
            .connector_requests()
            .retrieve(ConnectorRequestRetrieveParams::new(
                "directory_connector_id",
            ))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "ce-connectors-2026-09-16");
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connector_requests()
        .retrieve(
            ConnectorRequestRetrieveParams::new("directory_connector_id")
                .organization_id("organization_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_directory_connector_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .connector_requests()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("directory_connector_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connector_requests()
        .list(ConnectorRequestListParams::new())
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
            .connector_requests()
            .list(ConnectorRequestListParams::new())
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "ce-connectors-2026-09-16");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connector_requests()
        .list(
            ConnectorRequestListParams::new()
                .actor_ids(["string"])
                .directory_connector_ids(["string"])
                .limit(1)
                .organization_id("organization_id")
                .page("page")
                .status([BetaConnectorRequestStatus::Approved])
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn approve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connector_requests()
        .approve(ConnectorRequestApproveParams::new("directory_connector_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn approve_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .connector_requests()
            .approve(ConnectorRequestApproveParams::new("directory_connector_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "ce-connectors-2026-09-16");
}

#[tokio::test]
async fn approve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connector_requests()
        .approve(
            ConnectorRequestApproveParams::new("directory_connector_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn approve_rejects_empty_directory_connector_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .connector_requests()
        .approve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("directory_connector_id", result);
}

#[tokio::test]
async fn deny() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connector_requests()
        .deny(ConnectorRequestDenyParams::new("directory_connector_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn deny_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .connector_requests()
            .deny(ConnectorRequestDenyParams::new("directory_connector_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "ce-connectors-2026-09-16");
}

#[tokio::test]
async fn deny_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connector_requests()
        .deny(
            ConnectorRequestDenyParams::new("directory_connector_id")
                .block(true)
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn deny_rejects_empty_directory_connector_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .connector_requests()
        .deny("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("directory_connector_id", result);
}
