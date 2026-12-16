// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::workspaces::rate_limits::{
    RateLimitListGroupType, RateLimitListParams, RateLimitUpdateParams, WorkspaceRateLimitType,
    WorkspaceRateLimitUpdateValue,
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .rate_limits()
        .update(
            RateLimitUpdateParams::builder()
                .workspace_id("workspace_id")
                .rate_limit_id("rate_limit_id")
                .limits([WorkspaceRateLimitUpdateValue::builder()
                    .limit_type(WorkspaceRateLimitType::FastItpmca)
                    .value(0)
                    .build()])
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .organization()
        .workspaces()
        .rate_limits()
        .update(
            RateLimitUpdateParams::builder()
                .workspace_id("")
                .rate_limit_id("rate_limit_id")
                .limits([WorkspaceRateLimitUpdateValue::builder()
                    .limit_type(WorkspaceRateLimitType::FastItpmca)
                    .value(0)
                    .build()])
                .build(),
        )
        .await;
    assert_refuses_empty("workspace_id", result);
}

#[tokio::test]
async fn update_rejects_empty_rate_limit_id() {
    let client = test_client();
    let result = client
        .organization()
        .workspaces()
        .rate_limits()
        .update(
            RateLimitUpdateParams::builder()
                .workspace_id("workspace_id")
                .rate_limit_id("")
                .limits([WorkspaceRateLimitUpdateValue::builder()
                    .limit_type(WorkspaceRateLimitType::FastItpmca)
                    .value(0)
                    .build()])
                .build(),
        )
        .await;
    assert_refuses_empty("rate_limit_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .workspaces()
        .rate_limits()
        .list(RateLimitListParams::new("workspace_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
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
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_workspace_id() {
    let client = test_client();
    let result = client
        .organization()
        .workspaces()
        .rate_limits()
        .list("")
        .await;
    assert_refuses_empty("workspace_id", result);
}
