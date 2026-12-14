// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    client::Client,
    resources::beta::organization::claude_tag::{
        bundles::Bundles, slack_channels::SlackChannels, slack_workspaces::SlackWorkspaces,
    },
};

/// The `beta.organization.claude_tag.bundles` resource.
pub mod bundles;
/// The `beta.organization.claude_tag.slack_channels` resource.
pub mod slack_channels;
/// The `beta.organization.claude_tag.slack_workspaces` resource.
pub mod slack_workspaces;

/// The `beta.organization.claude_tag` resource.
///
/// This handle is returned by `client.beta().organization().claude_tag()`.
#[derive(Clone, Debug)]
pub struct ClaudeTag {
    pub(crate) client: Client,
}

impl ClaudeTag {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `beta.organization.claude_tag.slack_channels` resource.
    #[must_use]
    #[inline]
    pub fn slack_channels(&self) -> SlackChannels {
        SlackChannels::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.claude_tag.slack_workspaces` resource.
    #[must_use]
    #[inline]
    pub fn slack_workspaces(&self) -> SlackWorkspaces {
        SlackWorkspaces::new(self.client.clone())
    }

    /// Returns a handle to the `beta.organization.claude_tag.bundles` resource.
    #[must_use]
    #[inline]
    pub fn bundles(&self) -> Bundles {
        Bundles::new(self.client.clone())
    }
}
