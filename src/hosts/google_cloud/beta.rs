// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    IntoParams,
    call::Call,
    pagination::Page,
    types::beta::user_profiles::{
        BetaDeletedUserProfile, BetaUserProfile, BetaUserProfileEnrollmentUrl,
        UserProfileCreateEnrollmentUrlParams, UserProfileCreateParams, UserProfileDeleteParams,
        UserProfileListParams, UserProfileRetrieveParams, UserProfileUpdateParams,
    },
};

/// The methods of [`UserProfiles`](crate::resources::beta::user_profiles::UserProfiles) that Google
/// Cloud supports.
#[derive(Clone, Debug)]
pub struct UserProfiles(pub(crate) crate::resources::beta::user_profiles::UserProfiles);

impl UserProfiles {
    /// Returns a handle to the `beta.user_profiles.action_urls` resource.
    #[must_use]
    pub fn action_urls(&self) -> crate::resources::beta::user_profiles::action_urls::ActionUrls {
        self.0.action_urls()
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
    /// See [`create`](crate::resources::beta::user_profiles::UserProfiles::create) for the full documentation.
    pub fn create(
        &self,
        params: impl IntoParams<UserProfileCreateParams>,
    ) -> Call<BetaUserProfile> {
        self.0.create(params)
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
    /// See [`retrieve`](crate::resources::beta::user_profiles::UserProfiles::retrieve) for the full documentation.
    pub fn retrieve(
        &self,
        params: impl IntoParams<UserProfileRetrieveParams>,
    ) -> Call<BetaUserProfile> {
        self.0.retrieve(params)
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
    /// See [`update`](crate::resources::beta::user_profiles::UserProfiles::update) for the full documentation.
    pub fn update(
        &self,
        params: impl IntoParams<UserProfileUpdateParams>,
    ) -> Call<BetaUserProfile> {
        self.0.update(params)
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
    /// See [`list`](crate::resources::beta::user_profiles::UserProfiles::list) for the full documentation.
    pub fn list(
        &self,
        params: impl IntoParams<UserProfileListParams>,
    ) -> Call<Page<BetaUserProfile>> {
        self.0.list(params)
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
    /// See [`delete`](crate::resources::beta::user_profiles::UserProfiles::delete) for the full documentation.
    pub fn delete(
        &self,
        params: impl IntoParams<UserProfileDeleteParams>,
    ) -> Call<BetaDeletedUserProfile> {
        self.0.delete(params)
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
    /// See [`create_enrollment_url`](crate::resources::beta::user_profiles::UserProfiles::create_enrollment_url)
    /// for the full documentation.
    pub fn create_enrollment_url(
        &self,
        params: impl IntoParams<UserProfileCreateEnrollmentUrlParams>,
    ) -> Call<BetaUserProfileEnrollmentUrl> {
        self.0.create_enrollment_url(params)
    }
}
