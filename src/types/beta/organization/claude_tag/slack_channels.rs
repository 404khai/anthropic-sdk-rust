// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::Object;

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::beta::{
        AnthropicBeta,
        organization::claude_tag::{
            BetaClaudeTagSettingSources, BetaClaudeTagSettings, BetaClaudeTagSettingsCreate,
            BetaClaudeTagSettingsUpdate, BetaClaudeTagSlackChannelIdentifiers,
        },
    },
    wire::{Rest, Wire},
};

/// Confirms that a Slack channel was removed from Claude Tag.
///
/// On the wire: a JSON object with `"type": "slack_channel_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "slack_channel_deleted")]
#[non_exhaustive]
pub struct BetaClaudeTagDeletedSlackChannel {
    /// The removed channel's identifier.
    #[deprecated(note = "Use `slack_channel_id` instead. It always has the same value as `id`.")]
    pub id: String,
    /// The removed channel's identifier, starting with `slch_`.
    pub slack_channel_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagDeletedSlackChannel {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// A Slack channel set up for Claude Tag, with the settings it stores or, with `include_inherited`,
/// the settings that apply in it.
///
/// On the wire: a JSON object with `"type": "slack_channel"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "slack_channel")]
#[non_exhaustive]
pub struct BetaClaudeTagSlackChannel {
    /// The channel's identifier. Starts with `slch_`. It does not change for as long as the channel
    /// is set up, with one exception: a channel that is not configured can get a new one. A channel that
    /// is removed and set up again also has a new one. The old one keeps returning 404; look the channel
    /// up by its Slack identifiers for the new one.
    pub id: String,
    /// Time the channel was set up, by whichever route. It does not change for as long as `id` does not.
    pub created_at: Timestamp,
    /// What the channel itself stores or, with `include_inherited`, what applies in it. `sources` says which.
    #[wire(lazy)]
    pub settings: BetaClaudeTagSettings,
    /// Slack's own identifiers for the channel.
    #[wire(lazy)]
    pub slack: BetaClaudeTagSlackChannelIdentifiers,
    /// For each setting, the settings level its value in `settings` comes from.
    #[wire(lazy)]
    pub sources: BetaClaudeTagSettingSources,
    /// Time Claude Tag's record of the channel last changed. It moves on every change to a setting, and
    /// can also move when something no response holds changes, so a later value says to read the channel
    /// again, not that a setting changed. Attaching or detaching a Bundle does not by itself move it.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagSlackChannel {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// Parameters for [`SlackChannels::create`](crate::resources::beta::organization::claude_tag::slack_channels::SlackChannels::create).
///
/// `slack` is the only required value, so the method also accepts it alone: `create(slack)`. Use this
/// struct to set optional parameters.
///
/// These params serialize to the request's JSON body and deserialize from it. Fields that are sent as
/// headers or in the URL are not part of the JSON. Unknown keys in deserialized JSON are kept and sent
/// with the request.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct SlackChannelCreateParams {
    /// Slack's own identifiers for the channel to set up. The organization must own the workspace.
    pub slack: BetaClaudeTagSlackChannelIdentifiers,
    /// Settings to store on the channel, applied as Update Slack Channel applies them.
    pub settings: Option<BetaClaudeTagSettingsCreate>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl SlackChannelCreateParams {
    /// Creates the params from the required `slack`.
    #[must_use]
    pub fn new(slack: impl Into<BetaClaudeTagSlackChannelIdentifiers>) -> Self {
        Self {
            slack: slack.into(),
            settings: None,
            betas: None,
            rest: Rest::NONE,
        }
    }

    /// Slack's own identifiers for the channel to set up. The organization must own the workspace.
    #[must_use]
    pub fn slack(mut self, value: impl Into<BetaClaudeTagSlackChannelIdentifiers>) -> Self {
        self.slack = value.into();
        self.rest.reset(Self::SHAPE, "slack");
        self
    }

    /// Settings to store on the channel, applied as Update Slack Channel applies them.
    #[must_use]
    pub fn settings(mut self, value: impl crate::IntoOption<BetaClaudeTagSettingsCreate>) -> Self {
        self.settings = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<SlackChannelCreateParams> for BetaClaudeTagSlackChannelIdentifiers {
    #[inline]
    fn into_params(self) -> impl Borrow<SlackChannelCreateParams> {
        SlackChannelCreateParams::new(self)
    }
}

/// Parameters for [`SlackChannels::retrieve`](crate::resources::beta::organization::claude_tag::slack_channels::SlackChannels::retrieve).
///
/// `id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use this struct
/// to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SlackChannelRetrieveParams {
    /// The channel's identifier, starting with `slch_`.
    pub id: String,
    /// When `true`, `settings` holds what applies in the channel once the settings levels above it are
    /// taken into account, and every member of `sources` names the level a value comes from. When `false`
    /// or left out, `settings` holds what the channel itself stores.
    ///
    /// Sent as the `include_inherited` query parameter.
    pub include_inherited: Option<bool>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl SlackChannelRetrieveParams {
    /// Creates the params from the required `id`.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            include_inherited: None,
            betas: None,
        }
    }

    /// When `true`, `settings` holds what applies in the channel once the settings levels above it are
    /// taken into account, and every member of `sources` names the level a value comes from. When `false`
    /// or left out, `settings` holds what the channel itself stores.
    #[must_use]
    pub fn include_inherited(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_inherited = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<SlackChannelRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<SlackChannelRetrieveParams> {
        SlackChannelRetrieveParams::new(self)
    }
}

impl IntoParams<SlackChannelRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<SlackChannelRetrieveParams> {
        SlackChannelRetrieveParams::new(self)
    }
}

impl IntoParams<SlackChannelRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<SlackChannelRetrieveParams> {
        SlackChannelRetrieveParams::new(self)
    }
}

/// Parameters for [`SlackChannels::update`](crate::resources::beta::organization::claude_tag::slack_channels::SlackChannels::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct SlackChannelUpdateParams {
    /// The channel's identifier, starting with `slch_`.
    #[wire(beside)]
    pub id: String,
    /// The settings to change.
    pub settings: BetaClaudeTagSettingsUpdate,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl SlackChannelUpdateParams {
    /// The settings to change.
    #[must_use]
    pub fn settings(mut self, value: impl Into<BetaClaudeTagSettingsUpdate>) -> Self {
        self.settings = value.into();
        self.rest.reset(Self::SHAPE, "settings");
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`SlackChannelUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `id`
/// - `settings`
#[must_use]
pub struct SlackChannelUpdateParamsBuilder<_S>(SlackChannelUpdateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum id {}

    #[derive(Debug)]
    pub enum settings {}

    impl SlackChannelUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](SlackChannelUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> SlackChannelUpdateParamsBuilder<(Unset<id>, Unset<settings>)> {
            let blank = Self {
                id: Wire::empty(),
                settings: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            SlackChannelUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> SlackChannelUpdateParamsBuilder<(_S1, _S2)> {
    /// Sets [`id`](field@SlackChannelUpdateParams::id).
    #[inline]
    pub fn id(mut self, value: impl Into<String>) -> SlackChannelUpdateParamsBuilder<(Set, _S2)> {
        self.0.id = value.into();
        SlackChannelUpdateParamsBuilder(self.0, PhantomData)
    }

    /// The settings to change.
    #[inline]
    pub fn settings(
        mut self,
        value: impl Into<BetaClaudeTagSettingsUpdate>,
    ) -> SlackChannelUpdateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.settings(value);
        SlackChannelUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> SlackChannelUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> SlackChannelUpdateParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@SlackChannelUpdateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`SlackChannelUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for SlackChannelUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for SlackChannelUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("SlackChannelUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`SlackChannels::list`](crate::resources::beta::organization::claude_tag::slack_channels::SlackChannels::list).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SlackChannelListParams {
    /// The Slack workspace whose channels to list: Slack's identifier for it, as in the channel object's
    /// `slack.workspace_id`, not the workspace object's `id`.
    ///
    /// Sent as the `slack_workspace_id` query parameter.
    pub slack_workspace_id: String,
    /// When `true`, `settings` holds what applies in each channel once the settings levels above it are
    /// taken into account, and every member of `sources` names the level a value comes from. When `false`
    /// or left out, `settings` holds what each channel itself stores.
    ///
    /// Sent as the `include_inherited` query parameter.
    pub include_inherited: Option<bool>,
    /// Number of items to return per page, between 1 and 100\. Defaults to 20\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Slack's identifier for one channel of that workspace, as in the channel object's `slack.channel_id`.
    /// It is not the channel object's `id`. With it `data` holds that channel alone, or nothing when
    /// the channel is not set up.
    ///
    /// Sent as the `slack_channel_id` query parameter.
    pub slack_channel_id: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl SlackChannelListParams {
    /// Creates the params from the required `slack_workspace_id`.
    #[must_use]
    pub fn new(slack_workspace_id: impl Into<String>) -> Self {
        Self {
            slack_workspace_id: slack_workspace_id.into(),
            include_inherited: None,
            limit: None,
            page: None,
            slack_channel_id: None,
            betas: None,
        }
    }

    /// When `true`, `settings` holds what applies in each channel once the settings levels above it are
    /// taken into account, and every member of `sources` names the level a value comes from. When `false`
    /// or left out, `settings` holds what each channel itself stores.
    #[must_use]
    pub fn include_inherited(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.include_inherited = value.into_option();
        self
    }

    /// Number of items to return per page, between 1 and 100\. Defaults to 20\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Slack's identifier for one channel of that workspace, as in the channel object's `slack.channel_id`.
    /// It is not the channel object's `id`. With it `data` holds that channel alone, or nothing when
    /// the channel is not set up.
    #[must_use]
    pub fn slack_channel_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.slack_channel_id = value.into_option();
        self
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`SlackChannels::delete`](crate::resources::beta::organization::claude_tag::slack_channels::SlackChannels::delete).
///
/// `id` is the only required value, so the method also accepts it alone: `delete("…")`. Use this struct
/// to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SlackChannelDeleteParams {
    /// The channel's identifier, starting with `slch_`.
    pub id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl SlackChannelDeleteParams {
    /// Creates the params from the required `id`.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            betas: None,
        }
    }

    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<SlackChannelDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<SlackChannelDeleteParams> {
        SlackChannelDeleteParams::new(self)
    }
}

impl IntoParams<SlackChannelDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<SlackChannelDeleteParams> {
        SlackChannelDeleteParams::new(self)
    }
}

impl IntoParams<SlackChannelDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<SlackChannelDeleteParams> {
        SlackChannelDeleteParams::new(self)
    }
}

impl SlackChannelCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.slack_channels.create",
                    "/v1/organizations/claude_tag/slack_channels",
                )
                .created_id("anthropic.organization.claude_tag.slack_channel.id", "id")
            },
            http::Method::POST,
            "/v1/organizations/claude_tag/slack_channels",
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")])
        .json(self)
    }
}

