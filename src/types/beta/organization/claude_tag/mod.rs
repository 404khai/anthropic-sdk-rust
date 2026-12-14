// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::marker::PhantomData;

use serde_json::Value;
use wire_derive::{Object, Union};

use crate::{
    Nullable,
    builder::{IsSet, Set, Unset},
    types::UnknownVariant,
    wire::{Rest, Wire},
};

/// Params and responses of `client.beta().organization().claude_tag().bundles()`.
///
/// - [`retrieve`](crate::resources::beta::organization::claude_tag::bundles::Bundles::retrieve) takes [`BundleRetrieveParams`](crate::types::beta::organization::claude_tag::bundles::BundleRetrieveParams) and returns [`BetaClaudeTagBundle`](crate::types::beta::organization::claude_tag::bundles::BetaClaudeTagBundle).
/// - [`update`](crate::resources::beta::organization::claude_tag::bundles::Bundles::update) takes [`BundleUpdateParams`](crate::types::beta::organization::claude_tag::bundles::BundleUpdateParams) and returns [`BetaClaudeTagBundle`](crate::types::beta::organization::claude_tag::bundles::BetaClaudeTagBundle).
/// - [`list`](crate::resources::beta::organization::claude_tag::bundles::Bundles::list) takes [`BundleListParams`](crate::types::beta::organization::claude_tag::bundles::BundleListParams) and returns pages of [`BetaClaudeTagBundle`](crate::types::beta::organization::claude_tag::bundles::BetaClaudeTagBundle).
pub mod bundles;
/// Params and responses of `client.beta().organization().claude_tag().slack_channels()`.
///
/// - [`create`](crate::resources::beta::organization::claude_tag::slack_channels::SlackChannels::create) takes [`SlackChannelCreateParams`](crate::types::beta::organization::claude_tag::slack_channels::SlackChannelCreateParams) and returns [`BetaClaudeTagSlackChannel`](crate::types::beta::organization::claude_tag::slack_channels::BetaClaudeTagSlackChannel).
/// - [`retrieve`](crate::resources::beta::organization::claude_tag::slack_channels::SlackChannels::retrieve) takes [`SlackChannelRetrieveParams`](crate::types::beta::organization::claude_tag::slack_channels::SlackChannelRetrieveParams) and returns [`BetaClaudeTagSlackChannel`](crate::types::beta::organization::claude_tag::slack_channels::BetaClaudeTagSlackChannel).
/// - [`update`](crate::resources::beta::organization::claude_tag::slack_channels::SlackChannels::update) takes [`SlackChannelUpdateParams`](crate::types::beta::organization::claude_tag::slack_channels::SlackChannelUpdateParams) and returns [`BetaClaudeTagSlackChannel`](crate::types::beta::organization::claude_tag::slack_channels::BetaClaudeTagSlackChannel).
/// - [`list`](crate::resources::beta::organization::claude_tag::slack_channels::SlackChannels::list) takes [`SlackChannelListParams`](crate::types::beta::organization::claude_tag::slack_channels::SlackChannelListParams) and returns pages of [`BetaClaudeTagSlackChannel`](crate::types::beta::organization::claude_tag::slack_channels::BetaClaudeTagSlackChannel).
/// - [`delete`](crate::resources::beta::organization::claude_tag::slack_channels::SlackChannels::delete) takes [`SlackChannelDeleteParams`](crate::types::beta::organization::claude_tag::slack_channels::SlackChannelDeleteParams) and returns [`BetaClaudeTagDeletedSlackChannel`](crate::types::beta::organization::claude_tag::slack_channels::BetaClaudeTagDeletedSlackChannel).
pub mod slack_channels;
/// Params and responses of `client.beta().organization().claude_tag().slack_workspaces()`.
///
/// - [`retrieve`](crate::resources::beta::organization::claude_tag::slack_workspaces::SlackWorkspaces::retrieve) takes [`SlackWorkspaceRetrieveParams`](crate::types::beta::organization::claude_tag::slack_workspaces::SlackWorkspaceRetrieveParams) and returns [`BetaClaudeTagSlackWorkspace`](crate::types::beta::organization::claude_tag::slack_workspaces::BetaClaudeTagSlackWorkspace).
/// - [`update`](crate::resources::beta::organization::claude_tag::slack_workspaces::SlackWorkspaces::update) takes [`SlackWorkspaceUpdateParams`](crate::types::beta::organization::claude_tag::slack_workspaces::SlackWorkspaceUpdateParams) and returns [`BetaClaudeTagSlackWorkspace`](crate::types::beta::organization::claude_tag::slack_workspaces::BetaClaudeTagSlackWorkspace).
/// - [`list`](crate::resources::beta::organization::claude_tag::slack_workspaces::SlackWorkspaces::list) takes [`SlackWorkspaceListParams`](crate::types::beta::organization::claude_tag::slack_workspaces::SlackWorkspaceListParams) and returns pages of [`BetaClaudeTagSlackWorkspace`](crate::types::beta::organization::claude_tag::slack_workspaces::BetaClaudeTagSlackWorkspace).
pub mod slack_workspaces;

