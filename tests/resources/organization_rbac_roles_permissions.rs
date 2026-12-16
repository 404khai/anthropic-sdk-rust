// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::rbac_roles::permissions::PermissionListParams;

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .rbac_roles()
        .permissions()
        .list(PermissionListParams::new("rbac_role_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .rbac_roles()
        .permissions()
        .list(
            PermissionListParams::new("rbac_role_id")
                .limit(1)
                .page("eyJjdXJzb3IiOiAicmJhY19yb2xlXzAxIn0"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_rbac_role_id() {
    let client = test_client();
    let result = client
        .organization()
        .rbac_roles()
        .permissions()
        .list("")
        .await;
    assert_refuses_empty("rbac_role_id", result);
}
