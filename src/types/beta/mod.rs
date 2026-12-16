// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{collections::BTreeMap, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    builder::{IsSet, Set, Unset},
    types::{OtherValue, UnknownValue, UnknownVariant},
    wire::{Rest, Wire},
};

/// Params and responses of `client.beta().agents()`.
///
/// - [`create`](crate::resources::beta::agents::Agents::create) takes [`AgentCreateParams`](crate::types::beta::agents::AgentCreateParams) and returns [`BetaManagedAgentsAgent`](crate::types::beta::agents::BetaManagedAgentsAgent).
/// - [`retrieve`](crate::resources::beta::agents::Agents::retrieve) takes [`AgentRetrieveParams`](crate::types::beta::agents::AgentRetrieveParams) and returns [`BetaManagedAgentsAgent`](crate::types::beta::agents::BetaManagedAgentsAgent).
/// - [`update`](crate::resources::beta::agents::Agents::update) takes [`AgentUpdateParams`](crate::types::beta::agents::AgentUpdateParams) and returns [`BetaManagedAgentsAgent`](crate::types::beta::agents::BetaManagedAgentsAgent).
/// - [`list`](crate::resources::beta::agents::Agents::list) takes [`AgentListParams`](crate::types::beta::agents::AgentListParams) and returns pages of [`BetaManagedAgentsAgent`](crate::types::beta::agents::BetaManagedAgentsAgent).
/// - [`archive`](crate::resources::beta::agents::Agents::archive) takes [`AgentArchiveParams`](crate::types::beta::agents::AgentArchiveParams) and returns [`BetaManagedAgentsAgent`](crate::types::beta::agents::BetaManagedAgentsAgent).
#[cfg(feature = "managed-agents")]
pub mod agents;
/// Params and responses of `anthropic::resources::beta::bedrock::Bedrock::new(client.clone())`.
#[doc(hidden)]
#[cfg(feature = "managed-agents")]
pub mod bedrock;
/// Params and responses of `client.beta().compliance()`.
#[cfg(feature = "admin")]
pub mod compliance;
/// Params and responses of `client.beta().deployment_runs()`.
///
/// - [`retrieve`](crate::resources::beta::deployment_runs::DeploymentRuns::retrieve) takes [`DeploymentRunRetrieveParams`](crate::types::beta::deployment_runs::DeploymentRunRetrieveParams) and returns [`BetaManagedAgentsDeploymentRun`](crate::types::beta::deployment_runs::BetaManagedAgentsDeploymentRun).
/// - [`list`](crate::resources::beta::deployment_runs::DeploymentRuns::list) takes [`DeploymentRunListParams`](crate::types::beta::deployment_runs::DeploymentRunListParams) and returns pages of [`BetaManagedAgentsDeploymentRun`](crate::types::beta::deployment_runs::BetaManagedAgentsDeploymentRun).
#[cfg(feature = "managed-agents")]
pub mod deployment_runs;
/// Params and responses of `client.beta().deployments()`.
///
/// - [`create`](crate::resources::beta::deployments::Deployments::create) takes [`DeploymentCreateParams`](crate::types::beta::deployments::DeploymentCreateParams) and returns [`BetaManagedAgentsDeployment`](crate::types::beta::deployments::BetaManagedAgentsDeployment).
/// - [`retrieve`](crate::resources::beta::deployments::Deployments::retrieve) takes [`DeploymentRetrieveParams`](crate::types::beta::deployments::DeploymentRetrieveParams) and returns [`BetaManagedAgentsDeployment`](crate::types::beta::deployments::BetaManagedAgentsDeployment).
/// - [`update`](crate::resources::beta::deployments::Deployments::update) takes [`DeploymentUpdateParams`](crate::types::beta::deployments::DeploymentUpdateParams) and returns [`BetaManagedAgentsDeployment`](crate::types::beta::deployments::BetaManagedAgentsDeployment).
/// - [`list`](crate::resources::beta::deployments::Deployments::list) takes [`DeploymentListParams`](crate::types::beta::deployments::DeploymentListParams) and returns pages of [`BetaManagedAgentsDeployment`](crate::types::beta::deployments::BetaManagedAgentsDeployment).
/// - [`archive`](crate::resources::beta::deployments::Deployments::archive) takes [`DeploymentArchiveParams`](crate::types::beta::deployments::DeploymentArchiveParams) and returns [`BetaManagedAgentsDeployment`](crate::types::beta::deployments::BetaManagedAgentsDeployment).
/// - [`pause`](crate::resources::beta::deployments::Deployments::pause) takes [`DeploymentPauseParams`](crate::types::beta::deployments::DeploymentPauseParams) and returns [`BetaManagedAgentsDeployment`](crate::types::beta::deployments::BetaManagedAgentsDeployment).
/// - [`run`](crate::resources::beta::deployments::Deployments::run) takes [`DeploymentRunParams`](crate::types::beta::deployments::DeploymentRunParams) and returns [`BetaManagedAgentsDeploymentRun`](crate::types::beta::deployment_runs::BetaManagedAgentsDeploymentRun).
/// - [`unpause`](crate::resources::beta::deployments::Deployments::unpause) takes [`DeploymentUnpauseParams`](crate::types::beta::deployments::DeploymentUnpauseParams) and returns [`BetaManagedAgentsDeployment`](crate::types::beta::deployments::BetaManagedAgentsDeployment).
#[cfg(feature = "managed-agents")]
pub mod deployments;
/// Params and responses of `client.beta().dreams()`.
///
/// - [`create`](crate::resources::beta::dreams::Dreams::create) takes [`DreamCreateParams`](crate::types::beta::dreams::DreamCreateParams) and returns [`BetaDream`](crate::types::beta::dreams::BetaDream).
/// - [`retrieve`](crate::resources::beta::dreams::Dreams::retrieve) takes [`DreamRetrieveParams`](crate::types::beta::dreams::DreamRetrieveParams) and returns [`BetaDream`](crate::types::beta::dreams::BetaDream).
/// - [`list`](crate::resources::beta::dreams::Dreams::list) takes [`DreamListParams`](crate::types::beta::dreams::DreamListParams) and returns pages of [`BetaDream`](crate::types::beta::dreams::BetaDream).
/// - [`archive`](crate::resources::beta::dreams::Dreams::archive) takes [`DreamArchiveParams`](crate::types::beta::dreams::DreamArchiveParams) and returns [`BetaDream`](crate::types::beta::dreams::BetaDream).
/// - [`cancel`](crate::resources::beta::dreams::Dreams::cancel) takes [`DreamCancelParams`](crate::types::beta::dreams::DreamCancelParams) and returns [`BetaDream`](crate::types::beta::dreams::BetaDream).
#[cfg(feature = "managed-agents")]
pub mod dreams;
/// Params and responses of `client.beta().environments()`.
///
/// - [`create`](crate::resources::beta::environments::Environments::create) takes [`EnvironmentCreateParams`](crate::types::beta::environments::EnvironmentCreateParams) and returns [`BetaEnvironment`](crate::types::beta::environments::BetaEnvironment).
/// - [`retrieve`](crate::resources::beta::environments::Environments::retrieve) takes [`EnvironmentRetrieveParams`](crate::types::beta::environments::EnvironmentRetrieveParams) and returns [`BetaEnvironment`](crate::types::beta::environments::BetaEnvironment).
/// - [`update`](crate::resources::beta::environments::Environments::update) takes [`EnvironmentUpdateParams`](crate::types::beta::environments::EnvironmentUpdateParams) and returns [`BetaEnvironment`](crate::types::beta::environments::BetaEnvironment).
/// - [`list`](crate::resources::beta::environments::Environments::list) takes [`EnvironmentListParams`](crate::types::beta::environments::EnvironmentListParams) and returns pages of [`BetaEnvironment`](crate::types::beta::environments::BetaEnvironment).
/// - [`delete`](crate::resources::beta::environments::Environments::delete) takes [`EnvironmentDeleteParams`](crate::types::beta::environments::EnvironmentDeleteParams) and returns [`BetaEnvironmentDeleteResponse`](crate::types::beta::environments::BetaEnvironmentDeleteResponse).
/// - [`archive`](crate::resources::beta::environments::Environments::archive) takes [`EnvironmentArchiveParams`](crate::types::beta::environments::EnvironmentArchiveParams) and returns [`BetaEnvironment`](crate::types::beta::environments::BetaEnvironment).
#[cfg(feature = "managed-agents")]
pub mod environments;
/// Params and responses of `client.beta().files()`.
///
/// - [`list`](crate::resources::beta::files::Files::list) takes [`FileListParams`](crate::types::beta::files::FileListParams) and returns pages of [`BetaFileMetadata`](crate::types::beta::files::BetaFileMetadata).
/// - [`delete`](crate::resources::beta::files::Files::delete) takes [`FileDeleteParams`](crate::types::beta::files::FileDeleteParams) and returns [`BetaDeletedFile`](crate::types::beta::files::BetaDeletedFile).
/// - [`download`](crate::resources::beta::files::Files::download) takes [`FileDownloadParams`](crate::types::beta::files::FileDownloadParams) and returns a [`ByteStream`](crate::streaming::ByteStream).
/// - [`retrieve_metadata`](crate::resources::beta::files::Files::retrieve_metadata) takes [`FileRetrieveMetadataParams`](crate::types::beta::files::FileRetrieveMetadataParams) and returns [`BetaFileMetadata`](crate::types::beta::files::BetaFileMetadata).
/// - [`upload`](crate::resources::beta::files::Files::upload) takes [`FileUploadParams`](crate::types::beta::files::FileUploadParams) and returns [`BetaFileMetadata`](crate::types::beta::files::BetaFileMetadata).
pub mod files;
/// Params and responses of `client.beta().memory_stores()`.
///
/// - [`create`](crate::resources::beta::memory_stores::MemoryStores::create) takes [`MemoryStoreCreateParams`](crate::types::beta::memory_stores::MemoryStoreCreateParams) and returns [`BetaManagedAgentsMemoryStore`](crate::types::beta::memory_stores::BetaManagedAgentsMemoryStore).
/// - [`retrieve`](crate::resources::beta::memory_stores::MemoryStores::retrieve) takes [`MemoryStoreRetrieveParams`](crate::types::beta::memory_stores::MemoryStoreRetrieveParams) and returns [`BetaManagedAgentsMemoryStore`](crate::types::beta::memory_stores::BetaManagedAgentsMemoryStore).
/// - [`update`](crate::resources::beta::memory_stores::MemoryStores::update) takes [`MemoryStoreUpdateParams`](crate::types::beta::memory_stores::MemoryStoreUpdateParams) and returns [`BetaManagedAgentsMemoryStore`](crate::types::beta::memory_stores::BetaManagedAgentsMemoryStore).
/// - [`list`](crate::resources::beta::memory_stores::MemoryStores::list) takes [`MemoryStoreListParams`](crate::types::beta::memory_stores::MemoryStoreListParams) and returns pages of [`BetaManagedAgentsMemoryStore`](crate::types::beta::memory_stores::BetaManagedAgentsMemoryStore).
/// - [`delete`](crate::resources::beta::memory_stores::MemoryStores::delete) takes [`MemoryStoreDeleteParams`](crate::types::beta::memory_stores::MemoryStoreDeleteParams) and returns [`BetaManagedAgentsDeletedMemoryStore`](crate::types::beta::memory_stores::BetaManagedAgentsDeletedMemoryStore).
/// - [`archive`](crate::resources::beta::memory_stores::MemoryStores::archive) takes [`MemoryStoreArchiveParams`](crate::types::beta::memory_stores::MemoryStoreArchiveParams) and returns [`BetaManagedAgentsMemoryStore`](crate::types::beta::memory_stores::BetaManagedAgentsMemoryStore).
#[cfg(feature = "managed-agents")]
pub mod memory_stores;
/// Params and responses of `client.beta().messages()`.
///
/// - [`create`](crate::resources::beta::messages::Messages::create) takes [`MessageCreateParams`](crate::types::beta::messages::MessageCreateParams) and returns [`BetaMessage`](crate::types::beta::messages::BetaMessage).
/// - [`create_stream`](crate::resources::beta::messages::Messages::create_stream) takes [`MessageCreateParams`](crate::types::beta::messages::MessageCreateParams) and returns a stream of [`BetaMessageStreamEvent`](crate::types::beta::messages::BetaMessageStreamEvent).
/// - [`count_tokens`](crate::resources::beta::messages::Messages::count_tokens) takes [`MessageCountTokensParams`](crate::types::beta::messages::MessageCountTokensParams) and returns [`BetaMessageTokensCount`](crate::types::beta::messages::BetaMessageTokensCount).
pub mod messages;
/// Params and responses of `client.beta().models()`.
///
/// - [`retrieve`](crate::resources::beta::models::Models::retrieve) takes [`ModelRetrieveParams`](crate::types::beta::models::ModelRetrieveParams) and returns [`BetaModelInfo`](crate::types::beta::models::BetaModelInfo).
/// - [`list`](crate::resources::beta::models::Models::list) takes [`ModelListParams`](crate::types::beta::models::ModelListParams) and returns pages of [`BetaModelInfo`](crate::types::beta::models::BetaModelInfo).
pub mod models;
/// Params and responses of `client.beta().organization()`.
///
/// - [`retrieve`](crate::resources::beta::organization::Organization::retrieve) takes [`OrganizationRetrieveParams`](crate::types::beta::organization::OrganizationRetrieveParams) and returns [`BetaOrganization`](crate::types::beta::organization::BetaOrganization).
#[cfg(feature = "admin")]
pub mod organization;
/// Params and responses of `client.beta().sessions()`.
///
/// - [`create`](crate::resources::beta::sessions::Sessions::create) takes [`SessionCreateParams`](crate::types::beta::sessions::SessionCreateParams) and returns [`BetaManagedAgentsSession`](crate::types::beta::sessions::BetaManagedAgentsSession).
/// - [`retrieve`](crate::resources::beta::sessions::Sessions::retrieve) takes [`SessionRetrieveParams`](crate::types::beta::sessions::SessionRetrieveParams) and returns [`BetaManagedAgentsSession`](crate::types::beta::sessions::BetaManagedAgentsSession).
/// - [`update`](crate::resources::beta::sessions::Sessions::update) takes [`SessionUpdateParams`](crate::types::beta::sessions::SessionUpdateParams) and returns [`BetaManagedAgentsSession`](crate::types::beta::sessions::BetaManagedAgentsSession).
/// - [`list`](crate::resources::beta::sessions::Sessions::list) takes [`SessionListParams`](crate::types::beta::sessions::SessionListParams) and returns pages of [`BetaManagedAgentsSession`](crate::types::beta::sessions::BetaManagedAgentsSession).
/// - [`delete`](crate::resources::beta::sessions::Sessions::delete) takes [`SessionDeleteParams`](crate::types::beta::sessions::SessionDeleteParams) and returns [`BetaManagedAgentsDeletedSession`](crate::types::beta::sessions::BetaManagedAgentsDeletedSession).
/// - [`archive`](crate::resources::beta::sessions::Sessions::archive) takes [`SessionArchiveParams`](crate::types::beta::sessions::SessionArchiveParams) and returns [`BetaManagedAgentsSession`](crate::types::beta::sessions::BetaManagedAgentsSession).
#[cfg(feature = "managed-agents")]
pub mod sessions;
/// Params and responses of `client.beta().skills()`.
///
/// - [`create`](crate::resources::beta::skills::Skills::create) takes [`SkillCreateParams`](crate::types::beta::skills::SkillCreateParams) and returns [`BetaSkill`](crate::types::beta::skills::BetaSkill).
/// - [`retrieve`](crate::resources::beta::skills::Skills::retrieve) takes [`SkillRetrieveParams`](crate::types::beta::skills::SkillRetrieveParams) and returns [`BetaSkill`](crate::types::beta::skills::BetaSkill).
/// - [`list`](crate::resources::beta::skills::Skills::list) takes [`SkillListParams`](crate::types::beta::skills::SkillListParams) and returns pages of [`BetaSkill`](crate::types::beta::skills::BetaSkill).
/// - [`delete`](crate::resources::beta::skills::Skills::delete) takes [`SkillDeleteParams`](crate::types::beta::skills::SkillDeleteParams) and returns [`BetaDeletedSkill`](crate::types::beta::skills::BetaDeletedSkill).
pub mod skills;
/// Params and responses of `client.beta().tunnels()`.
///
/// - [`create`](crate::resources::beta::tunnels::Tunnels::create) takes [`TunnelCreateParams`](crate::types::beta::tunnels::TunnelCreateParams) and returns [`BetaTunnel`](crate::types::beta::tunnels::BetaTunnel).
/// - [`retrieve`](crate::resources::beta::tunnels::Tunnels::retrieve) takes [`TunnelRetrieveParams`](crate::types::beta::tunnels::TunnelRetrieveParams) and returns [`BetaTunnel`](crate::types::beta::tunnels::BetaTunnel).
/// - [`list`](crate::resources::beta::tunnels::Tunnels::list) takes [`TunnelListParams`](crate::types::beta::tunnels::TunnelListParams) and returns pages of [`BetaTunnel`](crate::types::beta::tunnels::BetaTunnel).
/// - [`archive`](crate::resources::beta::tunnels::Tunnels::archive) takes [`TunnelArchiveParams`](crate::types::beta::tunnels::TunnelArchiveParams) and returns [`BetaTunnel`](crate::types::beta::tunnels::BetaTunnel).
/// - [`reveal_token`](crate::resources::beta::tunnels::Tunnels::reveal_token) takes [`TunnelRevealTokenParams`](crate::types::beta::tunnels::TunnelRevealTokenParams) and returns [`BetaTunnelToken`](crate::types::beta::tunnels::BetaTunnelToken).
/// - [`rotate_token`](crate::resources::beta::tunnels::Tunnels::rotate_token) takes [`TunnelRotateTokenParams`](crate::types::beta::tunnels::TunnelRotateTokenParams) and returns [`BetaTunnelToken`](crate::types::beta::tunnels::BetaTunnelToken).
#[cfg(feature = "managed-agents")]
pub mod tunnels;
/// Params and responses of `client.beta().user_profiles()`.
///
/// - [`create`](crate::resources::beta::user_profiles::UserProfiles::create) takes [`UserProfileCreateParams`](crate::types::beta::user_profiles::UserProfileCreateParams) and returns [`BetaUserProfile`](crate::types::beta::user_profiles::BetaUserProfile).
/// - [`retrieve`](crate::resources::beta::user_profiles::UserProfiles::retrieve) takes [`UserProfileRetrieveParams`](crate::types::beta::user_profiles::UserProfileRetrieveParams) and returns [`BetaUserProfile`](crate::types::beta::user_profiles::BetaUserProfile).
/// - [`update`](crate::resources::beta::user_profiles::UserProfiles::update) takes [`UserProfileUpdateParams`](crate::types::beta::user_profiles::UserProfileUpdateParams) and returns [`BetaUserProfile`](crate::types::beta::user_profiles::BetaUserProfile).
/// - [`list`](crate::resources::beta::user_profiles::UserProfiles::list) takes [`UserProfileListParams`](crate::types::beta::user_profiles::UserProfileListParams) and returns pages of [`BetaUserProfile`](crate::types::beta::user_profiles::BetaUserProfile).
/// - [`delete`](crate::resources::beta::user_profiles::UserProfiles::delete) takes [`UserProfileDeleteParams`](crate::types::beta::user_profiles::UserProfileDeleteParams) and returns [`BetaDeletedUserProfile`](crate::types::beta::user_profiles::BetaDeletedUserProfile).
/// - [`create_enrollment_url`](crate::resources::beta::user_profiles::UserProfiles::create_enrollment_url) takes [`UserProfileCreateEnrollmentUrlParams`](crate::types::beta::user_profiles::UserProfileCreateEnrollmentUrlParams) and returns [`BetaUserProfileEnrollmentUrl`](crate::types::beta::user_profiles::BetaUserProfileEnrollmentUrl).
pub mod user_profiles;
/// Params and responses of `client.beta().vaults()`.
///
/// - [`create`](crate::resources::beta::vaults::Vaults::create) takes [`VaultCreateParams`](crate::types::beta::vaults::VaultCreateParams) and returns [`BetaManagedAgentsVault`](crate::types::beta::vaults::BetaManagedAgentsVault).
/// - [`retrieve`](crate::resources::beta::vaults::Vaults::retrieve) takes [`VaultRetrieveParams`](crate::types::beta::vaults::VaultRetrieveParams) and returns [`BetaManagedAgentsVault`](crate::types::beta::vaults::BetaManagedAgentsVault).
/// - [`update`](crate::resources::beta::vaults::Vaults::update) takes [`VaultUpdateParams`](crate::types::beta::vaults::VaultUpdateParams) and returns [`BetaManagedAgentsVault`](crate::types::beta::vaults::BetaManagedAgentsVault).
/// - [`list`](crate::resources::beta::vaults::Vaults::list) takes [`VaultListParams`](crate::types::beta::vaults::VaultListParams) and returns pages of [`BetaManagedAgentsVault`](crate::types::beta::vaults::BetaManagedAgentsVault).
/// - [`delete`](crate::resources::beta::vaults::Vaults::delete) takes [`VaultDeleteParams`](crate::types::beta::vaults::VaultDeleteParams) and returns [`BetaManagedAgentsDeletedVault`](crate::types::beta::vaults::BetaManagedAgentsDeletedVault).
/// - [`archive`](crate::resources::beta::vaults::Vaults::archive) takes [`VaultArchiveParams`](crate::types::beta::vaults::VaultArchiveParams) and returns [`BetaManagedAgentsVault`](crate::types::beta::vaults::BetaManagedAgentsVault).
#[cfg(feature = "managed-agents")]
pub mod vaults;
/// Params and responses of `client.beta().webhooks()`.
pub mod webhooks;

