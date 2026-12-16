// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::claude_tag::bundles::repositories::{
        RepositoryRetrieveParams, RepositoryUpdateParams,
    },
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
        .repositories()
        .retrieve(RepositoryRetrieveParams::new(
            "capp_011CZkZjLP1cWxj5EtMmdgbq",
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
            .claude_tag()
            .bundles()
            .repositories()
            .retrieve(RepositoryRetrieveParams::new(
                "capp_011CZkZjLP1cWxj5EtMmdgbq",
            ))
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
        .repositories()
        .retrieve(
            RepositoryRetrieveParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq")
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
        .repositories()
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
        .repositories()
        .update(RepositoryUpdateParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq"))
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
            .repositories()
            .update(RepositoryUpdateParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq"))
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
        .repositories()
        .update(
            RepositoryUpdateParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .read_only_repositories(["acme/docs"])
                .repositories(["acme/api", "acme-labs/*"])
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
        .repositories()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("bundle_id", result);
}
