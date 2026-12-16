// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::federation::rules::{
        BetaFederationRuleMatch, BetaFederationRuleTarget, BetaServiceAccountTarget,
        RuleArchiveParams, RuleCreateParams, RuleListParams, RuleRetrieveParams, RuleUpdateParams,
    },
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .federation()
        .rules()
        .create(
            RuleCreateParams::builder()
                .issuer_id("fdis_01SDCCSbTxrXDpWc1phhtcfK")
                .rule_match(BetaFederationRuleMatch::new())
                .name("prod-deploy-pipeline")
                .oauth_scope("workspace:developer")
                .target(BetaFederationRuleTarget::service_account(
                    "svac_01SDCCSbTxrXDpWc1phhtcfK",
                ))
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .federation()
        .rules()
        .create(
            RuleCreateParams::builder()
                .issuer_id("fdis_01SDCCSbTxrXDpWc1phhtcfK")
                .rule_match(
                    BetaFederationRuleMatch::new()
                        .audience("audience")
                        .claims([
                            ("event_name".to_string(), "push".to_string()),
                            ("ref".to_string(), "refs/heads/main".to_string()),
                            ("repository_id".to_string(), "123456789".to_string()),
                            ("repository_owner_id".to_string(), "987654321".to_string()),
                        ])
                        .condition("condition")
                        .subject_prefix("subject_prefix"),
                )
                .name("prod-deploy-pipeline")
                .oauth_scope("workspace:developer")
                .target(
                    BetaServiceAccountTarget::new("svac_01SDCCSbTxrXDpWc1phhtcfK")
                        .service_account_name("service_account_name"),
                )
                .applies_to_all_workspaces(true)
                .attributes([("foo".to_string(), "string".to_string())])
                .description("description")
                .token_lifetime_seconds(60)
                .workspace_id("wrkspc_01AbCdEfGhJkLmNpQrStUvWx")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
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
        .organization()
        .federation()
        .rules()
        .retrieve(RuleRetrieveParams::new("federation_rule_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .federation()
        .rules()
        .retrieve(
            RuleRetrieveParams::new("federation_rule_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_federation_rule_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .federation()
        .rules()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("federation_rule_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .federation()
        .rules()
        .update(RuleUpdateParams::new("federation_rule_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .federation()
        .rules()
        .update(
            RuleUpdateParams::new("federation_rule_id")
                .applies_to_all_workspaces(true)
                .attributes([("foo".to_string(), "string".to_string())])
                .description("description")
                .rule_match(
                    BetaFederationRuleMatch::new()
                        .audience("audience")
                        .claims([("foo".to_string(), "string".to_string())])
                        .condition("condition")
                        .subject_prefix("subject_prefix"),
                )
                .name("x")
                .oauth_scope("x")
                .target(
                    BetaServiceAccountTarget::new("svac_01SDCCSbTxrXDpWc1phhtcfK")
                        .service_account_name("service_account_name"),
                )
                .token_lifetime_seconds(60)
                .workspace_id("workspace_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_federation_rule_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .federation()
        .rules()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("federation_rule_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .federation()
        .rules()
        .list(RuleListParams::new())
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .federation()
        .rules()
        .list(
            RuleListParams::new()
                .include_archived(true)
                .issuer_id("issuer_id")
                .limit(1)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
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
        .organization()
        .federation()
        .rules()
        .archive(RuleArchiveParams::new("federation_rule_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .federation()
        .rules()
        .archive(
            RuleArchiveParams::new("federation_rule_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_federation_rule_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .federation()
        .rules()
        .archive("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("federation_rule_id", result);
}