impl SlackChannelRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/slack_channels/{}",
            crate::dispatch::path_segment("id", &self.id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.slack_channels.retrieve",
                    "/v1/organizations/claude_tag/slack_channels/{id}",
                )
                .query(&["include_inherited"])
                .path_ids(&["anthropic.organization.claude_tag.slack_channel.id"])
            },
            http::Method::GET,
            path,
        )
        .query("include_inherited", &self.include_inherited)
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl SlackChannelUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/slack_channels/{}",
            crate::dispatch::path_segment("id", &self.id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.slack_channels.update",
                    "/v1/organizations/claude_tag/slack_channels/{id}",
                )
                .path_ids(&["anthropic.organization.claude_tag.slack_channel.id"])
            },
            http::Method::POST,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}

impl SlackChannelListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.slack_channels.list",
                    "/v1/organizations/claude_tag/slack_channels",
                )
                .query(&[
                    "include_inherited",
                    "limit",
                    "page",
                    "slack_channel_id",
                    "slack_workspace_id",
                ])
            },
            http::Method::GET,
            "/v1/organizations/claude_tag/slack_channels",
        )
        .query("slack_workspace_id", &self.slack_workspace_id)
        .query("include_inherited", &self.include_inherited)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .query("slack_channel_id", &self.slack_channel_id)
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")])
    }
}

impl SlackChannelDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/slack_channels/{}",
            crate::dispatch::path_segment("id", &self.id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.slack_channels.delete",
                    "/v1/organizations/claude_tag/slack_channels/{id}",
                )
                .path_ids(&["anthropic.organization.claude_tag.slack_channel.id"])
            },
            http::Method::DELETE,
            path,
        )
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")]))
    }
}
