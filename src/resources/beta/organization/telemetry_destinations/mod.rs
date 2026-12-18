// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    resources::beta::organization::telemetry_destinations::workspaces::Workspaces,
    types::beta::organization::telemetry_destinations::{
        BetaDeletedTelemetryDestination, BetaTelemetryDestination,
        BetaTelemetryDestinationTestResponse, TelemetryDestinationCreateParams,
        TelemetryDestinationDeleteParams, TelemetryDestinationListParams,
        TelemetryDestinationRetrieveParams, TelemetryDestinationTestParams,
        TelemetryDestinationUpdateParams,
    },
};

/// The `beta.organization.telemetry_destinations.workspaces` resource.
pub mod workspaces;

/// The `beta.organization.telemetry_destinations` resource.
///
/// This handle is returned by `client.beta().organization().telemetry_destinations()`.
#[derive(Clone, Debug)]
pub struct TelemetryDestinations {
    pub(crate) client: Client,
}

impl TelemetryDestinations {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.telemetry_destinations.workspaces` resource.
    #[must_use]
    #[inline]
    pub fn workspaces(&self) -> Workspaces {
        Workspaces::new(self.client.clone())
    }

    /// Creates a telemetry destination.
    ///
    /// Register an OpenTelemetry destination for the organization.
    ///
    /// The destination starts in state `enabled`. An organization can have at most 10 destinations,
    /// including disabled ones.
    ///
    /// See the [OpenTelemetry export guide](https://platform.claude.com/docs/en/manage-claude/opentelemetry/api#add-a-destination)
    /// to learn more about adding a destination.
    ///
    /// `POST /v1/organizations/telemetry_destinations`
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::telemetry_destinations::{
    ///     BetaTelemetryDestinationWorkspacesParams, TelemetryDestinationCreateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = TelemetryDestinationCreateParams::builder()
    ///     .endpoint_url("https://gateway.example.com")
    ///     .workspaces(BetaTelemetryDestinationWorkspacesParams::all())
    ///     .build();
    /// let telemetry_destination = client
    ///     .beta()
    ///     .organization()
    ///     .telemetry_destinations()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<TelemetryDestinationCreateParams>,
    ) -> Call<BetaTelemetryDestination> {
        Call::new_json(
            &self.client,
            Borrow::<TelemetryDestinationCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Retrieves a telemetry destination.
    ///
    /// Read a destination's configuration, state, and most recent delivery results.
    ///
    /// See the [OpenTelemetry export guide](https://platform.claude.com/docs/en/manage-claude/opentelemetry/api#delivery-and-health)
    /// to learn how the API delivers spans and when it disables a destination.
    ///
    /// `GET /v1/organizations/telemetry_destinations/{destination_id}`
    ///
    /// Accepts [`TelemetryDestinationRetrieveParams`], or `destination_id` alone instead of the struct,
    /// as in `retrieve("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let telemetry_destination = client
    ///     .beta()
    ///     .organization()
    ///     .telemetry_destinations()
    ///     .retrieve("destination_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<TelemetryDestinationRetrieveParams>,
    ) -> Call<BetaTelemetryDestination> {
        Call::new_json(
            &self.client,
            Borrow::<TelemetryDestinationRetrieveParams>::borrow(&params.into_params())
                .to_request(),
        )
    }

    /// Updates a telemetry destination.
    ///
    /// Change a telemetry destination's settings, its state, or which workspaces it covers.
    ///
    /// Send at least one field. Omitted fields keep their stored values, except the registered headers,
    /// which a change of the endpoint's hostname or port removes. Only `display_name`, `traces`, `traces.endpoint_url`,
    /// `traces.content_mode`, `traces.max_content_bytes`, and individual `headers` values accept `null`.
    ///
    /// If another request changes the destination while the update runs, the API returns a 409 `conflict_error`.
    /// Read the destination again, then retry the update.
    ///
    /// See the [OpenTelemetry export guide](https://platform.claude.com/docs/en/manage-claude/opentelemetry/api#delivery-and-health)
    /// to learn more about changing a destination.
    ///
    /// `POST /v1/organizations/telemetry_destinations/{destination_id}`
    ///
    /// Accepts [`TelemetryDestinationUpdateParams`], or `destination_id` alone instead of the struct,
    /// as in `update("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::telemetry_destinations::TelemetryDestinationUpdateParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params =
    ///     TelemetryDestinationUpdateParams::new("destination_id").display_name("display_name");
    /// let telemetry_destination = client
    ///     .beta()
    ///     .organization()
    ///     .telemetry_destinations()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<TelemetryDestinationUpdateParams>,
    ) -> Call<BetaTelemetryDestination> {
        Call::new_json(
            &self.client,
            Borrow::<TelemetryDestinationUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the organization's destinations, newest first, optionally only those that cover given workspaces.
    ///
    /// See the [OpenTelemetry export guide](https://platform.claude.com/docs/en/manage-claude/opentelemetry/api)
    /// to learn more about destinations.
    ///
    /// `GET /v1/organizations/telemetry_destinations`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::telemetry_destinations::TelemetryDestinationListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .telemetry_destinations()
    ///     .list(TelemetryDestinationListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<TelemetryDestinationListParams>,
    ) -> Call<Page<BetaTelemetryDestination>> {
        Call::new_page(
            &self.client,
            Borrow::<TelemetryDestinationListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes a destination and its workspace list.
    ///
    /// The API stops sending spans to the destination. The spans of the workspaces it covered still
    /// go to the other destinations that cover them. A deleted destination can't be read, listed, or restored.
    ///
    /// See the [OpenTelemetry export guide](https://platform.claude.com/docs/en/manage-claude/opentelemetry/api#delivery-and-health)
    /// to learn more about managing a destination.
    ///
    /// `DELETE /v1/organizations/telemetry_destinations/{destination_id}`
    ///
    /// Accepts [`TelemetryDestinationDeleteParams`], or `destination_id` alone instead of the struct,
    /// as in `delete("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_telemetry_destination = client
    ///     .beta()
    ///     .organization()
    ///     .telemetry_destinations()
    ///     .delete("destination_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<TelemetryDestinationDeleteParams>,
    ) -> Call<BetaDeletedTelemetryDestination> {
        Call::new_json(
            &self.client,
            Borrow::<TelemetryDestinationDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Sends one test span, named `anthropic.test`, to the destination with its registered headers, once
    /// and without retries, and report the destination's answer. The response is 200 whether or not the
    /// destination answered with a 2xx status: its `result` has the type `success`, or the type `failure`
    /// and the reason in `error`. The destination's configuration, `state` and `delivery_health` do
    /// not change. A disabled destination can be tested too. Wait 10 seconds between tests of one destination;
    /// a request that comes sooner may be answered with status 429\.
    ///
    /// `POST /v1/organizations/telemetry_destinations/{destination_id}/test`
    ///
    /// Accepts [`TelemetryDestinationTestParams`], or `destination_id` alone instead of the struct, as
    /// in `test("…")`. Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let telemetry_destination_test_response = client
    ///     .beta()
    ///     .organization()
    ///     .telemetry_destinations()
    ///     .test("destination_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn test(
        &self,
        params: impl IntoParams<TelemetryDestinationTestParams>,
    ) -> Call<BetaTelemetryDestinationTestResponse> {
        Call::new_json(
            &self.client,
            Borrow::<TelemetryDestinationTestParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
