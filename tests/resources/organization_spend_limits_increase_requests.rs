// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::organization::spend_limits::{
    SpendLimitPeriod,
    increase_requests::{
        IncreaseRequestApproveParams, IncreaseRequestDenyParams, IncreaseRequestListParams,
        IncreaseRequestRetrieveParams, SpendLimitIncreaseRequestStatus,
    },
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .spend_limits()
        .increase_requests()
        .retrieve(IncreaseRequestRetrieveParams::new(
            "spend_limit_increase_request_id",
        ))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_spend_limit_increase_request_id() {
    let client = test_client();
    let result = client
        .organization()
        .spend_limits()
        .increase_requests()
        .retrieve("")
        .await;
    assert_refuses_empty("spend_limit_increase_request_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .spend_limits()
        .increase_requests()
        .list(IncreaseRequestListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .spend_limits()
        .increase_requests()
        .list(
            IncreaseRequestListParams::new()
                .actor_ids(["string"])
                .limit(1)
                .page("page")
                .status([SpendLimitIncreaseRequestStatus::Approved]),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn approve() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .spend_limits()
        .increase_requests()
        .approve(
            IncreaseRequestApproveParams::builder()
                .spend_limit_increase_request_id("spend_limit_increase_request_id")
                .amount("50000")
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn approve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .spend_limits()
        .increase_requests()
        .approve(
            IncreaseRequestApproveParams::builder()
                .spend_limit_increase_request_id("spend_limit_increase_request_id")
                .amount("50000")
                .period(SpendLimitPeriod::Monthly)
                .suppress_notification(true)
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn approve_rejects_empty_spend_limit_increase_request_id() {
    let client = test_client();
    let result = client
        .organization()
        .spend_limits()
        .increase_requests()
        .approve(
            IncreaseRequestApproveParams::builder()
                .spend_limit_increase_request_id("")
                .amount("50000")
                .build(),
        )
        .await;
    assert_refuses_empty("spend_limit_increase_request_id", result);
}

#[tokio::test]
async fn deny() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .spend_limits()
        .increase_requests()
        .deny(IncreaseRequestDenyParams::new(
            "spend_limit_increase_request_id",
        ))
        .await
        .unwrap();
}

#[tokio::test]
async fn deny_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .spend_limits()
        .increase_requests()
        .deny(
            IncreaseRequestDenyParams::new("spend_limit_increase_request_id")
                .suppress_notification(true),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn deny_rejects_empty_spend_limit_increase_request_id() {
    let client = test_client();
    let result = client
        .organization()
        .spend_limits()
        .increase_requests()
        .deny("")
        .await;
    assert_refuses_empty("spend_limit_increase_request_id", result);
}