/// Beta names you can send in the `anthropic-beta` header.
///
/// See [Beta headers](https://platform.claude.com/docs/en/api/beta-headers) for how to send them and
/// where to find the name a feature needs.
///
/// Any string converts into this type, so you can send values that are newer than this version of the SDK.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum AnthropicBeta {
    /// Wire value: `computer-use-2024-10-22`.
    ComputerUse2024_10_22,
    /// Wire value: `computer-use-2025-01-24`.
    ComputerUse2025_01_24,
    /// Wire value: `output-128k-2025-02-19`.
    Output128k2025_02_19,
    /// Wire value: `mcp-client-2025-04-04`.
    McpClient2025_04_04,
    /// Wire value: `mcp-client-2025-11-20`.
    McpClient2025_11_20,
    /// Wire value: `dev-full-thinking-2025-05-14`.
    DevFullThinking2025_05_14,
    /// Wire value: `interleaved-thinking-2025-05-14`.
    InterleavedThinking2025_05_14,
    /// Wire value: `code-execution-2025-05-22`.
    CodeExecution2025_05_22,
    /// Wire value: `context-1m-2025-08-07`.
    Context1m2025_08_07,
    /// Wire value: `context-management-2025-06-27`.
    ContextManagement2025_06_27,
    /// Wire value: `model-context-window-exceeded-2025-08-26`.
    ModelContextWindowExceeded2025_08_26,
    /// Wire value: `fast-mode-2026-02-01`.
    FastMode2026_02_01,
    /// Wire value: `output-300k-2026-03-24`.
    Output300k2026_03_24,
    /// Wire value: `user-profiles-2026-03-24`.
    UserProfiles2026_03_24,
    /// Wire value: `user-profiles-2026-08-18`.
    UserProfiles2026_08_18,
    /// Wire value: `user-profiles-2026-09-04`.
    UserProfiles2026_09_04,
    /// Wire value: `advisor-tool-2026-03-01`.
    AdvisorTool2026_03_01,
    /// Wire value: `managed-agents-2026-04-01`.
    ManagedAgents2026_04_01,
    /// Wire value: `dreaming-2026-04-21`.
    Dreaming2026_04_21,
    /// Wire value: `thinking-token-count-2026-05-13`.
    ThinkingTokenCount2026_05_13,
    /// Wire value: `server-side-fallback-2026-06-01`.
    ServerSideFallback2026_06_01,
    /// Wire value: `server-side-fallback-2026-07-01`.
    ServerSideFallback2026_07_01,
    /// Wire value: `fallback-credit-2026-06-01`.
    FallbackCredit2026_06_01,
    /// Wire value: `fallback-credit-2026-07-01`.
    FallbackCredit2026_07_01,
    /// Wire value: `agent-memory-2026-07-22`.
    AgentMemory2026_07_22,
    /// Wire value: `mid-conversation-tool-changes-2026-07-01`.
    MidConversationToolChanges2026_07_01,
    /// Wire value: `compact-2026-01-12`.
    Compact2026_01_12,
    /// Wire value: `computer-use-2025-11-24`.
    ComputerUse2025_11_24,
    /// Wire value: `mcp-tunnels-2026-06-22`.
    McpTunnels2026_06_22,
    /// Wire value: `structured-outputs-2025-11-13`.
    StructuredOutputs2025_11_13,
    /// Wire value: `task-budgets-2026-03-13`.
    TaskBudgets2026_03_13,
    /// Wire value: `thinking-display-updates-2026-08-18`.
    ThinkingDisplayUpdates2026_08_18,
    /// Wire value: `mid-conversation-output-config-2026-07-01`.
    MidConversationOutputConfig2026_07_01,
    /// Wire value: `thinking-binding-controls-2026-08-01`.
    ThinkingBindingControls2026_08_01,
    /// Wire value: `mid-conversation-system-clear-at-2026-08-21`.
    MidConversationSystemClearAt2026_08_21,
    /// Wire value: `compact-2026-09-04`.
    Compact2026_09_04,
    /// Wire value: `inline-tools-2026-09-15`.
    InlineTools2026_09_15,
    /// Wire value: `mcp-client-2026-09-15`.
    McpClient2026_09_15,
    /// Wire value: `ce-plugins-2026-09-01`.
    CePlugins2026_09_01,
    /// Wire value: `spend-limit-reads-2026-09-26`.
    SpendLimitReads2026_09_26,
    /// Wire value: `telemetry-destinations-2026-08-11`.
    TelemetryDestinations2026_08_11,
    /// Wire value: `webhooks-2026-10-07`.
    Webhooks2026_10_07,
    /// Wire value: `admin-user-sign-out-2026-10-08`.
    AdminUserSignOut2026_10_08,
    /// Wire value: `message-threads-2026-08-12`.
    MessageThreads2026_08_12,
    /// Wire value: `analytics-usage-cost-2026-08-24`.
    AnalyticsUsageCost2026_08_24,
    /// Wire value: `experimental-claude-tag-2026-10-21`.
    ExperimentalClaudeTag2026_10_21,
    /// Wire value: `message-batches-2024-09-24`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    MessageBatches2024_09_24,
    /// Wire value: `prompt-caching-2024-07-31`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    PromptCaching2024_07_31,
    /// Wire value: `pdfs-2024-09-25`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    Pdfs2024_09_25,
    /// Wire value: `token-counting-2024-11-01`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    TokenCounting2024_11_01,
    /// Wire value: `token-efficient-tools-2025-02-19`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    TokenEfficientTools2025_02_19,
    /// Wire value: `files-api-2025-04-14`.
    #[deprecated(
        note = "Sending this value selects the beta response shapes. Removing it moves you to the current shapes, so follow the migration steps: <https://platform.claude.com/docs/en/build-with-claude/files#migrate-from-files-api-2025-04-14>"
    )]
    FilesApi2025_04_14,
    /// Wire value: `extended-cache-ttl-2025-04-11`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    ExtendedCacheTtl2025_04_11,
    /// Wire value: `skills-2025-10-02`.
    #[deprecated(
        note = "Sending this value selects the beta response shapes. Removing it moves you to the current shapes, so follow the migration steps: <https://platform.claude.com/docs/en/build-with-claude/skills-guide#migrate-from-skills-2025-10-02>"
    )]
    Skills2025_10_02,
    /// Wire value: `cache-diagnosis-2026-04-07`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    CacheDiagnosis2026_04_07,
    /// Wire value: `ce-user-management-2026-07-13`.
    #[deprecated(note = "This value is no longer needed. Remove it from your requests.")]
    CeUserManagement2026_07_13,
    /// Wire value: `admin-ip-allowlist-2026-10-22`.
    AdminIpAllowlist2026_10_22,
    /// Wire value: `ce-claude-code-managed-settings-2026-10-06`.
    CeClaudeCodeManagedSettings2026_10_06,
    /// Wire value: `ce-connectors-2026-09-16`.
    CeConnectors2026_09_16,
    /// Wire value: `ce-project-tags-2026-10-09`.
    CeProjectTags2026_10_09,
    /// Wire value: `efs-2026-10-01`.
    Efs2026_10_01,
    /// Wire value: `google-managed-data-controls-2026-09-01`.
    GoogleManagedDataControls2026_09_01,
    /// Wire value: `platform-efs-attestation-2026-11-05`.
    PlatformEfsAttestation2026_11_05,
    /// Wire value: `user-profiles-billing-2026-10-01`.
    UserProfilesBilling2026_10_01,
    /// A value that this type does not list. Make one with `from`. In a `match`, use `_`
    /// instead of `Other`, because a later version may add a variant for the value.
    Other(OtherValue),
}

