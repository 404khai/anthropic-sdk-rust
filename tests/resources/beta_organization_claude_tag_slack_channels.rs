// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::claude_tag::{
        BetaClaudeTagGuestPolicy, BetaClaudeTagReplyMode, BetaClaudeTagSettingsCreate,
        BetaClaudeTagSettingsUpdate, BetaClaudeTagSlackChannelIdentifiers,
        slack_channels::{
            SlackChannelCreateParams, SlackChannelDeleteParams, SlackChannelListParams,
            SlackChannelRetrieveParams, SlackChannelUpdateParams,
        },
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .slack_channels()
        .create(SlackChannelCreateParams::new(
            BetaClaudeTagSlackChannelIdentifiers::builder()
                .workspace_id("T0123ABCD")
                .channel_id("C0456EFGH")
                .build(),
        ))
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
            .organization()
            .claude_tag()
            .slack_channels()
            .create(SlackChannelCreateParams::new(
                BetaClaudeTagSlackChannelIdentifiers::builder()
                    .workspace_id("T0123ABCD")
                    .channel_id("C0456EFGH")
                    .build(),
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
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .slack_channels()
        .create(
            SlackChannelCreateParams::new(
                BetaClaudeTagSlackChannelIdentifiers::builder()
                    .workspace_id("T0123ABCD")
                    .channel_id("C0456EFGH")
                    .build(),
            )
            .settings(
                BetaClaudeTagSettingsCreate::new()
                    .enabled(true)
                    .environment_id("x")
                    .guest_policy(BetaClaudeTagGuestPolicy::allow())
                    .instructions("Keep replies short.")
                    .model("x")
                    .reply_mode(BetaClaudeTagReplyMode::automatic()),
            )
            .betas([AnthropicBeta::ComputerUse2024_10_22]),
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
        .organization()
        .claude_tag()
        .slack_channels()
        .retrieve(SlackChannelRetrieveParams::new(
            "slch_01SvpyRQK3nN6eH9uhRA7n1q",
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
            .slack_channels()
            .retrieve(SlackChannelRetrieveParams::new(
                "slch_01SvpyRQK3nN6eH9uhRA7n1q",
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
        .slack_channels()
        .retrieve(
            SlackChannelRetrieveParams::new("slch_01SvpyRQK3nN6eH9uhRA7n1q")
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
        .slack_channels()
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
        .slack_channels()
        .update(
            SlackChannelUpdateParams::builder()
                .id("slch_01SvpyRQK3nN6eH9uhRA7n1q")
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
            .slack_channels()
            .update(
                SlackChannelUpdateParams::builder()
                    .id("slch_01SvpyRQK3nN6eH9uhRA7n1q")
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
        .slack_channels()
        .update(
            SlackChannelUpdateParams::builder()
                .id("slch_01SvpyRQK3nN6eH9uhRA7n1q")
                .settings(
                    BetaClaudeTagSettingsUpdate::new()
                        .enabled(true)
                        .environment_id("x")
                        .guest_policy(BetaClaudeTagGuestPolicy::allow())
                        .instructions("instructions")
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
        .slack_channels()
        .update(
            SlackChannelUpdateParams::builder()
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
        .slack_channels()
        .list(SlackChannelListParams::new("slack_workspace_id"))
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
            .slack_channels()
            .list(SlackChannelListParams::new("slack_workspace_id"))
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
        .slack_channels()
        .list(
            SlackChannelListParams::new("slack_workspace_id")
                .include_inherited(true)
                .limit(0)
                .page("page")
                .slack_channel_id("slack_channel_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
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
        .claude_tag()
        .slack_channels()
        .delete(SlackChannelDeleteParams::new(
            "slch_01SvpyRQK3nN6eH9uhRA7n1q",
        ))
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
            .organization()
            .claude_tag()
            .slack_channels()
            .delete(SlackChannelDeleteParams::new(
                "slch_01SvpyRQK3nN6eH9uhRA7n1q",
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
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .claude_tag()
        .slack_channels()
        .delete(
            SlackChannelDeleteParams::new("slch_01SvpyRQK3nN6eH9uhRA7n1q")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .claude_tag()
        .slack_channels()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("id", result);
}
