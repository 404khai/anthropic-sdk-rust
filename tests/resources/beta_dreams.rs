// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta,
        dreams::{
            BetaDreamInput, BetaDreamStatus, BetaOutputBehavior, DreamArchiveParams,
            DreamCancelParams, DreamCreateParams, DreamListParams, DreamRetrieveParams,
        },
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .dreams()
        .create(
            DreamCreateParams::builder()
                .inputs([BetaDreamInput::memory_store("x")])
                .model("string")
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
            .dreams()
            .create(
                DreamCreateParams::builder()
                    .inputs([BetaDreamInput::memory_store("x")])
                    .model("string")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "dreaming-2026-04-21");
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .dreams()
        .create(
            DreamCreateParams::builder()
                .inputs([BetaDreamInput::memory_store("x")])
                .model("string")
                .instructions("x")
                .output_behavior(BetaOutputBehavior::create_new())
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy")
                .build(),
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
        .dreams()
        .retrieve(DreamRetrieveParams::new("dream_id"))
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
            .dreams()
            .retrieve(DreamRetrieveParams::new("dream_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "dreaming-2026-04-21");
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .dreams()
        .retrieve(
            DreamRetrieveParams::new("dream_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_dream_id() {
    let client = test_client();
    let result = client
        .beta()
        .dreams()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("dream_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .dreams()
        .list(DreamListParams::new())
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
            .dreams()
            .list(DreamListParams::new())
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "dreaming-2026-04-21");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .dreams()
        .list(
            DreamListParams::new()
                .created_at_gt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .include_archived(true)
                .limit(0)
                .page("page")
                .statuses([BetaDreamStatus::Pending])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .dreams()
        .archive(DreamArchiveParams::new("dream_id"))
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
            .dreams()
            .archive(DreamArchiveParams::new("dream_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "dreaming-2026-04-21");
}

#[tokio::test]
async fn archive_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .dreams()
        .archive(
            DreamArchiveParams::new("dream_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn archive_rejects_empty_dream_id() {
    let client = test_client();
    let result = client
        .beta()
        .dreams()
        .archive("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("dream_id", result);
}

#[tokio::test]
async fn cancel() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .dreams()
        .cancel(DreamCancelParams::new("dream_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn cancel_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .dreams()
            .cancel(DreamCancelParams::new("dream_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "dreaming-2026-04-21");
}

#[tokio::test]
async fn cancel_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .dreams()
        .cancel(
            DreamCancelParams::new("dream_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn cancel_rejects_empty_dream_id() {
    let client = test_client();
    let result = client
        .beta()
        .dreams()
        .cancel("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("dream_id", result);
}
