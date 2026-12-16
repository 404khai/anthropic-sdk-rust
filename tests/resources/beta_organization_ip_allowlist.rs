// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::ip_allowlist::{IpAllowlistRetrieveParams, IpAllowlistUpdateParams},
};

use crate::support::{headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .ip_allowlist()
        .retrieve(IpAllowlistRetrieveParams::new())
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
            .ip_allowlist()
            .retrieve(IpAllowlistRetrieveParams::new())
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "admin-ip-allowlist-2026-10-22");
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .ip_allowlist()
        .retrieve(IpAllowlistRetrieveParams::new().betas([AnthropicBeta::ComputerUse2024_10_22]))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .ip_allowlist()
        .update(
            IpAllowlistUpdateParams::builder()
                .ip_ranges(["192.0.2.0/24", "2001:db8::/48"])
                .ip_ranges_version(
                    "308c1d686d21b8f5ba8ad995ce27a5c68ffb2278b0979e6446406b4fdb02a5ae",
                )
                .build(),
        )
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
            .ip_allowlist()
            .update(
                IpAllowlistUpdateParams::builder()
                    .ip_ranges(["192.0.2.0/24", "2001:db8::/48"])
                    .ip_ranges_version(
                        "308c1d686d21b8f5ba8ad995ce27a5c68ffb2278b0979e6446406b4fdb02a5ae",
                    )
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "admin-ip-allowlist-2026-10-22");
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .ip_allowlist()
        .update(
            IpAllowlistUpdateParams::builder()
                .ip_ranges(["192.0.2.0/24", "2001:db8::/48"])
                .ip_ranges_version(
                    "308c1d686d21b8f5ba8ad995ce27a5c68ffb2278b0979e6446406b4fdb02a5ae",
                )
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}
