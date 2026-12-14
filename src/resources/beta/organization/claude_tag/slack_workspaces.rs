// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::claude_tag::slack_workspaces::{
        BetaClaudeTagSlackWorkspace, SlackWorkspaceListParams, SlackWorkspaceRetrieveParams,
        SlackWorkspaceUpdateParams,
    },
};

/// The `beta.organization.claude_tag.slack_workspaces` resource.
///
/// This handle is returned by `client.beta().organization().claude_tag().slack_workspaces()`.
#[derive(Clone, Debug)]
pub struct SlackWorkspaces {
    pub(crate) client: Client,
}

impl SlackWorkspaces {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Gets one Slack workspace and its settings. By default `settings` holds what the workspace itself
    /// stores: a setting that is null there is not set on the workspace and is inherited. With `include_inherited=true`,
    /// `settings` holds what applies in the workspace once the organization's Slack defaults are taken
    /// into account, and the request fails with 503 rather than resolve against a settings level that
    /// could not be read. Either way `sources` names the settings level each value comes from.
    ///
    /// `GET /v1/organizations/claude_tag/slack_workspaces/{id}`
    ///
    /// Accepts [`SlackWorkspaceRetrieveParams`], or `id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let claude_tag_slack_workspace = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .slack_workspaces()
    ///     .retrieve("slws_01Hq8TzW5mKc2YbX7vNd4RfJ")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<SlackWorkspaceRetrieveParams>,
    ) -> Call<BetaClaudeTagSlackWorkspace> {
        Call::new_json(
            &self.client,
            Borrow::<SlackWorkspaceRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a Slack workspace.
    ///
    /// Change the settings a Slack workspace stores. The update is partial: a setting left out is unchanged,
    /// and a setting sent as null is cleared, so the workspace inherits it. If any value is refused,
    /// no setting in the request is stored.
    ///
    /// `POST /v1/organizations/claude_tag/slack_workspaces/{id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::{
    ///     BetaClaudeTagSettingsUpdate, slack_workspaces::SlackWorkspaceUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = SlackWorkspaceUpdateParams::builder()
    ///     .id("slws_01Hq8TzW5mKc2YbX7vNd4RfJ")
    ///     .settings(
    ///         BetaClaudeTagSettingsUpdate::new()
    ///             .enabled(true)
    ///             .instructions("Keep replies short."),
    ///     )
    ///     .build();
    /// let claude_tag_slack_workspace = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .slack_workspaces()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<SlackWorkspaceUpdateParams>,
    ) -> Call<BetaClaudeTagSlackWorkspace> {
        Call::new_json(
            &self.client,
            Borrow::<SlackWorkspaceUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the set-up Slack workspaces the organization owns, newest first by `created_at`. Pass `slack_workspace_id`
    /// to look one workspace up by its Slack identifier: `data` then holds that workspace, or is empty
    /// when it is not set up. A workspace of a Slack Enterprise Grid the organization has connected
    /// returns 404 until it is set up. With `include_inherited=true` each workspace's `settings` holds
    /// what applies in it, and the request fails with 503 rather than resolve against a settings level
    /// that could not be read. A `page` cursor resumes only a request with the same `include_inherited`.
    ///
    /// `GET /v1/organizations/claude_tag/slack_workspaces`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::slack_workspaces::SlackWorkspaceListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .slack_workspaces()
    ///     .list(SlackWorkspaceListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<SlackWorkspaceListParams>,
    ) -> Call<Page<BetaClaudeTagSlackWorkspace>> {
        Call::new_page(
            &self.client,
            Borrow::<SlackWorkspaceListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }
}
