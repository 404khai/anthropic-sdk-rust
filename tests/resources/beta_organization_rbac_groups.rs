// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::organization::rbac_groups::{
    RbacGroupCreateParams, RbacGroupDeleteParams, RbacGroupListParams, RbacGroupRetrieveParams,
    RbacGroupUpdateParams,
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .rbac_groups()
        .create(RbacGroupCreateParams::new("Engineering"))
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
        .rbac_groups()
        .retrieve(RbacGroupRetrieveParams::new("rbac_group_id"))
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
        .rbac_groups()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("rbac_group_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .rbac_groups()
        .update(RbacGroupUpdateParams::new("rbac_group_id"))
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
        .rbac_groups()
        .update(RbacGroupUpdateParams::new("rbac_group_id").name("Engineering"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_rbac_group_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .rbac_groups()
        .update("")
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
        .rbac_groups()
        .list(RbacGroupListParams::new())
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
        .rbac_groups()
        .list(
            RbacGroupListParams::new()
                .limit(1)
                .page("eyJjdXJzb3IiOiAicmJhY19ncm91cF8wMSJ9"),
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
        .rbac_groups()
        .delete(RbacGroupDeleteParams::new("rbac_group_id"))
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
        .rbac_groups()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("rbac_group_id", result);
}
