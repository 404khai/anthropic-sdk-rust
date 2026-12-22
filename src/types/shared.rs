// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Cow;

use wire_derive::{Object, StringEnum, Union};

use crate::{
    types::{
        UnknownValue, UnknownVariant,
        beta::{
            BetaApprovalRequiredErrorDetails, BetaConnectorRequiresSetupErrorDetails,
            BetaCredentialAlreadyExistsErrorDetails, BetaCredentialHostInUseErrorDetails,
            BetaDomainAlreadyExistsErrorDetails, BetaHeartbeatPreconditionFailedErrorDetails,
            BetaIpAllowlistDuplicateRangeErrorDetails, BetaIpAllowlistRangeTooBroadErrorDetails,
            BetaIpAllowlistTooManyChangesErrorDetails, BetaIpAllowlistTooManyRangesErrorDetails,
            BetaIpAllowlistWouldLockOutErrorDetails, BetaPluginNotAvailableErrorDetails,
            BetaRepositoryNotAvailableErrorDetails, BetaRepositoryReadOnlyErrorDetails,
            BetaRepositoryRenamedErrorDetails, BetaRepositoryWritableErrorDetails,
            BetaSlackChannelSetUpEnvironmentNotFoundErrorDetails,
            BetaSlackChannelSetUpSettingsConflictErrorDetails,
            BetaSlackChannelSetUpSettingsRefusedErrorDetails,
            BetaStorageCapacityReachedErrorDetails, BetaStorageChangedConcurrentlyErrorDetails,
            BetaStorageNotAttachableErrorDetails, BetaStorageVerificationFailedErrorDetails,
            BetaWorkspaceChangedConcurrentlyErrorDetails,
        },
        messages::{
            ImageDimensionsTooLargeErrorDetails, MediaDownloadFailedErrorDetails,
            MediaProcessingFailedErrorDetails, ThreadUnsupportedRequestErrorDetails,
        },
    },
    wire::Rest,
};

