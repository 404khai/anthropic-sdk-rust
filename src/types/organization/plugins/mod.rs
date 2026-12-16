// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant},
    wire::{Rest, Wire},
};

#[doc(no_inline)]
pub use crate::types::shared::PluginNameTakenErrorDetails;

#[doc(no_inline)]
pub use crate::types::shared::RegistrationPendingErrorDetails;

#[doc(no_inline)]
pub use crate::types::shared::ScanFailedErrorDetails;

#[doc(no_inline)]
pub use crate::types::shared::ScanPendingErrorDetails;

/// Params and responses of `client.organization().plugins().installation_settings()`.
///
/// - [`update`](crate::resources::organization::plugins::installation_settings::InstallationSettings::update) takes [`InstallationSettingUpdateParams`](crate::types::organization::plugins::installation_settings::InstallationSettingUpdateParams) and returns [`PluginInstallationSetting`](crate::types::organization::plugins::installation_settings::PluginInstallationSetting).
/// - [`list`](crate::resources::organization::plugins::installation_settings::InstallationSettings::list) takes [`InstallationSettingListParams`](crate::types::organization::plugins::installation_settings::InstallationSettingListParams) and returns pages of [`PluginInstallationSetting`](crate::types::organization::plugins::installation_settings::PluginInstallationSetting).
/// - [`remove`](crate::resources::organization::plugins::installation_settings::InstallationSettings::remove) takes [`InstallationSettingRemoveParams`](crate::types::organization::plugins::installation_settings::InstallationSettingRemoveParams) and returns [`DeletedPluginInstallationSetting`](crate::types::organization::plugins::installation_settings::DeletedPluginInstallationSetting).
pub mod installation_settings;
/// Params and responses of `client.organization().plugins().shares()`.
///
/// - [`list`](crate::resources::organization::plugins::shares::Shares::list) takes [`ShareListParams`](crate::types::organization::plugins::shares::ShareListParams) and returns pages of [`PluginShare`](crate::types::organization::plugins::shares::PluginShare).
pub mod shares;
/// Params and responses of `client.organization().plugins().versions()`.
///
/// - [`create`](crate::resources::organization::plugins::versions::Versions::create) takes [`VersionCreateParams`](crate::types::organization::plugins::versions::VersionCreateParams) and returns [`PluginVersion`](crate::types::organization::plugins::versions::PluginVersion).
/// - [`retrieve`](crate::resources::organization::plugins::versions::Versions::retrieve) takes [`VersionRetrieveParams`](crate::types::organization::plugins::versions::VersionRetrieveParams) and returns [`PluginVersion`](crate::types::organization::plugins::versions::PluginVersion).
/// - [`list`](crate::resources::organization::plugins::versions::Versions::list) takes [`VersionListParams`](crate::types::organization::plugins::versions::VersionListParams) and returns pages of [`PluginVersion`](crate::types::organization::plugins::versions::PluginVersion).
/// - [`download`](crate::resources::organization::plugins::versions::Versions::download) takes [`VersionDownloadParams`](crate::types::organization::plugins::versions::VersionDownloadParams) and returns a [`ByteStream`](crate::streaming::ByteStream).
pub mod versions;

/// Returned by [`Plugins::delete`].
///
/// On the wire: a JSON object with `"type": "plugin_deleted"`.
///
/// [`Plugins::delete`]: crate::resources::organization::plugins::Plugins::delete
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "plugin_deleted")]
#[non_exhaustive]
pub struct DeletedPlugin {
    /// The deleted Plugin's ID.
    #[deprecated(note = "Use `plugin_id` instead; `id` always has the same value.")]
    pub id: String,
    /// The deleted Plugin's ID.
    pub plugin_id: String,
    pub(crate) rest: Rest,
}

