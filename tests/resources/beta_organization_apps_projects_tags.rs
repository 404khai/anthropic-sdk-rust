// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::apps::projects::tags::{TagRetrieveParams, TagUpdateParams},
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .apps()
        .projects()
        .tags()
        .retrieve(TagRetrieveParams::new("claude_project_id"))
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
            .apps()
            .projects()
            .tags()
            .retrieve(TagRetrieveParams::new("claude_project_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "ce-project-tags-2026-10-09");
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .apps()
        .projects()
        .tags()
        .retrieve(
            TagRetrieveParams::new("claude_project_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_claude_project_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .apps()
        .projects()
        .tags()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("claude_project_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .apps()
        .projects()
        .tags()
        .update(
            TagUpdateParams::builder()
                .claude_project_id("claude_project_id")
                .tags([("foo".to_string(), Some("x".to_string()))])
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
            .apps()
            .projects()
            .tags()
            .update(
                TagUpdateParams::builder()
                    .claude_project_id("claude_project_id")
                    .tags([("foo".to_string(), Some("x".to_string()))])
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "ce-project-tags-2026-10-09");
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .apps()
        .projects()
        .tags()
        .update(
            TagUpdateParams::builder()
                .claude_project_id("claude_project_id")
                .tags([("foo".to_string(), Some("x".to_string()))])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_claude_project_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .apps()
        .projects()
        .tags()
        .update(
            TagUpdateParams::builder()
                .claude_project_id("")
                .tags([("foo".to_string(), Some("x".to_string()))])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("claude_project_id", result);
}