/// Carried by the [`ErrorObject::Api`] variant.
///
/// On the wire: a JSON object with `"type": "api_error"`.
///
/// [`ErrorObject::Api`]: variant@crate::types::shared::ErrorObject::Api
#[derive(Clone, Object)]
#[wire(reply, tag = "api_error")]
#[non_exhaustive]
pub struct ApiErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Internal server error\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`ErrorObject::Authentication`] variant.
///
/// On the wire: a JSON object with `"type": "authentication_error"`.
///
/// [`ErrorObject::Authentication`]: variant@crate::types::shared::ErrorObject::Authentication
#[derive(Clone, Object)]
#[wire(reply, tag = "authentication_error")]
#[non_exhaustive]
pub struct AuthenticationErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Authentication error\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`ErrorObject::Billing`] variant.
///
/// On the wire: a JSON object with `"type": "billing_error"`.
///
/// [`ErrorObject::Billing`]: variant@crate::types::shared::ErrorObject::Billing
#[derive(Clone, Object)]
#[wire(reply, tag = "billing_error")]
#[non_exhaustive]
pub struct BillingErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Billing error\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// The details of an API error. See [`ApiError::details`].
///
/// [`ApiError::details`]: crate::ApiError::details
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "error_code")]
#[non_exhaustive]
pub enum ErrorDetails {
    /// The longest side of one or more images in the request exceeds the image size limit. Scale each
    /// image in `paths` so that neither side exceeds `max_side_length_pixels`, or remove it, then retry.
    ///
    /// `"error_code": "image_dimensions_too_large"`
    #[wire("image_dimensions_too_large")]
    ImageDimensionsTooLarge(ImageDimensionsTooLargeErrorDetails),
    /// One or more images or documents in the request could not be downloaded from their URLs, and trying
    /// again is not expected to help. Fix the URL of each block in `paths`, send its content another
    /// way, or remove it, then retry.
    ///
    /// `"error_code": "media_download_failed"`
    #[wire("media_download_failed")]
    MediaDownloadFailed(MediaDownloadFailedErrorDetails),
    /// The content of one or more images or documents in the request is corrupt, is not the kind of file
    /// that the block takes, or cannot be rendered. Replace or remove each block in `paths`, then retry.
    /// Token counting stops at the first PDF that fails, and then lists only that block.
    ///
    /// `"error_code": "media_processing_failed"`
    #[wire("media_processing_failed")]
    MediaProcessingFailed(MediaProcessingFailedErrorDetails),
    /// Anthropic has disabled the organization for trust and safety reasons. An organization disabled
    /// for any other reason, such as billing, does not get this code. `appeal_url`, when present, is
    /// where the organization can appeal.
    ///
    /// `"error_code": "organization_on_hold"`
    #[wire("organization_on_hold")]
    OrganizationOnHold(OrganizationOnHoldErrorDetails),
    /// The request combines `thread` with a request field or an organization setting that Threads do
    /// not support; `unsupported`, when present, names it. Send the full conversation without `thread`,
    /// or change that field.
    ///
    /// `"error_code": "thread_unsupported_request"`
    #[wire("thread_unsupported_request")]
    ThreadUnsupportedRequest(ThreadUnsupportedRequestErrorDetails),
    /// The request breaks the organization's Workspace Policy. The message says which rule it broke;
    /// an organization admin can see and change the policy in the Console.
    ///
    /// `"error_code": "workspace_policy_violation"`
    #[wire("workspace_policy_violation")]
    WorkspacePolicyViolation(WorkspacePolicyViolationErrorDetails),
    /// The Workspace was created, but some of what the request asked for did not take effect, or may
    /// not have. Don't send the create again. The error's `message` says what to do with the Workspace
    /// at `workspace_id`.
    ///
    /// `"error_code": "workspace_created_incomplete"`
    #[wire("workspace_created_incomplete")]
    WorkspaceCreatedIncomplete(WorkspaceCreatedIncompleteErrorDetails),
    /// The Workspace's storage and its user profile don't match: the Workspace and its storage must have
    /// the same user profile, or both have none.
    ///
    /// `"error_code": "storage_profile_mismatch"`
    #[wire("storage_profile_mismatch")]
    StorageProfileMismatch(StorageProfileMismatchErrorDetails),
    /// The marketplace already holds this name. `plugin_id` is the Plugin that holds it, and can be absent.
    ///
    /// `"error_code": "plugin_name_taken"`
    #[wire("plugin_name_taken")]
    PluginNameTaken(PluginNameTakenErrorDetails),
    /// One of the Plugin's skills has the name of an organization skill that this API does not list.
    /// `skill_name` is that name.
    ///
    /// `"error_code": "skill_name_taken"`
    #[wire("skill_name_taken")]
    SkillNameTaken(SkillNameTakenErrorDetails),
    /// The Plugin version was stored but is not yet usable in claude.ai. `plugin_id` and `plugin_version_id`
    /// identify what was stored.
    ///
    /// `"error_code": "registration_pending"`
    #[wire("registration_pending")]
    RegistrationPending(RegistrationPendingErrorDetails),
    /// The version in `plugin_version_id` did not pass its content scan, so it cannot be served.
    ///
    /// `"error_code": "scan_failed"`
    #[wire("scan_failed")]
    ScanFailed(ScanFailedErrorDetails),
    /// The content scan of the version in `plugin_version_id` is still running. Retry once the scan finishes.
    ///
    /// `"error_code": "scan_pending"`
    #[wire("scan_pending")]
    ScanPending(ScanPendingErrorDetails),
    /// `expected_last_heartbeat` does not match the stored heartbeat, so another worker may hold the lease.
    ///
    /// `"error_code": "heartbeat_precondition_failed"`
    #[wire("heartbeat_precondition_failed")]
    HeartbeatPreconditionFailed(BetaHeartbeatPreconditionFailedErrorDetails),
    /// The External Storage failed verification, so the request changed nothing. `failed_checks` lists
    /// what to fix.
    ///
    /// `"error_code": "storage_verification_failed"`
    #[wire("storage_verification_failed")]
    StorageVerificationFailed(BetaStorageVerificationFailedErrorDetails),
    /// Turning human review off needs Anthropic's approval for the organization, and the organization
    /// doesn't have it. Contact Anthropic support to request approval.
    ///
    /// `"error_code": "approval_required"`
    #[wire("approval_required")]
    ApprovalRequired(BetaApprovalRequiredErrorDetails),
    /// Anthropic has no room for this External Storage at the moment. Contact your Anthropic account team.
    ///
    /// `"error_code": "storage_capacity_reached"`
    #[wire("storage_capacity_reached")]
    StorageCapacityReached(BetaStorageCapacityReachedErrorDetails),
    /// This External Storage can't be attached to the setting named in `field`. The error's `message`
    /// says why.
    ///
    /// `"error_code": "storage_not_attachable"`
    #[wire("storage_not_attachable")]
    StorageNotAttachable(BetaStorageNotAttachableErrorDetails),
    /// Another request changed this storage setting while this one was running, so this request left
    /// it as it is. Read the Workspace and send the request again if you still want the change.
    ///
    /// `"error_code": "storage_changed_concurrently"`
    #[wire("storage_changed_concurrently")]
    StorageChangedConcurrently(BetaStorageChangedConcurrentlyErrorDetails),
    /// Another request changed the Workspace, so this request left the setting named in `field` as it
    /// is. The error's `message` says which of this request's other changes are in place. Read the Workspace
    /// and send the request again if you still want the change.
    ///
    /// `"error_code": "workspace_changed_concurrently"`
    #[wire("workspace_changed_concurrently")]
    WorkspaceChangedConcurrently(BetaWorkspaceChangedConcurrentlyErrorDetails),
    /// Two elements of `ip_ranges` are the same network.
    ///
    /// `"error_code": "ip_allowlist_duplicate_range"`
    #[wire("ip_allowlist_duplicate_range")]
    IpAllowlistDuplicateRange(BetaIpAllowlistDuplicateRangeErrorDetails),
    /// A range the request adds is broader than the API accepts.
    ///
    /// `"error_code": "ip_allowlist_range_too_broad"`
    #[wire("ip_allowlist_range_too_broad")]
    IpAllowlistRangeTooBroad(BetaIpAllowlistRangeTooBroadErrorDetails),
    /// The request adds and removes more ranges than one request can. Make the change over several requests.
    ///
    /// `"error_code": "ip_allowlist_too_many_changes"`
    #[wire("ip_allowlist_too_many_changes")]
    IpAllowlistTooManyChanges(BetaIpAllowlistTooManyChangesErrorDetails),
    /// The list would grow past the most ranges it can hold.
    ///
    /// `"error_code": "ip_allowlist_too_many_ranges"`
    #[wire("ip_allowlist_too_many_ranges")]
    IpAllowlistTooManyRanges(BetaIpAllowlistTooManyRangesErrorDetails),
    /// The list is enforced, and the new list leaves out the address the request came from.
    ///
    /// `"error_code": "ip_allowlist_would_lock_out"`
    #[wire("ip_allowlist_would_lock_out")]
    IpAllowlistWouldLockOut(BetaIpAllowlistWouldLockOutErrorDetails),
    /// Enabling the connector needs input that only claude.ai's settings can take, so it cannot be enabled
    /// through this API. An owner who enables it in claude.ai approves the Connector Request.
    ///
    /// `"error_code": "connector_requires_setup"`
    #[wire("connector_requires_setup")]
    ConnectorRequiresSetup(BetaConnectorRequiresSetupErrorDetails),
    /// The request set the channel up, and `settings` was then refused. The channel stays set up with
    /// every setting unset.
    ///
    /// `"error_code": "slack_channel_set_up_settings_refused"`
    #[wire("slack_channel_set_up_settings_refused")]
    SlackChannelSetUpSettingsRefused(BetaSlackChannelSetUpSettingsRefusedErrorDetails),
    /// `settings.environment_id` names no Environment within the organization's reach, and the request
    /// had set the channel up by then. The channel stays set up with every setting unset.
    ///
    /// `"error_code": "slack_channel_set_up_environment_not_found"`
    #[wire("slack_channel_set_up_environment_not_found")]
    SlackChannelSetUpEnvironmentNotFound(BetaSlackChannelSetUpEnvironmentNotFoundErrorDetails),
    /// The request set the channel up, and something else then changed the channel or removed it. Nothing
    /// of `settings` was stored.
    ///
    /// `"error_code": "slack_channel_set_up_settings_conflict"`
    #[wire("slack_channel_set_up_settings_conflict")]
    SlackChannelSetUpSettingsConflict(BetaSlackChannelSetUpSettingsConflictErrorDetails),
    /// The update adds a Plugin that is not available to the organization.
    ///
    /// `"error_code": "plugin_not_available"`
    #[wire("plugin_not_available")]
    PluginNotAvailable(BetaPluginNotAvailableErrorDetails),
    /// An added entry names nothing available to the organization.
    ///
    /// `"error_code": "repository_not_available"`
    #[wire("repository_not_available")]
    RepositoryNotAvailable(BetaRepositoryNotAvailableErrorDetails),
    /// An added entry of `repositories` would raise read-only access that the Bundle grants, and the
    /// request leaves `read_only_repositories` out.
    ///
    /// `"error_code": "repository_read_only"`
    #[wire("repository_read_only")]
    RepositoryReadOnly(BetaRepositoryReadOnlyErrorDetails),
    /// An added entry is a former name of a repository that is available to the organization.
    ///
    /// `"error_code": "repository_renamed"`
    #[wire("repository_renamed")]
    RepositoryRenamed(BetaRepositoryRenamedErrorDetails),
    /// An added entry of `read_only_repositories` names a repository that the Bundle grants write access
    /// to, and the request leaves `repositories` out.
    ///
    /// `"error_code": "repository_writable"`
    #[wire("repository_writable")]
    RepositoryWritable(BetaRepositoryWritableErrorDetails),
    /// Another credential of the Bundle has the same `allowed_hosts` and `path_prefixes`.
    ///
    /// `"error_code": "credential_already_exists"`
    #[wire("credential_already_exists")]
    CredentialAlreadyExists(BetaCredentialAlreadyExistsErrorDetails),
    /// `allowed_hosts` covers a host that a read-only credential of the Bundle also covers.
    ///
    /// `"error_code": "credential_host_in_use"`
    #[wire("credential_host_in_use")]
    CredentialHostInUse(BetaCredentialHostInUseErrorDetails),
    /// Another Bundle Domain of the Bundle has the same `match` and `action`.
    ///
    /// `"error_code": "domain_already_exists"`
    #[wire("domain_already_exists")]
    DomainAlreadyExists(BetaDomainAlreadyExistsErrorDetails),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ErrorDetails {
    /// Returns the `error_code` of the variant. For `Unknown`, returns the `error_code` field of the
    /// JSON, or `""` if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::ImageDimensionsTooLarge(_) => "image_dimensions_too_large",
            Self::MediaDownloadFailed(_) => "media_download_failed",
            Self::MediaProcessingFailed(_) => "media_processing_failed",
            Self::OrganizationOnHold(_) => "organization_on_hold",
            Self::ThreadUnsupportedRequest(_) => "thread_unsupported_request",
            Self::WorkspacePolicyViolation(_) => "workspace_policy_violation",
            Self::WorkspaceCreatedIncomplete(_) => "workspace_created_incomplete",
            Self::StorageProfileMismatch(_) => "storage_profile_mismatch",
            Self::PluginNameTaken(_) => "plugin_name_taken",
            Self::SkillNameTaken(_) => "skill_name_taken",
            Self::RegistrationPending(_) => "registration_pending",
            Self::ScanFailed(_) => "scan_failed",
            Self::ScanPending(_) => "scan_pending",
            Self::HeartbeatPreconditionFailed(_) => "heartbeat_precondition_failed",
            Self::StorageVerificationFailed(_) => "storage_verification_failed",
            Self::ApprovalRequired(_) => "approval_required",
            Self::StorageCapacityReached(_) => "storage_capacity_reached",
            Self::StorageNotAttachable(_) => "storage_not_attachable",
            Self::StorageChangedConcurrently(_) => "storage_changed_concurrently",
            Self::WorkspaceChangedConcurrently(_) => "workspace_changed_concurrently",
            Self::IpAllowlistDuplicateRange(_) => "ip_allowlist_duplicate_range",
            Self::IpAllowlistRangeTooBroad(_) => "ip_allowlist_range_too_broad",
            Self::IpAllowlistTooManyChanges(_) => "ip_allowlist_too_many_changes",
            Self::IpAllowlistTooManyRanges(_) => "ip_allowlist_too_many_ranges",
            Self::IpAllowlistWouldLockOut(_) => "ip_allowlist_would_lock_out",
            Self::ConnectorRequiresSetup(_) => "connector_requires_setup",
            Self::SlackChannelSetUpSettingsRefused(_) => "slack_channel_set_up_settings_refused",
            Self::SlackChannelSetUpEnvironmentNotFound(_) => {
                "slack_channel_set_up_environment_not_found"
            }
            Self::SlackChannelSetUpSettingsConflict(_) => "slack_channel_set_up_settings_conflict",
            Self::PluginNotAvailable(_) => "plugin_not_available",
            Self::RepositoryNotAvailable(_) => "repository_not_available",
            Self::RepositoryReadOnly(_) => "repository_read_only",
            Self::RepositoryRenamed(_) => "repository_renamed",
            Self::RepositoryWritable(_) => "repository_writable",
            Self::CredentialAlreadyExists(_) => "credential_already_exists",
            Self::CredentialHostInUse(_) => "credential_host_in_use",
            Self::DomainAlreadyExists(_) => "domain_already_exists",
            Self::Unknown(value) => value.as_json()["error_code"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `paths` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn paths(&self) -> Option<Cow<'_, [String]>> {
        match self {
            Self::ImageDimensionsTooLarge(value) => Some(Cow::Borrowed(&value.paths)),
            Self::MediaDownloadFailed(value) => Some(Cow::Borrowed(&value.paths)),
            Self::MediaProcessingFailed(value) => Some(Cow::Borrowed(&value.paths)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["paths"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `field` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn field(&self) -> Option<&str> {
        match self {
            Self::StorageProfileMismatch(value) => Some(value.field.as_str()),
            Self::StorageVerificationFailed(value) => value.field.as_deref(),
            Self::ApprovalRequired(value) => Some(value.field.as_str()),
            Self::StorageCapacityReached(value) => Some(value.field.as_str()),
            Self::StorageNotAttachable(value) => Some(value.field.as_str()),
            Self::StorageChangedConcurrently(value) => Some(value.field.as_str()),
            Self::WorkspacePolicyViolation(value) => Some(value.field.as_str()),
            Self::WorkspaceChangedConcurrently(value) => Some(value.field.as_str()),
            Self::Unknown(value) => value.as_json()["field"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `plugin_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn plugin_id(&self) -> Option<&str> {
        match self {
            Self::PluginNameTaken(value) => value.plugin_id.as_deref(),
            Self::RegistrationPending(value) => Some(value.plugin_id.as_str()),
            Self::Unknown(value) => value.as_json()["plugin_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `plugin_version_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn plugin_version_id(&self) -> Option<&str> {
        match self {
            Self::RegistrationPending(value) => Some(value.plugin_version_id.as_str()),
            Self::ScanFailed(value) => Some(value.plugin_version_id.as_str()),
            Self::ScanPending(value) => Some(value.plugin_version_id.as_str()),
            Self::Unknown(value) => value.as_json()["plugin_version_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `ip_range` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn ip_range(&self) -> Option<&str> {
        match self {
            Self::IpAllowlistDuplicateRange(value) => Some(value.ip_range.as_str()),
            Self::IpAllowlistRangeTooBroad(value) => Some(value.ip_range.as_str()),
            Self::Unknown(value) => value.as_json()["ip_range"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `slack_channel_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn slack_channel_id(&self) -> Option<&str> {
        match self {
            Self::SlackChannelSetUpSettingsRefused(value) => Some(value.slack_channel_id.as_str()),
            Self::SlackChannelSetUpEnvironmentNotFound(value) => {
                Some(value.slack_channel_id.as_str())
            }
            Self::SlackChannelSetUpSettingsConflict(value) => Some(value.slack_channel_id.as_str()),
            Self::Unknown(value) => value.as_json()["slack_channel_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `repositories` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// To get its JSON, pass the enum to `serde_json::to_value`.
    #[must_use]
    #[inline]
    pub fn repositories(&self) -> Option<Cow<'_, [String]>> {
        match self {
            Self::RepositoryNotAvailable(value) => Some(Cow::Borrowed(&value.repositories)),
            Self::RepositoryReadOnly(value) => Some(Cow::Borrowed(&value.repositories)),
            Self::RepositoryWritable(value) => Some(Cow::Borrowed(&value.repositories)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["repositories"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `credential_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn credential_id(&self) -> Option<&str> {
        match self {
            Self::CredentialAlreadyExists(value) => Some(value.credential_id.as_str()),
            Self::CredentialHostInUse(value) => Some(value.credential_id.as_str()),
            Self::Unknown(value) => value.as_json()["credential_id"].as_str(),
            _ => None,
        }
    }
}

impl From<ImageDimensionsTooLargeErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ImageDimensionsTooLargeErrorDetails) -> Self {
        Self::ImageDimensionsTooLarge(value)
    }
}

impl From<MediaDownloadFailedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: MediaDownloadFailedErrorDetails) -> Self {
        Self::MediaDownloadFailed(value)
    }
}

impl From<MediaProcessingFailedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: MediaProcessingFailedErrorDetails) -> Self {
        Self::MediaProcessingFailed(value)
    }
}

impl From<OrganizationOnHoldErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: OrganizationOnHoldErrorDetails) -> Self {
        Self::OrganizationOnHold(value)
    }
}

impl From<ThreadUnsupportedRequestErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ThreadUnsupportedRequestErrorDetails) -> Self {
        Self::ThreadUnsupportedRequest(value)
    }
}

impl From<WorkspacePolicyViolationErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: WorkspacePolicyViolationErrorDetails) -> Self {
        Self::WorkspacePolicyViolation(value)
    }
}

impl From<WorkspaceCreatedIncompleteErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: WorkspaceCreatedIncompleteErrorDetails) -> Self {
        Self::WorkspaceCreatedIncomplete(value)
    }
}

