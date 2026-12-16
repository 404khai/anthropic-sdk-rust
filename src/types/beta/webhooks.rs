// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use wire_derive::{Object, Union};

use crate::{Timestamp, types::UnknownVariant, wire::Rest};

/// Carried by the [`BetaWebhookEventData::AgentArchived`] variant.
///
/// On the wire: a JSON object with `"type": "agent.archived"`.
///
/// [`BetaWebhookEventData::AgentArchived`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::AgentArchived
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.archived")]
#[non_exhaustive]
pub struct BetaWebhookAgentArchivedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the agent that triggered the event.
    pub agent_id: Option<String>,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::AgentCreated`] variant.
///
/// On the wire: a JSON object with `"type": "agent.created"`.
///
/// [`BetaWebhookEventData::AgentCreated`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::AgentCreated
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.created")]
#[non_exhaustive]
pub struct BetaWebhookAgentCreatedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the agent that triggered the event.
    pub agent_id: Option<String>,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::AgentDeleted`] variant.
///
/// On the wire: a JSON object with `"type": "agent.deleted"`.
///
/// [`BetaWebhookEventData::AgentDeleted`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::AgentDeleted
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.deleted")]
#[non_exhaustive]
pub struct BetaWebhookAgentDeletedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the agent that triggered the event.
    pub agent_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::AgentUpdated`] variant.
///
/// On the wire: a JSON object with `"type": "agent.updated"`.
///
/// [`BetaWebhookEventData::AgentUpdated`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::AgentUpdated
#[derive(Clone, Object)]
#[wire(reply, tag = "agent.updated")]
#[non_exhaustive]
pub struct BetaWebhookAgentUpdatedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the agent that triggered the event.
    pub agent_id: Option<String>,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::DeploymentArchived`] variant.
///
/// On the wire: a JSON object with `"type": "deployment.archived"`.
///
/// [`BetaWebhookEventData::DeploymentArchived`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::DeploymentArchived
#[derive(Clone, Object)]
#[wire(reply, tag = "deployment.archived")]
#[non_exhaustive]
pub struct BetaWebhookDeploymentArchivedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the deployment that triggered the event.
    pub deployment_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::DeploymentCreated`] variant.
///
/// On the wire: a JSON object with `"type": "deployment.created"`.
///
/// [`BetaWebhookEventData::DeploymentCreated`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::DeploymentCreated
#[derive(Clone, Object)]
#[wire(reply, tag = "deployment.created")]
#[non_exhaustive]
pub struct BetaWebhookDeploymentCreatedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the deployment that triggered the event.
    pub deployment_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::DeploymentDeleted`] variant.
///
/// On the wire: a JSON object with `"type": "deployment.deleted"`.
///
/// [`BetaWebhookEventData::DeploymentDeleted`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::DeploymentDeleted
#[derive(Clone, Object)]
#[wire(reply, tag = "deployment.deleted")]
#[non_exhaustive]
pub struct BetaWebhookDeploymentDeletedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the deployment that triggered the event.
    pub deployment_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::DeploymentPaused`] variant.
///
/// On the wire: a JSON object with `"type": "deployment.paused"`.
///
/// [`BetaWebhookEventData::DeploymentPaused`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::DeploymentPaused
#[derive(Clone, Object)]
#[wire(reply, tag = "deployment.paused")]
#[non_exhaustive]
pub struct BetaWebhookDeploymentPausedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the deployment that triggered the event.
    pub deployment_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::DeploymentRunFailed`] variant.
///
/// On the wire: a JSON object with `"type": "deployment_run.failed"`.
///
/// [`BetaWebhookEventData::DeploymentRunFailed`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::DeploymentRunFailed
#[derive(Clone, Object)]
#[wire(reply, tag = "deployment_run.failed")]
#[non_exhaustive]
pub struct BetaWebhookDeploymentRunFailedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the deployment run that triggered the event.
    pub deployment_run_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::DeploymentRunStarted`] variant.
///
/// On the wire: a JSON object with `"type": "deployment_run.started"`.
///
/// [`BetaWebhookEventData::DeploymentRunStarted`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::DeploymentRunStarted
#[derive(Clone, Object)]
#[wire(reply, tag = "deployment_run.started")]
#[non_exhaustive]
pub struct BetaWebhookDeploymentRunStartedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the deployment run that triggered the event.
    pub deployment_run_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::DeploymentRunSucceeded`] variant.
///
/// On the wire: a JSON object with `"type": "deployment_run.succeeded"`.
///
/// [`BetaWebhookEventData::DeploymentRunSucceeded`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::DeploymentRunSucceeded
#[derive(Clone, Object)]
#[wire(reply, tag = "deployment_run.succeeded")]
#[non_exhaustive]
pub struct BetaWebhookDeploymentRunSucceededEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the deployment run that triggered the event.
    pub deployment_run_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::DeploymentUnpaused`] variant.
///
/// On the wire: a JSON object with `"type": "deployment.unpaused"`.
///
/// [`BetaWebhookEventData::DeploymentUnpaused`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::DeploymentUnpaused
#[derive(Clone, Object)]
#[wire(reply, tag = "deployment.unpaused")]
#[non_exhaustive]
pub struct BetaWebhookDeploymentUnpausedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the deployment that triggered the event.
    pub deployment_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::DeploymentUpdated`] variant.
///
/// On the wire: a JSON object with `"type": "deployment.updated"`.
///
/// [`BetaWebhookEventData::DeploymentUpdated`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::DeploymentUpdated
#[derive(Clone, Object)]
#[wire(reply, tag = "deployment.updated")]
#[non_exhaustive]
pub struct BetaWebhookDeploymentUpdatedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the deployment that triggered the event.
    pub deployment_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::EnvironmentArchived`] variant.
///
/// On the wire: a JSON object with `"type": "environment.archived"`.
///
/// [`BetaWebhookEventData::EnvironmentArchived`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::EnvironmentArchived
#[derive(Clone, Object)]
#[wire(reply, tag = "environment.archived")]
#[non_exhaustive]
pub struct BetaWebhookEnvironmentArchivedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the environment that triggered the event.
    pub environment_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::EnvironmentCreated`] variant.
///
/// On the wire: a JSON object with `"type": "environment.created"`.
///
/// [`BetaWebhookEventData::EnvironmentCreated`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::EnvironmentCreated
#[derive(Clone, Object)]
#[wire(reply, tag = "environment.created")]
#[non_exhaustive]
pub struct BetaWebhookEnvironmentCreatedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the environment that triggered the event.
    pub environment_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::EnvironmentDeleted`] variant.
///
/// On the wire: a JSON object with `"type": "environment.deleted"`.
///
/// [`BetaWebhookEventData::EnvironmentDeleted`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::EnvironmentDeleted
#[derive(Clone, Object)]
#[wire(reply, tag = "environment.deleted")]
#[non_exhaustive]
pub struct BetaWebhookEnvironmentDeletedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the environment that triggered the event.
    pub environment_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::EnvironmentUpdated`] variant.
///
/// On the wire: a JSON object with `"type": "environment.updated"`.
///
/// [`BetaWebhookEventData::EnvironmentUpdated`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::EnvironmentUpdated
#[derive(Clone, Object)]
#[wire(reply, tag = "environment.updated")]
#[non_exhaustive]
pub struct BetaWebhookEnvironmentUpdatedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the environment that triggered the event.
    pub environment_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// The request body of every webhook delivery.
