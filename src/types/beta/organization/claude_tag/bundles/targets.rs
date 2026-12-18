// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, Union};

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownVariant, beta::AnthropicBeta},
    wire::{Rest, Wire},
};

/// One Bundle attached to one Slack channel or one Slack workspace. More types of target can be added.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaClaudeTagBundleTarget {
    /// One Bundle attached to one Slack channel. The Bundle can be used in that channel only.
    ///
    /// `"type": "slack_channel"`
    #[wire("slack_channel")]
    SlackChannel(BetaClaudeTagSlackChannelBundleTarget),
    /// One Bundle attached to one Slack workspace. The Bundle can be used in the workspace and in every
    /// channel in it.
    ///
    /// `"type": "slack_workspace"`
    #[wire("slack_workspace")]
    SlackWorkspace(BetaClaudeTagSlackWorkspaceBundleTarget),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClaudeTagBundleTarget {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::SlackChannel(_) => "slack_channel",
            Self::SlackWorkspace(_) => "slack_workspace",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::SlackChannel(value) => Some(value.id.as_str()),
            Self::SlackWorkspace(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
        }
    }

    /// Returns the variant's `created_at` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn created_at(&self) -> Option<Timestamp> {
        match self {
            Self::SlackChannel(value) => Some(value.created_at),
            Self::SlackWorkspace(value) => Some(value.created_at),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["created_at"]),
        }
    }

    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response. Also returns `None` if the variant is
    /// `Unknown` or if the response body was not a JSON object (a string, for example).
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

impl From<BetaClaudeTagSlackChannelBundleTarget> for BetaClaudeTagBundleTarget {
    #[inline]
    fn from(value: BetaClaudeTagSlackChannelBundleTarget) -> Self {
        Self::SlackChannel(value)
    }
}

impl From<BetaClaudeTagSlackWorkspaceBundleTarget> for BetaClaudeTagBundleTarget {
    #[inline]
    fn from(value: BetaClaudeTagSlackWorkspaceBundleTarget) -> Self {
        Self::SlackWorkspace(value)
    }
}

