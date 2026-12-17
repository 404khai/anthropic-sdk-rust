// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::user_profiles::{
        action_urls::ActionUrls, eligibility_lists::EligibilityLists, providers::Providers,
    },
    types::beta::user_profiles::{
        BetaDeletedUserProfile, BetaUserProfile, BetaUserProfileEnrollmentUrl,
        UserProfileCreateEnrollmentUrlParams, UserProfileCreateParams, UserProfileDeleteParams,
        UserProfileListParams, UserProfileRetrieveParams, UserProfileUpdateParams,
    },
};

/// The `beta.user_profiles.action_urls` resource.
pub mod action_urls;
/// The `beta.user_profiles.eligibility_lists` resource.
pub mod eligibility_lists;
/// The `beta.user_profiles.providers` resource.
pub mod providers;

/// Register the end customers that your platform serves, so each request can name who it's for. To get
/// started, see the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles).
///
/// This handle is returned by `client.beta().user_profiles()`.
#[derive(Clone, Debug)]
pub struct UserProfiles {
    pub(crate) client: Client,
}

impl UserProfiles {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.user_profiles.action_urls` resource.
    #[must_use]
    #[inline]
    pub fn action_urls(&self) -> ActionUrls {
        ActionUrls::new(self.client.clone())
    }

    /// Returns a handle to the `beta.user_profiles.eligibility_lists` resource.
    #[must_use]
    #[inline]
    pub fn eligibility_lists(&self) -> EligibilityLists {
        EligibilityLists::new(self.client.clone())
    }

    /// Returns a handle to the `beta.user_profiles.providers` resource.
    #[must_use]
    #[inline]
    pub fn providers(&self) -> Providers {
        Providers::new(self.client.clone())
    }

    /// Creates a user profile.
    ///
    /// Register one of your end customers and get the ID to send on the requests you make for them.
    ///
    /// See the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles#create-a-profile-for-each-end-customer)
    /// for what to send.
    ///
    /// `POST /v1/user_profiles`
    ///
    /// ```no_run
    /// use anthropic::types::beta::user_profiles::UserProfileCreateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let user_profile = client
    ///     .beta()
    ///     .user_profiles()
    ///     .create(UserProfileCreateParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<UserProfileCreateParams>,
    ) -> Call<BetaUserProfile> {
        Call::new_json(
            &self.client,
            Borrow::<UserProfileCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets a user profile by ID to check the details stored for it.
    ///
    /// See the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles)
    /// for how to set up and manage profiles.
    ///
    /// `GET /v1/user_profiles/{user_profile_id}`
    ///
    /// Accepts [`UserProfileRetrieveParams`], or `user_profile_id` alone instead of the struct, as in
    /// `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let user_profile = client
    ///     .beta()
    ///     .user_profiles()
    ///     .retrieve("uprof_011CZkZCu8hGbp5mYRQgUmz9")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<UserProfileRetrieveParams>,
    ) -> Call<BetaUserProfile> {
        Call::new_json(
            &self.client,
            Borrow::<UserProfileRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a user profile.
    ///
    /// Change the details of a user profile, leaving the fields that you don't send as they are.
    ///
    /// See the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles#update-a-profile)
    /// for how each field is updated.
    ///
    /// `POST /v1/user_profiles/{user_profile_id}`
    ///
    /// Accepts [`UserProfileUpdateParams`], or `user_profile_id` alone instead of the struct, as in `update("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::user_profiles::UserProfileUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = UserProfileUpdateParams::new("uprof_011CZkZCu8hGbp5mYRQgUmz9").name("name");
    /// let user_profile = client.beta().user_profiles().update(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<UserProfileUpdateParams>,
    ) -> Call<BetaUserProfile> {
        Call::new_json(
            &self.client,
            Borrow::<UserProfileUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the user profiles in your organization, newest first by default.
    ///
    /// See the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles)
    /// for how to set up and manage profiles.
    ///
    /// `GET /v1/user_profiles`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::user_profiles::UserProfileListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .user_profiles()
    ///     .list(UserProfileListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<UserProfileListParams>,
    ) -> Call<Page<BetaUserProfile>> {
        Call::new_page(
            &self.client,
            Borrow::<UserProfileListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes a user profile, for example when the end customer closes their account.
    ///
    /// Stop sending the profile's ID first. See the [User profiles guide](https://platform.claude.com/docs/en/manage-claude/user-profiles#delete-a-profile)
    /// for what happens after a delete.
    ///
    /// `DELETE /v1/user_profiles/{user_profile_id}`
    ///
    /// Accepts [`UserProfileDeleteParams`], or `user_profile_id` alone instead of the struct, as in `delete("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_user_profile = client
    ///     .beta()
    ///     .user_profiles()
    ///     .delete("uprof_011CZkZCu8hGbp5mYRQgUmz9")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<UserProfileDeleteParams>,
    ) -> Call<BetaDeletedUserProfile> {
        Call::new_json(
            &self.client,
            Borrow::<UserProfileDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Creates a link that sends the profile's end customer to the Verification Portal from Claude Platform
    /// on AWS.
    ///
    /// On the Claude API, create an action URL instead. See [Send an end customer a link to the Verification
    /// Portal](https://platform.claude.com/docs/en/manage-claude/user-profiles-verification-portal)
    /// for when to create the link and what the end customer sees.
    ///
    /// `POST /v1/user_profiles/{user_profile_id}/enrollment_url`
    ///
    /// Accepts [`UserProfileCreateEnrollmentUrlParams`], or `user_profile_id` alone instead of the struct,
    /// as in `create_enrollment_url("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let user_profile_enrollment_url = client
    ///     .beta()
    ///     .user_profiles()
    ///     .create_enrollment_url("uprof_011CZkZCu8hGbp5mYRQgUmz9")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_enrollment_url(
        &self,
        params: impl IntoParams<UserProfileCreateEnrollmentUrlParams>,
    ) -> Call<BetaUserProfileEnrollmentUrl> {
        Call::new_json(
            &self.client,
            Borrow::<UserProfileCreateEnrollmentUrlParams>::borrow(&params.into_params())
                .to_request(),
        )
    }
}
