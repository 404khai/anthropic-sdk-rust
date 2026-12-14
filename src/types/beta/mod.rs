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

mod anthropic;
mod connector;
mod error;
mod external;
mod ip;
mod storage;

pub use anthropic::*;
pub use connector::*;
pub use error::*;
pub use external::*;
pub use ip::*;
pub use storage::*;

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

/// The API key lacks the scope the request needs: `read:claude_tag` for a read, `write:claude_tag` for
/// a change.
///
/// On the wire: a JSON object with `"error_code": "api_key_scope_missing"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "api_key_scope_missing"))]
#[non_exhaustive]
pub struct BetaApiKeyScopeMissingErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaApiKeyScopeMissingErrorDetails {
    /// Returns the `error_code` field. It is normally `api_key_scope_missing`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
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

/// Anthropic has not approved customer-managed encryption keys for the organization, project or user
/// profile this request applies to, or has paused or withdrawn its approval. If you did not expect this,
/// contact Anthropic.
///
/// On the wire: a JSON object with `"error_code": "cmek_not_approved"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cmek_not_approved"))]
#[non_exhaustive]
pub struct BetaCmekNotApprovedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaCmekNotApprovedErrorDetails {
    /// Returns the `error_code` field. It is normally `cmek_not_approved`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The request is not supported for an organization that may use customer-managed encryption keys.
///
/// On the wire: a JSON object with `"error_code": "cmek_not_ruled_out"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cmek_not_ruled_out"))]
#[non_exhaustive]
pub struct BetaCmekNotRuledOutErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaCmekNotRuledOutErrorDetails {
    /// Returns the `error_code` field. It is normally `cmek_not_ruled_out`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The request is not supported for an organization that uses customer-managed encryption keys.
///
/// On the wire: a JSON object with `"error_code": "cmek_operation_unsupported"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cmek_operation_unsupported"))]
#[non_exhaustive]
pub struct BetaCmekOperationUnsupportedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaCmekOperationUnsupportedErrorDetails {
    /// Returns the `error_code` field. It is normally `cmek_operation_unsupported`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// This stored settings document currently cannot be read or replaced. Contact support, or, if you no
/// longer need these settings, delete the group's settings or clear the default.
///
/// On the wire: a JSON object with `"error_code": "cmek_feature_unsupported"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cmek_feature_unsupported"))]
#[non_exhaustive]
pub struct BetaCmekFeatureUnsupportedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaCmekFeatureUnsupportedErrorDetails {
    /// Returns the `error_code` field. It is normally `cmek_feature_unsupported`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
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

/// Another organization has data controls turned on for this Google Cloud project, or turned them off
/// recently. The message says how long to wait.
///
/// On the wire: a JSON object with `"error_code": "gcp_project_controlled_by_another_organization"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "gcp_project_controlled_by_another_organization"))]
#[non_exhaustive]
pub struct BetaGcpProjectControlledByAnotherOrganizationErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaGcpProjectControlledByAnotherOrganizationErrorDetails {
    /// Returns the `error_code` field. It is normally `gcp_project_controlled_by_another_organization`,
    /// but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The organization has not proved that it owns the Google Cloud project that holds the key or bucket.
/// The message names the field.
///
/// On the wire: a JSON object with `"error_code": "gcp_project_not_verified"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "gcp_project_not_verified"))]
#[non_exhaustive]
pub struct BetaGcpProjectNotVerifiedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaGcpProjectNotVerifiedErrorDetails {
    /// Returns the `error_code` field. It is normally `gcp_project_not_verified`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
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

/// `config.type` differs from the environment's stored type, which cannot change after creation.
///
/// On the wire: a JSON object with `"error_code": "invalid_config_type_change"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "invalid_config_type_change"))]
#[non_exhaustive]
pub struct BetaInvalidConfigTypeChangeErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaInvalidConfigTypeChangeErrorDetails {
    /// Returns the `error_code` field. It is normally `invalid_config_type_change`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// `metadata` has too many keys, a key or value that is too long, or a reserved key. The message names
/// each problem.
///
/// On the wire: a JSON object with `"error_code": "invalid_metadata"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "invalid_metadata"))]
#[non_exhaustive]
pub struct BetaInvalidMetadataErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaInvalidMetadataErrorDetails {
    /// Returns the `error_code` field. It is normally `invalid_metadata`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// A tag value is not a string of 1 to 256 characters with no leading or trailing whitespace, no `anthropic:`
/// prefix in any letter case, and no control, line-break, invisible or blank-looking characters. A project's
/// tags also take `null`, which removes a key's value.
///
/// On the wire: a JSON object with `"error_code": "invalid_tag_value"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "invalid_tag_value"))]
#[non_exhaustive]
pub struct BetaInvalidTagValueErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaInvalidTagValueErrorDetails {
    /// Returns the `error_code` field. It is normally `invalid_tag_value`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// On Claude Platform on AWS, the External Storage ID in the request is neither a bucket ARN nor an `estrg_`
/// ID, or is the `estrg_` ID of AWS storage. Name AWS storage by its bucket ARN, `arn:<partition>:s3:::<bucket_name>`,
/// which responses return as its `id`.
///
/// On the wire: a JSON object with `"error_code": "invalid_storage_arn"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "invalid_storage_arn"))]
#[non_exhaustive]
pub struct BetaInvalidStorageArnErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaInvalidStorageArnErrorDetails {
    /// Returns the `error_code` field. It is normally `invalid_storage_arn`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The model does not accept the name of an MCP server that the request names, in `mcp_servers` or in
/// an `mcp_tool_use` block. Rename the server everywhere the request names it, then retry.
///
/// On the wire: a JSON object with `"error_code": "mcp_server_name_invalid"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "mcp_server_name_invalid"))]
#[non_exhaustive]
pub struct BetaMcpServerNameInvalidErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaMcpServerNameInvalidErrorDetails {
    /// Returns the `error_code` field. It is normally `mcp_server_name_invalid`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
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

/// The beta that the endpoint requires is not enabled for the organization. The message names the beta value.
///
/// On the wire: a JSON object with `"error_code": "organization_not_enrolled_in_beta"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "organization_not_enrolled_in_beta"))]
#[non_exhaustive]
pub struct BetaOrganizationNotEnrolledInBetaErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaOrganizationNotEnrolledInBetaErrorDetails {
    /// Returns the `error_code` field. It is normally `organization_not_enrolled_in_beta`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The feature isn't offered to this organization. The error's `message` names the kind of organization
/// or, when it names none, says to contact your Anthropic account team.
///
/// On the wire: a JSON object with `"error_code": "organization_not_eligible"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "organization_not_eligible"))]
#[non_exhaustive]
pub struct BetaOrganizationNotEligibleErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaOrganizationNotEligibleErrorDetails {
    /// Returns the `error_code` field. It is normally `organization_not_eligible`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The credential is not a scoped API key that is bound at the organization level.
///
/// On the wire: a JSON object with `"error_code": "organization_level_scoped_api_key_required"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "organization_level_scoped_api_key_required"))]
#[non_exhaustive]
pub struct BetaOrganizationLevelScopedApiKeyRequiredErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaOrganizationLevelScopedApiKeyRequiredErrorDetails {
    /// Returns the `error_code` field. It is normally `organization_level_scoped_api_key_required`,
    /// but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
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

/// The request names a region code that the control does not take from this organization. The message
/// names the field.
///
/// On the wire: a JSON object with `"error_code": "region_not_supported"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "region_not_supported"))]
#[non_exhaustive]
pub struct BetaRegionNotSupportedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaRegionNotSupportedErrorDetails {
    /// Returns the `error_code` field. It is normally `region_not_supported`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Remote sessions are not enabled for the organization.
///
/// On the wire: a JSON object with `"error_code": "remote_sessions_not_enabled"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "remote_sessions_not_enabled"))]
#[non_exhaustive]
pub struct BetaRemoteSessionsNotEnabledErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaRemoteSessionsNotEnabledErrorDetails {
    /// Returns the `error_code` field. It is normally `remote_sessions_not_enabled`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The request body did not finish arriving in time, so nothing was done. Send a smaller body, or send
/// it over a faster connection.
///
/// On the wire: a JSON object with `"error_code": "request_body_timeout"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "request_body_timeout"))]
#[non_exhaustive]
pub struct BetaRequestBodyTimeoutErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaRequestBodyTimeoutErrorDetails {
    /// Returns the `error_code` field. It is normally `request_body_timeout`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The environment is archived, so it cannot be updated.
///
/// On the wire: a JSON object with `"error_code": "environment_archived"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "environment_archived"))]
#[non_exhaustive]
pub struct BetaEnvironmentArchivedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaEnvironmentArchivedErrorDetails {
    /// Returns the `error_code` field. It is normally `environment_archived`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Anthropic has turned off creating environments for this organization. Existing environments still work.
///
/// On the wire: a JSON object with `"error_code": "environment_create_disabled"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "environment_create_disabled"))]
#[non_exhaustive]
pub struct BetaEnvironmentCreateDisabledErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaEnvironmentCreateDisabledErrorDetails {
    /// Returns the `error_code` field. It is normally `environment_create_disabled`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// `settings.environment_id` names no Environment within the organization's reach.
///
/// On the wire: a JSON object with `"error_code": "environment_not_found"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "environment_not_found"))]
#[non_exhaustive]
pub struct BetaEnvironmentNotFoundErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaEnvironmentNotFoundErrorDetails {
    /// Returns the `error_code` field. It is normally `environment_not_found`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Anthropic has turned off updating environments for this organization. Existing environments still
/// work as they are.
///
/// On the wire: a JSON object with `"error_code": "environment_update_disabled"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "environment_update_disabled"))]
#[non_exhaustive]
pub struct BetaEnvironmentUpdateDisabledErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaEnvironmentUpdateDisabledErrorDetails {
    /// Returns the `error_code` field. It is normally `environment_update_disabled`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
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

/// One of the organization's approvals from Anthropic could not be read right now, so nothing was done.
/// Retry, after the `Retry-After` delay if the response gives one.
///
/// On the wire: a JSON object with `"error_code": "authorization_check_unavailable"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "authorization_check_unavailable"))]
#[non_exhaustive]
pub struct BetaAuthorizationCheckUnavailableErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaAuthorizationCheckUnavailableErrorDetails {
    /// Returns the `error_code` field. It is normally `authorization_check_unavailable`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Human review can't be set as requested on this Workspace, so the request changed nothing. The error's
/// `message` says what to do instead.
///
/// On the wire: a JSON object with `"error_code": "human_review_not_available"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "human_review_not_available"))]
#[non_exhaustive]
pub struct BetaHumanReviewNotAvailableErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaHumanReviewNotAvailableErrorDetails {
    /// Returns the `error_code` field. It is normally `human_review_not_available`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The request would leave the Workspace with `inference_data_privacy.safeguards_storage` set to External
/// Storage and `inference_data_privacy.human_review` enabled. Anthropic doesn't offer human review of
/// data in a customer's own storage. Set `human_review` to `disabled`, or `safeguards_storage` to `internal`.
///
/// On the wire: a JSON object with `"error_code": "human_review_on_with_external_storage"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "human_review_on_with_external_storage"))]
#[non_exhaustive]
pub struct BetaHumanReviewOnWithExternalStorageErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaHumanReviewOnWithExternalStorageErrorDetails {
    /// Returns the `error_code` field. It is normally `human_review_on_with_external_storage`, but a
    /// newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The organization must accept legal terms each time it enables a connector, which only a signed-in
/// owner can do, so the connector cannot be enabled through this API. An owner who enables it in claude.ai
/// approves the Connector Request.
///
/// On the wire: a JSON object with `"error_code": "legal_attestation_required"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "legal_attestation_required"))]
#[non_exhaustive]
pub struct BetaLegalAttestationRequiredErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaLegalAttestationRequiredErrorDetails {
    /// Returns the `error_code` field. It is normally `legal_attestation_required`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The requested page of the report has more usage than one page can hold. Send a lower `limit` and page
/// through the rest.
///
/// On the wire: a JSON object with `"error_code": "report_page_too_large"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "report_page_too_large"))]
#[non_exhaustive]
pub struct BetaReportPageTooLargeErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaReportPageTooLargeErrorDetails {
    /// Returns the `error_code` field. It is normally `report_page_too_large`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// A day in the report has usage in more groups than the report can return. The error message names the
/// endpoint to use instead.
///
/// On the wire: a JSON object with `"error_code": "too_many_report_groups"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "too_many_report_groups"))]
#[non_exhaustive]
pub struct BetaTooManyReportGroupsErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaTooManyReportGroupsErrorDetails {
    /// Returns the `error_code` field. It is normally `too_many_report_groups`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The organization has more connectors than this endpoint can list or, with the `enabled` filter, more
/// connector tool restrictions than it can filter by, and retrying will not help. The message says whether
/// listing without `enabled` will.
///
/// On the wire: a JSON object with `"error_code": "too_many_connectors"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "too_many_connectors"))]
#[non_exhaustive]
pub struct BetaTooManyConnectorsErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaTooManyConnectorsErrorDetails {
    /// Returns the `error_code` field. It is normally `too_many_connectors`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// There are more connector requests than this endpoint can read in one call, and retrying will not help.
/// The message says which filter, if any, narrows the call.
///
/// On the wire: a JSON object with `"error_code": "too_many_connector_requests"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "too_many_connector_requests"))]
#[non_exhaustive]
pub struct BetaTooManyConnectorRequestsErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaTooManyConnectorRequestsErrorDetails {
    /// Returns the `error_code` field. It is normally `too_many_connector_requests`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The tag key already has the maximum number of active values on its list. Archive values in claude.ai's
/// settings first.
///
/// On the wire: a JSON object with `"error_code": "too_many_listed_tag_values"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "too_many_listed_tag_values"))]
#[non_exhaustive]
pub struct BetaTooManyListedTagValuesErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaTooManyListedTagValuesErrorDetails {
    /// Returns the `error_code` field. It is normally `too_many_listed_tag_values`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The tag key accepts any value and has reached its limit of different values that are not on its list.
/// Use a value it has had before, use another tag key, or have an owner switch it to a list in claude.ai's
/// settings and add the value to the list.
///
/// On the wire: a JSON object with `"error_code": "too_many_unlisted_tag_values"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "too_many_unlisted_tag_values"))]
#[non_exhaustive]
pub struct BetaTooManyUnlistedTagValuesErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaTooManyUnlistedTagValuesErrorDetails {
    /// Returns the `error_code` field. It is normally `too_many_unlisted_tag_values`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Anthropic has not approved External Storage for the organization, for the Workspace or, for storage
/// bound to a user profile, for that user profile. Contact your Anthropic account team.
///
/// On the wire: a JSON object with `"error_code": "grant_required"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "grant_required"))]
#[non_exhaustive]
pub struct BetaGrantRequiredErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaGrantRequiredErrorDetails {
    /// Returns the `error_code` field. It is normally `grant_required`, but a newer version of the API
    /// may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The request can't use External Storage on this cloud provider. The error's message says why.
///
/// On the wire: a JSON object with `"error_code": "provider_not_allowed"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "provider_not_allowed"))]
#[non_exhaustive]
pub struct BetaProviderNotAllowedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaProviderNotAllowedErrorDetails {
    /// Returns the `error_code` field. It is normally `provider_not_allowed`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// `provider_config.region` is not a region where External Storage is available.
///
/// On the wire: a JSON object with `"error_code": "unsupported_region"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "unsupported_region"))]
#[non_exhaustive]
pub struct BetaUnsupportedRegionErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaUnsupportedRegionErrorDetails {
    /// Returns the `error_code` field. It is normally `unsupported_region`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The member has the `managed` role, and this API key or token cannot sign them out. The error message
/// says which keys and tokens can.
///
/// On the wire: a JSON object with `"error_code": "cannot_sign_out_managed_member"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cannot_sign_out_managed_member"))]
#[non_exhaustive]
pub struct BetaCannotSignOutManagedMemberErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaCannotSignOutManagedMemberErrorDetails {
    /// Returns the `error_code` field. It is normally `cannot_sign_out_managed_member`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The member is a membership admin, and the person the API key or token belongs to is not allowed to
/// sign out membership admins.
///
/// On the wire: a JSON object with `"error_code": "cannot_sign_out_membership_admin"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cannot_sign_out_membership_admin"))]
#[non_exhaustive]
pub struct BetaCannotSignOutMembershipAdminErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaCannotSignOutMembershipAdminErrorDetails {
    /// Returns the `error_code` field. It is normally `cannot_sign_out_membership_admin`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The member is an owner or has owner permissions, and this API key or token cannot sign them out. In
/// a Claude Enterprise organization, an API key with the `write:members` scope can.
///
/// On the wire: a JSON object with `"error_code": "cannot_sign_out_owner"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cannot_sign_out_owner"))]
#[non_exhaustive]
pub struct BetaCannotSignOutOwnerErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaCannotSignOutOwnerErrorDetails {
    /// Returns the `error_code` field. It is normally `cannot_sign_out_owner`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The member is the organization's primary owner, whom no API key or token can sign out.
///
/// On the wire: a JSON object with `"error_code": "cannot_sign_out_primary_owner"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cannot_sign_out_primary_owner"))]
#[non_exhaustive]
pub struct BetaCannotSignOutPrimaryOwnerErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaCannotSignOutPrimaryOwnerErrorDetails {
    /// Returns the `error_code` field. It is normally `cannot_sign_out_primary_owner`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// This OAuth token cannot sign out a membership admin or a member whose roles grant owner, user management,
/// or identity and access management.
///
/// On the wire: a JSON object with `"error_code": "cannot_sign_out_privileged_member"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cannot_sign_out_privileged_member"))]
#[non_exhaustive]
pub struct BetaCannotSignOutPrivilegedMemberErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaCannotSignOutPrivilegedMemberErrorDetails {
    /// Returns the `error_code` field. It is normally `cannot_sign_out_privileged_member`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The member is the user the API key or token belongs to.
///
/// On the wire: a JSON object with `"error_code": "cannot_sign_out_self"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cannot_sign_out_self"))]
#[non_exhaustive]
pub struct BetaCannotSignOutSelfErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaCannotSignOutSelfErrorDetails {
    /// Returns the `error_code` field. It is normally `cannot_sign_out_self`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// In an organization managed through AWS or Google Cloud, the request would leave the Workspace with
/// `inference_data_privacy.human_review` disabled and `inference_data_privacy.transcripts_storage` not
/// set to External Storage. With human review disabled, the organization reviews its own flagged requests,
/// and it receives them only in that storage.
///
/// On the wire: a JSON object with `"error_code": "transcripts_storage_required"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "transcripts_storage_required"))]
#[non_exhaustive]
pub struct BetaTranscriptsStorageRequiredErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaTranscriptsStorageRequiredErrorDetails {
    /// Returns the `error_code` field. It is normally `transcripts_storage_required`, but a newer version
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

/// The organization cannot retrieve, set or delete spend limits with an Admin API credential.
///
/// On the wire: a JSON object with `"error_code": "spend_limits_admin_api_writes_not_enabled"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "spend_limits_admin_api_writes_not_enabled"))]
#[non_exhaustive]
pub struct BetaSpendLimitsAdminApiWritesNotEnabledErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaSpendLimitsAdminApiWritesNotEnabledErrorDetails {
    /// Returns the `error_code` field. It is normally `spend_limits_admin_api_writes_not_enabled`, but
    /// a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The RBAC Group is not one of the organization's groups.
///
/// On the wire: a JSON object with `"error_code": "rbac_group_not_found"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "rbac_group_not_found"))]
#[non_exhaustive]
pub struct BetaRbacGroupNotFoundErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaRbacGroupNotFoundErrorDetails {
    /// Returns the `error_code` field. It is normally `rbac_group_not_found`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// This RBAC Group has no Claude Code managed settings.
///
/// On the wire: a JSON object with `"error_code": "rbac_group_managed_settings_not_found"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "rbac_group_managed_settings_not_found"))]
#[non_exhaustive]
pub struct BetaRbacGroupManagedSettingsNotFoundErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaRbacGroupManagedSettingsNotFoundErrorDetails {
    /// Returns the `error_code` field. It is normally `rbac_group_managed_settings_not_found`, but a
    /// newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The RBAC Group order already has the most groups allowed. Delete another group's settings first.
///
/// On the wire: a JSON object with `"error_code": "rbac_group_order_limit_exceeded"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "rbac_group_order_limit_exceeded"))]
#[non_exhaustive]
pub struct BetaRbacGroupOrderLimitExceededErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaRbacGroupOrderLimitExceededErrorDetails {
    /// Returns the `error_code` field. It is normally `rbac_group_order_limit_exceeded`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The members waiting on the connector were denied, but the Connector Request Block could not be recorded.
/// Repeat the request to finish.
///
/// On the wire: a JSON object with `"error_code": "block_not_recorded"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "block_not_recorded"))]
#[non_exhaustive]
pub struct BetaBlockNotRecordedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaBlockNotRecordedErrorDetails {
    /// Returns the `error_code` field. It is normally `block_not_recorded`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The connector was enabled and the Connector Request approved, but its Connector Request Block could
/// not be removed. Repeat the request, or delete the block, to finish.
///
/// On the wire: a JSON object with `"error_code": "block_not_removed"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "block_not_removed"))]
#[non_exhaustive]
pub struct BetaBlockNotRemovedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaBlockNotRemovedErrorDetails {
    /// Returns the `error_code` field. It is normally `block_not_removed`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The tag key is archived. Values cannot be added to it, and a project's value for it can only be removed
/// or sent back unchanged.
///
/// On the wire: a JSON object with `"error_code": "tag_key_archived"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "tag_key_archived"))]
#[non_exhaustive]
pub struct BetaTagKeyArchivedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaTagKeyArchivedErrorDetails {
    /// Returns the `error_code` field. It is normally `tag_key_archived`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The tag key accepts any value, so this API does not list its values or add values to it. An owner
/// can switch it to a list in claude.ai's settings.
///
/// On the wire: a JSON object with `"error_code": "tag_key_not_list"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "tag_key_not_list"))]
#[non_exhaustive]
pub struct BetaTagKeyNotListErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaTagKeyNotListErrorDetails {
    /// Returns the `error_code` field. It is normally `tag_key_not_list`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The tag key accepts any value except the archived values on its list, and this is one of them, so
/// only a project that already has it can keep it. Use another value.
///
/// On the wire: a JSON object with `"error_code": "tag_value_archived"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "tag_value_archived"))]
#[non_exhaustive]
pub struct BetaTagValueArchivedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaTagValueArchivedErrorDetails {
    /// Returns the `error_code` field. It is normally `tag_value_archived`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The tag key accepts only its active listed values, or the value the project already has. Add the
/// value to the list first; an archived value must be made active again in claude.ai's settings.
///
/// On the wire: a JSON object with `"error_code": "tag_value_not_on_list"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "tag_value_not_on_list"))]
#[non_exhaustive]
pub struct BetaTagValueNotOnListErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaTagValueNotOnListErrorDetails {
    /// Returns the `error_code` field. It is normally `tag_value_not_on_list`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// A key in `tags` does not exactly match the name of one of the organization's tag keys (case-sensitive).
///
/// On the wire: a JSON object with `"error_code": "unknown_tag_key"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "unknown_tag_key"))]
#[non_exhaustive]
pub struct BetaUnknownTagKeyErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaUnknownTagKeyErrorDetails {
    /// Returns the `error_code` field. It is normally `unknown_tag_key`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The organization has reached its limit of settings documents, counting unused ones. An owner can remove
/// unused documents in claude.ai. Deleting a group's settings or clearing the default settings also
/// frees a document, if nothing else uses it. None of these works once the organization has also reached
/// its settings history limit.
///
/// On the wire: a JSON object with `"error_code": "settings_document_limit_exceeded"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "settings_document_limit_exceeded"))]
#[non_exhaustive]
pub struct BetaSettingsDocumentLimitExceededErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaSettingsDocumentLimitExceededErrorDetails {
    /// Returns the `error_code` field. It is normally `settings_document_limit_exceeded`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The organization has reached its settings history limit, a cap on stored versions of its settings
/// documents. Nothing in the API or claude.ai lowers the count, so contact support. Creating or deleting
/// group settings, creating or clearing the default settings, and reordering are refused. Changing the
/// mode still works, unless it would copy the organization settings into a new default.
///
/// On the wire: a JSON object with `"error_code": "settings_history_limit_exceeded"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "settings_history_limit_exceeded"))]
#[non_exhaustive]
pub struct BetaSettingsHistoryLimitExceededErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaSettingsHistoryLimitExceededErrorDetails {
    /// Returns the `error_code` field. It is normally `settings_history_limit_exceeded`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The Bundle has an attachment this API does not support editing, so the Bundle can be changed only
/// in claude.ai.
///
/// On the wire: a JSON object with `"error_code": "bundle_attachment_not_supported"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "bundle_attachment_not_supported"))]
#[non_exhaustive]
pub struct BetaBundleAttachmentNotSupportedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaBundleAttachmentNotSupportedErrorDetails {
    /// Returns the `error_code` field. It is normally `bundle_attachment_not_supported`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// This Bundle is managed in claude.ai and can't be changed through the API.
///
/// On the wire: a JSON object with `"error_code": "bundle_on_call"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "bundle_on_call"))]
#[non_exhaustive]
pub struct BetaBundleOnCallErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaBundleOnCallErrorDetails {
    /// Returns the `error_code` field. It is normally `bundle_on_call`, but a newer version of the API
    /// may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Changes through the Claude Tag API are not enabled for the organization.
///
/// On the wire: a JSON object with `"error_code": "claude_tag_writes_not_enabled"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "claude_tag_writes_not_enabled"))]
#[non_exhaustive]
pub struct BetaClaudeTagWritesNotEnabledErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaClaudeTagWritesNotEnabledErrorDetails {
    /// Returns the `error_code` field. It is normally `claude_tag_writes_not_enabled`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The organization's compliance configuration does not let Claude Tag store anything new.
///
/// On the wire: a JSON object with `"error_code": "compliance_configuration_restricted"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "compliance_configuration_restricted"))]
#[non_exhaustive]
pub struct BetaComplianceConfigurationRestrictedErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaComplianceConfigurationRestrictedErrorDetails {
    /// Returns the `error_code` field. It is normally `compliance_configuration_restricted`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The update adds an entry, and the list would hold more distinct entries than the limit.
///
/// On the wire: a JSON object with `"error_code": "plugin_limit_exceeded"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "plugin_limit_exceeded"))]
#[non_exhaustive]
pub struct BetaPluginLimitExceededErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaPluginLimitExceededErrorDetails {
    /// Returns the `error_code` field. It is normally `plugin_limit_exceeded`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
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

/// The update adds an entry, and the request or the Bundle would hold more than the limit.
///
/// On the wire: a JSON object with `"error_code": "repository_limit_exceeded"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "repository_limit_exceeded"))]
#[non_exhaustive]
pub struct BetaRepositoryLimitExceededErrorDetails {
    pub(crate) rest: Rest,
}

impl BetaRepositoryLimitExceededErrorDetails {
    /// Returns the `error_code` field. It is normally `repository_limit_exceeded`, but a newer version
    /// of the API may send another value.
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
