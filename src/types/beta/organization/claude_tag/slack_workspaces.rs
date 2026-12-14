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
            BetaClaudeTagSettingSources, BetaClaudeTagSettings, BetaClaudeTagSettingsUpdate,
            BetaClaudeTagSlackWorkspaceIdentifiers,
        },
    },
    wire::{Rest, Wire},
};

/// A Slack workspace the organization has connected, itself or through its Slack Enterprise Grid, with
/// the settings it stores or, with `include_inherited`, the settings that apply in it.
///
/// On the wire: a JSON object with `"type": "slack_workspace"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "slack_workspace")]
#[non_exhaustive]
pub struct BetaClaudeTagSlackWorkspace {
    /// The workspace's identifier. Starts with `slws_`. It does not change for as long as the workspace
    /// is set up. A workspace that is removed and set up again has a new one, and the old one keeps returning
    /// 404; look the workspace up by its Slack identifier for the new one.
    pub id: String,
    /// Time the workspace was set up, by whichever route. It does not change for as long as `id` does not.
    pub created_at: Timestamp,
    /// What the workspace itself stores or, with `include_inherited`, what applies in it. `sources` says which.
    #[wire(lazy)]
    pub settings: BetaClaudeTagSettings,
    /// Slack's own identifier for the workspace.
    #[wire(lazy)]
    pub slack: BetaClaudeTagSlackWorkspaceIdentifiers,
    /// For each setting, the settings level its value in `settings` comes from.
    #[wire(lazy)]
    pub sources: BetaClaudeTagSettingSources,
    /// Time Claude Tag's record of the workspace last changed. It moves on every change to a setting,
    /// and can also move when something no response holds changes, so a later value says to read the
    /// workspace again, not that a setting changed. Attaching or detaching a Bundle does not by itself
    /// move it.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagSlackWorkspace {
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

/// Parameters for [`SlackWorkspaces::retrieve`](crate::resources::beta::organization::claude_tag::slack_workspaces::SlackWorkspaces::retrieve).
///
/// `id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use this struct
/// to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SlackWorkspaceRetrieveParams {
    /// The workspace's identifier, starting with `slws_`.
    pub id: String,
    /// When `true`, `settings` holds what applies in the workspace once the organization's Slack defaults
    /// are taken into account, and every member of `sources` names the level a value comes from. When
    /// `false` or left out, `settings` holds what the workspace itself stores.
    ///
    /// Sent as the `include_inherited` query parameter.
    pub include_inherited: Option<bool>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl SlackWorkspaceRetrieveParams {
    /// Creates the params from the required `id`.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            include_inherited: None,
            betas: None,
        }
    }

    /// When `true`, `settings` holds what applies in the workspace once the organization's Slack defaults
    /// are taken into account, and every member of `sources` names the level a value comes from. When
    /// `false` or left out, `settings` holds what the workspace itself stores.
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

impl IntoParams<SlackWorkspaceRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<SlackWorkspaceRetrieveParams> {
        SlackWorkspaceRetrieveParams::new(self)
    }
}

impl IntoParams<SlackWorkspaceRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<SlackWorkspaceRetrieveParams> {
        SlackWorkspaceRetrieveParams::new(self)
    }
}

impl IntoParams<SlackWorkspaceRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<SlackWorkspaceRetrieveParams> {
        SlackWorkspaceRetrieveParams::new(self)
    }
}

/// Parameters for [`SlackWorkspaces::update`](crate::resources::beta::organization::claude_tag::slack_workspaces::SlackWorkspaces::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct SlackWorkspaceUpdateParams {
    /// The workspace's identifier, starting with `slws_`.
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

impl SlackWorkspaceUpdateParams {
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

/// A builder for [`SlackWorkspaceUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `id`
/// - `settings`
#[must_use]
pub struct SlackWorkspaceUpdateParamsBuilder<_S>(
    SlackWorkspaceUpdateParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum id {}

    #[derive(Debug)]
    pub enum settings {}

    impl SlackWorkspaceUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](SlackWorkspaceUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> SlackWorkspaceUpdateParamsBuilder<(Unset<id>, Unset<settings>)> {
            let blank = Self {
                id: Wire::empty(),
                settings: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            SlackWorkspaceUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> SlackWorkspaceUpdateParamsBuilder<(_S1, _S2)> {
    /// Sets [`id`](field@SlackWorkspaceUpdateParams::id).
    #[inline]
    pub fn id(mut self, value: impl Into<String>) -> SlackWorkspaceUpdateParamsBuilder<(Set, _S2)> {
        self.0.id = value.into();
        SlackWorkspaceUpdateParamsBuilder(self.0, PhantomData)
    }

    /// The settings to change.
    #[inline]
    pub fn settings(
        mut self,
        value: impl Into<BetaClaudeTagSettingsUpdate>,
    ) -> SlackWorkspaceUpdateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.settings(value);
        SlackWorkspaceUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> SlackWorkspaceUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> SlackWorkspaceUpdateParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@SlackWorkspaceUpdateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`SlackWorkspaceUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for SlackWorkspaceUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for SlackWorkspaceUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("SlackWorkspaceUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`SlackWorkspaces::list`](crate::resources::beta::organization::claude_tag::slack_workspaces::SlackWorkspaces::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct SlackWorkspaceListParams {
    /// When `true`, `settings` holds what applies in each workspace once the organization's Slack defaults
    /// are taken into account, and every member of `sources` names the level a value comes from. When
    /// `false` or left out, `settings` holds what each workspace itself stores.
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
    /// Slack's identifier for one workspace, as in the workspace object's `slack.workspace_id`, not
    /// its `id`. With it `data` holds that workspace alone, or nothing when it is not set up.
    ///
    /// Sent as the `slack_workspace_id` query parameter.
    pub slack_workspace_id: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl SlackWorkspaceListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// When `true`, `settings` holds what applies in each workspace once the organization's Slack defaults
    /// are taken into account, and every member of `sources` names the level a value comes from. When
    /// `false` or left out, `settings` holds what each workspace itself stores.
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

    /// Slack's identifier for one workspace, as in the workspace object's `slack.workspace_id`, not
    /// its `id`. With it `data` holds that workspace alone, or nothing when it is not set up.
    #[must_use]
    pub fn slack_workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.slack_workspace_id = value.into_option();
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

impl SlackWorkspaceRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/slack_workspaces/{}",
            crate::dispatch::path_segment("id", &self.id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.slack_workspaces.retrieve",
                    "/v1/organizations/claude_tag/slack_workspaces/{id}",
                )
                .query(&["include_inherited"])
                .path_ids(&["anthropic.organization.claude_tag.slack_workspace.id"])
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

impl SlackWorkspaceUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/slack_workspaces/{}",
            crate::dispatch::path_segment("id", &self.id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.slack_workspaces.update",
                    "/v1/organizations/claude_tag/slack_workspaces/{id}",
                )
                .path_ids(&["anthropic.organization.claude_tag.slack_workspace.id"])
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

impl SlackWorkspaceListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.slack_workspaces.list",
                    "/v1/organizations/claude_tag/slack_workspaces",
                )
                .query(&[
                    "include_inherited",
                    "limit",
                    "page",
                    "slack_workspace_id",
                ])
            },
            http::Method::GET,
            "/v1/organizations/claude_tag/slack_workspaces",
        )
        .query("include_inherited", &self.include_inherited)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .query("slack_workspace_id", &self.slack_workspace_id)
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")])
    }
}
