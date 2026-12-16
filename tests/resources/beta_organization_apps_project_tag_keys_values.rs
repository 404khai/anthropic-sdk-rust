// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::apps::project_tag_keys::values::{ValueCreateParams, ValueListParams},
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .apps()
        .project_tag_keys()
        .values()
        .create(
            ValueCreateParams::builder()
                .project_tag_key_id("project_tag_key_id")
                .value("x")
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
            .organization()
            .apps()
            .project_tag_keys()
            .values()
            .create(
                ValueCreateParams::builder()
                    .project_tag_key_id("project_tag_key_id")
                    .value("x")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "ce-project-tags-2026-10-09");
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .apps()
        .project_tag_keys()
        .values()
        .create(
            ValueCreateParams::builder()
                .project_tag_key_id("project_tag_key_id")
                .value("x")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_rejects_empty_project_tag_key_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .apps()
        .project_tag_keys()
        .values()
        .create(
            ValueCreateParams::builder()
                .project_tag_key_id("")
                .value("x")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("project_tag_key_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .apps()
        .project_tag_keys()
        .values()
        .list(ValueListParams::new("project_tag_key_id"))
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
            .apps()
            .project_tag_keys()
            .values()
            .list(ValueListParams::new("project_tag_key_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "ce-project-tags-2026-10-09");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .apps()
        .project_tag_keys()
        .values()
        .list(
            ValueListParams::new("project_tag_key_id")
                .include_archived(true)
                .limit(1)
                .page("page")
                .prefix("x")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_rejects_empty_project_tag_key_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .apps()
        .project_tag_keys()
        .values()
        .list("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("project_tag_key_id", result);
}