///
/// On the wire: a JSON object with `"type": "event"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "event")]
#[non_exhaustive]
pub struct BetaWebhookEvent {
    /// Unique event identifier for idempotency.
    pub id: String,
    /// RFC 3339 timestamp when the event occurred.
    pub created_at: Timestamp,
    /// The `data` field.
    #[wire(lazy)]
    pub data: BetaWebhookEventData,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaWebhookEvent::data`] field.
///
/// [`BetaWebhookEvent::data`]: field@crate::types::beta::webhooks::BetaWebhookEvent::data
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaWebhookEventData {
    /// `"type": "session.created"`
    #[doc(alias = "session.created")]
    #[wire("session.created")]
    SessionCreated(BetaWebhookSessionCreatedEventData),
    /// `"type": "session.pending"`
    #[doc(alias = "session.pending")]
    #[wire("session.pending")]
    SessionPending(BetaWebhookSessionPendingEventData),
    /// `"type": "session.running"`
    #[doc(alias = "session.running")]
    #[wire("session.running")]
    SessionRunning(BetaWebhookSessionRunningEventData),
    /// `"type": "session.idled"`
    #[doc(alias = "session.idled")]
    #[wire("session.idled")]
    SessionIdled(BetaWebhookSessionIdledEventData),
    /// `"type": "session.requires_action"`
    #[doc(alias = "session.requires_action")]
    #[wire("session.requires_action")]
    SessionRequiresAction(BetaWebhookSessionRequiresActionEventData),
    /// `"type": "session.archived"`
    #[doc(alias = "session.archived")]
    #[wire("session.archived")]
    SessionArchived(BetaWebhookSessionArchivedEventData),
    /// `"type": "session.deleted"`
    #[doc(alias = "session.deleted")]
    #[wire("session.deleted")]
    SessionDeleted(BetaWebhookSessionDeletedEventData),
    /// `"type": "session.status_rescheduled"`
    #[doc(alias = "session.status_rescheduled")]
    #[wire("session.status_rescheduled")]
    SessionStatusRescheduled(BetaWebhookSessionStatusRescheduledEventData),
    /// `"type": "session.status_run_started"`
    #[doc(alias = "session.status_run_started")]
    #[wire("session.status_run_started")]
    SessionStatusRunStarted(BetaWebhookSessionStatusRunStartedEventData),
    /// `"type": "session.status_idled"`
    #[doc(alias = "session.status_idled")]
    #[wire("session.status_idled")]
    SessionStatusIdled(BetaWebhookSessionStatusIdledEventData),
    /// `"type": "session.status_terminated"`
    #[doc(alias = "session.status_terminated")]
    #[wire("session.status_terminated")]
    SessionStatusTerminated(BetaWebhookSessionStatusTerminatedEventData),
    /// `"type": "session.thread_created"`
    #[doc(alias = "session.thread_created")]
    #[wire("session.thread_created")]
    SessionThreadCreated(BetaWebhookSessionThreadCreatedEventData),
    /// `"type": "session.thread_idled"`
    #[doc(alias = "session.thread_idled")]
    #[wire("session.thread_idled")]
    SessionThreadIdled(BetaWebhookSessionThreadIdledEventData),
    /// `"type": "session.thread_terminated"`
    #[doc(alias = "session.thread_terminated")]
    #[wire("session.thread_terminated")]
    SessionThreadTerminated(BetaWebhookSessionThreadTerminatedEventData),
    /// `"type": "session.outcome_evaluation_ended"`
    #[doc(alias = "session.outcome_evaluation_ended")]
    #[wire("session.outcome_evaluation_ended")]
    SessionOutcomeEvaluationEnded(BetaWebhookSessionOutcomeEvaluationEndedEventData),
    /// `"type": "vault.created"`
    #[doc(alias = "vault.created")]
    #[wire("vault.created")]
    VaultCreated(BetaWebhookVaultCreatedEventData),
    /// `"type": "vault.archived"`
    #[doc(alias = "vault.archived")]
    #[wire("vault.archived")]
    VaultArchived(BetaWebhookVaultArchivedEventData),
    /// `"type": "vault.deleted"`
    #[doc(alias = "vault.deleted")]
    #[wire("vault.deleted")]
    VaultDeleted(BetaWebhookVaultDeletedEventData),
    /// `"type": "vault_credential.created"`
    #[doc(alias = "vault_credential.created")]
    #[wire("vault_credential.created")]
    VaultCredentialCreated(BetaWebhookVaultCredentialCreatedEventData),
    /// `"type": "vault_credential.archived"`
    #[doc(alias = "vault_credential.archived")]
    #[wire("vault_credential.archived")]
    VaultCredentialArchived(BetaWebhookVaultCredentialArchivedEventData),
    /// `"type": "vault_credential.deleted"`
    #[doc(alias = "vault_credential.deleted")]
    #[wire("vault_credential.deleted")]
    VaultCredentialDeleted(BetaWebhookVaultCredentialDeletedEventData),
    /// `"type": "vault_credential.refresh_failed"`
    #[doc(alias = "vault_credential.refresh_failed")]
    #[wire("vault_credential.refresh_failed")]
    VaultCredentialRefreshFailed(BetaWebhookVaultCredentialRefreshFailedEventData),
    /// `"type": "session.updated"`
    #[doc(alias = "session.updated")]
    #[wire("session.updated")]
    SessionUpdated(BetaWebhookSessionUpdatedEventData),
    /// `"type": "agent.created"`
    #[doc(alias = "agent.created")]
    #[wire("agent.created")]
    AgentCreated(BetaWebhookAgentCreatedEventData),
    /// `"type": "agent.archived"`
    #[doc(alias = "agent.archived")]
    #[wire("agent.archived")]
    AgentArchived(BetaWebhookAgentArchivedEventData),
    /// `"type": "agent.deleted"`
    #[doc(alias = "agent.deleted")]
    #[wire("agent.deleted")]
    AgentDeleted(BetaWebhookAgentDeletedEventData),
    /// `"type": "deployment.paused"`
    #[doc(alias = "deployment.paused")]
    #[wire("deployment.paused")]
    DeploymentPaused(BetaWebhookDeploymentPausedEventData),
    /// `"type": "deployment_run.failed"`
    #[doc(alias = "deployment_run.failed")]
    #[wire("deployment_run.failed")]
    DeploymentRunFailed(BetaWebhookDeploymentRunFailedEventData),
    /// `"type": "deployment.created"`
    #[doc(alias = "deployment.created")]
    #[wire("deployment.created")]
    DeploymentCreated(BetaWebhookDeploymentCreatedEventData),
    /// `"type": "deployment.updated"`
    #[doc(alias = "deployment.updated")]
    #[wire("deployment.updated")]
    DeploymentUpdated(BetaWebhookDeploymentUpdatedEventData),
    /// `"type": "deployment.unpaused"`
    #[doc(alias = "deployment.unpaused")]
    #[wire("deployment.unpaused")]
    DeploymentUnpaused(BetaWebhookDeploymentUnpausedEventData),
    /// `"type": "agent.updated"`
    #[doc(alias = "agent.updated")]
    #[wire("agent.updated")]
    AgentUpdated(BetaWebhookAgentUpdatedEventData),
    /// `"type": "deployment.archived"`
    #[doc(alias = "deployment.archived")]
    #[wire("deployment.archived")]
    DeploymentArchived(BetaWebhookDeploymentArchivedEventData),
    /// `"type": "deployment_run.started"`
    #[doc(alias = "deployment_run.started")]
    #[wire("deployment_run.started")]
    DeploymentRunStarted(BetaWebhookDeploymentRunStartedEventData),
    /// `"type": "deployment.deleted"`
    #[doc(alias = "deployment.deleted")]
    #[wire("deployment.deleted")]
    DeploymentDeleted(BetaWebhookDeploymentDeletedEventData),
    /// `"type": "deployment_run.succeeded"`
    #[doc(alias = "deployment_run.succeeded")]
    #[wire("deployment_run.succeeded")]
    DeploymentRunSucceeded(BetaWebhookDeploymentRunSucceededEventData),
    /// `"type": "environment.created"`
    #[doc(alias = "environment.created")]
    #[wire("environment.created")]
    EnvironmentCreated(BetaWebhookEnvironmentCreatedEventData),
    /// `"type": "environment.updated"`
    #[doc(alias = "environment.updated")]
    #[wire("environment.updated")]
    EnvironmentUpdated(BetaWebhookEnvironmentUpdatedEventData),
    /// `"type": "environment.archived"`
    #[doc(alias = "environment.archived")]
    #[wire("environment.archived")]
    EnvironmentArchived(BetaWebhookEnvironmentArchivedEventData),
    /// `"type": "environment.deleted"`
    #[doc(alias = "environment.deleted")]
    #[wire("environment.deleted")]
    EnvironmentDeleted(BetaWebhookEnvironmentDeletedEventData),
    /// `"type": "memory_store.created"`
    #[doc(alias = "memory_store.created")]
    #[wire("memory_store.created")]
    MemoryStoreCreated(BetaWebhookMemoryStoreCreatedEventData),
    /// `"type": "memory_store.archived"`
    #[doc(alias = "memory_store.archived")]
    #[wire("memory_store.archived")]
    MemoryStoreArchived(BetaWebhookMemoryStoreArchivedEventData),
    /// `"type": "memory_store.deleted"`
    #[doc(alias = "memory_store.deleted")]
    #[wire("memory_store.deleted")]
    MemoryStoreDeleted(BetaWebhookMemoryStoreDeletedEventData),
    /// `"type": "session.budget_reached"`
    #[doc(alias = "session.budget_reached")]
    #[wire("session.budget_reached")]
    SessionBudgetReached(BetaWebhookSessionBudgetReachedEventData),
    /// `"type": "user_profile.enforcement_action_opened"`
    #[doc(alias = "user_profile.enforcement_action_opened")]
    #[wire("user_profile.enforcement_action_opened")]
    UserProfileEnforcementActionOpened(BetaWebhookUserProfileEnforcementActionOpenedEventData),
    /// `"type": "user_profile.enforcement_action_resolved"`
    #[doc(alias = "user_profile.enforcement_action_resolved")]
    #[wire("user_profile.enforcement_action_resolved")]
    UserProfileEnforcementActionResolved(BetaWebhookUserProfileEnforcementActionResolvedEventData),
    /// `"type": "user_profile.program_status_updated"`
    #[doc(alias = "user_profile.program_status_updated")]
    #[wire("user_profile.program_status_updated")]
    UserProfileProgramStatusUpdated(BetaWebhookUserProfileProgramStatusUpdatedEventData),
    /// `"type": "external_key.failed"`
    #[doc(alias = "external_key.failed")]
    #[wire("external_key.failed")]
    ExternalKeyFailed(BetaWebhookExternalKeyFailedEventData),
    /// `"type": "external_key.recovered"`
    #[doc(alias = "external_key.recovered")]
    #[wire("external_key.recovered")]
    ExternalKeyRecovered(BetaWebhookExternalKeyRecoveredEventData),
    /// `"type": "external_storage.failed"`
    #[doc(alias = "external_storage.failed")]
    #[wire("external_storage.failed")]
    ExternalStorageFailed(BetaWebhookExternalStorageFailedEventData),
    /// `"type": "external_storage.recovered"`
    #[doc(alias = "external_storage.recovered")]
    #[wire("external_storage.recovered")]
    ExternalStorageRecovered(BetaWebhookExternalStorageRecoveredEventData),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaWebhookEventData {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::SessionCreated(_) => "session.created",
            Self::SessionPending(_) => "session.pending",
            Self::SessionRunning(_) => "session.running",
            Self::SessionIdled(_) => "session.idled",
            Self::SessionRequiresAction(_) => "session.requires_action",
            Self::SessionArchived(_) => "session.archived",
            Self::SessionDeleted(_) => "session.deleted",
            Self::SessionStatusRescheduled(_) => "session.status_rescheduled",
            Self::SessionStatusRunStarted(_) => "session.status_run_started",
            Self::SessionStatusIdled(_) => "session.status_idled",
            Self::SessionStatusTerminated(_) => "session.status_terminated",
            Self::SessionThreadCreated(_) => "session.thread_created",
            Self::SessionThreadIdled(_) => "session.thread_idled",
            Self::SessionThreadTerminated(_) => "session.thread_terminated",
            Self::SessionOutcomeEvaluationEnded(_) => "session.outcome_evaluation_ended",
            Self::VaultCreated(_) => "vault.created",
            Self::VaultArchived(_) => "vault.archived",
            Self::VaultDeleted(_) => "vault.deleted",
            Self::VaultCredentialCreated(_) => "vault_credential.created",
            Self::VaultCredentialArchived(_) => "vault_credential.archived",
            Self::VaultCredentialDeleted(_) => "vault_credential.deleted",
            Self::VaultCredentialRefreshFailed(_) => "vault_credential.refresh_failed",
            Self::SessionUpdated(_) => "session.updated",
            Self::AgentCreated(_) => "agent.created",
            Self::AgentArchived(_) => "agent.archived",
            Self::AgentDeleted(_) => "agent.deleted",
            Self::DeploymentPaused(_) => "deployment.paused",
            Self::DeploymentRunFailed(_) => "deployment_run.failed",
            Self::DeploymentCreated(_) => "deployment.created",
            Self::DeploymentUpdated(_) => "deployment.updated",
            Self::DeploymentUnpaused(_) => "deployment.unpaused",
            Self::AgentUpdated(_) => "agent.updated",
            Self::DeploymentArchived(_) => "deployment.archived",
            Self::DeploymentRunStarted(_) => "deployment_run.started",
            Self::DeploymentDeleted(_) => "deployment.deleted",
            Self::DeploymentRunSucceeded(_) => "deployment_run.succeeded",
            Self::EnvironmentCreated(_) => "environment.created",
            Self::EnvironmentUpdated(_) => "environment.updated",
            Self::EnvironmentArchived(_) => "environment.archived",
            Self::EnvironmentDeleted(_) => "environment.deleted",
            Self::MemoryStoreCreated(_) => "memory_store.created",
            Self::MemoryStoreArchived(_) => "memory_store.archived",
            Self::MemoryStoreDeleted(_) => "memory_store.deleted",
            Self::SessionBudgetReached(_) => "session.budget_reached",
            Self::UserProfileEnforcementActionOpened(_) => "user_profile.enforcement_action_opened",
            Self::UserProfileEnforcementActionResolved(_) => {
                "user_profile.enforcement_action_resolved"
            }
            Self::UserProfileProgramStatusUpdated(_) => "user_profile.program_status_updated",
            Self::ExternalKeyFailed(_) => "external_key.failed",
            Self::ExternalKeyRecovered(_) => "external_key.recovered",
            Self::ExternalStorageFailed(_) => "external_storage.failed",
            Self::ExternalStorageRecovered(_) => "external_storage.recovered",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    #[must_use]
    #[inline]
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::SessionCreated(value) => Some(value.id.as_str()),
            Self::SessionPending(value) => Some(value.id.as_str()),
            Self::SessionRunning(value) => Some(value.id.as_str()),
            Self::SessionIdled(value) => Some(value.id.as_str()),
            Self::SessionRequiresAction(value) => Some(value.id.as_str()),
            Self::SessionArchived(value) => Some(value.id.as_str()),
            Self::SessionDeleted(value) => Some(value.id.as_str()),
            Self::SessionStatusRescheduled(value) => Some(value.id.as_str()),
            Self::SessionStatusRunStarted(value) => Some(value.id.as_str()),
            Self::SessionStatusIdled(value) => Some(value.id.as_str()),
            Self::SessionStatusTerminated(value) => Some(value.id.as_str()),
            Self::SessionThreadCreated(value) => Some(value.id.as_str()),
            Self::SessionThreadIdled(value) => Some(value.id.as_str()),
            Self::SessionThreadTerminated(value) => Some(value.id.as_str()),
            Self::SessionOutcomeEvaluationEnded(value) => Some(value.id.as_str()),
            Self::VaultCreated(value) => Some(value.id.as_str()),
            Self::VaultArchived(value) => Some(value.id.as_str()),
            Self::VaultDeleted(value) => Some(value.id.as_str()),
            Self::VaultCredentialCreated(value) => Some(value.id.as_str()),
            Self::VaultCredentialArchived(value) => Some(value.id.as_str()),
            Self::VaultCredentialDeleted(value) => Some(value.id.as_str()),
            Self::VaultCredentialRefreshFailed(value) => Some(value.id.as_str()),
            Self::SessionUpdated(value) => Some(value.id.as_str()),
            Self::AgentCreated(value) => Some(value.id.as_str()),
            Self::AgentArchived(value) => Some(value.id.as_str()),
            Self::AgentDeleted(value) => Some(value.id.as_str()),
            Self::DeploymentPaused(value) => Some(value.id.as_str()),
            Self::DeploymentRunFailed(value) => Some(value.id.as_str()),
            Self::DeploymentCreated(value) => Some(value.id.as_str()),
            Self::DeploymentUpdated(value) => Some(value.id.as_str()),
            Self::DeploymentUnpaused(value) => Some(value.id.as_str()),
            Self::AgentUpdated(value) => Some(value.id.as_str()),
            Self::DeploymentArchived(value) => Some(value.id.as_str()),
            Self::DeploymentRunStarted(value) => Some(value.id.as_str()),
            Self::DeploymentDeleted(value) => Some(value.id.as_str()),
            Self::DeploymentRunSucceeded(value) => Some(value.id.as_str()),
            Self::EnvironmentCreated(value) => Some(value.id.as_str()),
            Self::EnvironmentUpdated(value) => Some(value.id.as_str()),
            Self::EnvironmentArchived(value) => Some(value.id.as_str()),
            Self::EnvironmentDeleted(value) => Some(value.id.as_str()),
            Self::MemoryStoreCreated(value) => Some(value.id.as_str()),
            Self::MemoryStoreArchived(value) => Some(value.id.as_str()),
            Self::MemoryStoreDeleted(value) => Some(value.id.as_str()),
            Self::SessionBudgetReached(value) => Some(value.id.as_str()),
            Self::UserProfileEnforcementActionOpened(value) => Some(value.id.as_str()),
            Self::UserProfileEnforcementActionResolved(value) => Some(value.id.as_str()),
            Self::UserProfileProgramStatusUpdated(value) => Some(value.id.as_str()),
            Self::ExternalKeyFailed(value) => Some(value.id.as_str()),
            Self::ExternalKeyRecovered(value) => Some(value.id.as_str()),
            Self::ExternalStorageFailed(value) => Some(value.id.as_str()),
            Self::ExternalStorageRecovered(value) => Some(value.id.as_str()),
            Self::Unknown(value) => value.as_json()["id"].as_str(),
        }
    }

    /// Returns the variant's `organization_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn organization_id(&self) -> Option<&str> {
        match self {
            Self::SessionCreated(value) => Some(value.organization_id.as_str()),
            Self::SessionPending(value) => Some(value.organization_id.as_str()),
            Self::SessionRunning(value) => Some(value.organization_id.as_str()),
            Self::SessionIdled(value) => Some(value.organization_id.as_str()),
            Self::SessionRequiresAction(value) => Some(value.organization_id.as_str()),
            Self::SessionArchived(value) => Some(value.organization_id.as_str()),
            Self::SessionDeleted(value) => Some(value.organization_id.as_str()),
            Self::SessionStatusRescheduled(value) => Some(value.organization_id.as_str()),
            Self::SessionStatusRunStarted(value) => Some(value.organization_id.as_str()),
            Self::SessionStatusIdled(value) => Some(value.organization_id.as_str()),
            Self::SessionStatusTerminated(value) => Some(value.organization_id.as_str()),
            Self::SessionThreadCreated(value) => Some(value.organization_id.as_str()),
            Self::SessionThreadIdled(value) => Some(value.organization_id.as_str()),
            Self::SessionThreadTerminated(value) => Some(value.organization_id.as_str()),
            Self::SessionOutcomeEvaluationEnded(value) => Some(value.organization_id.as_str()),
            Self::VaultCreated(value) => Some(value.organization_id.as_str()),
            Self::VaultArchived(value) => Some(value.organization_id.as_str()),
            Self::VaultDeleted(value) => Some(value.organization_id.as_str()),
            Self::VaultCredentialCreated(value) => Some(value.organization_id.as_str()),
            Self::VaultCredentialArchived(value) => Some(value.organization_id.as_str()),
            Self::VaultCredentialDeleted(value) => Some(value.organization_id.as_str()),
            Self::VaultCredentialRefreshFailed(value) => Some(value.organization_id.as_str()),
            Self::SessionUpdated(value) => Some(value.organization_id.as_str()),
            Self::AgentCreated(value) => Some(value.organization_id.as_str()),
            Self::AgentArchived(value) => Some(value.organization_id.as_str()),
            Self::AgentDeleted(value) => Some(value.organization_id.as_str()),
            Self::DeploymentPaused(value) => Some(value.organization_id.as_str()),
            Self::DeploymentRunFailed(value) => Some(value.organization_id.as_str()),
            Self::DeploymentCreated(value) => Some(value.organization_id.as_str()),
            Self::DeploymentUpdated(value) => Some(value.organization_id.as_str()),
            Self::DeploymentUnpaused(value) => Some(value.organization_id.as_str()),
            Self::AgentUpdated(value) => Some(value.organization_id.as_str()),
            Self::DeploymentArchived(value) => Some(value.organization_id.as_str()),
            Self::DeploymentRunStarted(value) => Some(value.organization_id.as_str()),
            Self::DeploymentDeleted(value) => Some(value.organization_id.as_str()),
            Self::DeploymentRunSucceeded(value) => Some(value.organization_id.as_str()),
            Self::EnvironmentCreated(value) => Some(value.organization_id.as_str()),
            Self::EnvironmentUpdated(value) => Some(value.organization_id.as_str()),
            Self::EnvironmentArchived(value) => Some(value.organization_id.as_str()),
            Self::EnvironmentDeleted(value) => Some(value.organization_id.as_str()),
            Self::MemoryStoreCreated(value) => Some(value.organization_id.as_str()),
            Self::MemoryStoreArchived(value) => Some(value.organization_id.as_str()),
            Self::MemoryStoreDeleted(value) => Some(value.organization_id.as_str()),
            Self::SessionBudgetReached(value) => Some(value.organization_id.as_str()),
            Self::UserProfileEnforcementActionOpened(value) => Some(value.organization_id.as_str()),
            Self::UserProfileEnforcementActionResolved(value) => {
                Some(value.organization_id.as_str())
            }
            Self::UserProfileProgramStatusUpdated(value) => Some(value.organization_id.as_str()),
            Self::ExternalKeyFailed(value) => Some(value.organization_id.as_str()),
            Self::ExternalKeyRecovered(value) => Some(value.organization_id.as_str()),
            Self::ExternalStorageFailed(value) => Some(value.organization_id.as_str()),
            Self::ExternalStorageRecovered(value) => Some(value.organization_id.as_str()),
            Self::Unknown(value) => value.as_json()["organization_id"].as_str(),
        }
    }

