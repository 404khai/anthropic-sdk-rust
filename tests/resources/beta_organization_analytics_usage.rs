// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta,
        organization::analytics::{
            BetaAnalyticsActorType, BetaAnalyticsClaudeTagCategory, BetaAnalyticsContextWindow,
            BetaAnalyticsInferenceGeoFilter, BetaAnalyticsServiceTier, BetaAnalyticsSpeed,
            BetaAnalyticsTimeBucketWidth, BetaAnalyticsUsageCostProductFilter,
            BetaAnalyticsUsageCostSortOrder,
            usage::{
                BetaAnalyticsUsageGroupBy, BetaAnalyticsUsageOrderBy, UsageListGroupByItem,
                UsageListParams, UsageListTags,
            },
        },
    },
};

use crate::support::{headers_of, mock_client, route, test_client};

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .analytics()
        .usage()
        .list(
            UsageListParams::builder()
                .starting_at(Timestamp::try_from("2026-09-01T00:00:00Z").unwrap())
                .build(),
        )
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
            .analytics()
            .usage()
            .list(
                UsageListParams::builder()
                    .starting_at(Timestamp::try_from("2026-09-01T00:00:00Z").unwrap())
                    .build(),
            )
            .options(route(&[("beta", "true")])),
    )
    .await;
    assert_eq!(headers["anthropic-beta"], "analytics-usage-cost-2026-08-24");
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .organization()
        .analytics()
        .usage()
        .list(
            UsageListParams::builder()
                .starting_at(Timestamp::try_from("2026-09-01T00:00:00Z").unwrap())
                .actor_ids(["user_01WxYzAbCdEfGhJkMnPqRsTu"])
                .actor_types([BetaAnalyticsActorType::ServiceAccountActor])
                .agent_ids(["agent_01VHd3EAGJ6PLkP9LM7DDu3f"])
                .api_key_ids(["apikey_01BcDeFgHjKmNpQrStUvWxYz"])
                .claude_project_ids(["claude_proj_01Nm7PqRsTuVwXyZaBcDeFgH"])
                .claude_tag_categories([BetaAnalyticsClaudeTagCategory::Engaged])
                .claude_tag_user_ids(["U0123ABCDEF"])
                .context_windows([BetaAnalyticsContextWindow::From0To200k])
                .deployment_ids(["depl_01JFC6ihzZHtAuyHsaENdJhY"])
                .ending_at(Timestamp::try_from("2026-10-01T00:00:00Z").unwrap())
                .environment_ids(["env_017oTjuGedHtjhJauVC5xGJD"])
                .exclude_deleted_users(true)
                .group_by([UsageListGroupByItem::AnalyticsUsageGroupBy(
                    BetaAnalyticsUsageGroupBy::Actor,
                )])
                .inference_geos([BetaAnalyticsInferenceGeoFilter::Global])
                .limit(1)
                .models(["string"])
                .order(BetaAnalyticsUsageCostSortOrder::Asc)
                .order_by(BetaAnalyticsUsageOrderBy::OutputTokens)
                .organization_ids(["12345678-1234-5678-1234-567812345678"])
                .page("page")
                .products([BetaAnalyticsUsageCostProductFilter::Chat])
                .rbac_group_ids(["rbac_group_012rppKaSVsmTo6NqRDXQXNF"])
                .service_tiers([BetaAnalyticsServiceTier::Batch])
                .session_ids(["sesn_0187kPDyNCwibNNvfaPEApCJ"])
                .slack_channel_ids(["C0123ABCDEF"])
                .speeds([BetaAnalyticsSpeed::Fast])
                .tags(
                    UsageListTags::new()
                        .claude_apps([("foo".to_string(), vec!["string".to_string()])])
                        .claude_project([("foo".to_string(), vec!["string".to_string()])]),
                )
                .time_bucket_width(BetaAnalyticsTimeBucketWidth::Day)
                .user_profile_ids(["uprof_01M33NeYUQK2WV9PpYcsPHLi"])
                .workspace_ids(["wrkspc_01AbCdEfGhJkLmNpQrStUvWx"])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}
