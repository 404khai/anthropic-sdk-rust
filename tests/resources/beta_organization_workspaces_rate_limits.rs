// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::organization::workspaces::rate_limits::{
    BetaWorkspaceRateLimitType, BetaWorkspaceRateLimitUpdateValue, RateLimitListGroupType,
    RateLimitListParams, RateLimitUpdateParams,
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .rate_limits()
        .update(
            RateLimitUpdateParams::builder()
                .workspace_id("workspace_id")
                .rate_limit_id("rate_limit_id")
                .limits([BetaWorkspaceRateLimitUpdateValue::builder()
                    .limit_type(BetaWorkspaceRateLimitType::FastItpmca)
                    .value(0)
                    .build()])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .rate_limits()
        .update(
            RateLimitUpdateParams::builder()
                .workspace_id("")
                .rate_limit_id("rate_limit_id")
                .limits([BetaWorkspaceRateLimitUpdateValue::builder()
                    .limit_type(BetaWorkspaceRateLimitType::FastItpmca)
                    .value(0)
                    .build()])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn update_rejects_empty_rate_limit_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .rate_limits()
        .update(
            RateLimitUpdateParams::builder()
                .workspace_id("workspace_id")
                .rate_limit_id("")
                .limits([BetaWorkspaceRateLimitUpdateValue::builder()
                    .limit_type(BetaWorkspaceRateLimitType::FastItpmca)
                    .value(0)
                    .build()])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("rate_limit_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .workspaces()
        .rate_limits()
        .list(RateLimitListParams::new("workspace_id"))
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
        .workspaces()
        .rate_limits()
        .list(
            RateLimitListParams::new("workspace_id")
                .group_type(RateLimitListGroupType::Batch)
                .include_inherited(true)
                .limit(1)
                .page("page"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .workspaces()
        .rate_limits()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("workspace_id", result);
}