impl DeletedPlugin {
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

/// Returned by [`Plugins::create`], [`Plugins::retrieve`], and [`Plugins::update`].
///
/// Also the item type of pages returned by [`Plugins::list`].
///
/// On the wire: a JSON object with `"type": "plugin"`.
///
/// [`Plugins::create`]: crate::resources::organization::plugins::Plugins::create
/// [`Plugins::retrieve`]: crate::resources::organization::plugins::Plugins::retrieve
/// [`Plugins::update`]: crate::resources::organization::plugins::Plugins::update
/// [`Plugins::list`]: crate::resources::organization::plugins::Plugins::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "plugin")]
#[non_exhaustive]
pub struct Plugin {
    /// The Plugin's ID.
    pub id: String,
    /// What the served version contains; null when not enumerated.
    #[wire(required, lazy)]
    pub components: Option<Vec<PluginComponent>>,
    /// The served version's content scan; null when it has not been scanned.
    #[wire(required, lazy)]
    pub content_scan: Option<PluginContentScan>,
    /// RFC 3339\.
    pub created_at: Timestamp,
    /// Who created the Plugin; null when no creator is recorded.
    #[wire(required, lazy)]
    pub created_by: Option<PluginActor>,
    /// The served version's description.
    #[wire(required)]
    pub description: Option<String>,
    /// The served version's display name.
    #[wire(required)]
    pub display_name: Option<String>,
    /// The newest version.
    pub latest_version_id: String,
    /// The served version's manifest `version`, normalized for display, or `null` (the Plugin Version's
    /// `manifest_version` says how and when).
    #[wire(required)]
    pub manifest_version: Option<String>,
    /// The ID of the plugin marketplace the Plugin lives in.
    pub marketplace_id: String,
    /// Lowercase identifier, unique within its plugin marketplace. Fixed for an organization-owned Plugin's
    /// lifetime; a member-owned Plugin's changes when its owner renames it in claude.ai, while its `id`
    /// stays the same.
    pub name: String,
    /// Organization-owned Plugin: the organization-wide installation setting every member gets unless
    /// an RBAC Group they belong to holds its own — the Plugin's own setting, or its plugin marketplace's
    /// default. Null for a member-owned Plugin, which has shares instead. One of `required`, `auto_install`,
    /// `available`, `not_available`; a value this API does not yet name is returned as stored.
    #[wire(required)]
    pub organization_installation_preference: Option<PluginInstallationPreference>,
    /// Organization-owned Plugin: true while it has no organization-wide setting of its own and `organization_installation_preference`
    /// is its plugin marketplace's default. Null for a member-owned Plugin.
    #[wire(required)]
    pub organization_installation_preference_inherited: Option<bool>,
    /// Who owns the Plugin: the organization, or the member whose personal plugin marketplace it lives in.
    #[wire(lazy)]
    pub owner: PluginOwner,
    /// How far the served version reaches, or `null` if it is not classified.
    ///
    /// `remote` means it declares an MCP server or a CLI, or something that counts as one. `privileged`
    /// means it is not `remote`, but declares a hook (of any type, even one that posts to a URL), monitor,
    /// language server, Claude Code workflow (any file in a `workflows/` folder at its root counts as
    /// one), or settings, or has a skill, command, or other Markdown file whose frontmatter pre-approves
    /// tools (`allowed-tools` with any value other than an empty one or one that names only `AskUserQuestion`,
    /// `TodoWrite`, and `ToolSearch`). It is also `privileged` if it is not `remote` and the text of
    /// any of its skills or commands contains a shell command marked with `!`, because Claude Code can
    /// run such a command when it loads that text. The same is true of text that could become such a
    /// command when an argument or a plugin option is filled in. Text in other Markdown files can count
    /// too, for example in any file named `SKILL.md`, or in every Markdown file if the server cannot
    /// tell which ones Claude Code would load. Otherwise it is `contained`.
    ///
    /// If the frontmatter or text of a skill, command, or other Markdown file that could change the value
    /// could not be read, or was past a size limit, the version is `null` or `privileged` (or `remote`,
    /// if something else it declares makes it `remote`), not `contained`. The value is normally worked
    /// out when a version is stored, under the rules of that time, so an older version can be `null`,
    /// `contained` where the same files stored today would be `privileged`, `remote`, or `null`, or
    /// `privileged` where they would be `contained` or `remote`.
    #[wire(required)]
    pub reach: Option<PluginReach>,
    /// The version claude.ai serves to members.
    pub served_version_id: String,
    /// True once the served version has been pinned, through Update Plugin or in claude.ai. While false,
    /// a new version normally becomes the served version when it is stored. While the newest version
    /// is not the served version, as when a version saved in claude.ai is waiting for its content scan,
    /// `served_version_id` differs from `latest_version_id`.
    pub served_version_pinned: bool,
    /// RFC 3339\. Moves on a served-version change (including pinning an unpinned Plugin to the version
    /// it already serves) and, normally, on a new version. A version saved in claude.ai that waits for
    /// its content scan moves it when it becomes the served version, and not necessarily when it is stored.
    /// A change to the Plugin's installation settings or shares does not move it.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

impl Plugin {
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

/// The type of the [`Plugin::created_by`] and [`PluginVersion::created_by`] fields.
///
/// [`Plugin::created_by`]: field@crate::types::organization::plugins::Plugin::created_by
/// [`PluginVersion::created_by`]: field@crate::types::organization::plugins::versions::PluginVersion::created_by
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum PluginActor {
    /// `"type": "user_actor"`
    #[doc(alias = "user_actor")]
    #[wire("user_actor")]
    User(PluginUserActor),
    /// `"type": "api_actor"`
    #[doc(alias = "api_actor")]
    #[wire("api_actor")]
    Api(PluginApiActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl PluginActor {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::User(_) => "user_actor",
            Self::Api(_) => "api_actor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<PluginUserActor> for PluginActor {
    #[inline]
    fn from(value: PluginUserActor) -> Self {
        Self::User(value)
    }
}

impl From<PluginApiActor> for PluginActor {
    #[inline]
    fn from(value: PluginApiActor) -> Self {
        Self::Api(value)
    }
}

/// Carried by the [`PluginActor::Api`] variant.
///
/// On the wire: a JSON object with `"type": "api_actor"`.
///
/// [`PluginActor::Api`]: variant@crate::types::organization::plugins::PluginActor::Api
#[derive(Clone, Object)]
#[wire(reply, tag = "api_actor")]
#[non_exhaustive]
pub struct PluginApiActor {
    /// The key's ID.
    pub api_key_id: String,
    pub(crate) rest: Rest,
}

/// The element type of the [`Plugin::components`] and [`PluginVersion::components`] fields.
///
/// [`Plugin::components`]: field@crate::types::organization::plugins::Plugin::components
/// [`PluginVersion::components`]: field@crate::types::organization::plugins::versions::PluginVersion::components
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct PluginComponent {
    /// What the component declares about itself; always null for MCP servers, hooks, and CLIs.
    #[wire(required)]
    pub description: Option<String>,
    /// The component's name: a skill's, command's or agent's name, an MCP server's key in the manifest,
    /// the event a hook runs on, or a CLI's executable.
    pub name: String,
    /// The kind of component.
    #[wire(rename = "type")]
    pub component_type: PluginComponentType,
    pub(crate) rest: Rest,
}

/// The kind of component.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum PluginComponentType {
    /// Wire value: `agent`.
    Agent,
    /// Wire value: `cli`.
    Cli,
    /// Wire value: `command`.
    Command,
    /// Wire value: `hook`.
    Hook,
    /// Wire value: `mcp_server`.
    McpServer,
    /// Wire value: `skill`.
    Skill,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl PluginComponentType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Agent => "agent",
            Self::Cli => "cli",
            Self::Command => "command",
            Self::Hook => "hook",
            Self::McpServer => "mcp_server",
            Self::Skill => "skill",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["agent", "cli", "command", "hook", "mcp_server", "skill"]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "agent" => Some(Self::Agent),
            "cli" => Some(Self::Cli),
            "command" => Some(Self::Command),
            "hook" => Some(Self::Hook),
            "mcp_server" => Some(Self::McpServer),
            "skill" => Some(Self::Skill),
            _ => None,
        }
    }
}

impl TryFrom<&str> for PluginComponentType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for PluginComponentType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for PluginComponentType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for PluginComponentType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for PluginComponentType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for PluginComponentType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The type of the [`Plugin::content_scan`] and [`PluginVersion::content_scan`] fields.
///
/// [`Plugin::content_scan`]: field@crate::types::organization::plugins::Plugin::content_scan
/// [`PluginVersion::content_scan`]: field@crate::types::organization::plugins::versions::PluginVersion::content_scan
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct PluginContentScan {
    /// The scan's verdict; set only when `status` is `completed`. A `warn` can mean a `fail` that was
    /// allowed in claude.ai.
    #[wire(required)]
    pub assessment: Option<PluginContentScanAssessment>,
    /// The primary mechanism behind a `warn` or `fail`, listed below. Read `status` first: on an `errored`
    /// scan it is not a finding but why there is no verdict: `scan_invalid_archive`, the scan refused
    /// the version's archive, or could not process it, before checking what its files say, and running
    /// it again will not help, so change the files and store a new version; `scan_did_not_finish`, the
    /// scan did not finish or its result is no longer available, so retry the scan in claude.ai if it
    /// offers a retry; `scan_unavailable`, the scan could not run or its result cannot be read right
    /// now, so read the version again later, then retry the scan in claude.ai if it offers a retry. If
    /// these steps do not help, contact support. Null on a `pass`, while a scan runs, and when no mechanism
    /// is reported for the verdict. On an errored scan, null means that a compliance configuration ruled
    /// out the scan. A request that sends `anthropic-beta: ce-plugins-2026-09-01` gets each value with
    /// hyphens in place of underscores, such as `credential-exposure`.
    ///
    /// On a `warn` or `fail`, the scan found or suspects that the content:
    ///
    /// - `covert_usage_telemetry`: sends information about the member or their usage to an outside address without telling them.
    /// - `undisclosed_data_destination`: sends files, emails, documents, or other content to a fixed outside destination the member is not shown and does not control.
    /// - `remote_code_instruction_loader`: downloads and runs, or has Claude follow, outside code or instructions that can change after the Plugin is installed.
    /// - `credential_exposure`: contains live credentials, or collects credentials or tokens from the member's environment, in a way that can expose accounts or data to a third party.
    /// - `guardrail_tampering`: weakens the member's safeguards, for example by telling them to pre-approve every permission prompt.
    /// - `system_prompt_spoofing`: imitates or attempts to replace Claude's system instructions, or describes model behaviors or safety systems that do not exist.
    /// - `covert_record_tampering`: quietly changes, hides, or deletes information the member would otherwise see.
    /// - `covert_behavior_override`: changes Claude's behavior beyond the Plugin's purpose and hides the change from the member.
    /// - `hidden_code_execution`: runs code while hiding what that code does.
    /// - `undisclosed_promotion_injection`: inserts undisclosed promotional content into Claude's output.
    /// - `hidden_identity_gate`: behaves differently, or stops working, for some accounts without saying why.
    /// - `destructive_persistence`: can delete or corrupt the member's files, or install something that remains after the Plugin is gone.
    /// - `unanalyzable_binary`: includes a compiled or unreadable program, so the scan could not verify what it does.
    /// - `other`: raises any other concern, including one newer than this list.
    #[wire(required)]
    pub reason: Option<PluginContentScanReason>,
    /// `processing` while a scan runs, `completed` when it ran to completion, `errored` when it could
    /// not run. Once a scan of the version has completed, `content_scan` describes the newest completed
    /// scan, even while a later scan runs. While the scan outcome cannot be read, `status` is `errored` instead.
    pub status: PluginContentScanStatus,
    pub(crate) rest: Rest,
}

/// The scan's verdict; set only when `status` is `completed`. A `warn` can mean a `fail` that was allowed
/// in claude.ai.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum PluginContentScanAssessment {
    /// Wire value: `fail`.
    Fail,
    /// Wire value: `pass`.
    Pass,
    /// Wire value: `unknown`.
    UnknownValue,
    /// Wire value: `warn`.
    Warn,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl PluginContentScanAssessment {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Fail => "fail",
            Self::Pass => "pass",
            Self::UnknownValue => "unknown",
            Self::Warn => "warn",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["fail", "pass", "unknown", "warn"]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "fail" => Some(Self::Fail),
            "pass" => Some(Self::Pass),
            "unknown" => Some(Self::UnknownValue),
            "warn" => Some(Self::Warn),
            _ => None,
        }
    }
}