impl From<StorageProfileMismatchErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: StorageProfileMismatchErrorDetails) -> Self {
        Self::StorageProfileMismatch(value)
    }
}

impl From<PluginNameTakenErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: PluginNameTakenErrorDetails) -> Self {
        Self::PluginNameTaken(value)
    }
}

impl From<SkillNameTakenErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: SkillNameTakenErrorDetails) -> Self {
        Self::SkillNameTaken(value)
    }
}

impl From<RegistrationPendingErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: RegistrationPendingErrorDetails) -> Self {
        Self::RegistrationPending(value)
    }
}

impl From<ScanFailedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ScanFailedErrorDetails) -> Self {
        Self::ScanFailed(value)
    }
}

impl From<ScanPendingErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ScanPendingErrorDetails) -> Self {
        Self::ScanPending(value)
    }
}

impl From<BetaHeartbeatPreconditionFailedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaHeartbeatPreconditionFailedErrorDetails) -> Self {
        Self::HeartbeatPreconditionFailed(value)
    }
}

impl From<BetaStorageVerificationFailedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaStorageVerificationFailedErrorDetails) -> Self {
        Self::StorageVerificationFailed(value)
    }
}

impl From<BetaApprovalRequiredErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaApprovalRequiredErrorDetails) -> Self {
        Self::ApprovalRequired(value)
    }
}

impl From<BetaStorageCapacityReachedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaStorageCapacityReachedErrorDetails) -> Self {
        Self::StorageCapacityReached(value)
    }
}

impl From<BetaStorageNotAttachableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaStorageNotAttachableErrorDetails) -> Self {
        Self::StorageNotAttachable(value)
    }
}

impl From<BetaStorageChangedConcurrentlyErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaStorageChangedConcurrentlyErrorDetails) -> Self {
        Self::StorageChangedConcurrently(value)
    }
}

impl From<BetaWorkspaceChangedConcurrentlyErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaWorkspaceChangedConcurrentlyErrorDetails) -> Self {
        Self::WorkspaceChangedConcurrently(value)
    }
}

impl From<BetaIpAllowlistDuplicateRangeErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaIpAllowlistDuplicateRangeErrorDetails) -> Self {
        Self::IpAllowlistDuplicateRange(value)
    }
}

impl From<BetaIpAllowlistRangeTooBroadErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaIpAllowlistRangeTooBroadErrorDetails) -> Self {
        Self::IpAllowlistRangeTooBroad(value)
    }
}

impl From<BetaIpAllowlistTooManyChangesErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaIpAllowlistTooManyChangesErrorDetails) -> Self {
        Self::IpAllowlistTooManyChanges(value)
    }
}

