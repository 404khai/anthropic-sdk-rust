// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::federation::rules::{
    FederationRuleMatch, FederationRuleTarget, RuleArchiveParams, RuleCreateParams, RuleListParams,
    RuleRetrieveParams, RuleUpdateParams, ServiceAccountTarget,
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .federation()
        .rules()
        .create(
            RuleCreateParams::builder()
                .issuer_id("fdis_01SDCCSbTxrXDpWc1phhtcfK")
                .rule_match(FederationRuleMatch::new())
                .name("prod-deploy-pipeline")
                .oauth_scope("workspace:developer")
                .target(FederationRuleTarget::service_account(
                    "svac_01SDCCSbTxrXDpWc1phhtcfK",
                ))
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .federation()
        .rules()
        .create(
            RuleCreateParams::builder()
                .issuer_id("fdis_01SDCCSbTxrXDpWc1phhtcfK")
                .rule_match(
                    FederationRuleMatch::new()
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
                    ServiceAccountTarget::new("svac_01SDCCSbTxrXDpWc1phhtcfK")
                        .service_account_name("service_account_name"),
                )
                .applies_to_all_workspaces(true)
                .description("description")
                .token_lifetime_seconds(60)
                .workspace_id("wrkspc_01AbCdEfGhJkLmNpQrStUvWx")
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .federation()
        .rules()
        .retrieve(RuleRetrieveParams::new("federation_rule_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_federation_rule_id() {
    let client = test_client();
    let result = client
        .organization()
        .federation()
        .rules()
        .retrieve("")
        .await;
    assert_refuses_empty("federation_rule_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .federation()
        .rules()
        .update(RuleUpdateParams::new("federation_rule_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .federation()
        .rules()
        .update(
            RuleUpdateParams::new("federation_rule_id")
                .applies_to_all_workspaces(true)
                .description("description")
                .rule_match(
                    FederationRuleMatch::new()
                        .audience("audience")
                        .claims([("foo".to_string(), "string".to_string())])
                        .condition("condition")
                        .subject_prefix("subject_prefix"),
                )
                .name("x")
                .oauth_scope("x")
                .target(
                    ServiceAccountTarget::new("svac_01SDCCSbTxrXDpWc1phhtcfK")
                        .service_account_name("service_account_name"),
                )
                .token_lifetime_seconds(60)
                .workspace_id("workspace_id"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_federation_rule_id() {
    let client = test_client();
    let result = client.organization().federation().rules().update("").await;
    assert_refuses_empty("federation_rule_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .federation()
        .rules()
        .list(RuleListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .federation()
        .rules()
        .list(
            RuleListParams::new()
                .include_archived(true)
                .issuer_id("issuer_id")
                .limit(1)
                .page("page"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .federation()
        .rules()
        .archive(RuleArchiveParams::new("federation_rule_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_federation_rule_id() {
    let client = test_client();
    let result = client.organization().federation().rules().archive("").await;
    assert_refuses_empty("federation_rule_id", result);
}