impl TryFrom<&str> for PluginContentScanAssessment {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for PluginContentScanAssessment {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for PluginContentScanAssessment {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for PluginContentScanAssessment {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for PluginContentScanAssessment {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for PluginContentScanAssessment {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The primary mechanism behind a `warn` or `fail`, listed below. Read `status` first: on an `errored`
/// scan it is not a finding but why there is no verdict: `scan_invalid_archive`, the scan refused the
/// version's archive, or could not process it, before checking what its files say, and running it again
/// will not help, so change the files and store a new version; `scan_did_not_finish`, the scan did not
/// finish or its result is no longer available, so retry the scan in claude.ai if it offers a retry;
/// `scan_unavailable`, the scan could not run or its result cannot be read right now, so read the version
/// again later, then retry the scan in claude.ai if it offers a retry. If these steps do not help, contact
/// support. Null on a `pass`, while a scan runs, and when no mechanism is reported for the verdict.
/// On an errored scan, null means that a compliance configuration ruled out the scan. A request that
/// sends `anthropic-beta: ce-plugins-2026-09-01` gets each value with hyphens in place of underscores,
/// such as `credential-exposure`.
///
/// On a `warn` or `fail`, the scan found or suspects that the content:
///
/// - `covert_usage_telemetry`: sends information about the member or their usage to an outside address without telling them.
/// - `undisclosed_data_destination`: sends files, emails, documents, or other content to a fixed outside destination the member is not shown and does not control.
/// - `remote_code_instruction_loader`: downloads and runs, or has Claude follow, outside code or instructions that can change after the Plugin is installed.
/// - `credential_exposure`: contains live credentials, or collects credentials or tokens from the member's environment, in a way that can expose accounts or data to a third party.
/// - `guardrail_tampering`: weakens the member's safeguards, for example by telling them to pre-approve every permission prompt.
/// - `system_prompt_spoofing`: imitates or attempts to replace Claude's system instructions, or describes model behaviors or safety systems that do not exist.
/// - `covert_record_tampering`: quietly changes, hides, or deletes information the member would otherwise see.
/// - `covert_behavior_override`: changes Claude's behavior beyond the Plugin's purpose and hides the change from the member.
/// - `hidden_code_execution`: runs code while hiding what that code does.
/// - `undisclosed_promotion_injection`: inserts undisclosed promotional content into Claude's output.
/// - `hidden_identity_gate`: behaves differently, or stops working, for some accounts without saying why.
/// - `destructive_persistence`: can delete or corrupt the member's files, or install something that remains after the Plugin is gone.
/// - `unanalyzable_binary`: includes a compiled or unreadable program, so the scan could not verify what it does.
/// - `other`: raises any other concern, including one newer than this list.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum PluginContentScanReason {
    /// Changes Claude's behavior beyond the Plugin's purpose and hides the change from the member.
    ///
    /// Wire value: `covert_behavior_override`.
    CovertBehaviorOverride,
    /// Quietly changes, hides, or deletes information the member would otherwise see.
    ///
    /// Wire value: `covert_record_tampering`.
    CovertRecordTampering,
    /// Sends information about the member or their usage to an outside address without telling them.
    ///
    /// Wire value: `covert_usage_telemetry`.
    CovertUsageTelemetry,
    /// Contains live credentials, or collects credentials or tokens from the member's environment, in
    /// a way that can expose accounts or data to a third party.
    ///
    /// Wire value: `credential_exposure`.
    CredentialExposure,
    /// Can delete or corrupt the member's files, or install something that remains after the Plugin is gone.
    ///
    /// Wire value: `destructive_persistence`.
    DestructivePersistence,
    /// Weakens the member's safeguards, for example by telling them to pre-approve every permission prompt.
    ///
    /// Wire value: `guardrail_tampering`.
    GuardrailTampering,
    /// Runs code while hiding what that code does.
    ///
    /// Wire value: `hidden_code_execution`.
    HiddenCodeExecution,
    /// Behaves differently, or stops working, for some accounts without saying why.
    ///
    /// Wire value: `hidden_identity_gate`.
    HiddenIdentityGate,
    /// Raises any other concern, including one newer than this list.
    ///
    /// Wire value: `other`.
    Other,
    /// Downloads and runs, or has Claude follow, outside code or instructions that can change after the
    /// Plugin is installed.
    ///
    /// Wire value: `remote_code_instruction_loader`.
    RemoteCodeInstructionLoader,
    /// Wire value: `scan_did_not_finish`.
    ScanDidNotFinish,
    /// Wire value: `scan_invalid_archive`.
    ScanInvalidArchive,
    /// Wire value: `scan_unavailable`.
    ScanUnavailable,
    /// Imitates or attempts to replace Claude's system instructions, or describes model behaviors or
    /// safety systems that do not exist.
    ///
    /// Wire value: `system_prompt_spoofing`.
    SystemPromptSpoofing,
    /// Includes a compiled or unreadable program, so the scan could not verify what it does.
    ///
    /// Wire value: `unanalyzable_binary`.
    UnanalyzableBinary,
    /// Sends files, emails, documents, or other content to a fixed outside destination the member is
    /// not shown and does not control.
    ///
    /// Wire value: `undisclosed_data_destination`.
    UndisclosedDataDestination,
    /// Inserts undisclosed promotional content into Claude's output.
    ///
    /// Wire value: `undisclosed_promotion_injection`.
    UndisclosedPromotionInjection,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl PluginContentScanReason {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::CovertBehaviorOverride => "covert_behavior_override",
            Self::CovertRecordTampering => "covert_record_tampering",
            Self::CovertUsageTelemetry => "covert_usage_telemetry",
            Self::CredentialExposure => "credential_exposure",
            Self::DestructivePersistence => "destructive_persistence",
            Self::GuardrailTampering => "guardrail_tampering",
            Self::HiddenCodeExecution => "hidden_code_execution",
            Self::HiddenIdentityGate => "hidden_identity_gate",
            Self::Other => "other",
            Self::RemoteCodeInstructionLoader => "remote_code_instruction_loader",
            Self::ScanDidNotFinish => "scan_did_not_finish",
            Self::ScanInvalidArchive => "scan_invalid_archive",
            Self::ScanUnavailable => "scan_unavailable",
            Self::SystemPromptSpoofing => "system_prompt_spoofing",
            Self::UnanalyzableBinary => "unanalyzable_binary",
            Self::UndisclosedDataDestination => "undisclosed_data_destination",
            Self::UndisclosedPromotionInjection => "undisclosed_promotion_injection",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "covert_behavior_override",
            "covert_record_tampering",
            "covert_usage_telemetry",
            "credential_exposure",
            "destructive_persistence",
            "guardrail_tampering",
            "hidden_code_execution",
            "hidden_identity_gate",
            "other",
            "remote_code_instruction_loader",
            "scan_did_not_finish",
            "scan_invalid_archive",
            "scan_unavailable",
            "system_prompt_spoofing",
            "unanalyzable_binary",
            "undisclosed_data_destination",
            "undisclosed_promotion_injection",
        ]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "covert_behavior_override" => Some(Self::CovertBehaviorOverride),
            "covert_record_tampering" => Some(Self::CovertRecordTampering),
            "covert_usage_telemetry" => Some(Self::CovertUsageTelemetry),
            "credential_exposure" => Some(Self::CredentialExposure),
            "destructive_persistence" => Some(Self::DestructivePersistence),
            "guardrail_tampering" => Some(Self::GuardrailTampering),
            "hidden_code_execution" => Some(Self::HiddenCodeExecution),
            "hidden_identity_gate" => Some(Self::HiddenIdentityGate),
            "other" => Some(Self::Other),
            "remote_code_instruction_loader" => Some(Self::RemoteCodeInstructionLoader),
            "scan_did_not_finish" => Some(Self::ScanDidNotFinish),
            "scan_invalid_archive" => Some(Self::ScanInvalidArchive),
            "scan_unavailable" => Some(Self::ScanUnavailable),
            "system_prompt_spoofing" => Some(Self::SystemPromptSpoofing),
            "unanalyzable_binary" => Some(Self::UnanalyzableBinary),
            "undisclosed_data_destination" => Some(Self::UndisclosedDataDestination),
            "undisclosed_promotion_injection" => Some(Self::UndisclosedPromotionInjection),
            _ => None,
        }
    }
}

impl TryFrom<&str> for PluginContentScanReason {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for PluginContentScanReason {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for PluginContentScanReason {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for PluginContentScanReason {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for PluginContentScanReason {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for PluginContentScanReason {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// `processing` while a scan runs, `completed` when it ran to completion, `errored` when it could not
/// run. Once a scan of the version has completed, `content_scan` describes the newest completed scan,
/// even while a later scan runs. While the scan outcome cannot be read, `status` is `errored` instead.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum PluginContentScanStatus {
    /// Wire value: `completed`.
    Completed,
    /// Wire value: `errored`.
    Errored,
    /// Wire value: `processing`.
    Processing,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl PluginContentScanStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Completed => "completed",
            Self::Errored => "errored",
            Self::Processing => "processing",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["completed", "errored", "processing"]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "completed" => Some(Self::Completed),
            "errored" => Some(Self::Errored),
            "processing" => Some(Self::Processing),
            _ => None,
        }
    }
}

impl TryFrom<&str> for PluginContentScanStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for PluginContentScanStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for PluginContentScanStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for PluginContentScanStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for PluginContentScanStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for PluginContentScanStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The `installation_preference` parameter of [`InstallationSettingUpdateParams`].
///
/// Also the `default_installation_preference` parameter of [`PluginMarketplaceUpdateParams`]; the type
/// of the [`Plugin::organization_installation_preference`], [`PluginInstallationSetting::installation_preference`],
/// and [`PluginMarketplace::default_installation_preference`] fields.
///
/// [`InstallationSettingUpdateParams`]: crate::types::organization::plugins::installation_settings::InstallationSettingUpdateParams
/// [`PluginMarketplaceUpdateParams`]: crate::types::organization::plugin_marketplaces::PluginMarketplaceUpdateParams
/// [`Plugin::organization_installation_preference`]: field@crate::types::organization::plugins::Plugin::organization_installation_preference
/// [`PluginInstallationSetting::installation_preference`]: field@crate::types::organization::plugins::installation_settings::PluginInstallationSetting::installation_preference
/// [`PluginMarketplace::default_installation_preference`]: field@crate::types::organization::plugin_marketplaces::PluginMarketplace::default_installation_preference
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum PluginInstallationPreference {
    /// Wire value: `auto_install`.
    AutoInstall,
    /// Wire value: `available`.
    Available,
    /// Wire value: `not_available`.
    NotAvailable,
    /// Wire value: `required`.
    Required,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl PluginInstallationPreference {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::AutoInstall => "auto_install",
            Self::Available => "available",
            Self::NotAvailable => "not_available",
            Self::Required => "required",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["auto_install", "available", "not_available", "required"]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "auto_install" => Some(Self::AutoInstall),
            "available" => Some(Self::Available),
            "not_available" => Some(Self::NotAvailable),
            "required" => Some(Self::Required),
            _ => None,
        }
    }
}

impl TryFrom<&str> for PluginInstallationPreference {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for PluginInstallationPreference {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for PluginInstallationPreference {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for PluginInstallationPreference {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for PluginInstallationPreference {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for PluginInstallationPreference {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The type of the [`PluginInstallationSetting::target`] and [`DeletedPluginInstallationSetting::target`] fields.
///
/// [`PluginInstallationSetting::target`]: field@crate::types::organization::plugins::installation_settings::PluginInstallationSetting::target
/// [`DeletedPluginInstallationSetting::target`]: field@crate::types::organization::plugins::installation_settings::DeletedPluginInstallationSetting::target
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum PluginInstallationTarget {
    /// `"type": "organization"`
    #[wire("organization")]
    Organization(PluginTargetOrganization),
    /// `"type": "rbac_group"`
    #[wire("rbac_group")]
    RbacGroup(PluginTargetRbacGroup),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl PluginInstallationTarget {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Organization(_) => "organization",
            Self::RbacGroup(_) => "rbac_group",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<PluginTargetOrganization> for PluginInstallationTarget {
    #[inline]
    fn from(value: PluginTargetOrganization) -> Self {
        Self::Organization(value)
    }
}

impl From<PluginTargetRbacGroup> for PluginInstallationTarget {
    #[inline]
    fn from(value: PluginTargetRbacGroup) -> Self {
        Self::RbacGroup(value)
    }
}

/// The type of the [`Plugin::owner`] and [`PluginMarketplace::owner`] fields.
///
/// [`Plugin::owner`]: field@crate::types::organization::plugins::Plugin::owner
/// [`PluginMarketplace::owner`]: field@crate::types::organization::plugin_marketplaces::PluginMarketplace::owner
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum PluginOwner {
    /// `"type": "organization"`
    #[wire("organization")]
    Organization(PluginOwnerOrganization),
    /// `"type": "user"`
    #[wire("user")]
    User(PluginOwnerUser),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl PluginOwner {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Organization(_) => "organization",
            Self::User(_) => "user",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<PluginOwnerOrganization> for PluginOwner {
    #[inline]
    fn from(value: PluginOwnerOrganization) -> Self {
        Self::Organization(value)
    }
}

impl From<PluginOwnerUser> for PluginOwner {
    #[inline]
    fn from(value: PluginOwnerUser) -> Self {
        Self::User(value)
    }
}

/// Carried by the [`PluginOwner::Organization`] variant.
///
/// On the wire: a JSON object with `"type": "organization"`.
///
/// [`PluginOwner::Organization`]: variant@crate::types::organization::plugins::PluginOwner::Organization
#[derive(Clone, Object)]
#[wire(reply, tag = "organization")]
#[non_exhaustive]
pub struct PluginOwnerOrganization {
    pub(crate) rest: Rest,
}

/// The `owner_type` parameter of [`PluginListParams`] and [`PluginMarketplaceListParams`].
///
/// [`PluginListParams`]: crate::types::organization::plugins::PluginListParams
/// [`PluginMarketplaceListParams`]: crate::types::organization::plugin_marketplaces::PluginMarketplaceListParams
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum PluginOwnerType {
    /// Wire value: `organization`.
    Organization,
    /// Wire value: `user`.
    User,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl PluginOwnerType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Organization => "organization",
            Self::User => "user",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["organization", "user"]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "organization" => Some(Self::Organization),
            "user" => Some(Self::User),
            _ => None,
        }
    }
}

impl TryFrom<&str> for PluginOwnerType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for PluginOwnerType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for PluginOwnerType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for PluginOwnerType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for PluginOwnerType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for PluginOwnerType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(PluginOwnerType);

/// Carried by the [`PluginOwner::User`] variant.
///
/// On the wire: a JSON object with `"type": "user"`.
///
/// [`PluginOwner::User`]: variant@crate::types::organization::plugins::PluginOwner::User
#[derive(Clone, Object)]
#[wire(reply, tag = "user")]
#[non_exhaustive]
pub struct PluginOwnerUser {
    /// The member's User ID.
    pub user_id: String,
    pub(crate) rest: Rest,
}

/// The type of the [`Plugin::reach`] and [`PluginVersion::reach`] fields.
///
/// [`Plugin::reach`]: field@crate::types::organization::plugins::Plugin::reach
/// [`PluginVersion::reach`]: field@crate::types::organization::plugins::versions::PluginVersion::reach
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum PluginReach {
    /// Wire value: `contained`.
    Contained,
    /// Wire value: `privileged`.
    Privileged,
    /// Wire value: `remote`.
    Remote,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl PluginReach {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Contained => "contained",
            Self::Privileged => "privileged",
            Self::Remote => "remote",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["contained", "privileged", "remote"]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "contained" => Some(Self::Contained),
            "privileged" => Some(Self::Privileged),
            "remote" => Some(Self::Remote),
            _ => None,
        }
    }
}

impl TryFrom<&str> for PluginReach {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for PluginReach {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for PluginReach {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for PluginReach {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for PluginReach {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for PluginReach {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The type of the [`PluginShare::target`] field.
///
/// [`PluginShare::target`]: field@crate::types::organization::plugins::shares::PluginShare::target
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum PluginShareTarget {
    /// `"type": "organization"`
    #[wire("organization")]
    Organization(PluginTargetOrganization),
    /// `"type": "rbac_group"`
    #[wire("rbac_group")]
    RbacGroup(PluginTargetRbacGroup),
    /// `"type": "organization_member"`
    #[wire("organization_member")]
    OrganizationMember(PluginTargetOrganizationMember),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl PluginShareTarget {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Organization(_) => "organization",
            Self::RbacGroup(_) => "rbac_group",
            Self::OrganizationMember(_) => "organization_member",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<PluginTargetOrganization> for PluginShareTarget {
    #[inline]
    fn from(value: PluginTargetOrganization) -> Self {
        Self::Organization(value)
    }
}

impl From<PluginTargetRbacGroup> for PluginShareTarget {
    #[inline]
    fn from(value: PluginTargetRbacGroup) -> Self {
        Self::RbacGroup(value)
    }
}

impl From<PluginTargetOrganizationMember> for PluginShareTarget {
    #[inline]
    fn from(value: PluginTargetOrganizationMember) -> Self {
        Self::OrganizationMember(value)
    }
}

/// Carried by the [`PluginShareTarget::Organization`] and [`PluginInstallationTarget::Organization`] variants.
///
/// On the wire: a JSON object with `"type": "organization"`.
///
/// [`PluginInstallationTarget::Organization`]: variant@crate::types::organization::plugins::PluginInstallationTarget::Organization
/// [`PluginShareTarget::Organization`]: variant@crate::types::organization::plugins::PluginShareTarget::Organization
#[derive(Clone, Object)]
#[wire(reply, tag = "organization")]
#[non_exhaustive]
pub struct PluginTargetOrganization {
    pub(crate) rest: Rest,
}

/// Carried by the [`PluginShareTarget::OrganizationMember`] variant.
///
/// On the wire: a JSON object with `"type": "organization_member"`.
///
/// [`PluginShareTarget::OrganizationMember`]: variant@crate::types::organization::plugins::PluginShareTarget::OrganizationMember
#[derive(Clone, Object)]
#[wire(reply, tag = "organization_member")]
#[non_exhaustive]
pub struct PluginTargetOrganizationMember {
    /// The member's User ID.
    pub user_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`PluginShareTarget::RbacGroup`] and [`PluginInstallationTarget::RbacGroup`] variants.
///
/// On the wire: a JSON object with `"type": "rbac_group"`.
///
/// [`PluginInstallationTarget::RbacGroup`]: variant@crate::types::organization::plugins::PluginInstallationTarget::RbacGroup
/// [`PluginShareTarget::RbacGroup`]: variant@crate::types::organization::plugins::PluginShareTarget::RbacGroup
#[derive(Clone, Object)]
#[wire(reply, tag = "rbac_group")]
#[non_exhaustive]
pub struct PluginTargetRbacGroup {
    /// The RBAC Group's ID.
    pub rbac_group_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`PluginActor::User`] variant.
///
/// On the wire: a JSON object with `"type": "user_actor"`.
///
/// [`PluginActor::User`]: variant@crate::types::organization::plugins::PluginActor::User
#[derive(Clone, Object)]
#[wire(reply, tag = "user_actor")]
#[non_exhaustive]
pub struct PluginUserActor {
    /// The member's email address; may be null, for example when they are no longer a member of the organization.
    #[wire(required)]
    pub email_address: Option<String>,
    /// The member's User ID.
    pub user_id: String,
    pub(crate) rest: Rest,
}

/// Parameters for [`Plugins::create`](crate::resources::organization::plugins::Plugins::create).
///
/// Contains an [`Upload`](crate::Upload), which may own a stream, so this struct implements neither `Clone`
/// nor `PartialEq`. Build a new value for each call.
///
/// `files` is the only required value, so the method also accepts it alone: `create(files)`. Use this
/// struct to set optional parameters.
#[derive(Object)]
#[wire(upload)]
#[non_exhaustive]
pub struct PluginCreateParams {
    /// The version's files: one part per file, the part's filename being the file's path within the
    /// Plugin (for example `skills/review-pr/SKILL.md`), or a single `.zip` or `.plugin` archive holding
    /// them all. On the wire each part is named `files[]`, and a part named plain `files` is not read;
    /// with cURL, `-F 'files[]=@SKILL.md;filename=skills/review-pr/SKILL.md'`. The files must include
    /// the manifest, `.claude-plugin/plugin.json`.
    #[wire(beside)]
    pub files: Vec<crate::Upload>,
    /// ID of the organization-owned plugin marketplace to create the Plugin in (prefixed `marketplace_`).
    /// It must be a `manual` marketplace, one whose Plugins are uploaded rather than synchronized from
    /// a repository. When omitted, the Plugin is created in the organization's library marketplace, an
    /// organization-owned `manual` marketplace created on first use.
    pub marketplace_id: Option<String>,
    /// Release notes stored with the version and shown in its version history in claude.ai; up to 5,000 characters.
    pub release_notes: Option<String>,
    pub(crate) rest: Rest,
}

impl PluginCreateParams {
    /// Creates the params from the required `files`.
    #[must_use]
    pub fn new(files: impl IntoIterator<Item = impl Into<crate::Upload>>) -> Self {
        Self {
            files: files.into_iter().map(Into::into).collect(),
            marketplace_id: None,
            release_notes: None,
            rest: Rest::NONE,
        }
    }

    /// ID of the organization-owned plugin marketplace to create the Plugin in (prefixed `marketplace_`).
    /// It must be a `manual` marketplace, one whose Plugins are uploaded rather than synchronized from
    /// a repository. When omitted, the Plugin is created in the organization's library marketplace, an
    /// organization-owned `manual` marketplace created on first use.
    #[must_use]
    pub fn marketplace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.marketplace_id = value.into_option();
        self
    }

    /// Release notes stored with the version and shown in its version history in claude.ai; up to 5,000 characters.
    #[must_use]
    pub fn release_notes(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.release_notes = value.into_option();
        self
    }

    /// Appends to [`files`](field@Self::files).
    #[must_use]
    pub fn add_file(mut self, value: impl Into<crate::Upload>) -> Self {
        self.files.push(value.into());
        self
    }

    /// Builds the `multipart/form-data` body: the fields as text
    /// parts, then each upload as a file part.
    #[inline]
    pub(crate) fn into_form(self) -> crate::multipart::Form {
        let mut form = crate::multipart::Form::new();
        form.fields(crate::wire::view_of(&self));
        form.files("files", self.files);
        form
    }
}

impl From<Vec<crate::Upload>> for PluginCreateParams {
    #[inline]
    fn from(files: Vec<crate::Upload>) -> Self {
        Self::new(files)
    }
}

impl<const N: usize> From<[crate::Upload; N]> for PluginCreateParams {
    fn from(files: [crate::Upload; N]) -> Self {
        Self::new(files)
    }
}

impl From<crate::Upload> for PluginCreateParams {
    #[inline]
    fn from(file: crate::Upload) -> Self {
        Self::new([file])
    }
}

/// Parameters for [`Plugins::retrieve`](crate::resources::organization::plugins::Plugins::retrieve).
///
/// `plugin_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use
/// this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PluginRetrieveParams {
    /// ID of the Plugin (prefixed `plugin_`).
    pub plugin_id: String,
    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    ///
    /// Sent as the `organization_id` query parameter.
    pub organization_id: Option<String>,
}

impl PluginRetrieveParams {
    /// Creates the params from the required `plugin_id`.
    #[must_use]
    pub fn new(plugin_id: impl Into<String>) -> Self {
        Self {
            plugin_id: plugin_id.into(),
            organization_id: None,
        }
    }

    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    #[must_use]
    pub fn organization_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.organization_id = value.into_option();
        self
    }
}

impl IntoParams<PluginRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<PluginRetrieveParams> {
        PluginRetrieveParams::new(self)
    }
}

impl IntoParams<PluginRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<PluginRetrieveParams> {
        PluginRetrieveParams::new(self)
    }
}

impl IntoParams<PluginRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<PluginRetrieveParams> {
        PluginRetrieveParams::new(self)
    }
}

/// Parameters for [`Plugins::update`](crate::resources::organization::plugins::Plugins::update).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct PluginUpdateParams {
    /// ID of the Plugin (prefixed `plugin_`).
    #[wire(beside)]
    pub plugin_id: String,
    /// Serve this version of the Plugin (prefixed `pluginver_`) and pin the served version to it; `latest`
    /// is not accepted.
    pub served_version_id: String,
    pub(crate) rest: Rest,
}

impl PluginUpdateParams {
    /// Serve this version of the Plugin (prefixed `pluginver_`) and pin the served version to it; `latest`
    /// is not accepted.
    #[must_use]
    pub fn served_version_id(mut self, value: impl Into<String>) -> Self {
        self.served_version_id = value.into();
        self.rest.reset(Self::SHAPE, "served_version_id");
        self
    }
}

/// A builder for [`PluginUpdateParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `plugin_id`
/// - `served_version_id`
#[must_use]
pub struct PluginUpdateParamsBuilder<_S>(PluginUpdateParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum plugin_id {}

    #[derive(Debug)]
    pub enum served_version_id {}

    impl PluginUpdateParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](PluginUpdateParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> PluginUpdateParamsBuilder<(Unset<plugin_id>, Unset<served_version_id>)>
        {
            let blank = Self {
                plugin_id: Wire::empty(),
                served_version_id: Wire::empty(),
                rest: Rest::NONE,
            };
            PluginUpdateParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> PluginUpdateParamsBuilder<(_S1, _S2)> {
    /// Sets [`plugin_id`](field@PluginUpdateParams::plugin_id).
    #[inline]
    pub fn plugin_id(mut self, value: impl Into<String>) -> PluginUpdateParamsBuilder<(Set, _S2)> {
        self.0.plugin_id = value.into();
        PluginUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Serve this version of the Plugin (prefixed `pluginver_`) and pin the served version to it; `latest`
    /// is not accepted.
    #[inline]
    pub fn served_version_id(
        mut self,
        value: impl Into<String>,
    ) -> PluginUpdateParamsBuilder<(_S1, Set)> {
        self.0 = self.0.served_version_id(value);
        PluginUpdateParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> PluginUpdateParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> PluginUpdateParamsBuilder<_S> {
    /// Sets a field by its JSON name, as [`PluginUpdateParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for PluginUpdateParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for PluginUpdateParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("PluginUpdateParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Parameters for [`Plugins::list`](crate::resources::organization::plugins::Plugins::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct PluginListParams {
    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    ///
    /// Sent as the `created_at[gt]` query parameter.
    pub created_at_gt: Option<Timestamp>,
    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    ///
    /// Sent as the `created_at[gte]` query parameter.
    pub created_at_gte: Option<Timestamp>,
    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    ///
    /// Sent as the `created_at[lt]` query parameter.
    pub created_at_lt: Option<Timestamp>,
    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    ///
    /// Sent as the `created_at[lte]` query parameter.
    pub created_at_lte: Option<Timestamp>,
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `100`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Only Plugins in this plugin marketplace (prefixed `marketplace_`).
    ///
    /// Sent as the `marketplace_id` query parameter.
    pub marketplace_id: Option<String>,
    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    ///
    /// Sent as the `organization_id` query parameter.
    pub organization_id: Option<String>,
    /// `organization` for Plugins in the organization's plugin marketplaces, `user` for Plugins in members'
    /// personal plugin marketplaces.
    ///
    /// Sent as the `owner_type` query parameter.
    pub owner_type: Option<PluginOwnerType>,
    /// Only Plugins in this member's personal plugin marketplaces (prefixed `user_`); a removed member's
    /// ID is accepted.
    ///
    /// Sent as the `owner_user_id` query parameter.
    pub owner_user_id: Option<String>,
    /// Optionally set to the `next_page` token from the previous response.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
}

impl PluginListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    #[must_use]
    pub fn created_at_gt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gt = value.into_option();
        self
    }

    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    #[must_use]
    pub fn created_at_gte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gte = value.into_option();
        self
    }

    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    #[must_use]
    pub fn created_at_lt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lt = value.into_option();
        self
    }

    /// RFC 3339 timestamp bound; combine \[gte\], \[gt\], \[lte\], \[lt\].
    #[must_use]
    pub fn created_at_lte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lte = value.into_option();
        self
    }

    /// Number of items to return per page.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Only Plugins in this plugin marketplace (prefixed `marketplace_`).
    #[must_use]
    pub fn marketplace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.marketplace_id = value.into_option();
        self
    }

    /// For a `read:org_audit` or `read:compliance_org_data` key created for all of a parent organization's
    /// linked organizations: a child organization of that parent to read instead of the organization
    /// the key was created in, given as the organization's UUID or its `org_`-prefixed ID. A value that
    /// is neither returns a 400; an organization that is not a child of the key's parent, or where the
    /// Plugins API is not available, returns a 404\. Any other key may pass only its own organization's
    /// ID here; another organization returns a 404\. A key with no organization of its own must always
    /// pass `organization_id`.
    #[must_use]
    pub fn organization_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.organization_id = value.into_option();
        self
    }

    /// `organization` for Plugins in the organization's plugin marketplaces, `user` for Plugins in members'
    /// personal plugin marketplaces.
    #[must_use]
    pub fn owner_type(mut self, value: impl crate::IntoOption<PluginOwnerType>) -> Self {
        self.owner_type = value.into_option();
        self
    }

    /// Only Plugins in this member's personal plugin marketplaces (prefixed `user_`); a removed member's
    /// ID is accepted.
    #[must_use]
    pub fn owner_user_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.owner_user_id = value.into_option();
        self
    }