impl From<BetaIpAllowlistTooManyRangesErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaIpAllowlistTooManyRangesErrorDetails) -> Self {
        Self::IpAllowlistTooManyRanges(value)
    }
}

impl From<BetaIpAllowlistWouldLockOutErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaIpAllowlistWouldLockOutErrorDetails) -> Self {
        Self::IpAllowlistWouldLockOut(value)
    }
}

impl From<BetaConnectorRequiresSetupErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaConnectorRequiresSetupErrorDetails) -> Self {
        Self::ConnectorRequiresSetup(value)
    }
}

impl From<BetaSlackChannelSetUpSettingsRefusedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaSlackChannelSetUpSettingsRefusedErrorDetails) -> Self {
        Self::SlackChannelSetUpSettingsRefused(value)
    }
}

impl From<BetaSlackChannelSetUpEnvironmentNotFoundErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaSlackChannelSetUpEnvironmentNotFoundErrorDetails) -> Self {
        Self::SlackChannelSetUpEnvironmentNotFound(value)
    }
}

impl From<BetaSlackChannelSetUpSettingsConflictErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaSlackChannelSetUpSettingsConflictErrorDetails) -> Self {
        Self::SlackChannelSetUpSettingsConflict(value)
    }
}

impl From<BetaPluginNotAvailableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaPluginNotAvailableErrorDetails) -> Self {
        Self::PluginNotAvailable(value)
    }
}

impl From<BetaRepositoryNotAvailableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaRepositoryNotAvailableErrorDetails) -> Self {
        Self::RepositoryNotAvailable(value)
    }
}

impl From<BetaRepositoryReadOnlyErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaRepositoryReadOnlyErrorDetails) -> Self {
        Self::RepositoryReadOnly(value)
    }
}

impl From<BetaRepositoryRenamedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaRepositoryRenamedErrorDetails) -> Self {
        Self::RepositoryRenamed(value)
    }
}

impl From<BetaRepositoryWritableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaRepositoryWritableErrorDetails) -> Self {
        Self::RepositoryWritable(value)
    }
}

impl From<BetaCredentialAlreadyExistsErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaCredentialAlreadyExistsErrorDetails) -> Self {
        Self::CredentialAlreadyExists(value)
    }
}

impl From<BetaCredentialHostInUseErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaCredentialHostInUseErrorDetails) -> Self {
        Self::CredentialHostInUse(value)
    }
}

impl From<BetaDomainAlreadyExistsErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaDomainAlreadyExistsErrorDetails) -> Self {
        Self::DomainAlreadyExists(value)
    }
}

/// The type of the [`ErrorResponse::error`] field.
///
/// [`ErrorResponse::error`]: field@crate::types::shared::ErrorResponse::error
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum ErrorObject {
    /// `"type": "invalid_request_error"`
    #[doc(alias = "invalid_request_error")]
    #[wire("invalid_request_error")]
    InvalidRequest(InvalidRequestErrorObject),
    /// `"type": "authentication_error"`
    #[doc(alias = "authentication_error")]
    #[wire("authentication_error")]
    Authentication(AuthenticationErrorObject),
    /// `"type": "billing_error"`
    #[doc(alias = "billing_error")]
    #[wire("billing_error")]
    Billing(BillingErrorObject),
    /// `"type": "permission_error"`
    #[doc(alias = "permission_error")]
    #[wire("permission_error")]
    Permission(PermissionErrorObject),
    /// `"type": "not_found_error"`
    #[doc(alias = "not_found_error")]
    #[wire("not_found_error")]
    NotFound(NotFoundErrorObject),
    /// `"type": "rate_limit_error"`
    #[doc(alias = "rate_limit_error")]
    #[wire("rate_limit_error")]
    RateLimit(RateLimitErrorObject),
    /// `"type": "timeout_error"`
    #[doc(alias = "timeout_error")]
    #[wire("timeout_error")]
    Timeout(GatewayTimeoutErrorObject),
    /// `"type": "api_error"`
    #[doc(alias = "api_error")]
    #[wire("api_error")]
    Api(ApiErrorObject),
    /// `"type": "overloaded_error"`
    #[doc(alias = "overloaded_error")]
    #[wire("overloaded_error")]
    Overloaded(OverloadedErrorObject),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ErrorObject {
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

impl From<InvalidRequestErrorObject> for ErrorObject {
    #[inline]
    fn from(value: InvalidRequestErrorObject) -> Self {
        Self::InvalidRequest(value)
    }
}

impl From<AuthenticationErrorObject> for ErrorObject {
    #[inline]
    fn from(value: AuthenticationErrorObject) -> Self {
        Self::Authentication(value)
    }
}

impl From<BillingErrorObject> for ErrorObject {
    #[inline]
    fn from(value: BillingErrorObject) -> Self {
        Self::Billing(value)
    }
}

impl From<PermissionErrorObject> for ErrorObject {
    #[inline]
    fn from(value: PermissionErrorObject) -> Self {
        Self::Permission(value)
    }
}

impl From<NotFoundErrorObject> for ErrorObject {
    #[inline]
    fn from(value: NotFoundErrorObject) -> Self {
        Self::NotFound(value)
    }
}

impl From<RateLimitErrorObject> for ErrorObject {
    #[inline]
    fn from(value: RateLimitErrorObject) -> Self {
        Self::RateLimit(value)
    }
}

impl From<GatewayTimeoutErrorObject> for ErrorObject {
    #[inline]
    fn from(value: GatewayTimeoutErrorObject) -> Self {
        Self::Timeout(value)
    }
}

impl From<ApiErrorObject> for ErrorObject {
    #[inline]
    fn from(value: ApiErrorObject) -> Self {
        Self::Api(value)
    }
}

impl From<OverloadedErrorObject> for ErrorObject {
    #[inline]
    fn from(value: OverloadedErrorObject) -> Self {
        Self::Overloaded(value)
    }
}

/// The body of an error response. See [`ApiError::body`].
///
/// The type of the [`MessageBatchErroredResult::error`] field.
///
/// On the wire: a JSON object with `"type": "error"`.
///
/// [`ApiError::body`]: crate::ApiError::body
/// [`MessageBatchErroredResult::error`]: field@crate::types::messages::batches::MessageBatchErroredResult::error
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "error")]
#[non_exhaustive]
pub struct ErrorResponse {
    /// The `error` field.
    #[wire(lazy)]
    pub error: ErrorObject,
    /// The `request_id` field.
    #[wire(required)]
    pub request_id: Option<String>,
    pub(crate) rest: Rest,
}