/// The `target` parameter of [`TargetCreateParams`].
///
/// [`TargetCreateParams`]: crate::types::beta::organization::claude_tag::bundles::targets::TargetCreateParams
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaClaudeTagBundleTargetCreate {
    /// Attach the Bundle to a Slack channel.
    ///
    /// `"type": "slack_channel"`
    #[wire("slack_channel")]
    SlackChannel(BetaClaudeTagSlackChannelBundleTargetCreate),
    /// Attach the Bundle to a Slack workspace.
    ///
    /// `"type": "slack_workspace"`
    #[wire("slack_workspace")]
    SlackWorkspace(BetaClaudeTagSlackWorkspaceBundleTargetCreate),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClaudeTagBundleTargetCreate {
    /// Creates a value whose `type` field is `slack_channel`.
    ///
    /// Attach the Bundle to a Slack channel.
    #[must_use]
    pub fn slack_channel(slack_channel_id: impl Into<String>) -> Self {
        Self::SlackChannel(BetaClaudeTagSlackChannelBundleTargetCreate::new(
            slack_channel_id,
        ))
    }

    /// Creates a value whose `type` field is `slack_workspace`.
    ///
    /// Attach the Bundle to a Slack workspace.
    #[must_use]
    pub fn slack_workspace(slack_workspace_id: impl Into<String>) -> Self {
        Self::SlackWorkspace(BetaClaudeTagSlackWorkspaceBundleTargetCreate::new(
            slack_workspace_id,
        ))
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::SlackChannel(_) => "slack_channel",
            Self::SlackWorkspace(_) => "slack_workspace",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaClaudeTagSlackChannelBundleTargetCreate> for BetaClaudeTagBundleTargetCreate {
    #[inline]
    fn from(value: BetaClaudeTagSlackChannelBundleTargetCreate) -> Self {
        Self::SlackChannel(value)
    }
}

impl From<BetaClaudeTagSlackWorkspaceBundleTargetCreate> for BetaClaudeTagBundleTargetCreate {
    #[inline]
    fn from(value: BetaClaudeTagSlackWorkspaceBundleTargetCreate) -> Self {
        Self::SlackWorkspace(value)
    }
}

impl TryFrom<Value> for BetaClaudeTagBundleTargetCreate {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// Confirms that a Bundle was detached.
///
/// On the wire: a JSON object with `"type": "bundle_target_deleted"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "bundle_target_deleted")]
#[non_exhaustive]
pub struct BetaClaudeTagDeletedBundleTarget {
    /// The identifier the Bundle Target had.
    #[deprecated(note = "Use `bundle_target_id` instead. It always has the same value as `id`.")]
    pub id: String,
    /// The identifier the Bundle Target had.
    pub bundle_target_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagDeletedBundleTarget {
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

/// One Bundle attached to one Slack channel. The Bundle can be used in that channel only.
///
/// On the wire: a JSON object with `"type": "slack_channel"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "slack_channel")]
#[non_exhaustive]
pub struct BetaClaudeTagSlackChannelBundleTarget {
    /// The Bundle Target's identifier. Starts with `btgt_`. No two Bundle Targets have the same one,
    /// and the same Bundle and target always give the same one, also after a detach and a new attach.
    /// It is opaque.
    pub id: String,
    /// Time the Bundle was attached.
    pub created_at: Timestamp,
    /// The identifier of the Slack channel the Bundle is attached to, starting with `slch_`. It is the
    /// channel object's `id`, not Slack's `channel_id`.
    pub slack_channel_id: String,
    pub(crate) rest: Rest,
}

/// Attach the Bundle to a Slack channel.
///
/// On the wire: a JSON object with `"type": "slack_channel"`.
#[derive(Clone, Object)]
#[wire(request, tag = "slack_channel")]
#[non_exhaustive]
pub struct BetaClaudeTagSlackChannelBundleTargetCreate {
    /// The identifier of the Slack channel to attach the Bundle to, starting with `slch_`. It is the
    /// channel object's `id`, not Slack's `channel_id`.
    pub slack_channel_id: String,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagSlackChannelBundleTargetCreate {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(slack_channel_id: impl Into<String>) -> Self {
        Self {
            slack_channel_id: slack_channel_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// One Bundle attached to one Slack workspace. The Bundle can be used in the workspace and in every
/// channel in it.
///
/// On the wire: a JSON object with `"type": "slack_workspace"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "slack_workspace")]
#[non_exhaustive]
pub struct BetaClaudeTagSlackWorkspaceBundleTarget {
    /// The Bundle Target's identifier. Starts with `btgt_`. No two Bundle Targets have the same one,
    /// and the same Bundle and target always give the same one, also after a detach and a new attach.
    /// It is opaque.
    pub id: String,
    /// Time the Bundle was attached.
    pub created_at: Timestamp,
    /// The identifier of the Slack workspace the Bundle is attached to, starting with `slws_`.
    pub slack_workspace_id: String,
    pub(crate) rest: Rest,
}

/// Attach the Bundle to a Slack workspace.
///
/// On the wire: a JSON object with `"type": "slack_workspace"`.
#[derive(Clone, Object)]
#[wire(request, tag = "slack_workspace")]
#[non_exhaustive]
pub struct BetaClaudeTagSlackWorkspaceBundleTargetCreate {
    /// The identifier of the Slack workspace to attach the Bundle to, starting with `slws_`.
    pub slack_workspace_id: String,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagSlackWorkspaceBundleTargetCreate {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(slack_workspace_id: impl Into<String>) -> Self {
        Self {
            slack_workspace_id: slack_workspace_id.into(),
            rest: Rest::NONE,
        }
    }
}

/// Parameters for [`Targets::create`](crate::resources::beta::organization::claude_tag::bundles::targets::Targets::create).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TargetCreateParams {
    /// The Bundle's identifier, starting with `capp_`.
    pub bundle_id: String,
    /// Sent as the body of the request.
    pub target: BetaClaudeTagBundleTargetCreate,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl TargetCreateParams {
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

/// A builder for [`TargetCreateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `bundle_id`
/// - `target`
#[must_use]
pub struct TargetCreateParamsBuilder<_S>(TargetCreateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum bundle_id {}

    #[derive(Debug)]
    pub enum target {}

    impl TargetCreateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](TargetCreateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> TargetCreateParamsBuilder<(Unset<bundle_id>, Unset<target>)> {
            let blank = Self {
                bundle_id: Wire::empty(),
                target: Wire::empty(),
                betas: Wire::empty(),
            };
            TargetCreateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> TargetCreateParamsBuilder<(_S1, _S2)> {
    /// Sets [`bundle_id`](field@TargetCreateParams::bundle_id).
    #[inline]
    pub fn bundle_id(mut self, value: impl Into<String>) -> TargetCreateParamsBuilder<(Set, _S2)> {
        self.0.bundle_id = value.into();
        TargetCreateParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`target`](field@TargetCreateParams::target).
    #[inline]
    pub fn target(
        mut self,
        value: impl Into<BetaClaudeTagBundleTargetCreate>,
    ) -> TargetCreateParamsBuilder<(_S1, Set)> {
        self.0.target = value.into();
        TargetCreateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> TargetCreateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> TargetCreateParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@TargetCreateParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for TargetCreateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for TargetCreateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("TargetCreateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Serializes the value that is sent as the request body.
impl serde::Serialize for TargetCreateParams {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.target.serialize(serializer)
    }
}

/// Parameters for [`Targets::retrieve`](crate::resources::beta::organization::claude_tag::bundles::targets::Targets::retrieve).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TargetRetrieveParams {
    /// The Bundle's identifier, starting with `capp_`.
    pub bundle_id: String,
    /// The Bundle Target's identifier, starting with `btgt_`. Attach Bundle and List Bundle Targets return
    /// it. It is never the identifier of the channel or workspace.
    pub target_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl TargetRetrieveParams {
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

/// A builder for [`TargetRetrieveParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `bundle_id`
/// - `target_id`
#[must_use]
pub struct TargetRetrieveParamsBuilder<_S>(TargetRetrieveParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum bundle_id {}

    #[derive(Debug)]
    pub enum target_id {}

    impl TargetRetrieveParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](TargetRetrieveParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> TargetRetrieveParamsBuilder<(Unset<bundle_id>, Unset<target_id>)> {
            let blank = Self {
                bundle_id: Wire::empty(),
                target_id: Wire::empty(),
                betas: Wire::empty(),
            };
            TargetRetrieveParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> TargetRetrieveParamsBuilder<(_S1, _S2)> {
    /// Sets [`bundle_id`](field@TargetRetrieveParams::bundle_id).
    #[inline]
    pub fn bundle_id(
        mut self,
        value: impl Into<String>,
    ) -> TargetRetrieveParamsBuilder<(Set, _S2)> {
        self.0.bundle_id = value.into();
        TargetRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`target_id`](field@TargetRetrieveParams::target_id).
    #[inline]
    pub fn target_id(
        mut self,
        value: impl Into<String>,
    ) -> TargetRetrieveParamsBuilder<(_S1, Set)> {
        self.0.target_id = value.into();
        TargetRetrieveParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> TargetRetrieveParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> TargetRetrieveParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@TargetRetrieveParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for TargetRetrieveParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for TargetRetrieveParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("TargetRetrieveParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Targets::list`](crate::resources::beta::organization::claude_tag::bundles::targets::Targets::list).
///
/// `bundle_id` is the only required value, so the method also accepts it alone: `list("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TargetListParams {
    /// The Bundle's identifier, starting with `capp_`.
    pub bundle_id: String,
    /// Number of items to return per page, between 1 and 100\. Defaults to 20\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Opaque cursor from a previous response's `next_page`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl TargetListParams {
    /// Creates the params from the required `bundle_id`.
    #[must_use]
    pub fn new(bundle_id: impl Into<String>) -> Self {
        Self {
            bundle_id: bundle_id.into(),
            limit: None,
            page: None,
            betas: None,
        }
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

impl IntoParams<TargetListParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<TargetListParams> {
        TargetListParams::new(self)
    }
}

impl IntoParams<TargetListParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<TargetListParams> {
        TargetListParams::new(self)
    }
}

impl IntoParams<TargetListParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<TargetListParams> {
        TargetListParams::new(self)
    }
}

/// Parameters for [`Targets::delete`](crate::resources::beta::organization::claude_tag::bundles::targets::Targets::delete).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TargetDeleteParams {
    /// The Bundle's identifier, starting with `capp_`.
    pub bundle_id: String,
    /// The Bundle Target's identifier, starting with `btgt_`. Attach Bundle and List Bundle Targets return
    /// it. It is never the identifier of the channel or workspace.
    pub target_id: String,
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl TargetDeleteParams {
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

/// A builder for [`TargetDeleteParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `bundle_id`
/// - `target_id`
#[must_use]
pub struct TargetDeleteParamsBuilder<_S>(TargetDeleteParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum bundle_id {}

    #[derive(Debug)]
    pub enum target_id {}

    impl TargetDeleteParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](TargetDeleteParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> TargetDeleteParamsBuilder<(Unset<bundle_id>, Unset<target_id>)> {
            let blank = Self {
                bundle_id: Wire::empty(),
                target_id: Wire::empty(),
                betas: Wire::empty(),
            };
            TargetDeleteParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> TargetDeleteParamsBuilder<(_S1, _S2)> {
    /// Sets [`bundle_id`](field@TargetDeleteParams::bundle_id).
    #[inline]
    pub fn bundle_id(mut self, value: impl Into<String>) -> TargetDeleteParamsBuilder<(Set, _S2)> {
        self.0.bundle_id = value.into();
        TargetDeleteParamsBuilder(self.0, PhantomData)
    }

    /// Sets [`target_id`](field@TargetDeleteParams::target_id).
    #[inline]
    pub fn target_id(mut self, value: impl Into<String>) -> TargetDeleteParamsBuilder<(_S1, Set)> {
        self.0.target_id = value.into();
        TargetDeleteParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> TargetDeleteParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> TargetDeleteParamsBuilder<_S> {
    /// Additional values for the `anthropic-beta` header. The SDK always adds `experimental-claude-tag-2026-10-21`.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`betas`](field@TargetDeleteParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }
}

impl<_S> std::clone::Clone for TargetDeleteParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for TargetDeleteParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("TargetDeleteParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl TargetCreateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/targets",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.targets.create",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/targets",
                )
                .path_ids(&["anthropic.organization.claude_tag.bundle.id"])
                .created_id("anthropic.organization.claude_tag.bundle.target.id", "id")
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

impl TargetRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/targets/{}",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?,
            crate::dispatch::path_segment("target_id", &self.target_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.targets.retrieve",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/targets/{target_id}",
                )
                .path_ids(&[
                    "anthropic.organization.claude_tag.bundle.id",
                    "anthropic.organization.claude_tag.bundle.target.id",
                ])
            },
            http::Method::GET,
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

impl TargetListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/targets",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.targets.list",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/targets",
                )
                .query(&["limit", "page"])
                .path_ids(&["anthropic.organization.claude_tag.bundle.id"])
            },
            http::Method::GET,
            path,
        )
        .query("limit", &self.limit)
        .query("page", &self.page)
        .list_header(
            "anthropic-beta",
            &self.betas,
            "experimental-claude-tag-2026-10-21",
        )
        .qualifiers(&[("beta", "true")]))
    }
}

impl TargetDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/claude_tag/bundles/{}/targets/{}",
            crate::dispatch::path_segment("bundle_id", &self.bundle_id)?,
            crate::dispatch::path_segment("target_id", &self.target_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.claude_tag.bundles.targets.delete",
                    "/v1/organizations/claude_tag/bundles/{bundle_id}/targets/{target_id}",
                )
                .path_ids(&[
                    "anthropic.organization.claude_tag.bundle.id",
                    "anthropic.organization.claude_tag.bundle.target.id",
                ])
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
