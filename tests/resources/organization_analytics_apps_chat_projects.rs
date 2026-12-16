// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Date,
    types::organization::analytics::{
        AnalyticsOrder, AnalyticsProjectGroupBy, apps::chat::projects::ProjectListParams,
    },
};

use crate::support::mock_client;

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .analytics()
        .apps()
        .chat()
        .projects()
        .list(ProjectListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .analytics()
        .apps()
        .chat()
        .projects()
        .list(
            ProjectListParams::new()
                .date(Date::try_from("2019-12-27").unwrap())
                .ending_date(Date::try_from("2019-12-27").unwrap())
                .filter(["string"])
                .group_by([AnalyticsProjectGroupBy::RbacGroupId])
                .limit(1)
                .order(AnalyticsOrder::Asc)
                .order_by("order_by")
                .page("page")
                .starting_date(Date::try_from("2019-12-27").unwrap()),
        )
        .await
        .unwrap();
}