/// The type of an API error. See [`ApiError::error_type`].
///
/// [`ApiError::error_type`]: crate::ApiError::error_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ErrorType {
    /// Wire value: `invalid_request_error`.
    InvalidRequest,
    /// Wire value: `authentication_error`.
    Authentication,
    /// Wire value: `billing_error`.
    Billing,
    /// Wire value: `permission_error`.
    Permission,
    /// Wire value: `not_found_error`.
    NotFound,
    /// Wire value: `rate_limit_error`.
    RateLimit,
    /// Wire value: `timeout_error`.
    Timeout,
    /// Wire value: `api_error`.
    Api,
    /// Wire value: `overloaded_error`.
    Overloaded,
    /// Wire value: `memory_precondition_failed_error`.
    MemoryPreconditionFailed,
    /// Wire value: `memory_path_conflict_error`.
    MemoryPathConflict,
    /// Wire value: `conflict_error`.
    Conflict,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl ErrorType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::InvalidRequest => "invalid_request_error",
            Self::Authentication => "authentication_error",
            Self::Billing => "billing_error",
            Self::Permission => "permission_error",
            Self::NotFound => "not_found_error",
            Self::RateLimit => "rate_limit_error",
            Self::Timeout => "timeout_error",
            Self::Api => "api_error",
            Self::Overloaded => "overloaded_error",
            Self::MemoryPreconditionFailed => "memory_precondition_failed_error",
            Self::MemoryPathConflict => "memory_path_conflict_error",
            Self::Conflict => "conflict_error",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "invalid_request_error",
            "authentication_error",
            "billing_error",
            "permission_error",
            "not_found_error",
            "rate_limit_error",
            "timeout_error",
            "api_error",
            "overloaded_error",
            "memory_precondition_failed_error",
            "memory_path_conflict_error",
            "conflict_error",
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
            "invalid_request_error" => Some(Self::InvalidRequest),
            "authentication_error" => Some(Self::Authentication),
            "billing_error" => Some(Self::Billing),
            "permission_error" => Some(Self::Permission),
            "not_found_error" => Some(Self::NotFound),
            "rate_limit_error" => Some(Self::RateLimit),
            "timeout_error" => Some(Self::Timeout),
            "api_error" => Some(Self::Api),
            "overloaded_error" => Some(Self::Overloaded),
            "memory_precondition_failed_error" => Some(Self::MemoryPreconditionFailed),
            "memory_path_conflict_error" => Some(Self::MemoryPathConflict),
            "conflict_error" => Some(Self::Conflict),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ErrorType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ErrorType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ErrorType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ErrorType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ErrorType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ErrorType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`ErrorObject::Timeout`] variant.
///
/// On the wire: a JSON object with `"type": "timeout_error"`.
///
/// [`ErrorObject::Timeout`]: variant@crate::types::shared::ErrorObject::Timeout
#[derive(Clone, Object)]
#[wire(reply, tag = "timeout_error")]
#[non_exhaustive]
pub struct GatewayTimeoutErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Request timeout\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`ErrorObject::InvalidRequest`] variant.
///
/// On the wire: a JSON object with `"type": "invalid_request_error"`.
///
/// [`ErrorObject::InvalidRequest`]: variant@crate::types::shared::ErrorObject::InvalidRequest
#[derive(Clone, Object)]
#[wire(reply, tag = "invalid_request_error")]
#[non_exhaustive]
pub struct InvalidRequestErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Invalid request\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`ErrorObject::NotFound`] variant.
///
/// On the wire: a JSON object with `"type": "not_found_error"`.
///
/// [`ErrorObject::NotFound`]: variant@crate::types::shared::ErrorObject::NotFound
#[derive(Clone, Object)]
#[wire(reply, tag = "not_found_error")]
#[non_exhaustive]
pub struct NotFoundErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Not found\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// Anthropic has disabled the organization for trust and safety reasons. An organization disabled for
/// any other reason, such as billing, does not get this code. `appeal_url`, when present, is where the
/// organization can appeal.
///
/// On the wire: a JSON object with `"error_code": "organization_on_hold"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "organization_on_hold"))]
#[non_exhaustive]
pub struct OrganizationOnHoldErrorDetails {
    /// The `appeal_url` field.
    pub appeal_url: Option<String>,
    pub(crate) rest: Rest,
}

impl OrganizationOnHoldErrorDetails {
    /// Returns the `error_code` field. It is normally `organization_on_hold`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Carried by the [`ErrorObject::Overloaded`] variant.
///
/// On the wire: a JSON object with `"type": "overloaded_error"`.
///
/// [`ErrorObject::Overloaded`]: variant@crate::types::shared::ErrorObject::Overloaded
#[derive(Clone, Object)]
#[wire(reply, tag = "overloaded_error")]
#[non_exhaustive]
pub struct OverloadedErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Overloaded\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`ErrorObject::Permission`] variant.
///
/// On the wire: a JSON object with `"type": "permission_error"`.
///
/// [`ErrorObject::Permission`]: variant@crate::types::shared::ErrorObject::Permission
#[derive(Clone, Object)]
#[wire(reply, tag = "permission_error")]
#[non_exhaustive]
pub struct PermissionErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Permission denied\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`ErrorObject::RateLimit`] variant.
///
/// On the wire: a JSON object with `"type": "rate_limit_error"`.
///
/// [`ErrorObject::RateLimit`]: variant@crate::types::shared::ErrorObject::RateLimit
#[derive(Clone, Object)]
#[wire(reply, tag = "rate_limit_error")]
#[non_exhaustive]
pub struct RateLimitErrorObject {
    /// A human-readable explanation of the error. Its wording can change, so don't match on it.
    #[wire(default = "\"Rate limited\"")]
    pub message: String,
    pub(crate) rest: Rest,
}

