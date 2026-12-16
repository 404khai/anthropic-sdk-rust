// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Date,
    types::organization::analytics::{AnalyticsArtifactGroupBy, artifacts::ArtifactListParams},
};

use crate::support::mock_client;

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .analytics()
        .artifacts()
        .list(
            ArtifactListParams::builder()
                .date(Date::try_from("2026-09-01").unwrap())
                .build(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .organization()
        .analytics()
        .artifacts()
        .list(
            ArtifactListParams::builder()
                .date(Date::try_from("2026-09-01").unwrap())
                .filter(["string"])
                .group_by([AnalyticsArtifactGroupBy::Product])
                .limit(1)
                .page("page")
                .build(),
        )
        .await
        .unwrap();
}
