// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta,
        compliance::review::{
            BetaComplianceReviewOrder,
            cases::{
                BetaComplianceReviewCaseOrderBy, BetaComplianceReviewCaseStatusFilter,
                BetaComplianceReviewDetermination, BetaComplianceReviewVerdictParam,
                BetaComplianceReviewViolatedPolicyCategory, CaseListParams, CaseRespondParams,
                CaseRetrieveParams,
            },
        },
    },
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .compliance()
        .review()
        .cases()
        .retrieve(CaseRetrieveParams::new("case_id"))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .compliance()
        .review()
        .cases()
        .retrieve(CaseRetrieveParams::new("case_id").betas([AnthropicBeta::ComputerUse2024_10_22]))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_case_id() {
    let client = test_client();
    let result = client
        .beta()
        .compliance()
        .review()
        .cases()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("case_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .compliance()
        .review()
        .cases()
        .list(CaseListParams::new())
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .compliance()
        .review()
        .cases()
        .list(
            CaseListParams::new()
                .created_at_gt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_gte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .created_at_lte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .limit(0)
                .order(BetaComplianceReviewOrder::Asc)
                .order_by(BetaComplianceReviewCaseOrderBy::CreatedAt)
                .page("page")
                .status(BetaComplianceReviewCaseStatusFilter::Open)
                .updated_at_gt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .updated_at_gte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .updated_at_lt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .updated_at_lte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .user_profile_id("user_profile_id")
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn respond() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .compliance()
        .review()
        .cases()
        .respond(
            CaseRespondParams::builder()
                .case_id("case_id")
                .determination(BetaComplianceReviewDetermination::NoViolation)
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn respond_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .compliance()
        .review()
        .cases()
        .respond(
            CaseRespondParams::builder()
                .case_id("case_id")
                .determination(BetaComplianceReviewDetermination::NoViolation)
                .policy_categories([BetaComplianceReviewViolatedPolicyCategory::Cyber])
                .verdicts([BetaComplianceReviewVerdictParam::builder()
                    .item_id("item_id")
                    .determination(BetaComplianceReviewDetermination::Violation)
                    .policy_category(BetaComplianceReviewViolatedPolicyCategory::Cyber)
                    .build()])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn respond_rejects_empty_case_id() {
    let client = test_client();
    let result = client
        .beta()
        .compliance()
        .review()
        .cases()
        .respond(
            CaseRespondParams::builder()
                .case_id("")
                .determination(BetaComplianceReviewDetermination::NoViolation)
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("case_id", result);
}
