// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::models::{ModelListLifecycleItem, ModelListParams, ModelRetrieveParams};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .models()
        .retrieve(ModelRetrieveParams::new("model_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .models()
        .retrieve(
            ModelRetrieveParams::new("model_id").workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_model_id() {
    let client = test_client();
    let result = client.models().retrieve("").await;
    assert_refuses_empty("model_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client.models().list(ModelListParams::new()).await.unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .models()
        .list(
            ModelListParams::new()
                .after_id("after_id")
                .before_id("before_id")
                .lifecycle([ModelListLifecycleItem::Active])
                .limit(1)
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}