impl AnthropicBeta {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ComputerUse2024_10_22 => "computer-use-2024-10-22",
            Self::ComputerUse2025_01_24 => "computer-use-2025-01-24",
            Self::Output128k2025_02_19 => "output-128k-2025-02-19",
            Self::McpClient2025_04_04 => "mcp-client-2025-04-04",
            Self::McpClient2025_11_20 => "mcp-client-2025-11-20",
            Self::DevFullThinking2025_05_14 => "dev-full-thinking-2025-05-14",
            Self::InterleavedThinking2025_05_14 => "interleaved-thinking-2025-05-14",
            Self::CodeExecution2025_05_22 => "code-execution-2025-05-22",
            Self::Context1m2025_08_07 => "context-1m-2025-08-07",
            Self::ContextManagement2025_06_27 => "context-management-2025-06-27",
            Self::ModelContextWindowExceeded2025_08_26 => {
                "model-context-window-exceeded-2025-08-26"
            }
            Self::FastMode2026_02_01 => "fast-mode-2026-02-01",
            Self::Output300k2026_03_24 => "output-300k-2026-03-24",
            Self::UserProfiles2026_03_24 => "user-profiles-2026-03-24",
            Self::UserProfiles2026_08_18 => "user-profiles-2026-08-18",
            Self::UserProfiles2026_09_04 => "user-profiles-2026-09-04",
            Self::AdvisorTool2026_03_01 => "advisor-tool-2026-03-01",
            Self::ManagedAgents2026_04_01 => "managed-agents-2026-04-01",
            Self::Dreaming2026_04_21 => "dreaming-2026-04-21",
            Self::ThinkingTokenCount2026_05_13 => "thinking-token-count-2026-05-13",
            Self::ServerSideFallback2026_06_01 => "server-side-fallback-2026-06-01",
            Self::ServerSideFallback2026_07_01 => "server-side-fallback-2026-07-01",
            Self::FallbackCredit2026_06_01 => "fallback-credit-2026-06-01",
            Self::FallbackCredit2026_07_01 => "fallback-credit-2026-07-01",
            Self::AgentMemory2026_07_22 => "agent-memory-2026-07-22",
            Self::MidConversationToolChanges2026_07_01 => {
                "mid-conversation-tool-changes-2026-07-01"
            }
            Self::Compact2026_01_12 => "compact-2026-01-12",
            Self::ComputerUse2025_11_24 => "computer-use-2025-11-24",
            Self::McpTunnels2026_06_22 => "mcp-tunnels-2026-06-22",
            Self::StructuredOutputs2025_11_13 => "structured-outputs-2025-11-13",
            Self::TaskBudgets2026_03_13 => "task-budgets-2026-03-13",
            Self::ThinkingDisplayUpdates2026_08_18 => "thinking-display-updates-2026-08-18",
            Self::MidConversationOutputConfig2026_07_01 => {
                "mid-conversation-output-config-2026-07-01"
            }
            Self::ThinkingBindingControls2026_08_01 => "thinking-binding-controls-2026-08-01",
            Self::MidConversationSystemClearAt2026_08_21 => {
                "mid-conversation-system-clear-at-2026-08-21"
            }
            Self::Compact2026_09_04 => "compact-2026-09-04",
            Self::InlineTools2026_09_15 => "inline-tools-2026-09-15",
            Self::McpClient2026_09_15 => "mcp-client-2026-09-15",
            Self::CePlugins2026_09_01 => "ce-plugins-2026-09-01",
            Self::SpendLimitReads2026_09_26 => "spend-limit-reads-2026-09-26",
            Self::TelemetryDestinations2026_08_11 => "telemetry-destinations-2026-08-11",
            Self::Webhooks2026_10_07 => "webhooks-2026-10-07",
            Self::AdminUserSignOut2026_10_08 => "admin-user-sign-out-2026-10-08",
            Self::MessageThreads2026_08_12 => "message-threads-2026-08-12",
            Self::AnalyticsUsageCost2026_08_24 => "analytics-usage-cost-2026-08-24",
            Self::ExperimentalClaudeTag2026_10_21 => "experimental-claude-tag-2026-10-21",
            Self::MessageBatches2024_09_24 => "message-batches-2024-09-24",
            Self::PromptCaching2024_07_31 => "prompt-caching-2024-07-31",
            Self::Pdfs2024_09_25 => "pdfs-2024-09-25",
            Self::TokenCounting2024_11_01 => "token-counting-2024-11-01",
            Self::TokenEfficientTools2025_02_19 => "token-efficient-tools-2025-02-19",
            Self::FilesApi2025_04_14 => "files-api-2025-04-14",
            Self::ExtendedCacheTtl2025_04_11 => "extended-cache-ttl-2025-04-11",
            Self::Skills2025_10_02 => "skills-2025-10-02",
            Self::CacheDiagnosis2026_04_07 => "cache-diagnosis-2026-04-07",
            Self::CeUserManagement2026_07_13 => "ce-user-management-2026-07-13",
            Self::AdminIpAllowlist2026_10_22 => "admin-ip-allowlist-2026-10-22",
            Self::CeClaudeCodeManagedSettings2026_10_06 => {
                "ce-claude-code-managed-settings-2026-10-06"
            }
            Self::CeConnectors2026_09_16 => "ce-connectors-2026-09-16",
            Self::CeProjectTags2026_10_09 => "ce-project-tags-2026-10-09",
            Self::Efs2026_10_01 => "efs-2026-10-01",
            Self::GoogleManagedDataControls2026_09_01 => "google-managed-data-controls-2026-09-01",
            Self::PlatformEfsAttestation2026_11_05 => "platform-efs-attestation-2026-11-05",
            Self::UserProfilesBilling2026_10_01 => "user-profiles-billing-2026-10-01",
            Self::Other(value) => value.0.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "computer-use-2024-10-22",
            "computer-use-2025-01-24",
            "output-128k-2025-02-19",
            "mcp-client-2025-04-04",
            "mcp-client-2025-11-20",
            "dev-full-thinking-2025-05-14",
            "interleaved-thinking-2025-05-14",
            "code-execution-2025-05-22",
            "context-1m-2025-08-07",
            "context-management-2025-06-27",
            "model-context-window-exceeded-2025-08-26",
            "fast-mode-2026-02-01",
            "output-300k-2026-03-24",
            "user-profiles-2026-03-24",
            "user-profiles-2026-08-18",
            "user-profiles-2026-09-04",
            "advisor-tool-2026-03-01",
            "managed-agents-2026-04-01",
            "dreaming-2026-04-21",
            "thinking-token-count-2026-05-13",
            "server-side-fallback-2026-06-01",
            "server-side-fallback-2026-07-01",
            "fallback-credit-2026-06-01",
            "fallback-credit-2026-07-01",
            "agent-memory-2026-07-22",
            "mid-conversation-tool-changes-2026-07-01",
            "compact-2026-01-12",
            "computer-use-2025-11-24",
            "mcp-tunnels-2026-06-22",
            "structured-outputs-2025-11-13",
            "task-budgets-2026-03-13",
            "thinking-display-updates-2026-08-18",
            "mid-conversation-output-config-2026-07-01",
            "thinking-binding-controls-2026-08-01",
            "mid-conversation-system-clear-at-2026-08-21",
            "compact-2026-09-04",
            "inline-tools-2026-09-15",
            "mcp-client-2026-09-15",
            "ce-plugins-2026-09-01",
            "spend-limit-reads-2026-09-26",
            "telemetry-destinations-2026-08-11",
            "webhooks-2026-10-07",
            "admin-user-sign-out-2026-10-08",
            "message-threads-2026-08-12",
            "analytics-usage-cost-2026-08-24",
            "experimental-claude-tag-2026-10-21",
            "message-batches-2024-09-24",
            "prompt-caching-2024-07-31",
            "pdfs-2024-09-25",
            "token-counting-2024-11-01",
            "token-efficient-tools-2025-02-19",
            "files-api-2025-04-14",
            "extended-cache-ttl-2025-04-11",
            "skills-2025-10-02",
            "cache-diagnosis-2026-04-07",
            "ce-user-management-2026-07-13",
            "admin-ip-allowlist-2026-10-22",
            "ce-claude-code-managed-settings-2026-10-06",
            "ce-connectors-2026-09-16",
            "ce-project-tags-2026-10-09",
            "efs-2026-10-01",
            "google-managed-data-controls-2026-09-01",
            "platform-efs-attestation-2026-11-05",
            "user-profiles-billing-2026-10-01",
        ]
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "computer-use-2024-10-22" => Some(Self::ComputerUse2024_10_22),
            "computer-use-2025-01-24" => Some(Self::ComputerUse2025_01_24),
            "output-128k-2025-02-19" => Some(Self::Output128k2025_02_19),
            "mcp-client-2025-04-04" => Some(Self::McpClient2025_04_04),
            "mcp-client-2025-11-20" => Some(Self::McpClient2025_11_20),
            "dev-full-thinking-2025-05-14" => Some(Self::DevFullThinking2025_05_14),
            "interleaved-thinking-2025-05-14" => Some(Self::InterleavedThinking2025_05_14),
            "code-execution-2025-05-22" => Some(Self::CodeExecution2025_05_22),
            "context-1m-2025-08-07" => Some(Self::Context1m2025_08_07),
            "context-management-2025-06-27" => Some(Self::ContextManagement2025_06_27),
            "model-context-window-exceeded-2025-08-26" => {
                Some(Self::ModelContextWindowExceeded2025_08_26)
            }
            "fast-mode-2026-02-01" => Some(Self::FastMode2026_02_01),
            "output-300k-2026-03-24" => Some(Self::Output300k2026_03_24),
            "user-profiles-2026-03-24" => Some(Self::UserProfiles2026_03_24),
            "user-profiles-2026-08-18" => Some(Self::UserProfiles2026_08_18),
            "user-profiles-2026-09-04" => Some(Self::UserProfiles2026_09_04),
            "advisor-tool-2026-03-01" => Some(Self::AdvisorTool2026_03_01),
            "managed-agents-2026-04-01" => Some(Self::ManagedAgents2026_04_01),
            "dreaming-2026-04-21" => Some(Self::Dreaming2026_04_21),
            "thinking-token-count-2026-05-13" => Some(Self::ThinkingTokenCount2026_05_13),
            "server-side-fallback-2026-06-01" => Some(Self::ServerSideFallback2026_06_01),
            "server-side-fallback-2026-07-01" => Some(Self::ServerSideFallback2026_07_01),
            "fallback-credit-2026-06-01" => Some(Self::FallbackCredit2026_06_01),
            "fallback-credit-2026-07-01" => Some(Self::FallbackCredit2026_07_01),
            "agent-memory-2026-07-22" => Some(Self::AgentMemory2026_07_22),
            "mid-conversation-tool-changes-2026-07-01" => {
                Some(Self::MidConversationToolChanges2026_07_01)
            }
            "compact-2026-01-12" => Some(Self::Compact2026_01_12),
            "computer-use-2025-11-24" => Some(Self::ComputerUse2025_11_24),
            "mcp-tunnels-2026-06-22" => Some(Self::McpTunnels2026_06_22),
            "structured-outputs-2025-11-13" => Some(Self::StructuredOutputs2025_11_13),
            "task-budgets-2026-03-13" => Some(Self::TaskBudgets2026_03_13),
            "thinking-display-updates-2026-08-18" => Some(Self::ThinkingDisplayUpdates2026_08_18),
            "mid-conversation-output-config-2026-07-01" => {
                Some(Self::MidConversationOutputConfig2026_07_01)
            }
            "thinking-binding-controls-2026-08-01" => Some(Self::ThinkingBindingControls2026_08_01),
            "mid-conversation-system-clear-at-2026-08-21" => {
                Some(Self::MidConversationSystemClearAt2026_08_21)
            }
            "compact-2026-09-04" => Some(Self::Compact2026_09_04),
            "inline-tools-2026-09-15" => Some(Self::InlineTools2026_09_15),
            "mcp-client-2026-09-15" => Some(Self::McpClient2026_09_15),
            "ce-plugins-2026-09-01" => Some(Self::CePlugins2026_09_01),
            "spend-limit-reads-2026-09-26" => Some(Self::SpendLimitReads2026_09_26),
            "telemetry-destinations-2026-08-11" => Some(Self::TelemetryDestinations2026_08_11),
            "webhooks-2026-10-07" => Some(Self::Webhooks2026_10_07),
            "admin-user-sign-out-2026-10-08" => Some(Self::AdminUserSignOut2026_10_08),
            "message-threads-2026-08-12" => Some(Self::MessageThreads2026_08_12),
            "analytics-usage-cost-2026-08-24" => Some(Self::AnalyticsUsageCost2026_08_24),
            "experimental-claude-tag-2026-10-21" => Some(Self::ExperimentalClaudeTag2026_10_21),
            "message-batches-2024-09-24" => Some(Self::MessageBatches2024_09_24),
            "prompt-caching-2024-07-31" => Some(Self::PromptCaching2024_07_31),
            "pdfs-2024-09-25" => Some(Self::Pdfs2024_09_25),
            "token-counting-2024-11-01" => Some(Self::TokenCounting2024_11_01),
            "token-efficient-tools-2025-02-19" => Some(Self::TokenEfficientTools2025_02_19),
            "files-api-2025-04-14" => Some(Self::FilesApi2025_04_14),
            "extended-cache-ttl-2025-04-11" => Some(Self::ExtendedCacheTtl2025_04_11),
            "skills-2025-10-02" => Some(Self::Skills2025_10_02),
            "cache-diagnosis-2026-04-07" => Some(Self::CacheDiagnosis2026_04_07),
            "ce-user-management-2026-07-13" => Some(Self::CeUserManagement2026_07_13),
            "admin-ip-allowlist-2026-10-22" => Some(Self::AdminIpAllowlist2026_10_22),
            "ce-claude-code-managed-settings-2026-10-06" => {
                Some(Self::CeClaudeCodeManagedSettings2026_10_06)
            }
            "ce-connectors-2026-09-16" => Some(Self::CeConnectors2026_09_16),
            "ce-project-tags-2026-10-09" => Some(Self::CeProjectTags2026_10_09),
            "efs-2026-10-01" => Some(Self::Efs2026_10_01),
            "google-managed-data-controls-2026-09-01" => {
                Some(Self::GoogleManagedDataControls2026_09_01)
            }
            "platform-efs-attestation-2026-11-05" => Some(Self::PlatformEfsAttestation2026_11_05),
            "user-profiles-billing-2026-10-01" => Some(Self::UserProfilesBilling2026_10_01),
            _ => None,
        }
    }
}

