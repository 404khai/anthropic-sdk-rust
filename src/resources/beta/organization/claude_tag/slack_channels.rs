// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::organization::claude_tag::slack_channels::{
        BetaClaudeTagDeletedSlackChannel, BetaClaudeTagSlackChannel, SlackChannelCreateParams,
        SlackChannelDeleteParams, SlackChannelListParams, SlackChannelRetrieveParams,
        SlackChannelUpdateParams,
    },
};

/// The `beta.organization.claude_tag.slack_channels` resource.
///
/// This handle is returned by `client.beta().organization().claude_tag().slack_channels()`.
#[derive(Clone, Debug)]
pub struct SlackChannels {
    pub(crate) client: Client,
}

impl SlackChannels {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Sets a Slack channel up for Claude Tag and returns it with its identifier. If the channel is
    /// already set up, whether in claude.ai, by Claude's first use in it or by an earlier request, the
    /// existing channel is returned, so the request can be repeated. `settings`, when sent, is applied
    /// as an update applies it. Before a channel is set up, Claude's Slack app confirms with Slack that
    /// the channel is in the workspace, is not archived and is visible to the app; a channel that fails
    /// the confirmation returns 404\. Setting the channel up and applying `settings` are two steps:
    /// when the second is refused, the response is the refusal, the channel stays set up with every setting
    /// unset, and the error's `details.slack_channel_id` holds the channel's identifier.
    ///
    /// `POST /v1/organizations/claude_tag/slack_channels`
    ///
    /// Accepts [`SlackChannelCreateParams`], or `slack` alone instead of the struct, as in `create(slack)`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::{
    ///     BetaClaudeTagSettingsCreate, BetaClaudeTagSlackChannelIdentifiers,
    ///     slack_channels::SlackChannelCreateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = SlackChannelCreateParams::new(
    ///     BetaClaudeTagSlackChannelIdentifiers::builder()
    ///         .workspace_id("T0123ABCD")
    ///         .channel_id("C0456EFGH")
    ///         .build(),
    /// )
    /// .settings(
    ///     BetaClaudeTagSettingsCreate::new()
    ///         .enabled(true)
    ///         .instructions("Keep replies short."),
    /// );
    /// let claude_tag_slack_channel = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .slack_channels()
    ///     .create(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(
        &self,
        params: impl IntoParams<SlackChannelCreateParams>,
    ) -> Call<BetaClaudeTagSlackChannel> {
        Call::new_json(
            &self.client,
            Borrow::<SlackChannelCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets one Slack channel and its settings. By default `settings` holds what the channel itself stores:
    /// a setting that is null there is not set on the channel and is inherited. With `include_inherited=true`,
    /// `settings` holds what applies in the channel once the settings levels above it are taken into
    /// account, and the request fails with 503 rather than resolve against a settings level that could
    /// not be read. Either way `sources` names the settings level each value comes from, so a caller
    /// tells the channel's own value from an inherited one by its source, not by whether it is null.
    ///
    /// `GET /v1/organizations/claude_tag/slack_channels/{id}`
    ///
    /// Accepts [`SlackChannelRetrieveParams`], or `id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let claude_tag_slack_channel = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .slack_channels()
    ///     .retrieve("slch_01SvpyRQK3nN6eH9uhRA7n1q")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(
        &self,
        params: impl IntoParams<SlackChannelRetrieveParams>,
    ) -> Call<BetaClaudeTagSlackChannel> {
        Call::new_json(
            &self.client,
            Borrow::<SlackChannelRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Updates a Slack channel.
    ///
    /// Change the settings a Slack channel stores. The update is partial: a setting left out is unchanged,
    /// and a setting sent as null is cleared, so the channel inherits it. If any value is refused, no
    /// setting in the request is stored. A group direct message takes no settings and returns 400\.
    ///
    /// `POST /v1/organizations/claude_tag/slack_channels/{id}`
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::{
    ///     BetaClaudeTagSettingsUpdate, slack_channels::SlackChannelUpdateParams,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = SlackChannelUpdateParams::builder()
    ///     .id("slch_01SvpyRQK3nN6eH9uhRA7n1q")
    ///     .settings(BetaClaudeTagSettingsUpdate::new())
    ///     .build();
    /// let claude_tag_slack_channel = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .slack_channels()
    ///     .update(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update(
        &self,
        params: impl IntoParams<SlackChannelUpdateParams>,
    ) -> Call<BetaClaudeTagSlackChannel> {
        Call::new_json(
            &self.client,
            Borrow::<SlackChannelUpdateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists the set-up Slack channels of one Slack workspace, newest first by `created_at`. A channel
    /// that is not set up is not listed: Slack holds the full list of a workspace's channels. Pass `slack_channel_id`
    /// as well to look one channel up by its Slack identifiers: `data` then holds that channel, or is
    /// empty when it is not set up, and `limit` and `page` are ignored. A workspace that the organization
    /// owns only through a Slack Enterprise Grid returns 404 until it is set up. With `include_inherited=true`
    /// each channel's `settings` holds what applies in it, and the request fails with 503 rather than
    /// resolve against a settings level that could not be read. A `page` cursor resumes only a request
    /// with the same `include_inherited`.
    ///
    /// `GET /v1/organizations/claude_tag/slack_channels`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::organization::claude_tag::slack_channels::SlackChannelListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = SlackChannelListParams::new("slack_workspace_id");
    /// let page = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .slack_channels()
    ///     .list(params)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(
        &self,
        params: impl IntoParams<SlackChannelListParams>,
    ) -> Call<Page<BetaClaudeTagSlackChannel>> {
        Call::new_page(
            &self.client,
            Borrow::<SlackChannelListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Removes a Slack channel from Claude Tag. This deletes the channel's stored settings and its Bundle
    /// Targets at once, and then, in the background, the channel's sessions and their transcripts, its
    /// memory, its routines and the artifacts published from it. None of it can be restored. The channel
    /// in Slack and its messages are unchanged. The request is refused with 400 and `error.details.error_code`
    /// `slack_channel_enabled` while `enabled` resolves to `true` for the channel, as a read with `include_inherited=true`
    /// returns it: set `enabled` to `false` on the channel first. This guards against removing a channel
    /// in use by mistake; it is not a way to keep Claude out, because the removal deletes the channel's
    /// own `enabled: false` with its other settings, after which the channel inherits again and Claude's
    /// next use of it can set it up anew with a new identifier. The identifier returns 404 as soon as
    /// the request returns, so a repeated removal returns 404\. A group direct message returns 400, and
    /// so does a channel that holds configuration this API does not manage.
    ///
    /// `DELETE /v1/organizations/claude_tag/slack_channels/{id}`
    ///
    /// Accepts [`SlackChannelDeleteParams`], or `id` alone instead of the struct, as in `delete("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let claude_tag_deleted_slack_channel = client
    ///     .beta()
    ///     .organization()
    ///     .claude_tag()
    ///     .slack_channels()
    ///     .delete("slch_01SvpyRQK3nN6eH9uhRA7n1q")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<SlackChannelDeleteParams>,
    ) -> Call<BetaClaudeTagDeletedSlackChannel> {
        Call::new_json(
            &self.client,
            Borrow::<SlackChannelDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