    /// Returns the variant's `session_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn session_id(&self) -> Option<&str> {
        match self {
            Self::SessionCreated(value) => Some(value.session_id.as_str()),
            Self::SessionPending(value) => Some(value.session_id.as_str()),
            Self::SessionRunning(value) => Some(value.session_id.as_str()),
            Self::SessionIdled(value) => Some(value.session_id.as_str()),
            Self::SessionRequiresAction(value) => Some(value.session_id.as_str()),
            Self::SessionArchived(value) => Some(value.session_id.as_str()),
            Self::SessionDeleted(value) => value.session_id.as_deref(),
            Self::SessionStatusRescheduled(value) => value.session_id.as_deref(),
            Self::SessionStatusRunStarted(value) => value.session_id.as_deref(),
            Self::SessionStatusIdled(value) => value.session_id.as_deref(),
            Self::SessionStatusTerminated(value) => value.session_id.as_deref(),
            Self::SessionThreadCreated(value) => value.session_id.as_deref(),
            Self::SessionThreadIdled(value) => value.session_id.as_deref(),
            Self::SessionThreadTerminated(value) => value.session_id.as_deref(),
            Self::SessionOutcomeEvaluationEnded(value) => Some(value.session_id.as_str()),
            Self::SessionUpdated(value) => value.session_id.as_deref(),
            Self::SessionBudgetReached(value) => value.session_id.as_deref(),
            Self::Unknown(value) => value.as_json()["session_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `workspace_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn workspace_id(&self) -> Option<&str> {
        match self {
            Self::SessionCreated(value) => Some(value.workspace_id.as_str()),
            Self::SessionPending(value) => Some(value.workspace_id.as_str()),
            Self::SessionRunning(value) => Some(value.workspace_id.as_str()),
            Self::SessionIdled(value) => Some(value.workspace_id.as_str()),
            Self::SessionRequiresAction(value) => Some(value.workspace_id.as_str()),
            Self::SessionArchived(value) => Some(value.workspace_id.as_str()),
            Self::SessionDeleted(value) => Some(value.workspace_id.as_str()),
            Self::SessionStatusRescheduled(value) => Some(value.workspace_id.as_str()),
            Self::SessionStatusRunStarted(value) => Some(value.workspace_id.as_str()),
            Self::SessionStatusIdled(value) => Some(value.workspace_id.as_str()),
            Self::SessionStatusTerminated(value) => Some(value.workspace_id.as_str()),
            Self::SessionThreadCreated(value) => Some(value.workspace_id.as_str()),
            Self::SessionThreadIdled(value) => Some(value.workspace_id.as_str()),
            Self::SessionThreadTerminated(value) => Some(value.workspace_id.as_str()),
            Self::SessionOutcomeEvaluationEnded(value) => Some(value.workspace_id.as_str()),
            Self::VaultCreated(value) => Some(value.workspace_id.as_str()),
            Self::VaultArchived(value) => Some(value.workspace_id.as_str()),
            Self::VaultDeleted(value) => Some(value.workspace_id.as_str()),
            Self::VaultCredentialCreated(value) => Some(value.workspace_id.as_str()),
            Self::VaultCredentialArchived(value) => Some(value.workspace_id.as_str()),
            Self::VaultCredentialDeleted(value) => Some(value.workspace_id.as_str()),
            Self::VaultCredentialRefreshFailed(value) => Some(value.workspace_id.as_str()),
            Self::SessionUpdated(value) => Some(value.workspace_id.as_str()),
            Self::AgentCreated(value) => Some(value.workspace_id.as_str()),
            Self::AgentArchived(value) => Some(value.workspace_id.as_str()),
            Self::AgentDeleted(value) => Some(value.workspace_id.as_str()),
            Self::DeploymentPaused(value) => Some(value.workspace_id.as_str()),
            Self::DeploymentRunFailed(value) => Some(value.workspace_id.as_str()),
            Self::DeploymentCreated(value) => Some(value.workspace_id.as_str()),
            Self::DeploymentUpdated(value) => Some(value.workspace_id.as_str()),
            Self::DeploymentUnpaused(value) => Some(value.workspace_id.as_str()),
            Self::AgentUpdated(value) => Some(value.workspace_id.as_str()),
            Self::DeploymentArchived(value) => Some(value.workspace_id.as_str()),
            Self::DeploymentRunStarted(value) => Some(value.workspace_id.as_str()),
            Self::DeploymentDeleted(value) => Some(value.workspace_id.as_str()),
            Self::DeploymentRunSucceeded(value) => Some(value.workspace_id.as_str()),
            Self::EnvironmentCreated(value) => Some(value.workspace_id.as_str()),
            Self::EnvironmentUpdated(value) => Some(value.workspace_id.as_str()),
            Self::EnvironmentArchived(value) => Some(value.workspace_id.as_str()),
            Self::EnvironmentDeleted(value) => Some(value.workspace_id.as_str()),
            Self::MemoryStoreCreated(value) => Some(value.workspace_id.as_str()),
            Self::MemoryStoreArchived(value) => Some(value.workspace_id.as_str()),
            Self::MemoryStoreDeleted(value) => Some(value.workspace_id.as_str()),
            Self::SessionBudgetReached(value) => Some(value.workspace_id.as_str()),
            Self::Unknown(value) => value.as_json()["workspace_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `session_thread_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn session_thread_id(&self) -> Option<&str> {
        match self {
            Self::SessionThreadCreated(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadIdled(value) => Some(value.session_thread_id.as_str()),
            Self::SessionThreadTerminated(value) => Some(value.session_thread_id.as_str()),
            Self::Unknown(value) => value.as_json()["session_thread_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `vault_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn vault_id(&self) -> Option<&str> {
        match self {
            Self::VaultCreated(value) => Some(value.vault_id.as_str()),
            Self::VaultArchived(value) => Some(value.vault_id.as_str()),
            Self::VaultDeleted(value) => Some(value.vault_id.as_str()),
            Self::VaultCredentialCreated(value) => Some(value.vault_id.as_str()),
            Self::VaultCredentialArchived(value) => Some(value.vault_id.as_str()),
            Self::VaultCredentialDeleted(value) => Some(value.vault_id.as_str()),
            Self::VaultCredentialRefreshFailed(value) => Some(value.vault_id.as_str()),
            Self::Unknown(value) => value.as_json()["vault_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `vault_credential_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn vault_credential_id(&self) -> Option<&str> {
        match self {
            Self::VaultCredentialCreated(value) => Some(value.vault_credential_id.as_str()),
            Self::VaultCredentialArchived(value) => Some(value.vault_credential_id.as_str()),
            Self::VaultCredentialDeleted(value) => Some(value.vault_credential_id.as_str()),
            Self::VaultCredentialRefreshFailed(value) => Some(value.vault_credential_id.as_str()),
            Self::Unknown(value) => value.as_json()["vault_credential_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `agent_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn agent_id(&self) -> Option<&str> {
        match self {
            Self::AgentCreated(value) => value.agent_id.as_deref(),
            Self::AgentArchived(value) => value.agent_id.as_deref(),
            Self::AgentDeleted(value) => Some(value.agent_id.as_str()),
            Self::AgentUpdated(value) => value.agent_id.as_deref(),
            Self::Unknown(value) => value.as_json()["agent_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `deployment_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn deployment_id(&self) -> Option<&str> {
        match self {
            Self::DeploymentPaused(value) => Some(value.deployment_id.as_str()),
            Self::DeploymentCreated(value) => Some(value.deployment_id.as_str()),
            Self::DeploymentUpdated(value) => Some(value.deployment_id.as_str()),
            Self::DeploymentUnpaused(value) => Some(value.deployment_id.as_str()),
            Self::DeploymentArchived(value) => Some(value.deployment_id.as_str()),
            Self::DeploymentDeleted(value) => Some(value.deployment_id.as_str()),
            Self::Unknown(value) => value.as_json()["deployment_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `deployment_run_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn deployment_run_id(&self) -> Option<&str> {
        match self {
            Self::DeploymentRunFailed(value) => Some(value.deployment_run_id.as_str()),
            Self::DeploymentRunStarted(value) => Some(value.deployment_run_id.as_str()),
            Self::DeploymentRunSucceeded(value) => Some(value.deployment_run_id.as_str()),
            Self::Unknown(value) => value.as_json()["deployment_run_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `environment_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn environment_id(&self) -> Option<&str> {
        match self {
            Self::EnvironmentCreated(value) => Some(value.environment_id.as_str()),
            Self::EnvironmentUpdated(value) => Some(value.environment_id.as_str()),
            Self::EnvironmentArchived(value) => Some(value.environment_id.as_str()),
            Self::EnvironmentDeleted(value) => Some(value.environment_id.as_str()),
            Self::Unknown(value) => value.as_json()["environment_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `memory_store_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn memory_store_id(&self) -> Option<&str> {
        match self {
            Self::MemoryStoreCreated(value) => value.memory_store_id.as_deref(),
            Self::MemoryStoreArchived(value) => value.memory_store_id.as_deref(),
            Self::MemoryStoreDeleted(value) => value.memory_store_id.as_deref(),
            Self::Unknown(value) => value.as_json()["memory_store_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `enforcement_action_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn enforcement_action_id(&self) -> Option<&str> {
        match self {
            Self::UserProfileEnforcementActionOpened(value) => {
                Some(value.enforcement_action_id.as_str())
            }
            Self::UserProfileEnforcementActionResolved(value) => {
                Some(value.enforcement_action_id.as_str())
            }
            Self::Unknown(value) => value.as_json()["enforcement_action_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `user_profile_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn user_profile_id(&self) -> Option<&str> {
        match self {
            Self::UserProfileEnforcementActionOpened(value) => Some(value.user_profile_id.as_str()),
            Self::UserProfileEnforcementActionResolved(value) => {
                Some(value.user_profile_id.as_str())
            }
            Self::UserProfileProgramStatusUpdated(value) => Some(value.user_profile_id.as_str()),
            Self::Unknown(value) => value.as_json()["user_profile_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `external_key_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn external_key_id(&self) -> Option<&str> {
        match self {
            Self::ExternalKeyFailed(value) => Some(value.external_key_id.as_str()),
            Self::ExternalKeyRecovered(value) => Some(value.external_key_id.as_str()),
            Self::Unknown(value) => value.as_json()["external_key_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `external_storage_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn external_storage_id(&self) -> Option<&str> {
        match self {
            Self::ExternalStorageFailed(value) => Some(value.external_storage_id.as_str()),
            Self::ExternalStorageRecovered(value) => Some(value.external_storage_id.as_str()),
            Self::Unknown(value) => value.as_json()["external_storage_id"].as_str(),
            _ => None,
        }
    }
}

impl From<BetaWebhookSessionCreatedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionCreatedEventData) -> Self {
        Self::SessionCreated(value)
    }
}

impl From<BetaWebhookSessionPendingEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionPendingEventData) -> Self {
        Self::SessionPending(value)
    }
}

impl From<BetaWebhookSessionRunningEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionRunningEventData) -> Self {
        Self::SessionRunning(value)
    }
}

impl From<BetaWebhookSessionIdledEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionIdledEventData) -> Self {
        Self::SessionIdled(value)
    }
}

impl From<BetaWebhookSessionRequiresActionEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionRequiresActionEventData) -> Self {
        Self::SessionRequiresAction(value)
    }
}

impl From<BetaWebhookSessionArchivedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionArchivedEventData) -> Self {
        Self::SessionArchived(value)
    }
}

impl From<BetaWebhookSessionDeletedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionDeletedEventData) -> Self {
        Self::SessionDeleted(value)
    }
}

impl From<BetaWebhookSessionStatusRescheduledEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionStatusRescheduledEventData) -> Self {
        Self::SessionStatusRescheduled(value)
    }
}

impl From<BetaWebhookSessionStatusRunStartedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionStatusRunStartedEventData) -> Self {
        Self::SessionStatusRunStarted(value)
    }
}

impl From<BetaWebhookSessionStatusIdledEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionStatusIdledEventData) -> Self {
        Self::SessionStatusIdled(value)
    }
}

impl From<BetaWebhookSessionStatusTerminatedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionStatusTerminatedEventData) -> Self {
        Self::SessionStatusTerminated(value)
    }
}

impl From<BetaWebhookSessionThreadCreatedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionThreadCreatedEventData) -> Self {
        Self::SessionThreadCreated(value)
    }
}

impl From<BetaWebhookSessionThreadIdledEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionThreadIdledEventData) -> Self {
        Self::SessionThreadIdled(value)
    }
}