/// No settings level sets a value, and the built-in default applies.
///
/// On the wire: a JSON object with `"type": "default"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "default")]
#[non_exhaustive]
pub struct BetaClaudeTagDefaultSettingSource {
    pub(crate) rest: Rest,
}

/// What Claude does in a channel while a Slack guest is in it, for everyone in the channel. It changes
/// nothing in a channel without Slack guests. More types can be added.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaClaudeTagGuestPolicy {
    /// Claude answers in the channel.
    ///
    /// `"type": "allow"`
    #[wire("allow")]
    Allow(BetaClaudeTagGuestPolicyAllow),
    /// Claude does not answer in the channel.
    ///
    /// `"type": "restrict"`
    #[wire("restrict")]
    Restrict(BetaClaudeTagGuestPolicyRestrict),
    /// Claude answers with only the Bundles attached to the channel itself.
    ///
    /// `"type": "channel_only"`
    #[wire("channel_only")]
    ChannelOnly(BetaClaudeTagGuestPolicyChannelOnly),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClaudeTagGuestPolicy {
    /// Creates a value whose `type` field is `allow`.
    ///
    /// Claude answers in the channel.
    #[must_use]
    #[inline]
    pub fn allow() -> Self {
        Self::Allow(BetaClaudeTagGuestPolicyAllow::new())
    }

    /// Creates a value whose `type` field is `restrict`.
    ///
    /// Claude does not answer in the channel.
    #[must_use]
    #[inline]
    pub fn restrict() -> Self {
        Self::Restrict(BetaClaudeTagGuestPolicyRestrict::new())
    }

    /// Creates a value whose `type` field is `channel_only`.
    ///
    /// Claude answers with only the Bundles attached to the channel itself.
    #[must_use]
    #[inline]
    pub fn channel_only() -> Self {
        Self::ChannelOnly(BetaClaudeTagGuestPolicyChannelOnly::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Allow(_) => "allow",
            Self::Restrict(_) => "restrict",
            Self::ChannelOnly(_) => "channel_only",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaClaudeTagGuestPolicyAllow> for BetaClaudeTagGuestPolicy {
    #[inline]
    fn from(value: BetaClaudeTagGuestPolicyAllow) -> Self {
        Self::Allow(value)
    }
}

impl From<BetaClaudeTagGuestPolicyRestrict> for BetaClaudeTagGuestPolicy {
    #[inline]
    fn from(value: BetaClaudeTagGuestPolicyRestrict) -> Self {
        Self::Restrict(value)
    }
}

impl From<BetaClaudeTagGuestPolicyChannelOnly> for BetaClaudeTagGuestPolicy {
    #[inline]
    fn from(value: BetaClaudeTagGuestPolicyChannelOnly) -> Self {
        Self::ChannelOnly(value)
    }
}

impl TryFrom<serde_json::Value> for BetaClaudeTagGuestPolicy {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

impl<T: Into<BetaClaudeTagGuestPolicy>> From<T> for Nullable<BetaClaudeTagGuestPolicy> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Claude answers in the channel.
///
/// On the wire: a JSON object with `"type": "allow"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "allow")]
#[non_exhaustive]
pub struct BetaClaudeTagGuestPolicyAllow {
    pub(crate) rest: Rest,
}

impl BetaClaudeTagGuestPolicyAllow {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Claude answers with only the Bundles attached to the channel itself.
///
/// On the wire: a JSON object with `"type": "channel_only"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "channel_only")]
#[non_exhaustive]
pub struct BetaClaudeTagGuestPolicyChannelOnly {
    pub(crate) rest: Rest,
}

impl BetaClaudeTagGuestPolicyChannelOnly {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Claude does not answer in the channel.
///
/// On the wire: a JSON object with `"type": "restrict"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "restrict")]
#[non_exhaustive]
pub struct BetaClaudeTagGuestPolicyRestrict {
    pub(crate) rest: Rest,
}

impl BetaClaudeTagGuestPolicyRestrict {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// How Claude takes part in a Slack channel. A channel alone stores one. More types can be added.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaClaudeTagReplyMode {
    /// Claude reads along and joins in when it can help, and pauses on its own in quiet or busy channels.
    ///
    /// `"type": "automatic"`
    #[wire("automatic")]
    Automatic(BetaClaudeTagReplyModeAutomatic),
    /// Claude replies only when it is @-mentioned.
    ///
    /// `"type": "mention_only"`
    #[wire("mention_only")]
    MentionOnly(BetaClaudeTagReplyModeMentionOnly),
    /// Like `automatic`, but Claude never pauses on its own. Available where it is enabled for the channel.
    ///
    /// `"type": "always_awake"`
    #[wire("always_awake")]
    AlwaysAwake(BetaClaudeTagReplyModeAlwaysAwake),
    /// Every new top-level message in the channel gets its own reply from Claude, in a thread under it.
    /// Available where it is enabled for the channel, and only once Claude has been used in the channel.
    ///
    /// `"type": "thread"`
    #[wire("thread")]
    Thread(BetaClaudeTagReplyModeThread),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClaudeTagReplyMode {
    /// Creates a value whose `type` field is `automatic`.
    ///
    /// Claude reads along and joins in when it can help, and pauses on its own in quiet or busy channels.
    #[must_use]
    #[inline]
    pub fn automatic() -> Self {
        Self::Automatic(BetaClaudeTagReplyModeAutomatic::new())
    }

    /// Creates a value whose `type` field is `mention_only`.
    ///
    /// Claude replies only when it is @-mentioned.
    #[must_use]
    #[inline]
    pub fn mention_only() -> Self {
        Self::MentionOnly(BetaClaudeTagReplyModeMentionOnly::new())
    }

    /// Creates a value whose `type` field is `always_awake`.
    ///
    /// Like `automatic`, but Claude never pauses on its own. Available where it is enabled for the channel.
    #[must_use]
    #[inline]
    pub fn always_awake() -> Self {
        Self::AlwaysAwake(BetaClaudeTagReplyModeAlwaysAwake::new())
    }

    /// Creates a value whose `type` field is `thread`.
    ///
    /// Every new top-level message in the channel gets its own reply from Claude, in a thread under it.
    /// Available where it is enabled for the channel, and only once Claude has been used in the channel.
    #[must_use]
    #[inline]
    pub fn thread() -> Self {
        Self::Thread(BetaClaudeTagReplyModeThread::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Automatic(_) => "automatic",
            Self::MentionOnly(_) => "mention_only",
            Self::AlwaysAwake(_) => "always_awake",
            Self::Thread(_) => "thread",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaClaudeTagReplyModeAutomatic> for BetaClaudeTagReplyMode {
    #[inline]
    fn from(value: BetaClaudeTagReplyModeAutomatic) -> Self {
        Self::Automatic(value)
    }
}

impl From<BetaClaudeTagReplyModeMentionOnly> for BetaClaudeTagReplyMode {
    #[inline]
    fn from(value: BetaClaudeTagReplyModeMentionOnly) -> Self {
        Self::MentionOnly(value)
    }
}

impl From<BetaClaudeTagReplyModeAlwaysAwake> for BetaClaudeTagReplyMode {
    #[inline]
    fn from(value: BetaClaudeTagReplyModeAlwaysAwake) -> Self {
        Self::AlwaysAwake(value)
    }
}

impl From<BetaClaudeTagReplyModeThread> for BetaClaudeTagReplyMode {
    #[inline]
    fn from(value: BetaClaudeTagReplyModeThread) -> Self {
        Self::Thread(value)
    }
}

impl TryFrom<serde_json::Value> for BetaClaudeTagReplyMode {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

impl<T: Into<BetaClaudeTagReplyMode>> From<T> for Nullable<BetaClaudeTagReplyMode> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Like `automatic`, but Claude never pauses on its own. Available where it is enabled for the channel.
///
/// On the wire: a JSON object with `"type": "always_awake"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "always_awake")]
#[non_exhaustive]
pub struct BetaClaudeTagReplyModeAlwaysAwake {
    pub(crate) rest: Rest,
}

impl BetaClaudeTagReplyModeAlwaysAwake {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Claude reads along and joins in when it can help, and pauses on its own in quiet or busy channels.
///
/// On the wire: a JSON object with `"type": "automatic"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "automatic")]
#[non_exhaustive]
pub struct BetaClaudeTagReplyModeAutomatic {
    pub(crate) rest: Rest,
}

impl BetaClaudeTagReplyModeAutomatic {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Claude replies only when it is @-mentioned.
///
/// On the wire: a JSON object with `"type": "mention_only"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "mention_only")]
#[non_exhaustive]
pub struct BetaClaudeTagReplyModeMentionOnly {
    pub(crate) rest: Rest,
}

impl BetaClaudeTagReplyModeMentionOnly {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Every new top-level message in the channel gets its own reply from Claude, in a thread under it.
/// Available where it is enabled for the channel, and only once Claude has been used in the channel.
///
/// On the wire: a JSON object with `"type": "thread"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "thread")]
#[non_exhaustive]
pub struct BetaClaudeTagReplyModeThread {
    pub(crate) rest: Rest,
}

impl BetaClaudeTagReplyModeThread {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The settings level a value comes from. More types can be added.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaClaudeTagSettingSource {
    /// The value comes from the addressed Slack channel itself.
    ///
    /// `"type": "slack_channel"`
    #[wire("slack_channel")]
    SlackChannel(BetaClaudeTagSlackChannelSettingSource),
    /// The value comes from a Slack workspace of the organization.
    ///
    /// `"type": "slack_workspace"`
    #[wire("slack_workspace")]
    SlackWorkspace(BetaClaudeTagSlackWorkspaceSettingSource),
    /// The value comes from the channel that a code channel was started from. A parent channel contributes
    /// `instructions` and `environment_id` only.
    ///
    /// `"type": "slack_parent_channel"`
    #[wire("slack_parent_channel")]
    SlackParentChannel(BetaClaudeTagSlackParentChannelSettingSource),
    /// The value comes from the organization's Slack defaults, which have no identifier.
    ///
    /// `"type": "slack_default"`
    #[wire("slack_default")]
    SlackDefault(BetaClaudeTagSlackDefaultSettingSource),
    /// No settings level sets a value, and the built-in default applies.
    ///
    /// `"type": "default"`
    #[wire("default")]
    Default(BetaClaudeTagDefaultSettingSource),
    /// The value comes from the addressed channel as it is set up under another workspace of its Enterprise
    /// Grid: a channel shared across the Grid keeps one Slack channel identifier in every workspace that
    /// sees it.
    ///
    /// `"type": "slack_grid_channel"`
    #[wire("slack_grid_channel")]
    SlackGridChannel(BetaClaudeTagSlackGridChannelSettingSource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaClaudeTagSettingSource {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::SlackChannel(_) => "slack_channel",
            Self::SlackWorkspace(_) => "slack_workspace",
            Self::SlackParentChannel(_) => "slack_parent_channel",
            Self::SlackDefault(_) => "slack_default",
            Self::Default(_) => "default",
            Self::SlackGridChannel(_) => "slack_grid_channel",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `slack_channel_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn slack_channel_id(&self) -> Option<&str> {
        match self {
            Self::SlackChannel(value) => Some(value.slack_channel_id.as_str()),
            Self::SlackParentChannel(value) => Some(value.slack_channel_id.as_str()),
            Self::Unknown(value) => value.as_json()["slack_channel_id"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaClaudeTagSlackChannelSettingSource> for BetaClaudeTagSettingSource {
    #[inline]
    fn from(value: BetaClaudeTagSlackChannelSettingSource) -> Self {
        Self::SlackChannel(value)
    }
}

impl From<BetaClaudeTagSlackWorkspaceSettingSource> for BetaClaudeTagSettingSource {
    #[inline]
    fn from(value: BetaClaudeTagSlackWorkspaceSettingSource) -> Self {
        Self::SlackWorkspace(value)
    }
}

impl From<BetaClaudeTagSlackParentChannelSettingSource> for BetaClaudeTagSettingSource {
    #[inline]
    fn from(value: BetaClaudeTagSlackParentChannelSettingSource) -> Self {
        Self::SlackParentChannel(value)
    }
}

impl From<BetaClaudeTagSlackDefaultSettingSource> for BetaClaudeTagSettingSource {
    #[inline]
    fn from(value: BetaClaudeTagSlackDefaultSettingSource) -> Self {
        Self::SlackDefault(value)
    }
}

impl From<BetaClaudeTagDefaultSettingSource> for BetaClaudeTagSettingSource {
    #[inline]
    fn from(value: BetaClaudeTagDefaultSettingSource) -> Self {
        Self::Default(value)
    }
}

impl From<BetaClaudeTagSlackGridChannelSettingSource> for BetaClaudeTagSettingSource {
    #[inline]
    fn from(value: BetaClaudeTagSlackGridChannelSettingSource) -> Self {
        Self::SlackGridChannel(value)
    }
}

/// For each setting, the settings level its value in `settings` comes from. Without `include_inherited`,
/// a setting the channel or workspace stores has a source that names the channel or workspace itself,
/// and one it does not store has null, or an empty list for `instructions`. With `include_inherited=true`
/// no member is null: a value that no settings level sets has the source `default`.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaClaudeTagSettingSources {
    /// The settings level `enabled` comes from.
    #[wire(required, lazy)]
    pub enabled: Option<BetaClaudeTagSettingSource>,
    /// The settings level `environment_id` comes from.
    #[wire(required, lazy)]
    pub environment_id: Option<BetaClaudeTagSettingSource>,
    /// The settings level `guest_policy` comes from.
    #[wire(required, lazy)]
    pub guest_policy: Option<BetaClaudeTagSettingSource>,
    /// Every settings level that contributes text to `instructions`, broadest first, in the order their
    /// text is joined. Empty when none does.
    #[wire(lazy)]
    pub instructions: Vec<BetaClaudeTagSettingSource>,
    /// The settings level `model` comes from.
    #[wire(required, lazy)]
    pub model: Option<BetaClaudeTagSettingSource>,
    /// The settings level `reply_mode` comes from: the channel when it stores one. With `include_inherited=true`
    /// and no stored mode it is `default`.
    #[wire(required, lazy)]
    pub reply_mode: Option<BetaClaudeTagSettingSource>,
    pub(crate) rest: Rest,
}

/// Claude Tag settings. Without `include_inherited`, a setting that is null is not set on the settings
/// level and is inherited. With it, `enabled` and `guest_policy` are never null, `instructions`, `model`
/// and `environment_id` are null when no settings level sets them, and `reply_mode` is null unless the
/// channel itself stores one.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaClaudeTagSettings {
    /// Whether Claude is on. The nearest settings level that sets it decides.
    #[wire(required)]
    pub enabled: Option<bool>,
    /// The environment Claude's sessions run in, starting with `env_`, or the identifier of a self-hosted
    /// runner pool, starting with `ccpool_`. The nearest settings level that sets it decides.
    #[wire(required)]
    pub environment_id: Option<String>,
    /// What Claude does in a channel while a Slack guest is in it. The nearest settings level that sets
    /// it decides.
    #[wire(required, lazy)]
    pub guest_policy: Option<BetaClaudeTagGuestPolicy>,
    /// Instructions for Claude. Instructions add up: the text of every settings level that sets it is
    /// joined, broadest first.
    #[wire(required)]
    pub instructions: Option<String>,
    /// The model Claude uses: a model identifier or the name of a model line. The nearest settings level
    /// that sets it decides. When none does, Claude uses the product's default model.
    #[wire(required)]
    pub model: Option<String>,
    /// How Claude takes part in the channel. Only a channel stores one, and no settings level passes
    /// one on, so it is always null on a workspace. Null on a channel means the channel stores none
    /// yet: Claude then follows the reply mode chosen in Slack, if one was, else `automatic`. A stored
    /// reply mode can be changed but never cleared.
    #[wire(required, lazy)]
    pub reply_mode: Option<BetaClaudeTagReplyMode>,
    pub(crate) rest: Rest,
}

/// The settings in a request that sets a Slack channel up. A setting left out is not set. A setting
/// sent as null is cleared.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaClaudeTagSettingsCreate {
    /// Whether Claude is on. `true` on a channel turns Claude on in it even when its workspace stores
    /// `false`. Null clears it.
    pub enabled: Nullable<bool>,
    /// The environment Claude's sessions run in: the identifier of an active environment of the organization,
    /// starting with `env_`, or of a self-hosted runner pool of the organization that every member may
    /// use, starting with `ccpool_`. Null clears it.
    pub environment_id: Nullable<String>,
    /// What Claude does in a channel while a Slack guest is in it. Null clears it.
    pub guest_policy: Nullable<BetaClaudeTagGuestPolicy>,
    /// Instructions for Claude, up to 8,192 characters after leading and trailing white space is trimmed.
    /// Null or blank text clears them.
    pub instructions: Nullable<String>,
    /// The model Claude uses: the identifier of a model, or the name of a model line, that the organization
    /// is entitled to for Claude Tag. Null clears it.
    pub model: Nullable<String>,
    /// How Claude takes part in the channel: `automatic`, `mention_only`, `always_awake` or `thread`.
    /// Only a channel takes one: an update of a workspace that sends a value is refused, and one that
    /// sends null changes nothing. Null never clears it: sent to a channel that stores none it changes
    /// nothing, and sent to a channel that stores one it is refused, because a stored reply mode can
    /// be changed but never cleared; a caller that wants Claude's default behavior sends `automatic`.
    pub reply_mode: Nullable<BetaClaudeTagReplyMode>,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagSettingsCreate {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether Claude is on. `true` on a channel turns Claude on in it even when its workspace stores
    /// `false`. Null clears it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }

    /// The environment Claude's sessions run in: the identifier of an active environment of the organization,
    /// starting with `env_`, or of a self-hosted runner pool of the organization that every member may
    /// use, starting with `ccpool_`. Null clears it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn environment_id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.environment_id = value.into();
        self
    }

    /// What Claude does in a channel while a Slack guest is in it. Null clears it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn guest_policy(
        mut self,
        value: impl crate::IntoNullable<BetaClaudeTagGuestPolicy>,
    ) -> Self {
        self.guest_policy = value.into();
        self
    }

    /// Instructions for Claude, up to 8,192 characters after leading and trailing white space is trimmed.
    /// Null or blank text clears them.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn instructions(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.instructions = value.into();
        self
    }

    /// The model Claude uses: the identifier of a model, or the name of a model line, that the organization
    /// is entitled to for Claude Tag. Null clears it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn model(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.model = value.into();
        self
    }

    /// How Claude takes part in the channel: `automatic`, `mention_only`, `always_awake` or `thread`.
    /// Only a channel takes one: an update of a workspace that sends a value is refused, and one that
    /// sends null changes nothing. Null never clears it: sent to a channel that stores none it changes
    /// nothing, and sent to a channel that stores one it is refused, because a stored reply mode can
    /// be changed but never cleared; a caller that wants Claude's default behavior sends `automatic`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn reply_mode(mut self, value: impl crate::IntoNullable<BetaClaudeTagReplyMode>) -> Self {
        self.reply_mode = value.into();
        self
    }
}

crate::optional::values!(BetaClaudeTagSettingsCreate);

/// The settings to change. A setting left out is unchanged. A setting sent as null is cleared, so it
/// is inherited.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaClaudeTagSettingsUpdate {
    /// Whether Claude is on. `true` on a channel turns Claude on in it even when its workspace stores
    /// `false`. Null clears it.
    pub enabled: Nullable<bool>,
    /// The environment Claude's sessions run in: the identifier of an active environment of the organization,
    /// starting with `env_`, or of a self-hosted runner pool of the organization that every member may
    /// use, starting with `ccpool_`. Null clears it.
    pub environment_id: Nullable<String>,
    /// What Claude does in a channel while a Slack guest is in it. Null clears it.
    pub guest_policy: Nullable<BetaClaudeTagGuestPolicy>,
    /// Instructions for Claude, up to 8,192 characters after leading and trailing white space is trimmed.
    /// Null or blank text clears them.
    pub instructions: Nullable<String>,
    /// The model Claude uses: the identifier of a model, or the name of a model line, that the organization
    /// is entitled to for Claude Tag. Null clears it.
    pub model: Nullable<String>,
    /// How Claude takes part in the channel: `automatic`, `mention_only`, `always_awake` or `thread`.
    /// Only a channel takes one: an update of a workspace that sends a value is refused, and one that
    /// sends null changes nothing. Null never clears it: sent to a channel that stores none it changes
    /// nothing, and sent to a channel that stores one it is refused, because a stored reply mode can
    /// be changed but never cleared; a caller that wants Claude's default behavior sends `automatic`.
    pub reply_mode: Nullable<BetaClaudeTagReplyMode>,
    pub(crate) rest: Rest,
}

impl BetaClaudeTagSettingsUpdate {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether Claude is on. `true` on a channel turns Claude on in it even when its workspace stores
    /// `false`. Null clears it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoNullable<bool>) -> Self {
        self.enabled = value.into();
        self
    }

    /// The environment Claude's sessions run in: the identifier of an active environment of the organization,
    /// starting with `env_`, or of a self-hosted runner pool of the organization that every member may
    /// use, starting with `ccpool_`. Null clears it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn environment_id(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.environment_id = value.into();
        self
    }

    /// What Claude does in a channel while a Slack guest is in it. Null clears it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn guest_policy(
        mut self,
        value: impl crate::IntoNullable<BetaClaudeTagGuestPolicy>,
    ) -> Self {
        self.guest_policy = value.into();
        self
    }

    /// Instructions for Claude, up to 8,192 characters after leading and trailing white space is trimmed.
    /// Null or blank text clears them.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn instructions(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.instructions = value.into();
        self
    }

    /// The model Claude uses: the identifier of a model, or the name of a model line, that the organization
    /// is entitled to for Claude Tag. Null clears it.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn model(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.model = value.into();
        self
    }

    /// How Claude takes part in the channel: `automatic`, `mention_only`, `always_awake` or `thread`.
    /// Only a channel takes one: an update of a workspace that sends a value is refused, and one that
    /// sends null changes nothing. Null never clears it: sent to a channel that stores none it changes
    /// nothing, and sent to a channel that stores one it is refused, because a stored reply mode can
    /// be changed but never cleared; a caller that wants Claude's default behavior sends `automatic`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn reply_mode(mut self, value: impl crate::IntoNullable<BetaClaudeTagReplyMode>) -> Self {
        self.reply_mode = value.into();
        self
    }
}

/// The identifiers Slack shows for a channel. They are Slack's own, not identifiers of this API.
#[derive(Clone, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaClaudeTagSlackChannelIdentifiers {
    /// Slack's identifier for the channel, starting with `C` or `G`, such as `C0456EFGH`.
    pub channel_id: String,
    /// Slack's identifier for the workspace the channel is in, starting with `T`, such as `T0123ABCD`.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaClaudeTagSlackChannelIdentifiers`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `workspace_id`
/// - `channel_id`
#[must_use]
pub struct BetaClaudeTagSlackChannelIdentifiersBuilder<_S>(
    BetaClaudeTagSlackChannelIdentifiers,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum workspace_id {}

    #[derive(Debug)]
    pub enum channel_id {}

    impl BetaClaudeTagSlackChannelIdentifiers {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaClaudeTagSlackChannelIdentifiersBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaClaudeTagSlackChannelIdentifiersBuilder<(Unset<workspace_id>, Unset<channel_id>)>
        {
            let blank = Self {
                channel_id: Wire::empty(),
                workspace_id: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaClaudeTagSlackChannelIdentifiersBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaClaudeTagSlackChannelIdentifiersBuilder<(_S1, _S2)> {
    /// Slack's identifier for the channel, starting with `C` or `G`, such as `C0456EFGH`.
    #[inline]
    pub fn channel_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaClaudeTagSlackChannelIdentifiersBuilder<(_S1, Set)> {
        self.0.channel_id = value.into();
        BetaClaudeTagSlackChannelIdentifiersBuilder(self.0, PhantomData)
    }

    /// Slack's identifier for the workspace the channel is in, starting with `T`, such as `T0123ABCD`.
    #[inline]
    pub fn workspace_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaClaudeTagSlackChannelIdentifiersBuilder<(Set, _S2)> {
        self.0.workspace_id = value.into();
        BetaClaudeTagSlackChannelIdentifiersBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaClaudeTagSlackChannelIdentifiers
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaClaudeTagSlackChannelIdentifiersBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaClaudeTagSlackChannelIdentifiers::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaClaudeTagSlackChannelIdentifiersBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaClaudeTagSlackChannelIdentifiersBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaClaudeTagSlackChannelIdentifiersBuilder")
            .field(&self.0)
            .finish()
    }
}

/// The value comes from the addressed Slack channel itself.
///
/// On the wire: a JSON object with `"type": "slack_channel"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "slack_channel")]
#[non_exhaustive]
pub struct BetaClaudeTagSlackChannelSettingSource {
    /// The channel's identifier, starting with `slch_`.
    pub slack_channel_id: String,
    pub(crate) rest: Rest,
}

/// The value comes from the organization's Slack defaults, which have no identifier.
///
/// On the wire: a JSON object with `"type": "slack_default"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "slack_default")]
#[non_exhaustive]
pub struct BetaClaudeTagSlackDefaultSettingSource {
    pub(crate) rest: Rest,
}

/// The value comes from the addressed channel as it is set up under another workspace of its Enterprise
/// Grid: a channel shared across the Grid keeps one Slack channel identifier in every workspace that
/// sees it.
///
/// On the wire: a JSON object with `"type": "slack_grid_channel"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "slack_grid_channel")]
#[non_exhaustive]
pub struct BetaClaudeTagSlackGridChannelSettingSource {
    /// Slack's own identifiers for the channel under that other workspace.
    #[wire(lazy)]
    pub slack: BetaClaudeTagSlackChannelIdentifiers,
    pub(crate) rest: Rest,
}

/// The value comes from the channel that a code channel was started from. A parent channel contributes
/// `instructions` and `environment_id` only.
///
/// On the wire: a JSON object with `"type": "slack_parent_channel"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "slack_parent_channel")]
#[non_exhaustive]
pub struct BetaClaudeTagSlackParentChannelSettingSource {
    /// The parent channel's identifier, starting with `slch_`.
    pub slack_channel_id: String,
    pub(crate) rest: Rest,
}

/// The identifier Slack shows for a workspace. It is Slack's own, not an identifier of this API.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaClaudeTagSlackWorkspaceIdentifiers {
    /// Slack's identifier for the workspace, starting with `T`, such as `T0123ABCD`.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// The value comes from a Slack workspace of the organization.
///
/// On the wire: a JSON object with `"type": "slack_workspace"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "slack_workspace")]
#[non_exhaustive]
pub struct BetaClaudeTagSlackWorkspaceSettingSource {
    /// The workspace's identifier, starting with `slws_`.
    pub slack_workspace_id: String,
    pub(crate) rest: Rest,
}

#[doc(no_inline)]
pub use crate::types::beta::BetaApiKeyScopeMissingErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaBundleAttachmentNotSupportedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaBundleOnCallErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaClaudeTagWritesNotEnabledErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaComplianceConfigurationRestrictedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaOrganizationLevelScopedApiKeyRequiredErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaPluginLimitExceededErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaPluginNotAvailableErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaRepositoryLimitExceededErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaRepositoryNotAvailableErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaRepositoryReadOnlyErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaRepositoryRenamedErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaRepositoryWritableErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaSlackChannelSetUpEnvironmentNotFoundErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaSlackChannelSetUpSettingsConflictErrorDetails;

#[doc(no_inline)]
pub use crate::types::beta::BetaSlackChannelSetUpSettingsRefusedErrorDetails;
