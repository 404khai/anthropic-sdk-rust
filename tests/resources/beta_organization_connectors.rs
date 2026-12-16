// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta,
        organization::connectors::{
            ConnectorListInstallationSource, ConnectorListParams, ConnectorRetrieveParams,
        },
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connectors()
        .retrieve(ConnectorRetrieveParams::new("connector_id"))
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
            .connectors()
            .retrieve(ConnectorRetrieveParams::new("connector_id"))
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
        .connectors()
        .retrieve(
            ConnectorRetrieveParams::new("connector_id")
                .organization_id("organization_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_connector_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .connectors()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("connector_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connectors()
        .list(ConnectorListParams::new())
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
            .connectors()
            .list(ConnectorListParams::new())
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
        .connectors()
        .list(
            ConnectorListParams::new()
                .created_at_gt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_gte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .directory_connector_ids(["string"])
                .enabled(true)
                .installation_source(ConnectorListInstallationSource::Custom)
                .limit(1)
                .organization_id("organization_id")
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}
