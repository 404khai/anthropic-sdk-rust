// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::{
    Date,
    types::beta::organization::analytics::{
        BetaAnalyticsArtifactGroupBy, artifacts::ArtifactListParams,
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
        .artifacts()
        .list(
            ArtifactListParams::builder()
                .date(Date::try_from("2026-09-01").unwrap())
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
        .artifacts()
        .list(
            ArtifactListParams::builder()
                .date(Date::try_from("2026-09-01").unwrap())
                .filter(["string"])
                .group_by([BetaAnalyticsArtifactGroupBy::Product])
                .limit(1)
                .page("page")
                .build(),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}
