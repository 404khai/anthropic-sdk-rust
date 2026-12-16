// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::claude_tag::bundles::plugins::{PluginRetrieveParams, PluginUpdateParams},
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .plugins()
        .retrieve(PluginRetrieveParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq"))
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
            .claude_tag()
            .bundles()
            .plugins()
            .retrieve(PluginRetrieveParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "experimental-claude-tag-2026-10-21"
    );
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .plugins()
        .retrieve(
            PluginRetrieveParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_bundle_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .plugins()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("bundle_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .plugins()
        .update(PluginUpdateParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq"))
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
            .claude_tag()
            .bundles()
            .plugins()
            .update(PluginUpdateParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "experimental-claude-tag-2026-10-21"
    );
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .plugins()
        .update(
            PluginUpdateParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .plugin_ids(["plugin_01JyHfbRkZvD1gW7oTqXc3Ne"])
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_bundle_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .plugins()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("bundle_id", result);
}
