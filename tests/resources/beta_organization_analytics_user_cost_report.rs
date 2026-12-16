// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::organization::analytics::{
        BetaAnalyticsClaudeTagCategory, BetaAnalyticsContextWindow,
        BetaAnalyticsInferenceGeoFilter, BetaAnalyticsProductFilter,
        user_cost_report::{
            BetaAnalyticsCostUsersOrderBy, UserCostReportListBucketWidth,
            UserCostReportListGroupByItem, UserCostReportListParams, UserCostReportListSpeed,
        },
        user_usage_report::BetaAnalyticsSortOrder,
    },
};

use crate::support::{mock_client, route};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .analytics()
        .user_cost_report()
        .list(
            UserCostReportListParams::builder()
                .starting_at(Timestamp::try_from("2026-09-01T00:00:00Z").unwrap())
                .build(),
        )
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
        .analytics()
        .user_cost_report()
        .list(
            UserCostReportListParams::builder()
                .starting_at(Timestamp::try_from("2026-09-01T00:00:00Z").unwrap())
                .bucket_width(UserCostReportListBucketWidth::Day)
                .claude_tag_categories([BetaAnalyticsClaudeTagCategory::Engaged])
                .claude_tag_user_ids(["U0123ABCDEF"])
                .context_windows([BetaAnalyticsContextWindow::From0To200k])
                .ending_at(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                .exclude_deleted_users(true)
                .group_by([UserCostReportListGroupByItem::ClaudeTagCategory])
                .inference_geos([BetaAnalyticsInferenceGeoFilter::Global])
                .limit(1)
                .models(["string"])
                .order(BetaAnalyticsSortOrder::Asc)
                .order_by(BetaAnalyticsCostUsersOrderBy::Amount)
                .page("page")
                .products([BetaAnalyticsProductFilter::Chat])
                .rbac_group_ids(["rbac_group_012rppKaSVsmTo6NqRDXQXNF"])
                .slack_channel_ids(["C0123ABCDEF"])
                .speeds([UserCostReportListSpeed::Fast])
                .user_ids(["user_01AbCdEfGhIjKlMnOpQrSt"])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}