impl From<&str> for AnthropicBeta {
    #[inline]
    fn from(text: &str) -> Self {
        Self::known(text)
            .unwrap_or_else(|| Self::Other(OtherValue(UnknownValue::new(text.to_owned()))))
    }
}

impl From<String> for AnthropicBeta {
    #[inline]
    fn from(text: String) -> Self {
        Self::known(&text).unwrap_or_else(|| Self::Other(OtherValue(UnknownValue::new(text))))
    }
}

impl From<&String> for AnthropicBeta {
    #[inline]
    fn from(text: &String) -> Self {
        text.as_str().into()
    }
}

impl From<&Self> for AnthropicBeta {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for AnthropicBeta {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for AnthropicBeta {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaErrorObject::Api`], [`BetaDreamingErrorObject::Api`], and [`BetaManagedAgentsErrorObject::Api`] variants.
///
/// On the wire: a JSON object with `"type": "api_error"`.
///
/// [`BetaErrorObject::Api`]: variant@crate::types::beta::BetaErrorObject::Api
/// [`BetaManagedAgentsErrorObject::Api`]: variant@crate::types::beta::memory_stores::memories::BetaManagedAgentsErrorObject::Api
/// [`BetaDreamingErrorObject::Api`]: variant@crate::types::beta::dreams::BetaDreamingErrorObject::Api
#[derive(Clone, Object)]
#[wire(reply, tag = "api_error")]
#[non_exhaustive]
pub struct BetaApiErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Internal server error\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaErrorObject::Authentication`], [`BetaDreamingErrorObject::Authentication`], and
/// [`BetaManagedAgentsErrorObject::Authentication`] variants.
///
/// On the wire: a JSON object with `"type": "authentication_error"`.
///
/// [`BetaErrorObject::Authentication`]: variant@crate::types::beta::BetaErrorObject::Authentication
/// [`BetaManagedAgentsErrorObject::Authentication`]: variant@crate::types::beta::memory_stores::memories::BetaManagedAgentsErrorObject::Authentication
/// [`BetaDreamingErrorObject::Authentication`]: variant@crate::types::beta::dreams::BetaDreamingErrorObject::Authentication
#[derive(Clone, Object)]
#[wire(reply, tag = "authentication_error")]
#[non_exhaustive]
pub struct BetaAuthenticationErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Authentication error\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaErrorObject::Billing`], [`BetaDreamingErrorObject::Billing`], and [`BetaManagedAgentsErrorObject::Billing`] variants.
///
/// On the wire: a JSON object with `"type": "billing_error"`.
///
/// [`BetaErrorObject::Billing`]: variant@crate::types::beta::BetaErrorObject::Billing
/// [`BetaManagedAgentsErrorObject::Billing`]: variant@crate::types::beta::memory_stores::memories::BetaManagedAgentsErrorObject::Billing
/// [`BetaDreamingErrorObject::Billing`]: variant@crate::types::beta::dreams::BetaDreamingErrorObject::Billing
#[derive(Clone, Object)]
#[wire(reply, tag = "billing_error")]
#[non_exhaustive]
pub struct BetaBillingErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Billing error\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaMonetaryAmount::currency`] field.
///
/// [`BetaMonetaryAmount::currency`]: field@crate::types::beta::BetaMonetaryAmount::currency
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaCurrency {
    /// Wire value: `USD`.
    Usd,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaCurrency {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Usd => "USD",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["USD"]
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
            "USD" => Some(Self::Usd),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaCurrency {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaCurrency {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaCurrency {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaCurrency {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaCurrency {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaCurrency {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The type of the [`BetaErrorResponse::error`] field.
///
/// [`BetaErrorResponse::error`]: field@crate::types::beta::BetaErrorResponse::error
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaErrorObject {
    /// `"type": "invalid_request_error"`
    #[doc(alias = "invalid_request_error")]
    #[wire("invalid_request_error")]
    InvalidRequest(BetaInvalidRequestErrorObject),
    /// `"type": "authentication_error"`
    #[doc(alias = "authentication_error")]
    #[wire("authentication_error")]
    Authentication(BetaAuthenticationErrorObject),
    /// `"type": "billing_error"`
    #[doc(alias = "billing_error")]
    #[wire("billing_error")]
    Billing(BetaBillingErrorObject),
    /// `"type": "permission_error"`
    #[doc(alias = "permission_error")]
    #[wire("permission_error")]
    Permission(BetaPermissionErrorObject),
    /// `"type": "not_found_error"`
    #[doc(alias = "not_found_error")]
    #[wire("not_found_error")]
    NotFound(BetaNotFoundErrorObject),
    /// `"type": "rate_limit_error"`
    #[doc(alias = "rate_limit_error")]
    #[wire("rate_limit_error")]
    RateLimit(BetaRateLimitErrorObject),
    /// `"type": "timeout_error"`
    #[doc(alias = "timeout_error")]
    #[wire("timeout_error")]
    Timeout(BetaGatewayTimeoutErrorObject),
    /// `"type": "api_error"`
    #[doc(alias = "api_error")]
    #[wire("api_error")]
    Api(BetaApiErrorObject),
    /// `"type": "overloaded_error"`
    #[doc(alias = "overloaded_error")]
    #[wire("overloaded_error")]
    Overloaded(BetaOverloadedErrorObject),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaErrorObject {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::InvalidRequest(_) => "invalid_request_error",
            Self::Authentication(_) => "authentication_error",
            Self::Billing(_) => "billing_error",
            Self::Permission(_) => "permission_error",
            Self::NotFound(_) => "not_found_error",
            Self::RateLimit(_) => "rate_limit_error",
            Self::Timeout(_) => "timeout_error",
            Self::Api(_) => "api_error",
            Self::Overloaded(_) => "overloaded_error",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `message` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn message(&self) -> Option<&str> {
        match self {
            Self::InvalidRequest(value) => Some(value.message.as_str()),
            Self::Authentication(value) => Some(value.message.as_str()),
            Self::Billing(value) => Some(value.message.as_str()),
            Self::Permission(value) => Some(value.message.as_str()),
            Self::NotFound(value) => Some(value.message.as_str()),
            Self::RateLimit(value) => Some(value.message.as_str()),
            Self::Timeout(value) => Some(value.message.as_str()),
            Self::Api(value) => Some(value.message.as_str()),
            Self::Overloaded(value) => Some(value.message.as_str()),
            Self::Unknown(value) => value.as_json()["message"].as_str(),
        }
    }
}

impl From<BetaInvalidRequestErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaInvalidRequestErrorObject) -> Self {
        Self::InvalidRequest(value)
    }
}

impl From<BetaAuthenticationErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaAuthenticationErrorObject) -> Self {
        Self::Authentication(value)
    }
}

impl From<BetaBillingErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaBillingErrorObject) -> Self {
        Self::Billing(value)
    }
}

impl From<BetaPermissionErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaPermissionErrorObject) -> Self {
        Self::Permission(value)
    }
}

impl From<BetaNotFoundErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaNotFoundErrorObject) -> Self {
        Self::NotFound(value)
    }
}

