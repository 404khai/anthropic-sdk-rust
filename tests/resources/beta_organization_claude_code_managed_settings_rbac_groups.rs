// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::claude_code::managed_settings::rbac_groups::{
        RbacGroupDeleteParams, RbacGroupListParams, RbacGroupRetrieveParams, RbacGroupSetParams,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_code()
        .managed_settings()
        .rbac_groups()
        .retrieve(RbacGroupRetrieveParams::new("rbac_group_id"))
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
            .claude_code()
            .managed_settings()
            .rbac_groups()
            .retrieve(RbacGroupRetrieveParams::new("rbac_group_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "ce-claude-code-managed-settings-2026-10-06"
    );
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_code()
        .managed_settings()
        .rbac_groups()
        .retrieve(
            RbacGroupRetrieveParams::new("rbac_group_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_rbac_group_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_code()
        .managed_settings()
        .rbac_groups()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("rbac_group_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_code()
        .managed_settings()
        .rbac_groups()
        .list(RbacGroupListParams::new())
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
            .claude_code()
            .managed_settings()
            .rbac_groups()
            .list(RbacGroupListParams::new())
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "ce-claude-code-managed-settings-2026-10-06"
    );
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_code()
        .managed_settings()
        .rbac_groups()
        .list(
            RbacGroupListParams::new()
                .limit(1)
                .page("page")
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
        .claude_code()
        .managed_settings()
        .rbac_groups()
        .delete(RbacGroupDeleteParams::new("rbac_group_id"))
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
            .claude_code()
            .managed_settings()
            .rbac_groups()
            .delete(RbacGroupDeleteParams::new("rbac_group_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "ce-claude-code-managed-settings-2026-10-06"
    );
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_code()
        .managed_settings()
        .rbac_groups()
        .delete(
            RbacGroupDeleteParams::new("rbac_group_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_rbac_group_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_code()
        .managed_settings()
        .rbac_groups()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("rbac_group_id", result);
}

#[tokio::test]
async fn set() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_code()
        .managed_settings()
        .rbac_groups()
        .set(
            RbacGroupSetParams::builder()
                .rbac_group_id("rbac_group_id")
                .settings(serde_json::json!({ "foo": "bar" }))
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn set_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .claude_code()
            .managed_settings()
            .rbac_groups()
            .set(
                RbacGroupSetParams::builder()
                    .rbac_group_id("rbac_group_id")
                    .settings(serde_json::json!({ "foo": "bar" }))
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "ce-claude-code-managed-settings-2026-10-06"
    );
}

#[tokio::test]
async fn set_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_code()
        .managed_settings()
        .rbac_groups()
        .set(
            RbacGroupSetParams::builder()
                .rbac_group_id("rbac_group_id")
                .settings(serde_json::json!({ "foo": "bar" }))
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn set_rejects_empty_rbac_group_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_code()
        .managed_settings()
        .rbac_groups()
        .set(
            RbacGroupSetParams::builder()
                .rbac_group_id("")
                .settings(serde_json::json!({ "foo": "bar" }))
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("rbac_group_id", result);
}
