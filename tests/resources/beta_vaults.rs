// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    vaults::{
        VaultArchiveParams, VaultCreateParams, VaultDeleteParams, VaultListParams,
        VaultRetrieveParams, VaultUpdateParams,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .create(VaultCreateParams::new("Example vault"))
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
            .vaults()
            .create(VaultCreateParams::new("Example vault"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .create(
            VaultCreateParams::new("Example vault")
                .metadata([("environment".to_string(), "production".to_string())])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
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
        .vaults()
        .retrieve(VaultRetrieveParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv"))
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
            .vaults()
            .retrieve(VaultRetrieveParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .retrieve(
            VaultRetrieveParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_vault_id() {
    let client = test_client();
    let result = client
        .beta()
        .vaults()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("vault_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .update(VaultUpdateParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv"))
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
            .vaults()
            .update(VaultUpdateParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .update(
            VaultUpdateParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .display_name("Example vault")
                .metadata([("environment".to_string(), Some("production".to_string()))])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_vault_id() {
    let client = test_client();
    let result = client
        .beta()
        .vaults()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("vault_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .list(VaultListParams::new())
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
            .vaults()
            .list(VaultListParams::new())
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .list(
            VaultListParams::new()
                .include_archived(true)
                .limit(0)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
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
        .vaults()
        .delete(VaultDeleteParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv"))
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
            .vaults()
            .delete(VaultDeleteParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .delete(
            VaultDeleteParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_vault_id() {
    let client = test_client();
    let result = client
        .beta()
        .vaults()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("vault_id", result);
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .archive(VaultArchiveParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .vaults()
            .archive(VaultArchiveParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn archive_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .archive(
            VaultArchiveParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_vault_id() {
    let client = test_client();
    let result = client
        .beta()
        .vaults()
        .archive("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("vault_id", result);
}
