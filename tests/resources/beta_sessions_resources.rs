// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    sessions::{
        BetaManagedAgentsFileResourceParams,
        resources::{
            ResourceAddBody, ResourceAddParams, ResourceDeleteParams, ResourceListParams,
            ResourceRetrieveParams, ResourceUpdateParams,
        },
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .resources()
        .retrieve(
            ResourceRetrieveParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .resource_id("sesrsc_011CZkZBJq5dWxk9fVLNcPht")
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
            .sessions()
            .resources()
            .retrieve(
                ResourceRetrieveParams::builder()
                    .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                    .resource_id("sesrsc_011CZkZBJq5dWxk9fVLNcPht")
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
        .sessions()
        .resources()
        .retrieve(
            ResourceRetrieveParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .resource_id("sesrsc_011CZkZBJq5dWxk9fVLNcPht")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_session_id() {
    let client = test_client();
    let result = client
        .beta()
        .sessions()
        .resources()
        .retrieve(
            ResourceRetrieveParams::builder()
                .session_id("")
                .resource_id("sesrsc_011CZkZBJq5dWxk9fVLNcPht")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_resource_id() {
    let client = test_client();
    let result = client
        .beta()
        .sessions()
        .resources()
        .retrieve(
            ResourceRetrieveParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .resource_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("resource_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .resources()
        .update(
            ResourceUpdateParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .resource_id("sesrsc_011CZkZBJq5dWxk9fVLNcPht")
                .authorization_token("ghp_exampletoken")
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
            .sessions()
            .resources()
            .update(
                ResourceUpdateParams::builder()
                    .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                    .resource_id("sesrsc_011CZkZBJq5dWxk9fVLNcPht")
                    .authorization_token("ghp_exampletoken")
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
        .sessions()
        .resources()
        .update(
            ResourceUpdateParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .resource_id("sesrsc_011CZkZBJq5dWxk9fVLNcPht")
                .authorization_token("ghp_exampletoken")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_session_id() {
    let client = test_client();
    let result = client
        .beta()
        .sessions()
        .resources()
        .update(
            ResourceUpdateParams::builder()
                .session_id("")
                .resource_id("sesrsc_011CZkZBJq5dWxk9fVLNcPht")
                .authorization_token("ghp_exampletoken")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn update_rejects_empty_resource_id() {
    let client = test_client();
    let result = client
        .beta()
        .sessions()
        .resources()
        .update(
            ResourceUpdateParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .resource_id("")
                .authorization_token("ghp_exampletoken")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("resource_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .resources()
        .list(ResourceListParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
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
            .sessions()
            .resources()
            .list(ResourceListParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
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
        .sessions()
        .resources()
        .list(
            ResourceListParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7")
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
async fn list_rejects_empty_session_id() {
    let client = test_client();
    let result = client
        .beta()
        .sessions()
        .resources()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .resources()
        .delete(
            ResourceDeleteParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .resource_id("sesrsc_011CZkZBJq5dWxk9fVLNcPht")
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
            .sessions()
            .resources()
            .delete(
                ResourceDeleteParams::builder()
                    .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                    .resource_id("sesrsc_011CZkZBJq5dWxk9fVLNcPht")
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
        .sessions()
        .resources()
        .delete(
            ResourceDeleteParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .resource_id("sesrsc_011CZkZBJq5dWxk9fVLNcPht")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_session_id() {
    let client = test_client();
    let result = client
        .beta()
        .sessions()
        .resources()
        .delete(
            ResourceDeleteParams::builder()
                .session_id("")
                .resource_id("sesrsc_011CZkZBJq5dWxk9fVLNcPht")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn delete_rejects_empty_resource_id() {
    let client = test_client();
    let result = client
        .beta()
        .sessions()
        .resources()
        .delete(
            ResourceDeleteParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .resource_id("")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("resource_id", result);
}

#[tokio::test]
async fn add() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .resources()
        .add(
            ResourceAddParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .body(ResourceAddBody::file("file_011CNha8iCJcU1wXNR6q4V8w"))
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn add_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .sessions()
            .resources()
            .add(
                ResourceAddParams::builder()
                    .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                    .body(ResourceAddBody::file("file_011CNha8iCJcU1wXNR6q4V8w"))
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn add_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .resources()
        .add(
            ResourceAddParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .body(
                    BetaManagedAgentsFileResourceParams::new("file_011CNha8iCJcU1wXNR6q4V8w")
                        .mount_path("/uploads/receipt.pdf"),
                )
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn add_rejects_empty_session_id() {
    let client = test_client();
    let result = client
        .beta()
        .sessions()
        .resources()
        .add(
            ResourceAddParams::builder()
                .session_id("")
                .body(ResourceAddBody::file("file_011CNha8iCJcU1wXNR6q4V8w"))
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}
