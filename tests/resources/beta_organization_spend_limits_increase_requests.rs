// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::beta::organization::spend_limits::{
    BetaSpendLimitPeriod,
    increase_requests::{
        BetaSpendLimitIncreaseRequestStatus, IncreaseRequestApproveParams,
        IncreaseRequestDenyParams, IncreaseRequestListParams, IncreaseRequestRetrieveParams,
    },
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .spend_limits()
        .increase_requests()
        .retrieve(IncreaseRequestRetrieveParams::new(
            "spend_limit_increase_request_id",
        ))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_spend_limit_increase_request_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .spend_limits()
        .increase_requests()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("spend_limit_increase_request_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .spend_limits()
        .increase_requests()
        .list(IncreaseRequestListParams::new())
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .spend_limits()
        .increase_requests()
        .list(
            IncreaseRequestListParams::new()
                .actor_ids(["string"])
                .limit(1)
                .page("page")
                .status([BetaSpendLimitIncreaseRequestStatus::Approved]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn approve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .spend_limits()
        .increase_requests()
        .approve(
            IncreaseRequestApproveParams::builder()
                .spend_limit_increase_request_id("spend_limit_increase_request_id")
                .amount("50000")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn approve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .spend_limits()
        .increase_requests()
        .approve(
            IncreaseRequestApproveParams::builder()
                .spend_limit_increase_request_id("spend_limit_increase_request_id")
                .amount("50000")
                .period(BetaSpendLimitPeriod::Monthly)
                .suppress_notification(true)
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn approve_rejects_empty_spend_limit_increase_request_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .spend_limits()
        .increase_requests()
        .approve(
            IncreaseRequestApproveParams::builder()
                .spend_limit_increase_request_id("")
                .amount("50000")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("spend_limit_increase_request_id", result);
}

#[tokio::test]
async fn deny() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .spend_limits()
        .increase_requests()
        .deny(IncreaseRequestDenyParams::new(
            "spend_limit_increase_request_id",
        ))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn deny_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .spend_limits()
        .increase_requests()
        .deny(
            IncreaseRequestDenyParams::new("spend_limit_increase_request_id")
                .suppress_notification(true),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn deny_rejects_empty_spend_limit_increase_request_id() {
    let client = test_client();
    let result = client
        .beta()
        .organization()
        .spend_limits()
        .increase_requests()
        .deny("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("spend_limit_increase_request_id", result);
}
