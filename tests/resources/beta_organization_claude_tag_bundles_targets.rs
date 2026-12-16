// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::claude_tag::bundles::targets::{
        BetaClaudeTagBundleTargetCreate, TargetCreateParams, TargetDeleteParams, TargetListParams,
        TargetRetrieveParams,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .targets()
        .create(
            TargetCreateParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .target(BetaClaudeTagBundleTargetCreate::slack_channel(
                    "slch_01SvpyRQK3nN6eH9uhRA7n1q",
                ))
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
            .claude_tag()
            .bundles()
            .targets()
            .create(
                TargetCreateParams::builder()
                    .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                    .target(BetaClaudeTagBundleTargetCreate::slack_channel(
                        "slch_01SvpyRQK3nN6eH9uhRA7n1q",
                    ))
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "experimental-claude-tag-2026-10-21"
    );
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .targets()
        .create(
            TargetCreateParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .target(BetaClaudeTagBundleTargetCreate::slack_channel(
                    "slch_01SvpyRQK3nN6eH9uhRA7n1q",
                ))
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_rejects_empty_bundle_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .targets()
        .create(
            TargetCreateParams::builder()
                .bundle_id("")
                .target(BetaClaudeTagBundleTargetCreate::slack_channel(
                    "slch_01SvpyRQK3nN6eH9uhRA7n1q",
                ))
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("bundle_id", result);
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .targets()
        .retrieve(
            TargetRetrieveParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .target_id("btgt_01SvpyRQK3nN6eH9uhRA7n1qHq8TzW5mKc2YbX7vNd4RfJ")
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
            .organization()
            .claude_tag()
            .bundles()
            .targets()
            .retrieve(
                TargetRetrieveParams::builder()
                    .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                    .target_id("btgt_01SvpyRQK3nN6eH9uhRA7n1qHq8TzW5mKc2YbX7vNd4RfJ")
                    .build(),
            )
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
        .targets()
        .retrieve(
            TargetRetrieveParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .target_id("btgt_01SvpyRQK3nN6eH9uhRA7n1qHq8TzW5mKc2YbX7vNd4RfJ")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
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
        .targets()
        .retrieve(
            TargetRetrieveParams::builder()
                .bundle_id("")
                .target_id("btgt_01SvpyRQK3nN6eH9uhRA7n1qHq8TzW5mKc2YbX7vNd4RfJ")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("bundle_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_target_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .targets()
        .retrieve(
            TargetRetrieveParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .target_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("target_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .targets()
        .list(TargetListParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq"))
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
            .claude_tag()
            .bundles()
            .targets()
            .list(TargetListParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "experimental-claude-tag-2026-10-21"
    );
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .targets()
        .list(
            TargetListParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .limit(0)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_bundle_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .targets()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("bundle_id", result);
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .targets()
        .delete(
            TargetDeleteParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .target_id("btgt_01SvpyRQK3nN6eH9uhRA7n1qHq8TzW5mKc2YbX7vNd4RfJ")
                .build(),
        )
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
            .claude_tag()
            .bundles()
            .targets()
            .delete(
                TargetDeleteParams::builder()
                    .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                    .target_id("btgt_01SvpyRQK3nN6eH9uhRA7n1qHq8TzW5mKc2YbX7vNd4RfJ")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "experimental-claude-tag-2026-10-21"
    );
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .targets()
        .delete(
            TargetDeleteParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .target_id("btgt_01SvpyRQK3nN6eH9uhRA7n1qHq8TzW5mKc2YbX7vNd4RfJ")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_bundle_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .targets()
        .delete(
            TargetDeleteParams::builder()
                .bundle_id("")
                .target_id("btgt_01SvpyRQK3nN6eH9uhRA7n1qHq8TzW5mKc2YbX7vNd4RfJ")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("bundle_id", result);
}

#[tokio::test]
async fn delete_rejects_empty_target_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .targets()
        .delete(
            TargetDeleteParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .target_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("target_id", result);
}
