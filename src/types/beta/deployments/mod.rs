// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, collections::BTreeMap, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownValue, UnknownVariant,
        beta::{
            AnthropicBeta,
            agents::BetaManagedAgentsAgentReference,
            sessions::{
                BetaManagedAgentsAgentParams, BetaManagedAgentsSessionAsyncTools,
                BetaManagedAgentsSessionAsyncToolsParams, BetaManagedAgentsSystemContentBlock,
                events::{
                    BetaManagedAgentsRubricParams, BetaManagedAgentsSystemMessageEventParams,
                    BetaManagedAgentsUserDefineOutcomeEventParams,
                    BetaManagedAgentsUserMessageEventParams,
                },
            },
        },
    },
    wire::{Rest, Wire},
};

mod deployment;

pub use deployment::*;

/// The deployment's agent was archived.
///
/// On the wire: a JSON object with `"type": "agent_archived_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "agent_archived_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsAgentArchivedDeploymentPausedReasonErrorObject {
    pub(crate) rest: Rest,
}

/// The `agent` parameter of [`DeploymentCreateParams`] and [`DeploymentUpdateParams`].
///
/// [`DeploymentCreateParams`]: crate::types::beta::deployments::DeploymentCreateParams
/// [`DeploymentUpdateParams`]: crate::types::beta::deployments::DeploymentUpdateParams
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaManagedAgentsAgentUnionParams {
    /// A JSON string.
    String(String),
    /// Specification for an Agent. Provide a specific `version` or use the short-form `agent="agent_id"`
    /// for the most recent version
    Agent(BetaManagedAgentsAgentParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsAgentUnionParams {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }
}

impl From<String> for BetaManagedAgentsAgentUnionParams {
    #[inline]
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for BetaManagedAgentsAgentUnionParams {
    #[inline]
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}

impl From<&String> for BetaManagedAgentsAgentUnionParams {
    #[inline]
    fn from(value: &String) -> Self {
        Self::String(value.into())
    }
}

impl From<BetaManagedAgentsAgentParams> for BetaManagedAgentsAgentUnionParams {
    #[inline]
    fn from(value: BetaManagedAgentsAgentParams) -> Self {
        Self::Agent(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsAgentUnionParams {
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

crate::optional::values!(BetaManagedAgentsAgentUnionParams);

/// 5-field POSIX cron schedule with computed runtime timestamps.
///
/// On the wire: a JSON object with `"type": "cron"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "cron")]
#[non_exhaustive]
pub struct BetaManagedAgentsCronSchedule {
    /// 5-field POSIX cron expression: minute hour day-of-month month day-of-week (e.g., "0 9 \* \* 1-5"
    /// for weekdays at 9am). Day-of-week is 0-7 where 0 and 7 both mean Sunday. Extended cron syntax
    /// \- seconds or year fields, and the special characters L, W, #, and ? \- is not supported, nor
    /// are predefined shortcuts (@daily).
    pub expression: String,
    /// IANA timezone identifier (e.g., "America/Los_Angeles", "UTC").
    pub timezone: String,
    /// Time the most recent scheduled run actually started. Null until one completes; preserved after
    /// the deployment is archived. Manual runs do not update this.
    pub last_run_at: Option<Timestamp>,
    /// Up to 5 timestamps of upcoming cron occurrences. Non-empty for active and paused deployments
    /// (reflects what the schedule would do if unpaused); empty once the deployment is archived (`archived_at`
    /// set). Each fire is offset by a small per-schedule jitter, so a run will actually start at or shortly
    /// after its listed time.
    pub upcoming_runs_at: Option<Vec<Timestamp>>,
    pub(crate) rest: Rest,
}

/// 5-field POSIX cron schedule. Literal wall-clock matching in the configured timezone.
///
/// On the wire: a JSON object with `"type": "cron"`.
#[derive(Clone, Object)]
#[wire(request, tag = "cron")]
#[non_exhaustive]
pub struct BetaManagedAgentsCronScheduleParams {
    /// 5-field POSIX cron expression: minute hour day-of-month month day-of-week (e.g., "0 9 \* \* 1-5"
    /// for weekdays at 9am). Day-of-week is 0-7 where 0 and 7 both mean Sunday. Extended cron syntax
    /// \- seconds or year fields, and the special characters L, W, #, and ? \- is not supported, nor
    /// are predefined shortcuts (@daily).
    pub expression: String,
    /// Required. IANA timezone identifier (e.g., "America/Los_Angeles", "UTC"). Validated against the
    /// IANA timezone database.
    pub timezone: String,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaManagedAgentsCronScheduleParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `expression`
/// - `timezone`
#[must_use]
pub struct BetaManagedAgentsCronScheduleParamsBuilder<_S>(
    BetaManagedAgentsCronScheduleParams,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum expression {}

    #[derive(Debug)]
    pub enum timezone {}

    impl BetaManagedAgentsCronScheduleParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsCronScheduleParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaManagedAgentsCronScheduleParamsBuilder<(Unset<expression>, Unset<timezone>)>
        {
            let blank = Self {
                expression: Wire::empty(),
                timezone: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsCronScheduleParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaManagedAgentsCronScheduleParamsBuilder<(_S1, _S2)> {
    /// 5-field POSIX cron expression: minute hour day-of-month month day-of-week (e.g., "0 9 \* \* 1-5"
    /// for weekdays at 9am). Day-of-week is 0-7 where 0 and 7 both mean Sunday. Extended cron syntax
    /// \- seconds or year fields, and the special characters L, W, #, and ? \- is not supported, nor
    /// are predefined shortcuts (@daily).
    #[inline]
    pub fn expression(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsCronScheduleParamsBuilder<(Set, _S2)> {
        self.0.expression = value.into();
        BetaManagedAgentsCronScheduleParamsBuilder(self.0, PhantomData)
    }

    /// Required. IANA timezone identifier (e.g., "America/Los_Angeles", "UTC"). Validated against the
    /// IANA timezone database.
    #[inline]
    pub fn timezone(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsCronScheduleParamsBuilder<(_S1, Set)> {
        self.0.timezone = value.into();
        BetaManagedAgentsCronScheduleParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsCronScheduleParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsCronScheduleParamsBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaManagedAgentsCronScheduleParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsCronScheduleParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsCronScheduleParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsCronScheduleParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// The deployment's environment was archived.
///
/// On the wire: a JSON object with `"type": "environment_archived_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "environment_archived_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsEnvironmentArchivedDeploymentPausedReasonErrorObject {
    pub(crate) rest: Rest,
}

/// The deployment's environment no longer exists.
///
/// On the wire: a JSON object with `"type": "environment_not_found_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "environment_not_found_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsEnvironmentNotFoundDeploymentPausedReasonErrorObject {
    pub(crate) rest: Rest,
}

/// A scheduled fire recorded a failed run whose error auto-pauses the deployment.
///
/// On the wire: a JSON object with `"type": "error"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "error")]
#[non_exhaustive]
pub struct BetaManagedAgentsErrorDeploymentPausedReason {
    /// The failed run's error.
    #[wire(lazy)]
    pub error: BetaManagedAgentsDeploymentPausedReasonErrorObject,
    pub(crate) rest: Rest,
}

/// A file resource referenced by the deployment no longer exists.
///
/// On the wire: a JSON object with `"type": "file_not_found_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "file_not_found_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsFileNotFoundDeploymentPausedReasonErrorObject {
    pub(crate) rest: Rest,
}

/// A file mounted into each session's container.
///
/// On the wire: a JSON object with `"type": "file"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "file")]
#[non_exhaustive]
pub struct BetaManagedAgentsFileResourceConfig {
    /// ID of a previously uploaded file.
    pub file_id: String,
    /// Mount path in the container. Defaults to `/mnt/session/uploads/<file_id>`.
    pub mount_path: Option<String>,
    pub(crate) rest: Rest,
}

/// A GitHub repository mounted into each session's container. The authorization token is write-only and
/// never returned.
///
/// On the wire: a JSON object with `"type": "github_repository"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "github_repository")]
#[non_exhaustive]
pub struct BetaManagedAgentsGitHubRepositoryResourceConfig {
    /// Github URL of the repository
    pub url: String,
    /// Branch or commit to check out. Defaults to the repository's default branch.
    #[wire(lazy)]
    pub checkout: Option<BetaManagedAgentsRepositoryCheckout>,
    /// Mount path in the container. Defaults to `/workspace/<repo-name>`.
    pub mount_path: Option<String>,
    pub(crate) rest: Rest,
}

/// The caller invoked the pause endpoint on the deployment.
///
/// On the wire: a JSON object with `"type": "manual"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "manual")]
#[non_exhaustive]
pub struct BetaManagedAgentsManualDeploymentPausedReason {
    pub(crate) rest: Rest,
}

/// An MCP server host used by the deployment's agent is blocked by the environment's network policy.
///
/// On the wire: a JSON object with `"type": "mcp_egress_blocked_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "mcp_egress_blocked_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMcpEgressBlockedDeploymentPausedReasonErrorObject {
    pub(crate) rest: Rest,
}

/// A memory store referenced by the deployment is archived.
///
/// On the wire: a JSON object with `"type": "memory_store_archived_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "memory_store_archived_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsMemoryStoreArchivedDeploymentPausedReasonErrorObject {
    pub(crate) rest: Rest,
}

/// A memory store attached to each session created from this deployment.
///
/// On the wire: a JSON object with `"type": "memory_store"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "memory_store")]
#[non_exhaustive]
pub struct BetaManagedAgentsMemoryStoreResourceConfig {
    /// The memory store ID (memstore_...). Must belong to the caller's organization and workspace.
    pub memory_store_id: String,
    /// Access mode for the mounted store. Defaults to `read_write`. `read_only` mounts the store as
    /// a read-only filesystem.
    pub access: Option<BetaManagedAgentsMountMode>,
    /// Per-attachment guidance for the agent on how to use this store. Rendered into the memory section
    /// of the system prompt. Max 4096 chars.
    pub instructions: Option<String>,
    pub(crate) rest: Rest,
}

/// The deployment's organization is disabled.
///
/// On the wire: a JSON object with `"type": "organization_disabled_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "organization_disabled_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsOrganizationDisabledDeploymentPausedReasonErrorObject {
    pub(crate) rest: Rest,
}

/// A recurring schedule with computed runtime timestamps. Discriminated union — only cron is supported currently.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSchedule {
    /// 5-field POSIX cron schedule with computed runtime timestamps.
    ///
    /// `"type": "cron"`
    #[wire("cron")]
    Cron(BetaManagedAgentsCronSchedule),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSchedule {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Cron(_) => "cron",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsCronSchedule> for BetaManagedAgentsSchedule {
    #[inline]
    fn from(value: BetaManagedAgentsCronSchedule) -> Self {
        Self::Cron(value)
    }
}

/// A recurring schedule. Discriminated union — only cron is supported currently.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsScheduleParams {
    /// 5-field POSIX cron schedule. Literal wall-clock matching in the configured timezone.
    ///
    /// `"type": "cron"`
    #[wire("cron")]
    Cron(BetaManagedAgentsCronScheduleParams),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsScheduleParams {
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
            Self::Cron(_) => "cron",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsCronScheduleParams> for BetaManagedAgentsScheduleParams {
    #[inline]
    fn from(value: BetaManagedAgentsCronScheduleParams) -> Self {
        Self::Cron(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsScheduleParams {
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

impl<T: Into<BetaManagedAgentsScheduleParams>> From<T>
    for Nullable<BetaManagedAgentsScheduleParams>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The deployment configures resources, but its environment is self-hosted and cannot mount them.
///
/// On the wire: a JSON object with `"type": "self_hosted_resources_unsupported_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "self_hosted_resources_unsupported_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsSelfHostedResourcesUnsupportedDeploymentPausedReasonErrorObject {
    pub(crate) rest: Rest,
}

/// A configured session resource. Echoes the input minus write-only credentials.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsSessionResourceConfig {
    /// A GitHub repository mounted into each session's container. The authorization token is write-only
    /// and never returned.
    ///
    /// `"type": "github_repository"`
    #[wire("github_repository", getter_name = "as_github_repository")]
    GitHubRepository(BetaManagedAgentsGitHubRepositoryResourceConfig),
    /// A file mounted into each session's container.
    ///
    /// `"type": "file"`
    #[wire("file")]
    File(BetaManagedAgentsFileResourceConfig),
    /// A memory store attached to each session created from this deployment.
    ///
    /// `"type": "memory_store"`
    #[wire("memory_store")]
    MemoryStore(BetaManagedAgentsMemoryStoreResourceConfig),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsSessionResourceConfig {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::GitHubRepository(_) => "github_repository",
            Self::File(_) => "file",
            Self::MemoryStore(_) => "memory_store",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `mount_path` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn mount_path(&self) -> Option<&str> {
        match self {
            Self::GitHubRepository(value) => value.mount_path.as_deref(),
            Self::File(value) => value.mount_path.as_deref(),
            Self::Unknown(value) => value.as_json()["mount_path"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaManagedAgentsGitHubRepositoryResourceConfig>
    for BetaManagedAgentsSessionResourceConfig
{
    #[inline]
    fn from(value: BetaManagedAgentsGitHubRepositoryResourceConfig) -> Self {
        Self::GitHubRepository(value)
    }
}

impl From<BetaManagedAgentsFileResourceConfig> for BetaManagedAgentsSessionResourceConfig {
    #[inline]
    fn from(value: BetaManagedAgentsFileResourceConfig) -> Self {
        Self::File(value)
    }
}

impl From<BetaManagedAgentsMemoryStoreResourceConfig> for BetaManagedAgentsSessionResourceConfig {
    #[inline]
    fn from(value: BetaManagedAgentsMemoryStoreResourceConfig) -> Self {
        Self::MemoryStore(value)
    }
}

/// A referenced resource no longer exists and its kind was not reported.
///
/// On the wire: a JSON object with `"type": "session_resource_not_found_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "session_resource_not_found_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsSessionResourceNotFoundDeploymentPausedReasonErrorObject {
    pub(crate) rest: Rest,
}

/// A skill referenced by the deployment's agent no longer exists.
///
/// On the wire: a JSON object with `"type": "skill_not_found_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "skill_not_found_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsSkillNotFoundDeploymentPausedReasonErrorObject {
    pub(crate) rest: Rest,
}

/// An unrecognized error auto-paused the deployment. A fallback variant; matches a run whose `error.type`
/// is `unknown_error`.
///
/// On the wire: a JSON object with `"type": "unknown_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "unknown_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsUnknownDeploymentPausedReasonErrorObject {
    pub(crate) rest: Rest,
}

/// A vault referenced by the deployment is archived.
///
/// On the wire: a JSON object with `"type": "vault_archived_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "vault_archived_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsVaultArchivedDeploymentPausedReasonErrorObject {
    pub(crate) rest: Rest,
}

/// A vault referenced by the deployment no longer exists.
///
/// On the wire: a JSON object with `"type": "vault_not_found_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "vault_not_found_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsVaultNotFoundDeploymentPausedReasonErrorObject {
    pub(crate) rest: Rest,
}

/// The deployment's workspace was archived.
///
/// On the wire: a JSON object with `"type": "workspace_archived_error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "workspace_archived_error")]
#[non_exhaustive]
pub struct BetaManagedAgentsWorkspaceArchivedDeploymentPausedReasonErrorObject {
    pub(crate) rest: Rest,
}

#[doc(no_inline)]
pub use crate::types::beta::sessions::BetaManagedAgentsSessionResourceParams;

#[doc(no_inline)]
pub use crate::types::beta::sessions::BetaManagedAgentsBudget;

#[doc(no_inline)]
pub use crate::types::beta::sessions::BetaManagedAgentsRepositoryCheckout;

#[doc(no_inline)]
pub use crate::types::beta::sessions::BetaManagedAgentsMountMode;

#[doc(no_inline)]
pub use crate::types::beta::sessions::events::BetaManagedAgentsUserContentBlock;

#[doc(no_inline)]
pub use crate::types::beta::sessions::events::BetaManagedAgentsRubric;