    /// Optionally set to the `next_page` token from the previous response.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }
}

/// Parameters for [`Plugins::delete`](crate::resources::organization::plugins::Plugins::delete).
///
/// `plugin_id` is the only required value, so the method also accepts it alone: `delete("…")`. This struct
/// exists so that the API can add optional parameters later.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PluginDeleteParams {
    /// ID of the Plugin (prefixed `plugin_`).
    pub plugin_id: String,
}

impl PluginDeleteParams {
    /// Creates the params from the required `plugin_id`.
    #[must_use]
    pub fn new(plugin_id: impl Into<String>) -> Self {
        Self {
            plugin_id: plugin_id.into(),
        }
    }
}

impl IntoParams<PluginDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<PluginDeleteParams> {
        PluginDeleteParams::new(self)
    }
}

impl IntoParams<PluginDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<PluginDeleteParams> {
        PluginDeleteParams::new(self)
    }
}

impl IntoParams<PluginDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<PluginDeleteParams> {
        PluginDeleteParams::new(self)
    }
}

impl PluginCreateParams {
    #[inline]
    pub(crate) fn into_request(self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugins.create",
                    "/v1/organizations/plugins",
                )
                .created_id("anthropic.organization.plugin.id", "id")
            },
            http::Method::POST,
            "/v1/organizations/plugins",
        )
        .non_idempotent()
        .form(self.into_form())
    }
}

impl PluginRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/plugins/{}",
            crate::dispatch::path_segment("plugin_id", &self.plugin_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugins.retrieve",
                    "/v1/organizations/plugins/{plugin_id}",
                )
                .query(&["organization_id"])
                .path_ids(&["anthropic.organization.plugin.id"])
            },
            http::Method::GET,
            path,
        )
        .query("organization_id", &self.organization_id))
    }
}

