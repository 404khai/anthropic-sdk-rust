// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::spend_limits::{
        BetaSpendLimitPeriod, SpendLimitDeleteParams, SpendLimitListParams,
        SpendLimitListScopeTypeItem, SpendLimitRetrieveParams, SpendLimitSetParams,
        SpendLimitSetScope,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .spend_limits()
        .retrieve(SpendLimitRetrieveParams::new("spend_limit_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_spend_limit_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .spend_limits()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("spend_limit_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .spend_limits()
        .list(SpendLimitListParams::new())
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
            .spend_limits()
            .list(SpendLimitListParams::new())
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "spend-limit-reads-2026-09-26");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .spend_limits()
        .list(
            SpendLimitListParams::new()
                .limit(1)
                .page("page")
                .scope_type([SpendLimitListScopeTypeItem::Organization])
                .workspace_id("workspace_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .spend_limits()
        .delete(SpendLimitDeleteParams::new("spend_limit_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_spend_limit_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .spend_limits()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("spend_limit_id", result);
}

#[tokio::test]
async fn set() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .spend_limits()
        .set(
            SpendLimitSetParams::builder()
                .amount("50000")
                .scope(SpendLimitSetScope::user("user_01WxYzAbCdEfGhJkMnPqRsTu"))
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn set_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .spend_limits()
        .set(
            SpendLimitSetParams::builder()
                .amount("50000")
                .scope(SpendLimitSetScope::user("user_01WxYzAbCdEfGhJkMnPqRsTu"))
                .period(BetaSpendLimitPeriod::Monthly)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}