impl From<BetaWebhookSessionThreadTerminatedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionThreadTerminatedEventData) -> Self {
        Self::SessionThreadTerminated(value)
    }
}

impl From<BetaWebhookSessionOutcomeEvaluationEndedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionOutcomeEvaluationEndedEventData) -> Self {
        Self::SessionOutcomeEvaluationEnded(value)
    }
}

impl From<BetaWebhookVaultCreatedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookVaultCreatedEventData) -> Self {
        Self::VaultCreated(value)
    }
}

impl From<BetaWebhookVaultArchivedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookVaultArchivedEventData) -> Self {
        Self::VaultArchived(value)
    }
}

impl From<BetaWebhookVaultDeletedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookVaultDeletedEventData) -> Self {
        Self::VaultDeleted(value)
    }
}

impl From<BetaWebhookVaultCredentialCreatedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookVaultCredentialCreatedEventData) -> Self {
        Self::VaultCredentialCreated(value)
    }
}

impl From<BetaWebhookVaultCredentialArchivedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookVaultCredentialArchivedEventData) -> Self {
        Self::VaultCredentialArchived(value)
    }
}

impl From<BetaWebhookVaultCredentialDeletedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookVaultCredentialDeletedEventData) -> Self {
        Self::VaultCredentialDeleted(value)
    }
}

