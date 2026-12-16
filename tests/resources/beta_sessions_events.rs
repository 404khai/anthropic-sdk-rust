// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta,
        sessions::{
            BetaManagedAgentsDeltaType, BetaManagedAgentsListOrder,
            events::{
                BetaManagedAgentsEventParams, BetaManagedAgentsSessionEventType,
                BetaManagedAgentsUserContentBlock, EventListParams, EventSendParams,
                EventStreamParams,
            },
        },
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .events()
        .list(EventListParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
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
            .events()
            .list(EventListParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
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
        .events()
        .list(
            EventListParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .created_at_gt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_gte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .limit(0)
                .order(BetaManagedAgentsListOrder::Asc)
                .page("page")
                .types([BetaManagedAgentsSessionEventType::UserMessage])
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
        .events()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn send() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .events()
        .send(
            EventSendParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .events([BetaManagedAgentsEventParams::user_message([
                    BetaManagedAgentsUserContentBlock::text("Where is my order #1234?"),
                ])])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn send_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .sessions()
            .events()
            .send(
                EventSendParams::builder()
                    .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                    .events([BetaManagedAgentsEventParams::user_message([
                        BetaManagedAgentsUserContentBlock::text("Where is my order #1234?"),
                    ])])
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn send_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .events()
        .send(
            EventSendParams::builder()
                .session_id("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .events([BetaManagedAgentsEventParams::user_message([
                    BetaManagedAgentsUserContentBlock::text("Where is my order #1234?"),
                ])])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn send_rejects_empty_session_id() {
    let client = test_client();
    let result = client
        .beta()
        .sessions()
        .events()
        .send(
            EventSendParams::builder()
                .session_id("")
                .events([BetaManagedAgentsEventParams::user_message([
                    BetaManagedAgentsUserContentBlock::text("Where is my order #1234?"),
                ])])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}

#[tokio::test]
async fn stream() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .events()
        .stream(EventStreamParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn stream_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .sessions()
            .events()
            .stream(EventStreamParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "managed-agents-2026-04-01");
}

#[tokio::test]
async fn stream_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .sessions()
        .events()
        .stream(
            EventStreamParams::new("sesn_011CZkZAtmR3yMPDzynEDxu7")
                .event_deltas([BetaManagedAgentsDeltaType::AgentMessage])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn stream_rejects_empty_session_id() {
    let client = test_client();
    let result = client
        .beta()
        .sessions()
        .events()
        .stream("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("session_id", result);
}
