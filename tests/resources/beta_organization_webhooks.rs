// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::{
    AnthropicBeta,
    organization::webhooks::{
        WebhookCreateEnabledEvent, WebhookCreateParams, WebhookDeleteParams, WebhookListOrder,
        WebhookListParams, WebhookRegenerateSigningSecretParams, WebhookRetrieveParams,
        WebhookUpdateEnabledEvent, WebhookUpdateParams, WebhookUpdateState,
    },
};

use crate::support::{assert_refuses_empty, headers_of, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .webhooks()
        .create(
            WebhookCreateParams::builder()
                .enabled_events([
                    WebhookCreateEnabledEvent::UserProfileEnforcementActionOpened,
                    WebhookCreateEnabledEvent::UserProfileEnforcementActionResolved,
                ])
                .url("https://example.com/anthropic-webhooks")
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
            .webhooks()
            .create(
                WebhookCreateParams::builder()
                    .enabled_events([
                        WebhookCreateEnabledEvent::UserProfileEnforcementActionOpened,
                        WebhookCreateEnabledEvent::UserProfileEnforcementActionResolved,
                    ])
                    .url("https://example.com/anthropic-webhooks")
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "webhooks-2026-10-07");
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .webhooks()
        .create(
            WebhookCreateParams::builder()
                .enabled_events([
                    WebhookCreateEnabledEvent::UserProfileEnforcementActionOpened,
                    WebhookCreateEnabledEvent::UserProfileEnforcementActionResolved,
                ])
                .url("https://example.com/anthropic-webhooks")
                .description("description")
                .name("Enforcement actions")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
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
        .organization()
        .webhooks()
        .retrieve(WebhookRetrieveParams::new("webhook_endpoint_id"))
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
            .webhooks()
            .retrieve(WebhookRetrieveParams::new("webhook_endpoint_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "webhooks-2026-10-07");
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .webhooks()
        .retrieve(
            WebhookRetrieveParams::new("webhook_endpoint_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_webhook_endpoint_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .webhooks()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("webhook_endpoint_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .webhooks()
        .update(WebhookUpdateParams::new("webhook_endpoint_id"))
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
            .webhooks()
            .update(WebhookUpdateParams::new("webhook_endpoint_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "webhooks-2026-10-07");
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .webhooks()
        .update(
            WebhookUpdateParams::new("webhook_endpoint_id")
                .description("description")
                .enabled_events([WebhookUpdateEnabledEvent::ExternalKeyFailed])
                .name("name")
                .state(WebhookUpdateState::Disabled)
                .url("x")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_webhook_endpoint_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .webhooks()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("webhook_endpoint_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .webhooks()
        .list(WebhookListParams::new())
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
            .webhooks()
            .list(WebhookListParams::new())
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "webhooks-2026-10-07");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .webhooks()
        .list(
            WebhookListParams::new()
                .after_id("after_id")
                .before_id("before_id")
                .limit(0)
                .order(WebhookListOrder::Asc)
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
        .webhooks()
        .delete(WebhookDeleteParams::new("webhook_endpoint_id"))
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
            .webhooks()
            .delete(WebhookDeleteParams::new("webhook_endpoint_id"))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "webhooks-2026-10-07");
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .webhooks()
        .delete(
            WebhookDeleteParams::new("webhook_endpoint_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_webhook_endpoint_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .webhooks()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("webhook_endpoint_id", result);
}

#[tokio::test]
async fn regenerate_signing_secret() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .webhooks()
        .regenerate_signing_secret(WebhookRegenerateSigningSecretParams::new(
            "webhook_endpoint_id",
        ))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn regenerate_signing_secret_sends_its_default_headers() {
    let client = test_client();
    let headers = headers_of(
        client
            .beta()
            .organization()
            .webhooks()
            .regenerate_signing_secret(WebhookRegenerateSigningSecretParams::new(
                "webhook_endpoint_id",
            ))
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "webhooks-2026-10-07");
}

#[tokio::test]
async fn regenerate_signing_secret_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .webhooks()
        .regenerate_signing_secret(
            WebhookRegenerateSigningSecretParams::new("webhook_endpoint_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn regenerate_signing_secret_rejects_empty_webhook_endpoint_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .webhooks()
        .regenerate_signing_secret("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("webhook_endpoint_id", result);
}
