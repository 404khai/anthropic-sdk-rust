// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    types::beta::user_profiles::action_urls::{ActionUrlCreateParams, BetaUserProfileActionUrl},
};

/// The `beta.user_profiles.action_urls` resource.
///
/// This handle is returned by `client.beta().user_profiles().action_urls()`.
#[derive(Clone, Debug)]
pub struct ActionUrls {
    pub(crate) client: Client,
}

impl ActionUrls {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Creates a link that sends the profile's end customer to the Verification Portal.
    ///
    /// See [Send an end customer a link to the Verification Portal](https://platform.claude.com/docs/en/manage-claude/user-profiles-verification-portal)
    /// for when to create the link and what the end customer sees.
    ///
    /// `POST /v1/user_profiles/{user_profile_id}/action_urls`
    ///
    /// ```no_run
    /// use anthropic::types::beta::user_profiles::action_urls::{
    ///     ActionUrlCreateParams, BetaUserProfileAction,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = ActionUrlCreateParams::builder()
    ///     .user_profile_id("uprof_011CZkZCu8hGbp5mYRQgUmz9")
    ///     .action(BetaUserProfileAction::enroll_end_user())
    ///     .build();
    /// let user_profile_action_url = client
    ///     .beta()
    ///     .user_profiles()
    ///     .action_urls()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<ActionUrlCreateParams>,
    ) -> Call<BetaUserProfileActionUrl> {
        Call::new_json(
            &self.client,
            Borrow::<ActionUrlCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
