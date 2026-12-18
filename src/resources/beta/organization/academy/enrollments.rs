// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::academy::enrollments::{
        BetaAcademyEnrollment, EnrollmentListParams,
    },
};

/// The `beta.organization.academy.enrollments` resource.
///
/// This handle is returned by `client.beta().organization().academy().enrollments()`.
#[derive(Clone, Debug)]
pub struct Enrollments {
    pub(crate) client: Client,
}

impl Enrollments {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists the Academy Enrollments of the organization's members. Each one shows a member's progress
    /// in one Claude Academy course.
    ///
    /// The list includes only current members' enrollments that count toward the organization. An enrollment
    /// usually counts toward the organization that the member was signed in to when they enrolled. An
    /// enrollment can leave the list without notice, such as when a member leaves the organization or
    /// deletes their Claude Academy data.
    ///
    /// **Accepted credentials:** an Admin API key with the `read:academy` scope.
    ///
    /// This endpoint is available to Claude Enterprise organizations only. It is not available to Claude
    /// Platform (Claude Console) organizations, or to organizations with HIPAA readiness enabled.
    ///
    /// `GET /v1/organizations/academy/enrollments`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::academy::enrollments::EnrollmentListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .academy()
    ///     .enrollments()
    ///     .list(EnrollmentListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<EnrollmentListParams>,
    ) -> Call<Page<BetaAcademyEnrollment>> {
        Call::new_page(
            &self.client,
            Borrow::<EnrollmentListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}
