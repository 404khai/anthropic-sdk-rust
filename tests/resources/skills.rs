// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::types::skills::{
    SkillCreateParams, SkillDeleteParams, SkillListParams, SkillRetrieveParams,
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .skills()
        .create(SkillCreateParams::new([anthropic::Upload::from_bytes(
            "Example data",
            "file.txt",
        )]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .skills()
        .create(
            SkillCreateParams::new([anthropic::Upload::from_bytes("Example data", "file.txt")])
                .display_name("display_name")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .skills()
        .retrieve(SkillRetrieveParams::new("skill_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .skills()
        .retrieve(
            SkillRetrieveParams::new("skill_id").workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_skill_id() {
    let client = test_client();
    let result = client.skills().retrieve("").await;
    assert_refuses_empty("skill_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client.skills().list(SkillListParams::new()).await.unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .skills()
        .list(
            SkillListParams::new()
                .limit(1)
                .page("page")
                .source("source")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .skills()
        .delete(SkillDeleteParams::new("skill_id"))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .skills()
        .delete(SkillDeleteParams::new("skill_id").workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_skill_id() {
    let client = test_client();
    let result = client.skills().delete("").await;
    assert_refuses_empty("skill_id", result);
}
