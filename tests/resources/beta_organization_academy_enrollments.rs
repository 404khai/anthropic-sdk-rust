// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta,
        organization::academy::enrollments::{
            EnrollmentListOrder, EnrollmentListOrderBy, EnrollmentListParams,
        },
    },
};

use crate::support::{mock_client, route};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .academy()
        .enrollments()
        .list(EnrollmentListParams::new())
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
        .academy()
        .enrollments()
        .list(
            EnrollmentListParams::new()
                .limit(1)
                .order(EnrollmentListOrder::Asc)
                .order_by(EnrollmentListOrderBy::CreatedAt)
                .page("x")
                .updated_at_gt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .updated_at_gte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .updated_at_lt(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .updated_at_lte(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .betas([AnthropicBeta::ComputerUse2024_10_22]),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}
