// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::claude_tag::{
        BetaClaudeTagGuestPolicy, BetaClaudeTagReplyMode, BetaClaudeTagSettingsUpdate,
        slack_workspaces::{
            SlackWorkspaceListParams, SlackWorkspaceRetrieveParams, SlackWorkspaceUpdateParams,
        },
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .slack_workspaces()
        .retrieve(SlackWorkspaceRetrieveParams::new(
            "slws_01Hq8TzW5mKc2YbX7vNd4RfJ",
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
            .organization()
            .claude_tag()
            .slack_workspaces()
            .retrieve(SlackWorkspaceRetrieveParams::new(
                "slws_01Hq8TzW5mKc2YbX7vNd4RfJ",
            ))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "experimental-claude-tag-2026-10-21"
    );
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .slack_workspaces()
        .retrieve(
            SlackWorkspaceRetrieveParams::new("slws_01Hq8TzW5mKc2YbX7vNd4RfJ")
                .include_inherited(true)
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_tag()
        .slack_workspaces()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .slack_workspaces()
        .update(
            SlackWorkspaceUpdateParams::builder()
                .id("slws_01Hq8TzW5mKc2YbX7vNd4RfJ")
                .settings(BetaClaudeTagSettingsUpdate::new())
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
            .organization()
            .claude_tag()
            .slack_workspaces()
            .update(
                SlackWorkspaceUpdateParams::builder()
                    .id("slws_01Hq8TzW5mKc2YbX7vNd4RfJ")
                    .settings(BetaClaudeTagSettingsUpdate::new())
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "experimental-claude-tag-2026-10-21"
    );
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .slack_workspaces()
        .update(
            SlackWorkspaceUpdateParams::builder()
                .id("slws_01Hq8TzW5mKc2YbX7vNd4RfJ")
                .settings(
                    BetaClaudeTagSettingsUpdate::new()
                        .enabled(true)
                        .environment_id("x")
                        .guest_policy(BetaClaudeTagGuestPolicy::allow())
                        .instructions("Keep replies short.")
                        .model("x")
                        .reply_mode(BetaClaudeTagReplyMode::automatic()),
                )
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_tag()
        .slack_workspaces()
        .update(
            SlackWorkspaceUpdateParams::builder()
                .id("")
                .settings(BetaClaudeTagSettingsUpdate::new())
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .slack_workspaces()
        .list(SlackWorkspaceListParams::new())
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
            .organization()
            .claude_tag()
            .slack_workspaces()
            .list(SlackWorkspaceListParams::new())
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(
        headers["anthropic-beta"],
        "experimental-claude-tag-2026-10-21"
    );
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .slack_workspaces()
        .list(
            SlackWorkspaceListParams::new()
                .include_inherited(true)
                .limit(0)
                .page("page")
                .slack_workspace_id("slack_workspace_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}
