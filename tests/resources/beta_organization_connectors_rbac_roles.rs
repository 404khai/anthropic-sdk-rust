// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta, organization::connectors::rbac_roles::RbacRoleListParams,
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connectors()
        .rbac_roles()
        .list(RbacRoleListParams::new("connector_id"))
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
            .connectors()
            .rbac_roles()
            .list(RbacRoleListParams::new("connector_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "ce-connectors-2026-09-16");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .connectors()
        .rbac_roles()
        .list(
            RbacRoleListParams::new("connector_id")
                .limit(1)
                .organization_id("organization_id")
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_connector_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .connectors()
        .rbac_roles()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("connector_id", result);
}
