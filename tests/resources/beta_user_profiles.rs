// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use anthropic::{
    Timestamp,
    types::beta::{
        AnthropicBeta,
        user_profiles::{
            BetaUserProfileAccessType, BetaUserProfileEnforcementStatus,
            BetaUserProfileExternalUserAccountStatus, BetaUserProfileExternalUserDetailsParams,
            BetaUserProfileExternalUserEntityType, BetaUserProfileListOrder,
            BetaUserProfileListOrderBy, BetaUserProfilePolicyAttestationParams,
            UserProfileCreateEnrollmentUrlParams, UserProfileCreateParams, UserProfileDeleteParams,
            UserProfileListParams, UserProfileRetrieveParams, UserProfileUpdateParams,
        },
    },
};

use crate::support::{assert_refuses_empty, mock_client, route, test_client};

#[tokio::test]
async fn create() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .create(UserProfileCreateParams::new())
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .create(
            UserProfileCreateParams::new()
                .access_type(BetaUserProfileAccessType::Application)
                .external_user_details(
                    BetaUserProfileExternalUserDetailsParams::new()
                        .account_status(BetaUserProfileExternalUserAccountStatus::Active)
                        .country("US")
                        .email_hash("x")
                        .entity_type(BetaUserProfileExternalUserEntityType::Business)
                        .name_hash("x")
                        .onboarded_at(Timestamp::try_from("2024-11-02T08:15:00Z").unwrap())
                        .reference_id("user_12345"),
                )
                .metadata(BTreeMap::<String, String>::new())
                .name("Example User")
                .policy_attestations([(
                    "foo".to_string(),
                    Some(BetaUserProfilePolicyAttestationParams::list(
                        "eligibility_list_id",
                    )),
                )])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .retrieve(UserProfileRetrieveParams::new(
            "uprof_011CZkZCu8hGbp5mYRQgUmz9",
        ))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .retrieve(
            UserProfileRetrieveParams::new("uprof_011CZkZCu8hGbp5mYRQgUmz9")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn retrieve_rejects_empty_user_profile_id() {
    let client = test_client();
    let result = client
        .beta()
        .user_profiles()
        .retrieve("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("user_profile_id", result);
}

#[tokio::test]
async fn update() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .update(UserProfileUpdateParams::new(
            "uprof_011CZkZCu8hGbp5mYRQgUmz9",
        ))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .update(
            UserProfileUpdateParams::new("uprof_011CZkZCu8hGbp5mYRQgUmz9")
                .access_type(BetaUserProfileAccessType::Application)
                .external_user_details(
                    BetaUserProfileExternalUserDetailsParams::new()
                        .account_status(BetaUserProfileExternalUserAccountStatus::Suspended)
                        .country("SE")
                        .email_hash("x")
                        .entity_type(BetaUserProfileExternalUserEntityType::Individual)
                        .name_hash("x")
                        .onboarded_at(Timestamp::try_from("2019-12-27T18:11:19.117Z").unwrap())
                        .reference_id("x"),
                )
                .metadata([("foo".to_string(), "string".to_string())])
                .name("x")
                .policy_attestations([(
                    "foo".to_string(),
                    Some(BetaUserProfilePolicyAttestationParams::list(
                        "eligibility_list_id",
                    )),
                )])
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn update_rejects_empty_user_profile_id() {
    let client = test_client();
    let result = client
        .beta()
        .user_profiles()
        .update("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("user_profile_id", result);
}

#[tokio::test]
async fn list() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .list(UserProfileListParams::new())
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn list_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .list(
            UserProfileListParams::new()
                .enforcement_status([BetaUserProfileEnforcementStatus::Unrestricted])
                .limit(0)
                .order(BetaUserProfileListOrder::Asc)
                .order_by(BetaUserProfileListOrderBy::CreatedAt)
                .page("page")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .delete(UserProfileDeleteParams::new(
            "uprof_011CZkZCu8hGbp5mYRQgUmz9",
        ))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .delete(
            UserProfileDeleteParams::new("uprof_011CZkZCu8hGbp5mYRQgUmz9")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_rejects_empty_user_profile_id() {
    let client = test_client();
    let result = client
        .beta()
        .user_profiles()
        .delete("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("user_profile_id", result);
}

#[tokio::test]
async fn create_enrollment_url() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .create_enrollment_url(UserProfileCreateEnrollmentUrlParams::new(
            "uprof_011CZkZCu8hGbp5mYRQgUmz9",
        ))
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_enrollment_url_with_all_params() {
    let Some(client) = mock_client() else { return };
    client
        .beta()
        .user_profiles()
        .create_enrollment_url(
            UserProfileCreateEnrollmentUrlParams::new("uprof_011CZkZCu8hGbp5mYRQgUmz9")
                .betas([AnthropicBeta::ComputerUse2024_10_22])
                .workspace_id("wrkspc_011CZkZaBF1tNoB5wlCeusgy"),
        )
        .options(route(&[("beta", "true")]))
        .await
        .unwrap();
}

#[tokio::test]
async fn create_enrollment_url_rejects_empty_user_profile_id() {
    let client = test_client();
    let result = client
        .beta()
        .user_profiles()
        .create_enrollment_url("")
        .options(route(&[("beta", "true")]))
        .await;
    assert_refuses_empty("user_profile_id", result);
}