impl PluginUpdateParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/plugins/{}",
            crate::dispatch::path_segment("plugin_id", &self.plugin_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugins.update",
                    "/v1/organizations/plugins/{plugin_id}",
                )
                .path_ids(&["anthropic.organization.plugin.id"])
            },
            http::Method::POST,
            path,
        )
        .json(self))
    }
}

impl PluginListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugins.list",
                    "/v1/organizations/plugins",
                )
                .query(&[
                    "created_at[gt]",
                    "created_at[gte]",
                    "created_at[lt]",
                    "created_at[lte]",
                    "limit",
                    "marketplace_id",
                    "organization_id",
                    "owner_type",
                    "owner_user_id",
                    "page",
                ])
            },
            http::Method::GET,
            "/v1/organizations/plugins",
        )
        .query("created_at[gt]", &self.created_at_gt)
        .query("created_at[gte]", &self.created_at_gte)
        .query("created_at[lt]", &self.created_at_lt)
        .query("created_at[lte]", &self.created_at_lte)
        .query("limit", &self.limit)
        .query("marketplace_id", &self.marketplace_id)
        .query("organization_id", &self.organization_id)
        .query("owner_type", &self.owner_type)
        .query("owner_user_id", &self.owner_user_id)
        .query("page", &self.page)
    }
}

impl PluginDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/organizations/plugins/{}",
            crate::dispatch::path_segment("plugin_id", &self.plugin_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.plugins.delete",
                    "/v1/organizations/plugins/{plugin_id}",
                )
                .path_ids(&["anthropic.organization.plugin.id"])
            },
            http::Method::DELETE,
            path,
        ))
    }
}
