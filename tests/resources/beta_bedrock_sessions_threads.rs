// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    bedrock::sessions::threads::{
        BedrockThreadArchiveParams, BedrockThreadListParams, BedrockThreadRetrieveParams,
    },
};

use crate::support::*;

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .threads()
        .retrieve(
            BedrockThreadRetrieveParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
            .sessions()
            .threads()
            .retrieve(
                BedrockThreadRetrieveParams::builder()
                    .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                    .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
                    .build(),
            )
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .threads()
        .retrieve(
            BedrockThreadRetrieveParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_session_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .threads()
        .retrieve(
            BedrockThreadRetrieveParams::builder()
                .session_id("")
                .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn retrieve_rejects_empty_thread_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .threads()
        .retrieve(
            BedrockThreadRetrieveParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .thread_id("")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("thread_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .threads()
        .list(BedrockThreadListParams::new(
            "sesn_011CZkZAtmR3yMPDzynEDxu7",
        ))
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
            .sessions()
            .threads()
            .list(BedrockThreadListParams::new(
                "sesn_011CZkZAtmR3yMPDzynEDxu7",
            ))
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .threads()
        .list(
            BedrockThreadListParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .limit(0)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_session_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .threads()
        .list("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .threads()
        .archive(
            BedrockThreadArchiveParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
            .sessions()
            .threads()
            .archive(
                BedrockThreadArchiveParams::builder()
                    .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                    .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
                    .build(),
            )
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn archive_with_all_params() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .threads()
        .archive(
            BedrockThreadArchiveParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_session_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .threads()
        .archive(
            BedrockThreadArchiveParams::builder()
                .session_id("")
                .thread_id("sthr_011CZkZVWa6oJjw1rgXZpnBt")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn archive_rejects_empty_thread_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .threads()
        .archive(
            BedrockThreadArchiveParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .thread_id("")
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("thread_id", result);
}