/// One of the Plugin's skills has the name of an organization skill that this API does not list. `skill_name`
/// is that name.
///
/// On the wire: a JSON object with `"error_code": "skill_name_taken"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "skill_name_taken"))]
#[non_exhaustive]
pub struct SkillNameTakenErrorDetails {
    /// The `skill_name` field.
    pub skill_name: String,
    pub(crate) rest: Rest,
}

impl SkillNameTakenErrorDetails {
    /// Returns the `error_code` field. It is normally `skill_name_taken`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The Workspace's storage and its user profile don't match: the Workspace and its storage must have
/// the same user profile, or both have none.
///
/// On the wire: a JSON object with `"error_code": "storage_profile_mismatch"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_profile_mismatch"))]
#[non_exhaustive]
pub struct StorageProfileMismatchErrorDetails {
    /// The storage setting that doesn't match the Workspace's user profile.
    pub field: String,
    pub(crate) rest: Rest,
}

impl StorageProfileMismatchErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_profile_mismatch`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The Workspace was created, but some of what the request asked for did not take effect, or may not
/// have. Don't send the create again. The error's `message` says what to do with the Workspace at `workspace_id`.
///
/// On the wire: a JSON object with `"error_code": "workspace_created_incomplete"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "workspace_created_incomplete"))]
#[non_exhaustive]
pub struct WorkspaceCreatedIncompleteErrorDetails {
    /// ID of the Workspace the request created.
    pub workspace_id: String,
    pub(crate) rest: Rest,
}

impl WorkspaceCreatedIncompleteErrorDetails {
    /// Returns the `error_code` field. It is normally `workspace_created_incomplete`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The type of the [`WorkspacePolicyViolationErrorDetails::field`] field.
///
/// [`WorkspacePolicyViolationErrorDetails::field`]: field@crate::types::shared::WorkspacePolicyViolationErrorDetails::field
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum WorkspacePolicyField {
    /// Wire value: `external_key_id`.
    ExternalKeyId,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl WorkspacePolicyField {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ExternalKeyId => "external_key_id",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["external_key_id"]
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
            "external_key_id" => Some(Self::ExternalKeyId),
            _ => None,
        }
    }
}

impl TryFrom<&str> for WorkspacePolicyField {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for WorkspacePolicyField {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for WorkspacePolicyField {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for WorkspacePolicyField {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for WorkspacePolicyField {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for WorkspacePolicyField {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The request breaks the organization's Workspace Policy. The message says which rule it broke; an organization
/// admin can see and change the policy in the Console.
///
/// On the wire: a JSON object with `"error_code": "workspace_policy_violation"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "workspace_policy_violation"))]
#[non_exhaustive]
pub struct WorkspacePolicyViolationErrorDetails {
    /// The request field the broken rule applies to. Other values may be returned.
    pub field: WorkspacePolicyField,
    pub(crate) rest: Rest,
}

impl WorkspacePolicyViolationErrorDetails {
    /// Returns the `error_code` field. It is normally `workspace_policy_violation`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The marketplace already holds this name. `plugin_id` is the Plugin that holds it, and can be absent.
///
/// On the wire: a JSON object with `"error_code": "plugin_name_taken"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "plugin_name_taken"))]
#[non_exhaustive]
pub struct PluginNameTakenErrorDetails {
    /// The `plugin_id` field.
    pub plugin_id: Option<String>,
    pub(crate) rest: Rest,
}

impl PluginNameTakenErrorDetails {
    /// Returns the `error_code` field. It is normally `plugin_name_taken`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The Plugin version was stored but is not yet usable in claude.ai. `plugin_id` and `plugin_version_id`
/// identify what was stored.
///
/// On the wire: a JSON object with `"error_code": "registration_pending"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "registration_pending"))]
#[non_exhaustive]
pub struct RegistrationPendingErrorDetails {
    /// The `plugin_id` field.
    pub plugin_id: String,
    /// The `plugin_version_id` field.
    pub plugin_version_id: String,
    pub(crate) rest: Rest,
}

impl RegistrationPendingErrorDetails {
    /// Returns the `error_code` field. It is normally `registration_pending`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The version in `plugin_version_id` did not pass its content scan, so it cannot be served.
///
/// On the wire: a JSON object with `"error_code": "scan_failed"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "scan_failed"))]
#[non_exhaustive]
pub struct ScanFailedErrorDetails {
    /// The `plugin_version_id` field.
    pub plugin_version_id: String,
    pub(crate) rest: Rest,
}

impl ScanFailedErrorDetails {
    /// Returns the `error_code` field. It is normally `scan_failed`, but a newer version of the API may
    /// send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The content scan of the version in `plugin_version_id` is still running. Retry once the scan finishes.
///
/// On the wire: a JSON object with `"error_code": "scan_pending"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "scan_pending"))]
#[non_exhaustive]
pub struct ScanPendingErrorDetails {
    /// The `plugin_version_id` field.
    pub plugin_version_id: String,
    pub(crate) rest: Rest,
}

impl ScanPendingErrorDetails {
    /// Returns the `error_code` field. It is normally `scan_pending`, but a newer version of the API
    /// may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}