impl From<BetaWebhookVaultCredentialRefreshFailedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookVaultCredentialRefreshFailedEventData) -> Self {
        Self::VaultCredentialRefreshFailed(value)
    }
}

impl From<BetaWebhookSessionUpdatedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionUpdatedEventData) -> Self {
        Self::SessionUpdated(value)
    }
}

impl From<BetaWebhookAgentCreatedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookAgentCreatedEventData) -> Self {
        Self::AgentCreated(value)
    }
}

impl From<BetaWebhookAgentArchivedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookAgentArchivedEventData) -> Self {
        Self::AgentArchived(value)
    }
}

impl From<BetaWebhookAgentDeletedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookAgentDeletedEventData) -> Self {
        Self::AgentDeleted(value)
    }
}

impl From<BetaWebhookDeploymentPausedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookDeploymentPausedEventData) -> Self {
        Self::DeploymentPaused(value)
    }
}

impl From<BetaWebhookDeploymentRunFailedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookDeploymentRunFailedEventData) -> Self {
        Self::DeploymentRunFailed(value)
    }
}

impl From<BetaWebhookDeploymentCreatedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookDeploymentCreatedEventData) -> Self {
        Self::DeploymentCreated(value)
    }
}

impl From<BetaWebhookDeploymentUpdatedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookDeploymentUpdatedEventData) -> Self {
        Self::DeploymentUpdated(value)
    }
}

impl From<BetaWebhookDeploymentUnpausedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookDeploymentUnpausedEventData) -> Self {
        Self::DeploymentUnpaused(value)
    }
}

impl From<BetaWebhookAgentUpdatedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookAgentUpdatedEventData) -> Self {
        Self::AgentUpdated(value)
    }
}

impl From<BetaWebhookDeploymentArchivedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookDeploymentArchivedEventData) -> Self {
        Self::DeploymentArchived(value)
    }
}

impl From<BetaWebhookDeploymentRunStartedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookDeploymentRunStartedEventData) -> Self {
        Self::DeploymentRunStarted(value)
    }
}

impl From<BetaWebhookDeploymentDeletedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookDeploymentDeletedEventData) -> Self {
        Self::DeploymentDeleted(value)
    }
}

impl From<BetaWebhookDeploymentRunSucceededEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookDeploymentRunSucceededEventData) -> Self {
        Self::DeploymentRunSucceeded(value)
    }
}

impl From<BetaWebhookEnvironmentCreatedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookEnvironmentCreatedEventData) -> Self {
        Self::EnvironmentCreated(value)
    }
}

impl From<BetaWebhookEnvironmentUpdatedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookEnvironmentUpdatedEventData) -> Self {
        Self::EnvironmentUpdated(value)
    }
}

impl From<BetaWebhookEnvironmentArchivedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookEnvironmentArchivedEventData) -> Self {
        Self::EnvironmentArchived(value)
    }
}

impl From<BetaWebhookEnvironmentDeletedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookEnvironmentDeletedEventData) -> Self {
        Self::EnvironmentDeleted(value)
    }
}

impl From<BetaWebhookMemoryStoreCreatedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookMemoryStoreCreatedEventData) -> Self {
        Self::MemoryStoreCreated(value)
    }
}

impl From<BetaWebhookMemoryStoreArchivedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookMemoryStoreArchivedEventData) -> Self {
        Self::MemoryStoreArchived(value)
    }
}

impl From<BetaWebhookMemoryStoreDeletedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookMemoryStoreDeletedEventData) -> Self {
        Self::MemoryStoreDeleted(value)
    }
}

impl From<BetaWebhookSessionBudgetReachedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookSessionBudgetReachedEventData) -> Self {
        Self::SessionBudgetReached(value)
    }
}

impl From<BetaWebhookUserProfileEnforcementActionOpenedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookUserProfileEnforcementActionOpenedEventData) -> Self {
        Self::UserProfileEnforcementActionOpened(value)
    }
}

impl From<BetaWebhookUserProfileEnforcementActionResolvedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookUserProfileEnforcementActionResolvedEventData) -> Self {
        Self::UserProfileEnforcementActionResolved(value)
    }
}

impl From<BetaWebhookUserProfileProgramStatusUpdatedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookUserProfileProgramStatusUpdatedEventData) -> Self {
        Self::UserProfileProgramStatusUpdated(value)
    }
}

impl From<BetaWebhookExternalKeyFailedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookExternalKeyFailedEventData) -> Self {
        Self::ExternalKeyFailed(value)
    }
}

impl From<BetaWebhookExternalKeyRecoveredEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookExternalKeyRecoveredEventData) -> Self {
        Self::ExternalKeyRecovered(value)
    }
}

impl From<BetaWebhookExternalStorageFailedEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookExternalStorageFailedEventData) -> Self {
        Self::ExternalStorageFailed(value)
    }
}

impl From<BetaWebhookExternalStorageRecoveredEventData> for BetaWebhookEventData {
    #[inline]
    fn from(value: BetaWebhookExternalStorageRecoveredEventData) -> Self {
        Self::ExternalStorageRecovered(value)
    }
}

/// Carried by the [`BetaWebhookEventData::ExternalKeyFailed`] variant.
///
/// On the wire: a JSON object with `"type": "external_key.failed"`.
///
/// [`BetaWebhookEventData::ExternalKeyFailed`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::ExternalKeyFailed
#[derive(Clone, Object)]
#[wire(reply, tag = "external_key.failed")]
#[non_exhaustive]
pub struct BetaWebhookExternalKeyFailedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID (`ekey_...`) of the external key that stopped working or works again.
    pub external_key_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::ExternalKeyRecovered`] variant.
///
/// On the wire: a JSON object with `"type": "external_key.recovered"`.
///
/// [`BetaWebhookEventData::ExternalKeyRecovered`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::ExternalKeyRecovered
#[derive(Clone, Object)]
#[wire(reply, tag = "external_key.recovered")]
#[non_exhaustive]
pub struct BetaWebhookExternalKeyRecoveredEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID (`ekey_...`) of the external key that stopped working or works again.
    pub external_key_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::ExternalStorageFailed`] variant.
///
/// On the wire: a JSON object with `"type": "external_storage.failed"`.
///
/// [`BetaWebhookEventData::ExternalStorageFailed`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::ExternalStorageFailed
#[derive(Clone, Object)]
#[wire(reply, tag = "external_storage.failed")]
#[non_exhaustive]
pub struct BetaWebhookExternalStorageFailedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID (`estrg_...`) of the External Storage whose bucket failed Anthropic's check or passes it again.
    pub external_storage_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::ExternalStorageRecovered`] variant.
///
/// On the wire: a JSON object with `"type": "external_storage.recovered"`.
///
/// [`BetaWebhookEventData::ExternalStorageRecovered`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::ExternalStorageRecovered
#[derive(Clone, Object)]
#[wire(reply, tag = "external_storage.recovered")]
#[non_exhaustive]
pub struct BetaWebhookExternalStorageRecoveredEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID (`estrg_...`) of the External Storage whose bucket failed Anthropic's check or passes it again.
    pub external_storage_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::MemoryStoreArchived`] variant.
///
/// On the wire: a JSON object with `"type": "memory_store.archived"`.
///
/// [`BetaWebhookEventData::MemoryStoreArchived`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::MemoryStoreArchived
#[derive(Clone, Object)]
#[wire(reply, tag = "memory_store.archived")]
#[non_exhaustive]
pub struct BetaWebhookMemoryStoreArchivedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the memory store that triggered the event.
    pub memory_store_id: Option<String>,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::MemoryStoreCreated`] variant.
///
/// On the wire: a JSON object with `"type": "memory_store.created"`.
///
/// [`BetaWebhookEventData::MemoryStoreCreated`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::MemoryStoreCreated
#[derive(Clone, Object)]
#[wire(reply, tag = "memory_store.created")]
#[non_exhaustive]
pub struct BetaWebhookMemoryStoreCreatedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the memory store that triggered the event.
    pub memory_store_id: Option<String>,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::MemoryStoreDeleted`] variant.
///
/// On the wire: a JSON object with `"type": "memory_store.deleted"`.
///
/// [`BetaWebhookEventData::MemoryStoreDeleted`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::MemoryStoreDeleted
#[derive(Clone, Object)]
#[wire(reply, tag = "memory_store.deleted")]
#[non_exhaustive]
pub struct BetaWebhookMemoryStoreDeletedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID of the memory store that triggered the event.
    pub memory_store_id: Option<String>,
    /// The `organization_id` field.
    pub organization_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionArchived`] variant.
///
/// On the wire: a JSON object with `"type": "session.archived"`.
///
/// [`BetaWebhookEventData::SessionArchived`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionArchived
#[deprecated(note = "This event is never sent. Use `session.status_terminated` instead.")]
#[derive(Clone, Object)]
#[wire(reply, tag = "session.archived")]
#[non_exhaustive]
pub struct BetaWebhookSessionArchivedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionBudgetReached`] variant.
///
/// On the wire: a JSON object with `"type": "session.budget_reached"`.
///
/// [`BetaWebhookEventData::SessionBudgetReached`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionBudgetReached
#[derive(Clone, Object)]
#[wire(reply, tag = "session.budget_reached")]
#[non_exhaustive]
pub struct BetaWebhookSessionBudgetReachedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: Option<String>,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionCreated`] variant.
///
/// On the wire: a JSON object with `"type": "session.created"`.
///
/// [`BetaWebhookEventData::SessionCreated`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionCreated
#[deprecated(note = "This event is never sent, and nothing replaces it.")]
#[derive(Clone, Object)]
#[wire(reply, tag = "session.created")]
#[non_exhaustive]
pub struct BetaWebhookSessionCreatedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionDeleted`] variant.
///
/// On the wire: a JSON object with `"type": "session.deleted"`.
///
/// [`BetaWebhookEventData::SessionDeleted`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionDeleted
#[derive(Clone, Object)]
#[wire(reply, tag = "session.deleted")]
#[non_exhaustive]
pub struct BetaWebhookSessionDeletedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: Option<String>,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionIdled`] variant.
///
/// On the wire: a JSON object with `"type": "session.idled"`.
///
/// [`BetaWebhookEventData::SessionIdled`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionIdled
#[deprecated(note = "This event is never sent. Use `session.status_idled` instead.")]
#[derive(Clone, Object)]
#[wire(reply, tag = "session.idled")]
#[non_exhaustive]
pub struct BetaWebhookSessionIdledEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionOutcomeEvaluationEnded`] variant.
///
/// On the wire: a JSON object with `"type": "session.outcome_evaluation_ended"`.
///
/// [`BetaWebhookEventData::SessionOutcomeEvaluationEnded`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionOutcomeEvaluationEnded
#[derive(Clone, Object)]
#[wire(reply, tag = "session.outcome_evaluation_ended")]
#[non_exhaustive]
pub struct BetaWebhookSessionOutcomeEvaluationEndedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionPending`] variant.
///
/// On the wire: a JSON object with `"type": "session.pending"`.
///
/// [`BetaWebhookEventData::SessionPending`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionPending
#[deprecated(note = "This event is never sent, and nothing replaces it.")]
#[derive(Clone, Object)]
#[wire(reply, tag = "session.pending")]
#[non_exhaustive]
pub struct BetaWebhookSessionPendingEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionRequiresAction`] variant.
///
/// On the wire: a JSON object with `"type": "session.requires_action"`.
///
/// [`BetaWebhookEventData::SessionRequiresAction`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionRequiresAction
#[derive(Clone, Object)]
#[wire(reply, tag = "session.requires_action")]
#[non_exhaustive]
pub struct BetaWebhookSessionRequiresActionEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionRunning`] variant.
///
/// On the wire: a JSON object with `"type": "session.running"`.
///
/// [`BetaWebhookEventData::SessionRunning`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionRunning
#[deprecated(note = "This event is never sent. Use `session.status_run_started` instead.")]
#[derive(Clone, Object)]
#[wire(reply, tag = "session.running")]
#[non_exhaustive]
pub struct BetaWebhookSessionRunningEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionStatusIdled`] variant.
///
/// On the wire: a JSON object with `"type": "session.status_idled"`.
///
/// [`BetaWebhookEventData::SessionStatusIdled`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionStatusIdled
#[derive(Clone, Object)]
#[wire(reply, tag = "session.status_idled")]
#[non_exhaustive]
pub struct BetaWebhookSessionStatusIdledEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: Option<String>,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionStatusRescheduled`] variant.
///
/// On the wire: a JSON object with `"type": "session.status_rescheduled"`.
///
/// [`BetaWebhookEventData::SessionStatusRescheduled`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionStatusRescheduled
#[derive(Clone, Object)]
#[wire(reply, tag = "session.status_rescheduled")]
#[non_exhaustive]
pub struct BetaWebhookSessionStatusRescheduledEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: Option<String>,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionStatusRunStarted`] variant.
///
/// On the wire: a JSON object with `"type": "session.status_run_started"`.
///
/// [`BetaWebhookEventData::SessionStatusRunStarted`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionStatusRunStarted
#[derive(Clone, Object)]
#[wire(reply, tag = "session.status_run_started")]
#[non_exhaustive]
pub struct BetaWebhookSessionStatusRunStartedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: Option<String>,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionStatusTerminated`] variant.
///
/// On the wire: a JSON object with `"type": "session.status_terminated"`.
///
/// [`BetaWebhookEventData::SessionStatusTerminated`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionStatusTerminated
#[derive(Clone, Object)]
#[wire(reply, tag = "session.status_terminated")]
#[non_exhaustive]
pub struct BetaWebhookSessionStatusTerminatedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: Option<String>,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionThreadCreated`] variant.
///
/// On the wire: a JSON object with `"type": "session.thread_created"`.
///
/// [`BetaWebhookEventData::SessionThreadCreated`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionThreadCreated
#[derive(Clone, Object)]
#[wire(reply, tag = "session.thread_created")]
#[non_exhaustive]
pub struct BetaWebhookSessionThreadCreatedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: Option<String>,
    /// ID of the session thread this event refers to.
    pub session_thread_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionThreadIdled`] variant.
///
/// On the wire: a JSON object with `"type": "session.thread_idled"`.
///
/// [`BetaWebhookEventData::SessionThreadIdled`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionThreadIdled
#[derive(Clone, Object)]
#[wire(reply, tag = "session.thread_idled")]
#[non_exhaustive]
pub struct BetaWebhookSessionThreadIdledEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: Option<String>,
    /// ID of the session thread this event refers to.
    pub session_thread_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionThreadTerminated`] variant.
