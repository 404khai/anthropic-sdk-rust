// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta,
        bedrock::sessions::{
            BetaManagedAgentsBedrockDeltaType,
            events::{
                BedrockEventListParams, BedrockEventSendParams, BedrockEventStreamParams,
                BetaManagedAgentsBedrockEventParams, BetaManagedAgentsBedrockSessionEventType,
                BetaManagedAgentsBedrockUserContentBlock,
            },
        },
        sessions::BetaManagedAgentsListOrder,
    },
};

use crate::support::*;

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .events()
        .list(BedrockEventListParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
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
            .events()
            .list(BedrockEventListParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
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
        .events()
        .list(
            BedrockEventListParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .created_at_gt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_gte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .limit(0)
                .order(BetaManagedAgentsListOrder::Asc)
                .page("page")
                .types([BetaManagedAgentsBedrockSessionEventType::UserMessage])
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
        .events()
        .list("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn send() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .events()
        .send(
            BedrockEventSendParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .events([BetaManagedAgentsBedrockEventParams::user_message([
                    BetaManagedAgentsBedrockUserContentBlock::text("Summarize claim 2291."),
                ])])
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn send_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
            .sessions()
            .events()
            .send(
                BedrockEventSendParams::builder()
                    .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                    .events([BetaManagedAgentsBedrockEventParams::user_message([
                        BetaManagedAgentsBedrockUserContentBlock::text("Summarize claim 2291."),
                    ])])
                    .build(),
            )
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn send_with_all_params() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .events()
        .send(
            BedrockEventSendParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .events([BetaManagedAgentsBedrockEventParams::user_message([
                    BetaManagedAgentsBedrockUserContentBlock::text("Summarize claim 2291."),
                ])])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn send_rejects_empty_session_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .events()
        .send(
            BedrockEventSendParams::builder()
                .session_id("")
                .events([BetaManagedAgentsBedrockEventParams::user_message([
                    BetaManagedAgentsBedrockUserContentBlock::text("Summarize claim 2291."),
                ])])
                .build(),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn stream() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .events()
        .stream(BedrockEventStreamParams::new(
            "sesn_011CZkZAtmR3yMPDzynEDxu7",
        ))
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn stream_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
            .sessions()
            .events()
            .stream(BedrockEventStreamParams::new(
                "sesn_011CZkZAtmR3yMPDzynEDxu7",
            ))
            .options(route(&[("beta", "true"), ("bedrock", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn stream_with_all_params() {
    let Some(client) = mock_client() else { return };
    anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .events()
        .stream(
            BedrockEventStreamParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .event_deltas([BetaManagedAgentsBedrockDeltaType::AgentMessage])
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn stream_rejects_empty_session_id() {
    let client = test_client();
    let result = anthropic::resources::beta::bedrock::Bedrock::new(client.clone())
        .sessions()
        .events()
        .stream("")
        .options(route(&[("beta", "true"), ("bedrock", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}