impl From<BetaRateLimitErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaRateLimitErrorObject) -> Self {
        Self::RateLimit(value)
    }
}

impl From<BetaGatewayTimeoutErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaGatewayTimeoutErrorObject) -> Self {
        Self::Timeout(value)
    }
}

impl From<BetaApiErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaApiErrorObject) -> Self {
        Self::Api(value)
    }
}

impl From<BetaOverloadedErrorObject> for BetaErrorObject {
    #[inline]
    fn from(value: BetaOverloadedErrorObject) -> Self {
        Self::Overloaded(value)
    }
}

/// The type of the [`BetaMessageBatchErroredResult::error`] field.
///
/// On the wire: a JSON object with `"type": "error"`.
///
/// [`BetaMessageBatchErroredResult::error`]: field@crate::types::beta::messages::batches::BetaMessageBatchErroredResult::error
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "error")]
#[non_exhaustive]
pub struct BetaErrorResponse {
    /// The `error` field.
    #[wire(lazy)]
    pub error: BetaErrorObject,
    /// The `request_id` field.
    #[wire(required, getter_name = "request_id_")]
    pub request_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaErrorObject::Timeout`], [`BetaDreamingErrorObject::Timeout`], and [`BetaManagedAgentsErrorObject::Timeout`] variants.
///
/// On the wire: a JSON object with `"type": "timeout_error"`.
///
/// [`BetaErrorObject::Timeout`]: variant@crate::types::beta::BetaErrorObject::Timeout
/// [`BetaManagedAgentsErrorObject::Timeout`]: variant@crate::types::beta::memory_stores::memories::BetaManagedAgentsErrorObject::Timeout
/// [`BetaDreamingErrorObject::Timeout`]: variant@crate::types::beta::dreams::BetaDreamingErrorObject::Timeout
#[derive(Clone, Object)]
#[wire(reply, tag = "timeout_error")]
#[non_exhaustive]
pub struct BetaGatewayTimeoutErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Request timeout\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaErrorObject::InvalidRequest`], [`BetaDreamingErrorObject::InvalidRequest`], and
/// [`BetaManagedAgentsErrorObject::InvalidRequest`] variants.
///
/// On the wire: a JSON object with `"type": "invalid_request_error"`.
///
/// [`BetaErrorObject::InvalidRequest`]: variant@crate::types::beta::BetaErrorObject::InvalidRequest
/// [`BetaManagedAgentsErrorObject::InvalidRequest`]: variant@crate::types::beta::memory_stores::memories::BetaManagedAgentsErrorObject::InvalidRequest
/// [`BetaDreamingErrorObject::InvalidRequest`]: variant@crate::types::beta::dreams::BetaDreamingErrorObject::InvalidRequest
#[derive(Clone, Object)]
#[wire(reply, tag = "invalid_request_error")]
#[non_exhaustive]
pub struct BetaInvalidRequestErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Invalid request\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// A monetary amount in a specific currency.
#[derive(Clone, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaMonetaryAmount {
    /// Amount in minor units of the currency, as an integer decimal string with no leading zeros: "2500"
    /// is $25.00 and "50" is fifty cents. A string rather than a number so no float rounding is ever applied.
    pub amount: String,
    /// Uppercase ISO-4217 currency code. `USD` is the only currency currently supported; the accepted
    /// set is closed and grows only when a new currency is priced.
    pub currency: BetaCurrency,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaMonetaryAmount`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `currency`
/// - `amount`
#[must_use]
pub struct BetaMonetaryAmountBuilder<_S>(BetaMonetaryAmount, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum currency {}

    #[derive(Debug)]
    pub enum amount {}

    impl BetaMonetaryAmount {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaMonetaryAmountBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaMonetaryAmountBuilder<(Unset<currency>, Unset<amount>)> {
            let blank = Self {
                amount: Wire::empty(),
                currency: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaMonetaryAmountBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaMonetaryAmountBuilder<(_S1, _S2)> {
    /// Amount in minor units of the currency, as an integer decimal string with no leading zeros: "2500"
    /// is $25.00 and "50" is fifty cents. A string rather than a number so no float rounding is ever applied.
    #[inline]
    pub fn amount(mut self, value: impl Into<String>) -> BetaMonetaryAmountBuilder<(_S1, Set)> {
        self.0.amount = value.into();
        BetaMonetaryAmountBuilder(self.0, PhantomData)
    }

    /// Uppercase ISO-4217 currency code. `USD` is the only currency currently supported; the accepted
    /// set is closed and grows only when a new currency is priced.
    #[inline]
    pub fn currency(
        mut self,
        value: impl Into<BetaCurrency>,
    ) -> BetaMonetaryAmountBuilder<(Set, _S2)> {
        self.0.currency = value.into();
        BetaMonetaryAmountBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaMonetaryAmount
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaMonetaryAmountBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaMonetaryAmount::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaMonetaryAmountBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaMonetaryAmountBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaMonetaryAmountBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Carried by the [`BetaErrorObject::NotFound`], [`BetaDreamingErrorObject::NotFound`], and [`BetaManagedAgentsErrorObject::NotFound`] variants.
///
/// On the wire: a JSON object with `"type": "not_found_error"`.
///
/// [`BetaErrorObject::NotFound`]: variant@crate::types::beta::BetaErrorObject::NotFound
/// [`BetaManagedAgentsErrorObject::NotFound`]: variant@crate::types::beta::memory_stores::memories::BetaManagedAgentsErrorObject::NotFound
/// [`BetaDreamingErrorObject::NotFound`]: variant@crate::types::beta::dreams::BetaDreamingErrorObject::NotFound
#[derive(Clone, Object)]
#[wire(reply, tag = "not_found_error")]
#[non_exhaustive]
pub struct BetaNotFoundErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Not found\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaErrorObject::Overloaded`], [`BetaDreamingErrorObject::Overloaded`], and [`BetaManagedAgentsErrorObject::Overloaded`] variants.
///
/// On the wire: a JSON object with `"type": "overloaded_error"`.
///
/// [`BetaErrorObject::Overloaded`]: variant@crate::types::beta::BetaErrorObject::Overloaded
/// [`BetaManagedAgentsErrorObject::Overloaded`]: variant@crate::types::beta::memory_stores::memories::BetaManagedAgentsErrorObject::Overloaded
/// [`BetaDreamingErrorObject::Overloaded`]: variant@crate::types::beta::dreams::BetaDreamingErrorObject::Overloaded
#[derive(Clone, Object)]
#[wire(reply, tag = "overloaded_error")]
#[non_exhaustive]
pub struct BetaOverloadedErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Overloaded\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaErrorObject::Permission`], [`BetaDreamingErrorObject::Permission`], and [`BetaManagedAgentsErrorObject::Permission`] variants.
///
/// On the wire: a JSON object with `"type": "permission_error"`.
///
/// [`BetaErrorObject::Permission`]: variant@crate::types::beta::BetaErrorObject::Permission
/// [`BetaManagedAgentsErrorObject::Permission`]: variant@crate::types::beta::memory_stores::memories::BetaManagedAgentsErrorObject::Permission
/// [`BetaDreamingErrorObject::Permission`]: variant@crate::types::beta::dreams::BetaDreamingErrorObject::Permission
#[derive(Clone, Object)]
#[wire(reply, tag = "permission_error")]
#[non_exhaustive]
pub struct BetaPermissionErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Permission denied\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaErrorObject::RateLimit`], [`BetaDreamingErrorObject::RateLimit`], and [`BetaManagedAgentsErrorObject::RateLimit`] variants.
///
/// On the wire: a JSON object with `"type": "rate_limit_error"`.
///
/// [`BetaErrorObject::RateLimit`]: variant@crate::types::beta::BetaErrorObject::RateLimit
/// [`BetaManagedAgentsErrorObject::RateLimit`]: variant@crate::types::beta::memory_stores::memories::BetaManagedAgentsErrorObject::RateLimit
/// [`BetaDreamingErrorObject::RateLimit`]: variant@crate::types::beta::dreams::BetaDreamingErrorObject::RateLimit
#[derive(Clone, Object)]
#[wire(reply, tag = "rate_limit_error")]
#[non_exhaustive]
pub struct BetaRateLimitErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Rate limited\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// `expected_last_heartbeat` does not match the stored heartbeat, so another worker may hold the lease.
///
/// On the wire: a JSON object with `"error_code": "heartbeat_precondition_failed"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "heartbeat_precondition_failed"))]
#[non_exhaustive]
pub struct BetaHeartbeatPreconditionFailedErrorDetails {
    /// The lease as the server holds it.
    #[wire(lazy)]
    pub current_state: BetaWorkLeaseState,
    pub(crate) rest: Rest,
}

