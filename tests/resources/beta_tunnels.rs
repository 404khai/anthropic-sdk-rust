// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    tunnels::{
        TunnelArchiveParams, TunnelCreateParams, TunnelListParams, TunnelRetrieveParams,
        TunnelRevealTokenParams, TunnelRotateTokenParams,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .tunnels()
        .create(TunnelCreateParams::new())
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
            .create(TunnelCreateParams::new())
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
        .create(
            TunnelCreateParams::new()
                .display_name("Internal MCP servers")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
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
        .tunnels()
        .retrieve(TunnelRetrieveParams::new("tunnel_id"))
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
            .retrieve(TunnelRetrieveParams::new("tunnel_id"))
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
        .retrieve(
            TunnelRetrieveParams::new("tunnel_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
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
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("tunnel_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .tunnels()
        .list(TunnelListParams::new())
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
            .list(TunnelListParams::new())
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
        .list(
            TunnelListParams::new()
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
async fn archive() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .tunnels()
        .archive(TunnelArchiveParams::new("tunnel_id"))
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
            .archive(TunnelArchiveParams::new("tunnel_id"))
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
        .archive(
            TunnelArchiveParams::new("tunnel_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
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
        .archive("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("tunnel_id", result);
}

#[tokio::test]
async fn reveal_token() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .tunnels()
        .reveal_token(TunnelRevealTokenParams::new("tunnel_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn reveal_token_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .tunnels()
            .reveal_token(TunnelRevealTokenParams::new("tunnel_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "mcp-tunnels-2026-06-22");
}

#[tokio::test]
async fn reveal_token_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .tunnels()
        .reveal_token(
            TunnelRevealTokenParams::new("tunnel_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn reveal_token_rejects_empty_tunnel_id() {
    let client = test_client();
    let result = client
        .beta()
        .tunnels()
        .reveal_token("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("tunnel_id", result);
}

#[tokio::test]
async fn rotate_token() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .tunnels()
        .rotate_token(TunnelRotateTokenParams::new("tunnel_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn rotate_token_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .tunnels()
            .rotate_token(TunnelRotateTokenParams::new("tunnel_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "mcp-tunnels-2026-06-22");
}

#[tokio::test]
async fn rotate_token_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .tunnels()
        .rotate_token(
            TunnelRotateTokenParams::new("tunnel_id")
                .reason("reason")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn rotate_token_rejects_empty_tunnel_id() {
    let client = test_client();
    let result = client
        .beta()
        .tunnels()
        .rotate_token("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("tunnel_id", result);
}
