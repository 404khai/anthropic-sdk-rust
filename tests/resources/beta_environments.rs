// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    environments::{
        BetaCloudConfigParams, BetaLimitedNetworkParams, BetaPackagesParams,
        EnvironmentArchiveParams, EnvironmentCreateParams, EnvironmentCreateScope,
        EnvironmentDeleteParams, EnvironmentListParams, EnvironmentRetrieveParams,
        EnvironmentUpdateParams, EnvironmentUpdateScope,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .create(EnvironmentCreateParams::new("python-data-analysis"))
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
            .environments()
            .create(EnvironmentCreateParams::new("python-data-analysis"))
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
        .environments()
        .create(
            EnvironmentCreateParams::new("python-data-analysis")
                .config(
                    BetaCloudConfigParams::new()
                        .networking(
                            BetaLimitedNetworkParams::new()
                                .allow_mcp_servers(true)
                                .allow_package_managers(true)
                                .allowed_hosts(["api.example.com"]),
                        )
                        .packages(
                            BetaPackagesParams::new()
                                .apt(["string"])
                                .cargo(["string"])
                                .gem(["string"])
                                .go(["string"])
                                .npm(["string"])
                                .pip(["pandas", "numpy"]),
                        ),
                )
                .description("Python environment with data-analysis packages.")
                .metadata([("foo".to_string(), "string".to_string())])
                .scope(EnvironmentCreateScope::Organization)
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
        .environments()
        .retrieve(EnvironmentRetrieveParams::new(
            "env_011CZkZ9X2dpNyB7HsEFoRfW",
        ))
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
            .environments()
            .retrieve(EnvironmentRetrieveParams::new(
                "env_011CZkZ9X2dpNyB7HsEFoRfW",
            ))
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
        .environments()
        .retrieve(
            EnvironmentRetrieveParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_environment_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("environment_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .update(EnvironmentUpdateParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW"))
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
            .environments()
            .update(EnvironmentUpdateParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW"))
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
        .environments()
        .update(
            EnvironmentUpdateParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .config(
                    BetaCloudConfigParams::new()
                        .networking(
                            BetaLimitedNetworkParams::new()
                                .allow_mcp_servers(true)
                                .allow_package_managers(true)
                                .allowed_hosts(["api.example.com"]),
                        )
                        .packages(
                            BetaPackagesParams::new()
                                .apt(["string"])
                                .cargo(["string"])
                                .gem(["string"])
                                .go(["string"])
                                .npm(["string"])
                                .pip(["pandas", "numpy"]),
                        ),
                )
                .description("Python environment with data-analysis packages.")
                .metadata([("foo".to_string(), Some("string".to_string()))])
                .name("x")
                .scope(EnvironmentUpdateScope::Organization)
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_environment_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("environment_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .list(EnvironmentListParams::new())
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
            .environments()
            .list(EnvironmentListParams::new())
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
        .environments()
        .list(
            EnvironmentListParams::new()
                .include_archived(true)
                .limit(1)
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
        .environments()
        .delete(EnvironmentDeleteParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW"))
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
            .environments()
            .delete(EnvironmentDeleteParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW"))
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
        .environments()
        .delete(
            EnvironmentDeleteParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_environment_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("environment_id", result);
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .environments()
        .archive(EnvironmentArchiveParams::new(
            "env_011CZkZ9X2dpNyB7HsEFoRfW",
        ))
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
            .environments()
            .archive(EnvironmentArchiveParams::new(
                "env_011CZkZ9X2dpNyB7HsEFoRfW",
            ))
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
        .environments()
        .archive(
            EnvironmentArchiveParams::new("env_011CZkZ9X2dpNyB7HsEFoRfW")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_environment_id() {
    let client = test_client();
    let result = client
        .beta()
        .environments()
        .archive("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("environment_id", result);
}