impl BetaHeartbeatPreconditionFailedErrorDetails {
    /// Returns the `error_code` field. It is normally `heartbeat_precondition_failed`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// A work item's lease as the server holds it.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaWorkLeaseState {
    /// RFC 3339 timestamp of the stored heartbeat, or null if there has been none
    #[wire(required)]
    pub last_heartbeat: Option<String>,
    /// Always false: a refused heartbeat does not extend the lease
    pub lease_extended: bool,
    /// Current state of the work item
    pub state: BetaWorkLeaseStateState,
    /// TTL of the lease
    pub ttl_seconds: i64,
    pub(crate) rest: Rest,
}

/// Current state of the work item
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaWorkLeaseStateState {
    /// Wire value: `queued`.
    Queued,
    /// Wire value: `starting`.
    Starting,
    /// Wire value: `active`.
    Active,
    /// Wire value: `stopping`.
    Stopping,
    /// Wire value: `stopped`.
    Stopped,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaWorkLeaseStateState {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Queued => "queued",
            Self::Starting => "starting",
            Self::Active => "active",
            Self::Stopping => "stopping",
            Self::Stopped => "stopped",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["queued", "starting", "active", "stopping", "stopped"]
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
            "queued" => Some(Self::Queued),
            "starting" => Some(Self::Starting),
            "active" => Some(Self::Active),
            "stopping" => Some(Self::Stopping),
            "stopped" => Some(Self::Stopped),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaWorkLeaseStateState {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaWorkLeaseStateState {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaWorkLeaseStateState {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaWorkLeaseStateState {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaWorkLeaseStateState {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaWorkLeaseStateState {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Turning human review off needs Anthropic's approval for the organization, and the organization doesn't
/// have it. Contact Anthropic support to request approval.
///
/// On the wire: a JSON object with `"error_code": "approval_required"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "approval_required"))]
#[non_exhaustive]
pub struct BetaApprovalRequiredErrorDetails {
    /// The request field that needs the approval.
    #[wire(getter_name = "field_")]
    pub field: String,
    pub(crate) rest: Rest,
}

impl BetaApprovalRequiredErrorDetails {
    /// Returns the `error_code` field. It is normally `approval_required`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// One check that an External Storage's verification failed.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaExternalStorageFailedCheck {
    /// Name of the check that failed, such as `versioning`, for code to branch on. New names may be
    /// added; `other` is a check this API does not name. The value is a name with no data of its own.
    pub check: BetaExternalStorageFailedCheckCheck,
    /// What failed and how to fix it, in plain words.
    pub message: String,
    /// The part of your access grant that the check is about, such as `ingest`: on AWS, one of the IAM
    /// roles your setup created; on Google Cloud, the grant to one of Anthropic's service accounts. `null`
    /// when the check is not about one. New names may be added. The value is a name with no data of its own.
    #[wire(required)]
    pub role: Option<BetaExternalStorageFailedCheckRole>,
    pub(crate) rest: Rest,
}

/// Name of the check that failed, such as `versioning`, for code to branch on. New names may be added;
/// `other` is a check this API does not name. The value is a name with no data of its own.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaExternalStorageFailedCheckCheck {
    /// Wire value: `already_registered`.
    AlreadyRegistered,
    /// Wire value: `assume_role`.
    AssumeRole,
    /// Wire value: `bucket_empty`.
    BucketEmpty,
    /// Wire value: `bucket_not_confirmed`.
    BucketNotConfirmed,
    /// Wire value: `bucket_policy`.
    BucketPolicy,
    /// Wire value: `bucket_settings`.
    BucketSettings,
    /// Wire value: `default_encryption`.
    DefaultEncryption,
    /// Wire value: `deletion_policy`.
    DeletionPolicy,
    /// Wire value: `encryption`.
    Encryption,
    /// Wire value: `grant_mismatch`.
    GrantMismatch,
    /// Wire value: `key_usable`.
    KeyUsable,
    /// Wire value: `kms_key_refused`.
    KmsKeyRefused,
    /// Wire value: `lifecycle_no_archive`.
    LifecycleNoArchive,
    /// Wire value: `lifecycle_rules`.
    LifecycleRules,
    /// Wire value: `lifecycle_template`.
    LifecycleTemplate,
    /// Wire value: `location_mismatch`.
    LocationMismatch,
    /// Wire value: `object_lock`.
    ObjectLock,
    /// Wire value: `other`.
    Other,
    /// Wire value: `ownership_enforced`.
    OwnershipEnforced,
    /// Wire value: `probe_failed`.
    ProbeFailed,
    /// Wire value: `probe_object`.
    ProbeObject,
    /// Wire value: `probe_storage_class`.
    ProbeStorageClass,
    /// Wire value: `public_access_block`.
    PublicAccessBlock,
    /// Wire value: `region`.
    Region,
    /// Wire value: `replication`.
    Replication,
    /// Wire value: `request_metrics`.
    RequestMetrics,
    /// Wire value: `request_payment`.
    RequestPayment,
    /// Wire value: `transcripts_support`.
    TranscriptsSupport,
    /// Wire value: `trust_ingest_role`.
    TrustIngestRole,
    /// Wire value: `trust_maintenance_role`.
    TrustMaintenanceRole,
    /// Wire value: `trust_media_erasure_role`.
    TrustMediaErasureRole,
    /// Wire value: `trust_read_role`.
    TrustReadRole,
    /// Wire value: `trust_transcripts_role`.
    TrustTranscriptsRole,
    /// Wire value: `trust_transcripts_verify_role`.
    TrustTranscriptsVerifyRole,
    /// Wire value: `trust_verify_role`.
    TrustVerifyRole,
    /// Wire value: `versioning`.
    Versioning,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaExternalStorageFailedCheckCheck {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::AlreadyRegistered => "already_registered",
            Self::AssumeRole => "assume_role",
            Self::BucketEmpty => "bucket_empty",
            Self::BucketNotConfirmed => "bucket_not_confirmed",
            Self::BucketPolicy => "bucket_policy",
            Self::BucketSettings => "bucket_settings",
            Self::DefaultEncryption => "default_encryption",
            Self::DeletionPolicy => "deletion_policy",
            Self::Encryption => "encryption",
            Self::GrantMismatch => "grant_mismatch",
            Self::KeyUsable => "key_usable",
            Self::KmsKeyRefused => "kms_key_refused",
            Self::LifecycleNoArchive => "lifecycle_no_archive",
            Self::LifecycleRules => "lifecycle_rules",
            Self::LifecycleTemplate => "lifecycle_template",
            Self::LocationMismatch => "location_mismatch",
            Self::ObjectLock => "object_lock",
            Self::Other => "other",
            Self::OwnershipEnforced => "ownership_enforced",
            Self::ProbeFailed => "probe_failed",
            Self::ProbeObject => "probe_object",
            Self::ProbeStorageClass => "probe_storage_class",
            Self::PublicAccessBlock => "public_access_block",
            Self::Region => "region",
            Self::Replication => "replication",
            Self::RequestMetrics => "request_metrics",
            Self::RequestPayment => "request_payment",
            Self::TranscriptsSupport => "transcripts_support",
            Self::TrustIngestRole => "trust_ingest_role",
            Self::TrustMaintenanceRole => "trust_maintenance_role",
            Self::TrustMediaErasureRole => "trust_media_erasure_role",
            Self::TrustReadRole => "trust_read_role",
            Self::TrustTranscriptsRole => "trust_transcripts_role",
            Self::TrustTranscriptsVerifyRole => "trust_transcripts_verify_role",
            Self::TrustVerifyRole => "trust_verify_role",
            Self::Versioning => "versioning",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "already_registered",
            "assume_role",
            "bucket_empty",
            "bucket_not_confirmed",
            "bucket_policy",
            "bucket_settings",
            "default_encryption",
            "deletion_policy",
            "encryption",
            "grant_mismatch",
            "key_usable",
            "kms_key_refused",
            "lifecycle_no_archive",
            "lifecycle_rules",
            "lifecycle_template",
            "location_mismatch",
            "object_lock",
            "other",
            "ownership_enforced",
            "probe_failed",
            "probe_object",
            "probe_storage_class",
            "public_access_block",
            "region",
            "replication",
            "request_metrics",
            "request_payment",
            "transcripts_support",
            "trust_ingest_role",
            "trust_maintenance_role",
            "trust_media_erasure_role",
            "trust_read_role",
            "trust_transcripts_role",
            "trust_transcripts_verify_role",
            "trust_verify_role",
            "versioning",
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
            "already_registered" => Some(Self::AlreadyRegistered),
            "assume_role" => Some(Self::AssumeRole),
            "bucket_empty" => Some(Self::BucketEmpty),
            "bucket_not_confirmed" => Some(Self::BucketNotConfirmed),
            "bucket_policy" => Some(Self::BucketPolicy),
            "bucket_settings" => Some(Self::BucketSettings),
            "default_encryption" => Some(Self::DefaultEncryption),
            "deletion_policy" => Some(Self::DeletionPolicy),
            "encryption" => Some(Self::Encryption),
            "grant_mismatch" => Some(Self::GrantMismatch),
            "key_usable" => Some(Self::KeyUsable),
            "kms_key_refused" => Some(Self::KmsKeyRefused),
            "lifecycle_no_archive" => Some(Self::LifecycleNoArchive),
            "lifecycle_rules" => Some(Self::LifecycleRules),
            "lifecycle_template" => Some(Self::LifecycleTemplate),
            "location_mismatch" => Some(Self::LocationMismatch),
            "object_lock" => Some(Self::ObjectLock),
            "other" => Some(Self::Other),
            "ownership_enforced" => Some(Self::OwnershipEnforced),
            "probe_failed" => Some(Self::ProbeFailed),
            "probe_object" => Some(Self::ProbeObject),
            "probe_storage_class" => Some(Self::ProbeStorageClass),
            "public_access_block" => Some(Self::PublicAccessBlock),
            "region" => Some(Self::Region),
            "replication" => Some(Self::Replication),
            "request_metrics" => Some(Self::RequestMetrics),
            "request_payment" => Some(Self::RequestPayment),
            "transcripts_support" => Some(Self::TranscriptsSupport),
            "trust_ingest_role" => Some(Self::TrustIngestRole),
            "trust_maintenance_role" => Some(Self::TrustMaintenanceRole),
            "trust_media_erasure_role" => Some(Self::TrustMediaErasureRole),
            "trust_read_role" => Some(Self::TrustReadRole),
            "trust_transcripts_role" => Some(Self::TrustTranscriptsRole),
            "trust_transcripts_verify_role" => Some(Self::TrustTranscriptsVerifyRole),
            "trust_verify_role" => Some(Self::TrustVerifyRole),
            "versioning" => Some(Self::Versioning),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaExternalStorageFailedCheckCheck {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaExternalStorageFailedCheckCheck {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaExternalStorageFailedCheckCheck {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaExternalStorageFailedCheckCheck {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaExternalStorageFailedCheckCheck {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaExternalStorageFailedCheckCheck {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The part of your access grant that the check is about, such as `ingest`: on AWS, one of the IAM roles
/// your setup created; on Google Cloud, the grant to one of Anthropic's service accounts. `null` when
/// the check is not about one. New names may be added. The value is a name with no data of its own.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaExternalStorageFailedCheckRole {
    /// Wire value: `ingest`.
    Ingest,
    /// Wire value: `maintenance`.
    Maintenance,
    /// Wire value: `media_erasure`.
    MediaErasure,
    /// Wire value: `read`.
    Read,
    /// Wire value: `transcripts`.
    Transcripts,
    /// Wire value: `transcripts_verify`.
    TranscriptsVerify,
    /// Wire value: `verify`.
    Verify,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaExternalStorageFailedCheckRole {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ingest => "ingest",
            Self::Maintenance => "maintenance",
            Self::MediaErasure => "media_erasure",
            Self::Read => "read",
            Self::Transcripts => "transcripts",
            Self::TranscriptsVerify => "transcripts_verify",
            Self::Verify => "verify",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "ingest",
            "maintenance",
            "media_erasure",
            "read",
            "transcripts",
            "transcripts_verify",
            "verify",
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
            "ingest" => Some(Self::Ingest),
            "maintenance" => Some(Self::Maintenance),
            "media_erasure" => Some(Self::MediaErasure),
            "read" => Some(Self::Read),
            "transcripts" => Some(Self::Transcripts),
            "transcripts_verify" => Some(Self::TranscriptsVerify),
            "verify" => Some(Self::Verify),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaExternalStorageFailedCheckRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaExternalStorageFailedCheckRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaExternalStorageFailedCheckRole {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaExternalStorageFailedCheckRole {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaExternalStorageFailedCheckRole {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaExternalStorageFailedCheckRole {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Anthropic has no room for this External Storage at the moment. Contact your Anthropic account team.
///
/// On the wire: a JSON object with `"error_code": "storage_capacity_reached"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_capacity_reached"))]
#[non_exhaustive]
pub struct BetaStorageCapacityReachedErrorDetails {
    /// The request field at fault.
    #[wire(getter_name = "field_")]
    pub field: String,
    pub(crate) rest: Rest,
}

impl BetaStorageCapacityReachedErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_capacity_reached`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Another request changed this storage setting while this one was running, so this request left it
/// as it is. Read the Workspace and send the request again if you still want the change.
///
/// On the wire: a JSON object with `"error_code": "storage_changed_concurrently"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_changed_concurrently"))]
#[non_exhaustive]
pub struct BetaStorageChangedConcurrentlyErrorDetails {
    /// The storage setting that changed.
    #[wire(getter_name = "field_")]
    pub field: String,
    pub(crate) rest: Rest,
}

impl BetaStorageChangedConcurrentlyErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_changed_concurrently`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// This External Storage can't be attached to the setting named in `field`. The error's `message` says why.
///
/// On the wire: a JSON object with `"error_code": "storage_not_attachable"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_not_attachable"))]
#[non_exhaustive]
pub struct BetaStorageNotAttachableErrorDetails {
    /// The request field at fault.
    #[wire(getter_name = "field_")]
    pub field: String,
    pub(crate) rest: Rest,
}

impl BetaStorageNotAttachableErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_not_attachable`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The External Storage failed verification, so the request changed nothing. `failed_checks` lists what
/// to fix.
///
/// On the wire: a JSON object with `"error_code": "storage_verification_failed"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_verification_failed"))]
#[non_exhaustive]
pub struct BetaStorageVerificationFailedErrorDetails {
    /// One entry for each check that failed.
    #[wire(lazy)]
    pub failed_checks: Vec<BetaExternalStorageFailedCheck>,
    /// The request field at fault. Sent when the refused request is a Workspace's create or update.
    #[wire(getter_name = "field_")]
    pub field: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaStorageVerificationFailedErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_verification_failed`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Another request changed the Workspace, so this request left the setting named in `field` as it is.
/// The error's `message` says which of this request's other changes are in place. Read the Workspace
/// and send the request again if you still want the change.
///
/// On the wire: a JSON object with `"error_code": "workspace_changed_concurrently"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "workspace_changed_concurrently"))]
#[non_exhaustive]
pub struct BetaWorkspaceChangedConcurrentlyErrorDetails {
    /// The request field whose change was refused. Other values may be returned. The value is a name
    /// with no data of its own.
    #[wire(getter_name = "field_")]
    pub field: BetaWorkspaceChangedConcurrentlyField,
    pub(crate) rest: Rest,
}

impl BetaWorkspaceChangedConcurrentlyErrorDetails {
    /// Returns the `error_code` field. It is normally `workspace_changed_concurrently`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The type of the [`BetaWorkspaceChangedConcurrentlyErrorDetails::field`] field.
///
/// [`BetaWorkspaceChangedConcurrentlyErrorDetails::field`]: field@crate::types::beta::BetaWorkspaceChangedConcurrentlyErrorDetails::field
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaWorkspaceChangedConcurrentlyField {
    /// Wire value: `inference_data_privacy.human_review`.
    InferenceDataPrivacyHumanReview,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaWorkspaceChangedConcurrentlyField {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::InferenceDataPrivacyHumanReview => "inference_data_privacy.human_review",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["inference_data_privacy.human_review"]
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
            "inference_data_privacy.human_review" => Some(Self::InferenceDataPrivacyHumanReview),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaWorkspaceChangedConcurrentlyField {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaWorkspaceChangedConcurrentlyField {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaWorkspaceChangedConcurrentlyField {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaWorkspaceChangedConcurrentlyField {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaWorkspaceChangedConcurrentlyField {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaWorkspaceChangedConcurrentlyField {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Two elements of `ip_ranges` are the same network.
///
/// On the wire: a JSON object with `"error_code": "ip_allowlist_duplicate_range"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ip_allowlist_duplicate_range"))]
#[non_exhaustive]
pub struct BetaIpAllowlistDuplicateRangeErrorDetails {
    /// The network, normalized.
    pub ip_range: String,
    pub(crate) rest: Rest,
}

impl BetaIpAllowlistDuplicateRangeErrorDetails {
    /// Returns the `error_code` field. It is normally `ip_allowlist_duplicate_range`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// A range the request adds is broader than the API accepts.
///
/// On the wire: a JSON object with `"error_code": "ip_allowlist_range_too_broad"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ip_allowlist_range_too_broad"))]
#[non_exhaustive]
pub struct BetaIpAllowlistRangeTooBroadErrorDetails {
    /// The range, normalized.
    pub ip_range: String,
    /// The shortest prefix accepted for the range's IP version.
    pub min_prefix_length: i64,
    pub(crate) rest: Rest,
}

impl BetaIpAllowlistRangeTooBroadErrorDetails {
    /// Returns the `error_code` field. It is normally `ip_allowlist_range_too_broad`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The request adds and removes more ranges than one request can. Make the change over several requests.
///
/// On the wire: a JSON object with `"error_code": "ip_allowlist_too_many_changes"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ip_allowlist_too_many_changes"))]
#[non_exhaustive]
pub struct BetaIpAllowlistTooManyChangesErrorDetails {
    /// The number of ranges the request adds.
    pub added: i64,
    /// The most changes one request can make.
    pub max_changes: i64,
    /// The number of ranges the request removes.
    pub removed: i64,
    pub(crate) rest: Rest,
}

impl BetaIpAllowlistTooManyChangesErrorDetails {
    /// Returns the `error_code` field. It is normally `ip_allowlist_too_many_changes`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The list would grow past the most ranges it can hold.
///
/// On the wire: a JSON object with `"error_code": "ip_allowlist_too_many_ranges"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ip_allowlist_too_many_ranges"))]
#[non_exhaustive]
pub struct BetaIpAllowlistTooManyRangesErrorDetails {
    /// The most ranges the list can hold.
    pub max_ranges: i64,
    pub(crate) rest: Rest,
}

impl BetaIpAllowlistTooManyRangesErrorDetails {
    /// Returns the `error_code` field. It is normally `ip_allowlist_too_many_ranges`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The list is enforced, and the new list leaves out the address the request came from.
///
/// On the wire: a JSON object with `"error_code": "ip_allowlist_would_lock_out"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ip_allowlist_would_lock_out"))]
#[non_exhaustive]
pub struct BetaIpAllowlistWouldLockOutErrorDetails {
    /// The address the request came from.
    pub current_ip: String,
    pub(crate) rest: Rest,
}

impl BetaIpAllowlistWouldLockOutErrorDetails {
    /// Returns the `error_code` field. It is normally `ip_allowlist_would_lock_out`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Enabling the connector needs input that only claude.ai's settings can take, so it cannot be enabled
/// through this API. An owner who enables it in claude.ai approves the Connector Request.
///
/// On the wire: a JSON object with `"error_code": "connector_requires_setup"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "connector_requires_setup"))]
#[non_exhaustive]
pub struct BetaConnectorRequiresSetupErrorDetails {
    /// The input the connector needs: `url_choice`, a choice of URL; `organization_url`, an organization-specific
    /// URL; `oauth_client`, the organization's own OAuth client; `install_settings`, a choice of sign-in
    /// method or other install settings; `publisher_confirmation`, an owner's confirmation of its unverified
    /// publisher; `owner_account`, a signed-in owner's account. Values may be added, and any value means
    /// that an owner must enable the connector in claude.ai.
    pub setup: BetaConnectorRequiresSetupErrorDetailsSetup,
    pub(crate) rest: Rest,
}

impl BetaConnectorRequiresSetupErrorDetails {
    /// Returns the `error_code` field. It is normally `connector_requires_setup`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The input the connector needs: `url_choice`, a choice of URL; `organization_url`, an organization-specific
/// URL; `oauth_client`, the organization's own OAuth client; `install_settings`, a choice of sign-in
/// method or other install settings; `publisher_confirmation`, an owner's confirmation of its unverified
/// publisher; `owner_account`, a signed-in owner's account. Values may be added, and any value means
/// that an owner must enable the connector in claude.ai.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaConnectorRequiresSetupErrorDetailsSetup {
    /// Wire value: `install_settings`.
    InstallSettings,
    /// Wire value: `oauth_client`.
    OAuthClient,
    /// Wire value: `organization_url`.
    OrganizationUrl,
    /// Wire value: `owner_account`.
    OwnerAccount,
    /// Wire value: `publisher_confirmation`.
    PublisherConfirmation,
    /// Wire value: `url_choice`.
    UrlChoice,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaConnectorRequiresSetupErrorDetailsSetup {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::InstallSettings => "install_settings",
            Self::OAuthClient => "oauth_client",
            Self::OrganizationUrl => "organization_url",
            Self::OwnerAccount => "owner_account",
            Self::PublisherConfirmation => "publisher_confirmation",
            Self::UrlChoice => "url_choice",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "install_settings",
            "oauth_client",
            "organization_url",
            "owner_account",
            "publisher_confirmation",
            "url_choice",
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
            "install_settings" => Some(Self::InstallSettings),
            "oauth_client" => Some(Self::OAuthClient),
            "organization_url" => Some(Self::OrganizationUrl),
            "owner_account" => Some(Self::OwnerAccount),
            "publisher_confirmation" => Some(Self::PublisherConfirmation),
            "url_choice" => Some(Self::UrlChoice),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaConnectorRequiresSetupErrorDetailsSetup {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaConnectorRequiresSetupErrorDetailsSetup {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaConnectorRequiresSetupErrorDetailsSetup {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaConnectorRequiresSetupErrorDetailsSetup {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaConnectorRequiresSetupErrorDetailsSetup {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaConnectorRequiresSetupErrorDetailsSetup {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The update adds a Plugin that is not available to the organization.
///
/// On the wire: a JSON object with `"error_code": "plugin_not_available"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "plugin_not_available"))]
#[non_exhaustive]
pub struct BetaPluginNotAvailableErrorDetails {
    /// Each identifier of the request that names no Plugin available to the organization, in the order sent.
    pub plugin_ids: Vec<String>,
    pub(crate) rest: Rest,
}

impl BetaPluginNotAvailableErrorDetails {
    /// Returns the `error_code` field. It is normally `plugin_not_available`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// An added entry names nothing available to the organization.
///
/// On the wire: a JSON object with `"error_code": "repository_not_available"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "repository_not_available"))]
#[non_exhaustive]
pub struct BetaRepositoryNotAvailableErrorDetails {
    /// Each such entry as sent, in the order sent.
    pub repositories: Vec<String>,
    pub(crate) rest: Rest,
}

impl BetaRepositoryNotAvailableErrorDetails {
    /// Returns the `error_code` field. It is normally `repository_not_available`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// An added entry of `repositories` would raise read-only access that the Bundle grants, and the request
/// leaves `read_only_repositories` out.
///
/// On the wire: a JSON object with `"error_code": "repository_read_only"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "repository_read_only"))]
#[non_exhaustive]
pub struct BetaRepositoryReadOnlyErrorDetails {
    /// Each such entry as sent, in the order sent.
    pub repositories: Vec<String>,
    pub(crate) rest: Rest,
}

impl BetaRepositoryReadOnlyErrorDetails {
    /// Returns the `error_code` field. It is normally `repository_read_only`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// An added entry is a former name of a repository that is available to the organization.
///
/// On the wire: a JSON object with `"error_code": "repository_renamed"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "repository_renamed"))]
#[non_exhaustive]
pub struct BetaRepositoryRenamedErrorDetails {
    /// Each such entry as sent, mapped to the repository's current entry.
    pub current_names: BTreeMap<String, String>,
    pub(crate) rest: Rest,
}

impl BetaRepositoryRenamedErrorDetails {
    /// Returns the `error_code` field. It is normally `repository_renamed`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// An added entry of `read_only_repositories` names a repository that the Bundle grants write access
/// to, and the request leaves `repositories` out.
///
/// On the wire: a JSON object with `"error_code": "repository_writable"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "repository_writable"))]
#[non_exhaustive]
pub struct BetaRepositoryWritableErrorDetails {
    /// Each such entry as sent, in the order sent.
    pub repositories: Vec<String>,
    pub(crate) rest: Rest,
}

impl BetaRepositoryWritableErrorDetails {
    /// Returns the `error_code` field. It is normally `repository_writable`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// `settings.environment_id` names no Environment within the organization's reach, and the request had
/// set the channel up by then. The channel stays set up with every setting unset.
///
/// On the wire: a JSON object with `"error_code": "slack_channel_set_up_environment_not_found"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "slack_channel_set_up_environment_not_found"))]
#[non_exhaustive]
pub struct BetaSlackChannelSetUpEnvironmentNotFoundErrorDetails {
    /// The identifier of the channel the request set up, starting with `slch_`.
    pub slack_channel_id: String,
    pub(crate) rest: Rest,
}

impl BetaSlackChannelSetUpEnvironmentNotFoundErrorDetails {
    /// Returns the `error_code` field. It is normally `slack_channel_set_up_environment_not_found`,
    /// but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The request set the channel up, and something else then changed the channel or removed it. Nothing
/// of `settings` was stored.
///
/// On the wire: a JSON object with `"error_code": "slack_channel_set_up_settings_conflict"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "slack_channel_set_up_settings_conflict"))]
#[non_exhaustive]
pub struct BetaSlackChannelSetUpSettingsConflictErrorDetails {
    /// The identifier of the channel the request set up, starting with `slch_`.
    pub slack_channel_id: String,
    pub(crate) rest: Rest,
}

impl BetaSlackChannelSetUpSettingsConflictErrorDetails {
    /// Returns the `error_code` field. It is normally `slack_channel_set_up_settings_conflict`, but a
    /// newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The request set the channel up, and `settings` was then refused. The channel stays set up with every
/// setting unset.
///
/// On the wire: a JSON object with `"error_code": "slack_channel_set_up_settings_refused"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "slack_channel_set_up_settings_refused"))]
#[non_exhaustive]
pub struct BetaSlackChannelSetUpSettingsRefusedErrorDetails {
    /// The identifier of the channel the request set up, starting with `slch_`.
    pub slack_channel_id: String,
    pub(crate) rest: Rest,
}

impl BetaSlackChannelSetUpSettingsRefusedErrorDetails {
    /// Returns the `error_code` field. It is normally `slack_channel_set_up_settings_refused`, but a
    /// newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}
