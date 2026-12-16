// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta,
        vaults::credentials::{
            BetaManagedAgentsMcpOAuthRefreshUpdateParams, BetaManagedAgentsMcpOAuthUpdateParams,
            BetaManagedAgentsStaticBearerCreateParams,
            BetaManagedAgentsTokenEndpointAuthBasicUpdateParam, CredentialArchiveParams,
            CredentialCreateParams, CredentialDeleteParams, CredentialListParams,
            CredentialMcpOAuthValidateParams, CredentialRetrieveParams, CredentialUpdateParams,
        },
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .credentials()
        .create(
            CredentialCreateParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .auth(
                    BetaManagedAgentsStaticBearerCreateParams::builder()
                        .token("bearer_exampletoken")
                        .mcp_server_url("https://example-server.modelcontextprotocol.io/sse")
                        .build(),
                )
                .build(),
        )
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
            .credentials()
            .create(
                CredentialCreateParams::builder()
                    .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                    .auth(
                        BetaManagedAgentsStaticBearerCreateParams::builder()
                            .token("bearer_exampletoken")
                            .mcp_server_url("https://example-server.modelcontextprotocol.io/sse")
                            .build(),
                    )
                    .build(),
            )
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
        .credentials()
        .create(
            CredentialCreateParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .auth(
                    BetaManagedAgentsStaticBearerCreateParams::builder()
                        .token("bearer_exampletoken")
                        .mcp_server_url("https://example-server.modelcontextprotocol.io/sse")
                        .build(),
                )
                .display_name("Example credential")
                .metadata([("environment".to_string(), "production".to_string())])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_rejects_empty_vault_id() {
    let client = test_client();
    let result = client
        .beta()
        .vaults()
        .credentials()
        .create(
            CredentialCreateParams::builder()
                .vault_id("")
                .auth(
                    BetaManagedAgentsStaticBearerCreateParams::builder()
                        .token("bearer_exampletoken")
                        .mcp_server_url("https://example-server.modelcontextprotocol.io/sse")
                        .build(),
                )
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("vault_id", result);
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .credentials()
        .retrieve(
            CredentialRetrieveParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                .build(),
        )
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
            .credentials()
            .retrieve(
                CredentialRetrieveParams::builder()
                    .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                    .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                    .build(),
            )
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
        .credentials()
        .retrieve(
            CredentialRetrieveParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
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
        .credentials()
        .retrieve(
            CredentialRetrieveParams::builder()
                .vault_id("")
                .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("vault_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_credential_id() {
    let client = test_client();
    let result = client
        .beta()
        .vaults()
        .credentials()
        .retrieve(
            CredentialRetrieveParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .credential_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("credential_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .credentials()
        .update(
            CredentialUpdateParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                .build(),
        )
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
            .credentials()
            .update(
                CredentialUpdateParams::builder()
                    .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                    .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                    .build(),
            )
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
        .credentials()
        .update(
            CredentialUpdateParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                .auth(
                    BetaManagedAgentsMcpOAuthUpdateParams::new()
                        .access_token("access_token")
                        .expires_at(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                        .refresh(
                            BetaManagedAgentsMcpOAuthRefreshUpdateParams::new()
                                .refresh_token("x")
                                .scope("scope")
                                .token_endpoint_auth(
                                    BetaManagedAgentsTokenEndpointAuthBasicUpdateParam::new()
                                        .client_secret("x"),
                                ),
                        ),
                )
                .display_name("Example credential")
                .metadata([("environment".to_string(), Some("production".to_string()))])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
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
        .credentials()
        .update(
            CredentialUpdateParams::builder()
                .vault_id("")
                .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("vault_id", result);
}

#[tokio::test]
async fn update_rejects_empty_credential_id() {
    let client = test_client();
    let result = client
        .beta()
        .vaults()
        .credentials()
        .update(
            CredentialUpdateParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .credential_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("credential_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .credentials()
        .list(CredentialListParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv"))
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
            .credentials()
            .list(CredentialListParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv"))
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
        .credentials()
        .list(
            CredentialListParams::new("vlt_011CZkZDLs7fYzm1hXNPeRjv")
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
async fn list_rejects_empty_vault_id() {
    let client = test_client();
    let result = client
        .beta()
        .vaults()
        .credentials()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("vault_id", result);
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .credentials()
        .delete(
            CredentialDeleteParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                .build(),
        )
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
            .credentials()
            .delete(
                CredentialDeleteParams::builder()
                    .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                    .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                    .build(),
            )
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
        .credentials()
        .delete(
            CredentialDeleteParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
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
        .credentials()
        .delete(
            CredentialDeleteParams::builder()
                .vault_id("")
                .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("vault_id", result);
}

#[tokio::test]
async fn delete_rejects_empty_credential_id() {
    let client = test_client();
    let result = client
        .beta()
        .vaults()
        .credentials()
        .delete(
            CredentialDeleteParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .credential_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("credential_id", result);
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .credentials()
        .archive(
            CredentialArchiveParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                .build(),
        )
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
            .credentials()
            .archive(
                CredentialArchiveParams::builder()
                    .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                    .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                    .build(),
            )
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
        .credentials()
        .archive(
            CredentialArchiveParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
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
        .credentials()
        .archive(
            CredentialArchiveParams::builder()
                .vault_id("")
                .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("vault_id", result);
}

#[tokio::test]
async fn archive_rejects_empty_credential_id() {
    let client = test_client();
    let result = client
        .beta()
        .vaults()
        .credentials()
        .archive(
            CredentialArchiveParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .credential_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("credential_id", result);
}

#[tokio::test]
async fn mcp_oauth_validate() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .credentials()
        .mcp_oauth_validate(
            CredentialMcpOAuthValidateParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn mcp_oauth_validate_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .vaults()
            .credentials()
            .mcp_oauth_validate(
                CredentialMcpOAuthValidateParams::builder()
                    .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                    .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn mcp_oauth_validate_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .vaults()
        .credentials()
        .mcp_oauth_validate(
            CredentialMcpOAuthValidateParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn mcp_oauth_validate_rejects_empty_vault_id() {
    let client = test_client();
    let result = client
        .beta()
        .vaults()
        .credentials()
        .mcp_oauth_validate(
            CredentialMcpOAuthValidateParams::builder()
                .vault_id("")
                .credential_id("vcrd_011CZkZEMt8gZan2iYPQfSkw")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("vault_id", result);
}

#[tokio::test]
async fn mcp_oauth_validate_rejects_empty_credential_id() {
    let client = test_client();
    let result = client
        .beta()
        .vaults()
        .credentials()
        .mcp_oauth_validate(
            CredentialMcpOAuthValidateParams::builder()
                .vault_id("vlt_011CZkZDLs7fYzm1hXNPeRjv")
                .credential_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("credential_id", result);
}
