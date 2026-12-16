// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use anthropic::{
    Timestamp,
    types::user_profiles::{
        UserProfileAccessType, UserProfileCreateParams, UserProfileDeleteParams,
        UserProfileEnforcementStatus, UserProfileExternalUserAccountStatus,
        UserProfileExternalUserDetailsParams, UserProfileExternalUserEntityType,
        UserProfileListOrder, UserProfileListOrderBy, UserProfileListParams,
        UserProfileRetrieveParams, UserProfileUpdateParams,
    },
};

use crate::support::{assert_refuses_empty, mock_client, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .user_profiles()
        .create(UserProfileCreateParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .user_profiles()
        .create(
            UserProfileCreateParams::new()
                .access_type(UserProfileAccessType::Application)
                .external_user_details(
                    UserProfileExternalUserDetailsParams::new()
                        .account_status(UserProfileExternalUserAccountStatus::Active)
                        .country("US")
                        .email_hash("x")
                        .entity_type(UserProfileExternalUserEntityType::Business)
                        .name_hash("x")
                        .onboarded_at(Timestamp::try_from("2024-11-02T08:15:00Z").unwrap())
                        .reference_id("user_12345"),
                )
                .metadata(BTreeMap::<String, String>::new())
                .name("Example User")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .user_profiles()
        .retrieve(UserProfileRetrieveParams::new(
            "uprof_011CZkZCu8hGbp5mYRQgUmz9",
        ))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .user_profiles()
        .retrieve(
            UserProfileRetrieveParams::new("uprof_011CZkZCu8hGbp5mYRQgUmz9")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_user_profile_id() {
    let client = test_client();
    let result = client.user_profiles().retrieve("").await;
    assert_refuses_empty("user_profile_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .user_profiles()
        .update(UserProfileUpdateParams::new(
            "uprof_011CZkZCu8hGbp5mYRQgUmz9",
        ))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .user_profiles()
        .update(
            UserProfileUpdateParams::new("uprof_011CZkZCu8hGbp5mYRQgUmz9")
                .access_type(UserProfileAccessType::Application)
                .external_user_details(
                    UserProfileExternalUserDetailsParams::new()
                        .account_status(UserProfileExternalUserAccountStatus::Suspended)
                        .country("SE")
                        .email_hash("x")
                        .entity_type(UserProfileExternalUserEntityType::Individual)
                        .name_hash("x")
                        .onboarded_at(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                        .reference_id("x"),
                )
                .metadata([("foo".to_string(), "string".to_string())])
                .name("x")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_user_profile_id() {
    let client = test_client();
    let result = client.user_profiles().update("").await;
    assert_refuses_empty("user_profile_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .user_profiles()
        .list(UserProfileListParams::new())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .user_profiles()
        .list(
            UserProfileListParams::new()
                .enforcement_status([UserProfileEnforcementStatus::Unrestricted])
                .limit(0)
                .order(UserProfileListOrder::Asc)
                .order_by(UserProfileListOrderBy::CreatedAt)
                .page("page")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .user_profiles()
        .delete(UserProfileDeleteParams::new(
            "uprof_011CZkZCu8hGbp5mYRQgUmz9",
        ))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .user_profiles()
        .delete(
            UserProfileDeleteParams::new("uprof_011CZkZCu8hGbp5mYRQgUmz9")
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_user_profile_id() {
    let client = test_client();
    let result = client.user_profiles().delete("").await;
    assert_refuses_empty("user_profile_id", result);
}