///
/// On the wire: a JSON object with `"type": "session.thread_terminated"`.
///
/// [`BetaWebhookEventData::SessionThreadTerminated`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionThreadTerminated
#[derive(Clone, Object)]
#[wire(reply, tag = "session.thread_terminated")]
#[non_exhaustive]
pub struct BetaWebhookSessionThreadTerminatedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: Option<String>,
    /// ID of the session thread this event refers to.
    pub session_thread_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::SessionUpdated`] variant.
///
/// On the wire: a JSON object with `"type": "session.updated"`.
///
/// [`BetaWebhookEventData::SessionUpdated`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::SessionUpdated
#[derive(Clone, Object)]
#[wire(reply, tag = "session.updated")]
#[non_exhaustive]
pub struct BetaWebhookSessionUpdatedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the session that triggered the event.
    pub session_id: Option<String>,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::UserProfileEnforcementActionOpened`] variant.
///
/// On the wire: a JSON object with `"type": "user_profile.enforcement_action_opened"`.
///
/// [`BetaWebhookEventData::UserProfileEnforcementActionOpened`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::UserProfileEnforcementActionOpened
#[derive(Clone, Object)]
#[wire(reply, tag = "user_profile.enforcement_action_opened")]
#[non_exhaustive]
pub struct BetaWebhookUserProfileEnforcementActionOpenedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID (`enac_...`) of the enforcement action that was opened or resolved.
    pub enforcement_action_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the user profile the enforcement action is on.
    pub user_profile_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::UserProfileEnforcementActionResolved`] variant.
///
/// On the wire: a JSON object with `"type": "user_profile.enforcement_action_resolved"`.
///
/// [`BetaWebhookEventData::UserProfileEnforcementActionResolved`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::UserProfileEnforcementActionResolved
#[derive(Clone, Object)]
#[wire(reply, tag = "user_profile.enforcement_action_resolved")]
#[non_exhaustive]
pub struct BetaWebhookUserProfileEnforcementActionResolvedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// ID (`enac_...`) of the enforcement action that was opened or resolved.
    pub enforcement_action_id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the user profile the enforcement action is on.
    pub user_profile_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::UserProfileProgramStatusUpdated`] variant.
///
/// On the wire: a JSON object with `"type": "user_profile.program_status_updated"`.
///
/// [`BetaWebhookEventData::UserProfileProgramStatusUpdated`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::UserProfileProgramStatusUpdated
#[derive(Clone, Object)]
#[wire(reply, tag = "user_profile.program_status_updated")]
#[non_exhaustive]
pub struct BetaWebhookUserProfileProgramStatusUpdatedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the user profile that triggered the event.
    pub user_profile_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::VaultArchived`] variant.
///
/// On the wire: a JSON object with `"type": "vault.archived"`.
///
/// [`BetaWebhookEventData::VaultArchived`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::VaultArchived
#[derive(Clone, Object)]
#[wire(reply, tag = "vault.archived")]
#[non_exhaustive]
pub struct BetaWebhookVaultArchivedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the vault that triggered the event.
    pub vault_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::VaultCreated`] variant.
///
/// On the wire: a JSON object with `"type": "vault.created"`.
///
/// [`BetaWebhookEventData::VaultCreated`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::VaultCreated
#[derive(Clone, Object)]
#[wire(reply, tag = "vault.created")]
#[non_exhaustive]
pub struct BetaWebhookVaultCreatedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the vault that triggered the event.
    pub vault_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::VaultCredentialArchived`] variant.
///
/// On the wire: a JSON object with `"type": "vault_credential.archived"`.
///
/// [`BetaWebhookEventData::VaultCredentialArchived`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::VaultCredentialArchived
#[derive(Clone, Object)]
#[wire(reply, tag = "vault_credential.archived")]
#[non_exhaustive]
pub struct BetaWebhookVaultCredentialArchivedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the vault credential that triggered the event.
    pub vault_credential_id: String,
    /// ID of the vault that owns this credential.
    pub vault_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::VaultCredentialCreated`] variant.
///
/// On the wire: a JSON object with `"type": "vault_credential.created"`.
///
/// [`BetaWebhookEventData::VaultCredentialCreated`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::VaultCredentialCreated
#[derive(Clone, Object)]
#[wire(reply, tag = "vault_credential.created")]
#[non_exhaustive]
pub struct BetaWebhookVaultCredentialCreatedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the vault credential that triggered the event.
    pub vault_credential_id: String,
    /// ID of the vault that owns this credential.
    pub vault_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::VaultCredentialDeleted`] variant.
///
/// On the wire: a JSON object with `"type": "vault_credential.deleted"`.
///
/// [`BetaWebhookEventData::VaultCredentialDeleted`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::VaultCredentialDeleted
#[derive(Clone, Object)]
#[wire(reply, tag = "vault_credential.deleted")]
#[non_exhaustive]
pub struct BetaWebhookVaultCredentialDeletedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the vault credential that triggered the event.
    pub vault_credential_id: String,
    /// ID of the vault that owns this credential.
    pub vault_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::VaultCredentialRefreshFailed`] variant.
///
/// On the wire: a JSON object with `"type": "vault_credential.refresh_failed"`.
///
/// [`BetaWebhookEventData::VaultCredentialRefreshFailed`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::VaultCredentialRefreshFailed
#[derive(Clone, Object)]
#[wire(reply, tag = "vault_credential.refresh_failed")]
#[non_exhaustive]
pub struct BetaWebhookVaultCredentialRefreshFailedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the vault credential that triggered the event.
    pub vault_credential_id: String,
    /// ID of the vault that owns this credential.
    pub vault_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaWebhookEventData::VaultDeleted`] variant.
///
/// On the wire: a JSON object with `"type": "vault.deleted"`.
///
/// [`BetaWebhookEventData::VaultDeleted`]: variant@crate::types::beta::webhooks::BetaWebhookEventData::VaultDeleted
#[derive(Clone, Object)]
#[wire(reply, tag = "vault.deleted")]
#[non_exhaustive]
pub struct BetaWebhookVaultDeletedEventData {
    /// ID of the resource named by the prefix of `type`.
    #[deprecated(
        note = "Use the field named for the event's resource instead, such as `session_id` on a session event."
    )]
    pub id: String,
    /// The `organization_id` field.
    pub organization_id: String,
    /// ID of the vault that triggered the event.
    pub vault_id: String,
    /// The `workspace_id` field.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}
