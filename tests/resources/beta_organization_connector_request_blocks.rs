// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::connector_request_blocks::{
        ConnectorRequestBlockDeleteParams, ConnectorRequestBlockListParams,
        ConnectorRequestBlockRetrieveParams, ConnectorRequestBlockSetParams,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connector_request_blocks()
        .retrieve(ConnectorRequestBlockRetrieveParams::new(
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
            .connector_request_blocks()
            .retrieve(ConnectorRequestBlockRetrieveParams::new(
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
        .connector_request_blocks()
        .retrieve(
            ConnectorRequestBlockRetrieveParams::new("directory_connector_id")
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
        .connector_request_blocks()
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
        .connector_request_blocks()
        .list(ConnectorRequestBlockListParams::new())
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
            .connector_request_blocks()
            .list(ConnectorRequestBlockListParams::new())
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
        .connector_request_blocks()
        .list(
            ConnectorRequestBlockListParams::new()
                .limit(1)
                .organization_id("organization_id")
                .page("page")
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
        .connector_request_blocks()
        .delete(ConnectorRequestBlockDeleteParams::new(
            "directory_connector_id",
        ))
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
            .connector_request_blocks()
            .delete(ConnectorRequestBlockDeleteParams::new(
                "directory_connector_id",
            ))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "ce-connectors-2026-09-16");
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connector_request_blocks()
        .delete(
            ConnectorRequestBlockDeleteParams::new("directory_connector_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_directory_connector_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .connector_request_blocks()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("directory_connector_id", result);
}

#[tokio::test]
async fn set() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connector_request_blocks()
        .set(ConnectorRequestBlockSetParams::new(
            "directory_connector_id",
        ))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn set_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .connector_request_blocks()
            .set(ConnectorRequestBlockSetParams::new(
                "directory_connector_id",
            ))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "ce-connectors-2026-09-16");
}

#[tokio::test]
async fn set_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connector_request_blocks()
        .set(
            ConnectorRequestBlockSetParams::new("directory_connector_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn set_rejects_empty_directory_connector_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .connector_request_blocks()
        .set("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("directory_connector_id", result);
}
