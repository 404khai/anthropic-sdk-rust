// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    types::beta::compliance::review::items::{BetaComplianceReviewItem, ItemRetrieveParams},
};

/// The `beta.compliance.review.items` resource.
///
/// This handle is returned by `client.beta().compliance().review().items()`.
#[derive(Clone, Debug)]
pub struct Items {
    pub(crate) client: Client,
}

impl Items {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets a message that Anthropic flagged for your organization to review, including its request
    /// and response. If the message was recorded with a user profile, send the profile's ID in the `anthropic-user-profile-id` header.
    ///
    /// In a Claude Console organization, use an OAuth token with the `flagged_messages:read` scope. Its
    /// user or service account must have the Admin role.
    ///
    /// For a Compliance Access Key, use the `read:compliance_review_items` scope. If the key belongs
    /// to a parent organization or to an organization under one, you can use `read:compliance_user_data`
    /// or `read:org_audit` instead.
    ///
    /// You'll get the same 404 whether the message doesn't exist, isn't flagged or can't be read with
    /// your credential. You may also get a 404 if a flagged message is outside your credential's organization
    /// or belongs to your end customer's user profile or Workspace.
    ///
    /// If your encryption key or storage bucket refuses the read, you'll get a 400 with `error.details.error_code`
    /// set to `cmek_key_disabled`, `storage_bucket_unreadable` or `customer_storage_refusal_unattributed`.
    ///
    /// `GET /v1/compliance/review/items/{item_id}`
    ///
    /// Accepts [`ItemRetrieveParams`], or `item_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let compliance_review_item = client
    ///     .beta()
    ///     .compliance()
    ///     .review()
    ///     .items()
    ///     .retrieve("item_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<ItemRetrieveParams>,
    ) -> Call<BetaComplianceReviewItem> {
        Call::new_json(
            &self.client,
            Borrow::<ItemRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
