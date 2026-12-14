// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::telemetry_destinations::workspaces::{
        BetaDeletedTelemetryDestinationWorkspace, BetaTelemetryDestinationWorkspace,
        WorkspaceAddParams, WorkspaceListParams, WorkspaceRemoveParams,
    },
};

/// The `beta.organization.telemetry_destinations.workspaces` resource.
///
/// This handle is returned by `client.beta().organization().telemetry_destinations().workspaces()`.
#[derive(Clone, Debug)]
pub struct Workspaces {
    pub(crate) client: Client,
}

impl Workspaces {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists the workspaces on a destination's workspace list, newest entry first.
    ///
    /// A destination whose `workspaces.type` is `all` doesn't have a list, so its page is empty. The
    /// list includes archived workspaces.
    ///
    /// See the [OpenTelemetry export guide](https://platform.claude.com/docs/en/manage-claude/opentelemetry/api#choose-workspaces-for-a-destination)
    /// to learn more about choosing the workspaces of a destination.
    ///
    /// `GET /v1/organizations/telemetry_destinations/{destination_id}/workspaces`
    ///
    /// Accepts [`WorkspaceListParams`], or `destination_id` alone instead of the struct, as in `list("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .telemetry_destinations()
    ///     .workspaces()
    ///     .list("destination_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<WorkspaceListParams>,
    ) -> Call<Page<BetaTelemetryDestinationWorkspace>> {
        Call::new_page(
            &self.client,
            Borrow::<WorkspaceListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Adds one workspace to a destination's workspace list.
    ///
    /// Under `include` the workspace's spans start going to the destination. Under `exclude` they stop.
    /// A list holds at most 1,000 workspaces.
    ///
    /// Adding a workspace that is already on the list changes nothing and returns the existing entry.
    /// An archived workspace that isn't on the list yet can't be added. A destination whose `workspaces.type`
    /// is `all` doesn't have a list, so the API returns 400\. To change which workspaces such a destination
    /// covers, update its `workspaces`.
    ///
    /// See the [OpenTelemetry export guide](https://platform.claude.com/docs/en/manage-claude/opentelemetry/api#choose-workspaces-for-a-destination)
    /// to learn more about choosing the workspaces of a destination.
    ///
    /// `POST /v1/organizations/telemetry_destinations/{destination_id}/workspaces/{workspace_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::telemetry_destinations::workspaces::WorkspaceAddParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = WorkspaceAddParams::builder()
    ///     .destination_id("destination_id")
    ///     .workspace_id("workspace_id")
    ///     .build();
    /// let telemetry_destination_workspace = client
    ///     .beta()
    ///     .organization()
    ///     .telemetry_destinations()
    ///     .workspaces()
    ///     .add(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn add(
        &self,
        params: impl IntoParams<WorkspaceAddParams>,
    ) -> Call<BetaTelemetryDestinationWorkspace> {
        Call::new_json(
            &self.client,
            Borrow::<WorkspaceAddParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Removes one workspace from a destination's workspace list.
    ///
    /// Under `include` the workspace's spans stop going to the destination. Under `exclude` they start.
    /// An archived workspace can be removed too.
    ///
    /// The API returns 404 when the workspace isn't on the list. A destination whose `workspaces.type`
    /// is `all` doesn't have a list, so the API returns 400\.
    ///
    /// See the [OpenTelemetry export guide](https://platform.claude.com/docs/en/manage-claude/opentelemetry/api#choose-workspaces-for-a-destination)
    /// to learn more about choosing the workspaces of a destination.
    ///
    /// `DELETE /v1/organizations/telemetry_destinations/{destination_id}/workspaces/{workspace_id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::telemetry_destinations::workspaces::WorkspaceRemoveParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = WorkspaceRemoveParams::builder()
    ///     .destination_id("destination_id")
    ///     .workspace_id("workspace_id")
    ///     .build();
    /// let deleted_telemetry_destination_workspace = client
    ///     .beta()
    ///     .organization()
    ///     .telemetry_destinations()
    ///     .workspaces()
    ///     .remove(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn remove(
        &self,
        params: impl IntoParams<WorkspaceRemoveParams>,
    ) -> Call<BetaDeletedTelemetryDestinationWorkspace> {
        Call::new_json(
            &self.client,
            Borrow::<WorkspaceRemoveParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
