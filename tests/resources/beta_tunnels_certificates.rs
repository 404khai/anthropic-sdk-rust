// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    tunnels::certificates::{
        CertificateArchiveParams, CertificateCreateParams, CertificateListParams,
        CertificateRetrieveParams,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .tunnels()
        .certificates()
        .create(
            CertificateCreateParams::builder()
                .tunnel_id("tunnel_id")
                .ca_certificate_pem("ca_certificate_pem")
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
            .tunnels()
            .certificates()
            .create(
                CertificateCreateParams::builder()
                    .tunnel_id("tunnel_id")
                    .ca_certificate_pem("ca_certificate_pem")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "mcp-tunnels-2026-06-22");
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .tunnels()
        .certificates()
        .create(
            CertificateCreateParams::builder()
                .tunnel_id("tunnel_id")
                .ca_certificate_pem("ca_certificate_pem")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_rejects_empty_tunnel_id() {
    let client = test_client();
    let result = client
        .beta()
        .tunnels()
        .certificates()
        .create(
            CertificateCreateParams::builder()
                .tunnel_id("")
                .ca_certificate_pem("ca_certificate_pem")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("tunnel_id", result);
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .tunnels()
        .certificates()
        .retrieve(
            CertificateRetrieveParams::builder()
                .tunnel_id("tunnel_id")
                .certificate_id("certificate_id")
                .build(),
        )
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
            .tunnels()
            .certificates()
            .retrieve(
                CertificateRetrieveParams::builder()
                    .tunnel_id("tunnel_id")
                    .certificate_id("certificate_id")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "mcp-tunnels-2026-06-22");
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .tunnels()
        .certificates()
        .retrieve(
            CertificateRetrieveParams::builder()
                .tunnel_id("tunnel_id")
                .certificate_id("certificate_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_tunnel_id() {
    let client = test_client();
    let result = client
        .beta()
        .tunnels()
        .certificates()
        .retrieve(
            CertificateRetrieveParams::builder()
                .tunnel_id("")
                .certificate_id("certificate_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("tunnel_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_certificate_id() {
    let client = test_client();
    let result = client
        .beta()
        .tunnels()
        .certificates()
        .retrieve(
            CertificateRetrieveParams::builder()
                .tunnel_id("tunnel_id")
                .certificate_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("certificate_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .tunnels()
        .certificates()
        .list(CertificateListParams::new("tunnel_id"))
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
            .tunnels()
            .certificates()
            .list(CertificateListParams::new("tunnel_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "mcp-tunnels-2026-06-22");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .tunnels()
        .certificates()
        .list(
            CertificateListParams::new("tunnel_id")
                .include_archived(true)
                .limit(0)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_tunnel_id() {
    let client = test_client();
    let result = client
        .beta()
        .tunnels()
        .certificates()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("tunnel_id", result);
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .tunnels()
        .certificates()
        .archive(
            CertificateArchiveParams::builder()
                .tunnel_id("tunnel_id")
                .certificate_id("certificate_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .tunnels()
            .certificates()
            .archive(
                CertificateArchiveParams::builder()
                    .tunnel_id("tunnel_id")
                    .certificate_id("certificate_id")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "mcp-tunnels-2026-06-22");
}

#[tokio::test]
async fn archive_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .tunnels()
        .certificates()
        .archive(
            CertificateArchiveParams::builder()
                .tunnel_id("tunnel_id")
                .certificate_id("certificate_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_tunnel_id() {
    let client = test_client();
    let result = client
        .beta()
        .tunnels()
        .certificates()
        .archive(
            CertificateArchiveParams::builder()
                .tunnel_id("")
                .certificate_id("certificate_id")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("tunnel_id", result);
}

#[tokio::test]
async fn archive_rejects_empty_certificate_id() {
    let client = test_client();
    let result = client
        .beta()
        .tunnels()
        .certificates()
        .archive(
            CertificateArchiveParams::builder()
                .tunnel_id("tunnel_id")
                .certificate_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("certificate_id", result);
}
