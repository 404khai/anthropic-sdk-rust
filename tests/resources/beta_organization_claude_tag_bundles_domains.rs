// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::claude_tag::bundles::domains::{
        BetaClaudeTagBundleDomainAction, BetaClaudeTagBundleDomainMatchParam,
        BetaClaudeTagBundleDomainMatchUpdate, BetaClaudeTagBundleDomainMethod, DomainCreateParams,
        DomainDeleteParams, DomainListParams, DomainRetrieveParams, DomainUpdateParams,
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
        .domains()
        .create(
            DomainCreateParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .request_match(BetaClaudeTagBundleDomainMatchParam::new(["example.com"]))
                .action(BetaClaudeTagBundleDomainAction::allow())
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
            .domains()
            .create(
                DomainCreateParams::builder()
                    .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                    .request_match(BetaClaudeTagBundleDomainMatchParam::new(["example.com"]))
                    .action(BetaClaudeTagBundleDomainAction::allow())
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
        .domains()
        .create(
            DomainCreateParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .request_match(
                    BetaClaudeTagBundleDomainMatchParam::new(["example.com"])
                        .methods([BetaClaudeTagBundleDomainMethod::Get])
                        .path_patterns(["string"])
                        .ports([0]),
                )
                .action(BetaClaudeTagBundleDomainAction::allow())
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
        .domains()
        .create(
            DomainCreateParams::builder()
                .bundle_id("")
                .request_match(BetaClaudeTagBundleDomainMatchParam::new(["example.com"]))
                .action(BetaClaudeTagBundleDomainAction::allow())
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
        .domains()
        .retrieve(
            DomainRetrieveParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .domain_id("apr_01SvpyRQK3nN6eH9uhRA7n1q")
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
            .domains()
            .retrieve(
                DomainRetrieveParams::builder()
                    .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                    .domain_id("apr_01SvpyRQK3nN6eH9uhRA7n1q")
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
        .domains()
        .retrieve(
            DomainRetrieveParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .domain_id("apr_01SvpyRQK3nN6eH9uhRA7n1q")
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
        .domains()
        .retrieve(
            DomainRetrieveParams::builder()
                .bundle_id("")
                .domain_id("apr_01SvpyRQK3nN6eH9uhRA7n1q")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("bundle_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_domain_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .domains()
        .retrieve(
            DomainRetrieveParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .domain_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("domain_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .domains()
        .update(
            DomainUpdateParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .domain_id("apr_01SvpyRQK3nN6eH9uhRA7n1q")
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
            .claude_tag()
            .bundles()
            .domains()
            .update(
                DomainUpdateParams::builder()
                    .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                    .domain_id("apr_01SvpyRQK3nN6eH9uhRA7n1q")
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
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .domains()
        .update(
            DomainUpdateParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .domain_id("apr_01SvpyRQK3nN6eH9uhRA7n1q")
                .action(BetaClaudeTagBundleDomainAction::allow())
                .request_match(
                    BetaClaudeTagBundleDomainMatchUpdate::new()
                        .hosts(["example.com", "*.example.com"])
                        .methods([BetaClaudeTagBundleDomainMethod::Get])
                        .path_patterns(["string"])
                        .ports([0]),
                )
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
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
        .domains()
        .update(
            DomainUpdateParams::builder()
                .bundle_id("")
                .domain_id("apr_01SvpyRQK3nN6eH9uhRA7n1q")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("bundle_id", result);
}

#[tokio::test]
async fn update_rejects_empty_domain_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .domains()
        .update(
            DomainUpdateParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .domain_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("domain_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .domains()
        .list(DomainListParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq"))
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
            .domains()
            .list(DomainListParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq"))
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
        .domains()
        .list(
            DomainListParams::new("capp_011CZkZjLP1cWxj5EtMmdgbq")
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
        .domains()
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
        .domains()
        .delete(
            DomainDeleteParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .domain_id("apr_01SvpyRQK3nN6eH9uhRA7n1q")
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
            .domains()
            .delete(
                DomainDeleteParams::builder()
                    .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                    .domain_id("apr_01SvpyRQK3nN6eH9uhRA7n1q")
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
        .domains()
        .delete(
            DomainDeleteParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .domain_id("apr_01SvpyRQK3nN6eH9uhRA7n1q")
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
        .domains()
        .delete(
            DomainDeleteParams::builder()
                .bundle_id("")
                .domain_id("apr_01SvpyRQK3nN6eH9uhRA7n1q")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("bundle_id", result);
}

#[tokio::test]
async fn delete_rejects_empty_domain_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_tag()
        .bundles()
        .domains()
        .delete(
            DomainDeleteParams::builder()
                .bundle_id("capp_011CZkZjLP1cWxj5EtMmdgbq")
                .domain_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("domain_id", result);
}
