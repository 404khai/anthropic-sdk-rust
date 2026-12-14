// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Cow;

use wire_derive::{Object, StringEnum, Union};

use crate::{
    types::{
        UnknownValue, UnknownVariant,
        beta::{
            BetaApiKeyScopeMissingErrorDetails, BetaApprovalRequiredErrorDetails,
            BetaAuthorizationCheckUnavailableErrorDetails, BetaBlockNotRecordedErrorDetails,
            BetaBlockNotRemovedErrorDetails, BetaBundleAttachmentNotSupportedErrorDetails,
            BetaBundleOnCallErrorDetails, BetaCannotSignOutManagedMemberErrorDetails,
            BetaCannotSignOutMembershipAdminErrorDetails, BetaCannotSignOutOwnerErrorDetails,
            BetaCannotSignOutPrimaryOwnerErrorDetails,
            BetaCannotSignOutPrivilegedMemberErrorDetails, BetaCannotSignOutSelfErrorDetails,
            BetaClaudeTagWritesNotEnabledErrorDetails, BetaCmekFeatureUnsupportedErrorDetails,
            BetaCmekNotApprovedErrorDetails, BetaCmekNotRuledOutErrorDetails,
            BetaCmekOperationUnsupportedErrorDetails,
            BetaComplianceConfigurationRestrictedErrorDetails,
            BetaConnectorPreviouslyRemovedErrorDetails, BetaConnectorRequestApprovedErrorDetails,
            BetaConnectorRequestDeniedErrorDetails, BetaConnectorRequiresSetupErrorDetails,
            BetaConnectorUnavailableErrorDetails, BetaEnvironmentArchivedErrorDetails,
            BetaEnvironmentCreateDisabledErrorDetails, BetaEnvironmentNotFoundErrorDetails,
            BetaEnvironmentUpdateDisabledErrorDetails, BetaExternalKeyNotFoundErrorDetails,
            BetaExternalKeyProviderMismatchErrorDetails, BetaExternalStorageInUseErrorDetails,
            BetaExternalStorageInWorkspacePolicyErrorDetails,
            BetaExternalStorageNotAvailableErrorDetails,
            BetaGcpProjectControlledByAnotherOrganizationErrorDetails,
            BetaGcpProjectNotVerifiedErrorDetails, BetaGrantRequiredErrorDetails,
            BetaHeartbeatPreconditionFailedErrorDetails, BetaHumanReviewNotAvailableErrorDetails,
            BetaHumanReviewOnWithExternalStorageErrorDetails,
            BetaInvalidConfigTypeChangeErrorDetails, BetaInvalidMetadataErrorDetails,
            BetaInvalidStorageArnErrorDetails, BetaInvalidTagValueErrorDetails,
            BetaIpAllowlistBusyErrorDetails, BetaIpAllowlistCannotRemoveLastRangeErrorDetails,
            BetaIpAllowlistChangesDisabledErrorDetails, BetaIpAllowlistDuplicateRangeErrorDetails,
            BetaIpAllowlistRangeTooBroadErrorDetails, BetaIpAllowlistTooManyChangesErrorDetails,
            BetaIpAllowlistTooManyRangesErrorDetails, BetaIpAllowlistVersionMismatchErrorDetails,
            BetaIpAllowlistWouldLockOutErrorDetails, BetaIpNotInAllowedRangeErrorDetails,
            BetaLegalAttestationRequiredErrorDetails, BetaMcpServerNameInvalidErrorDetails,
            BetaOrganizationLevelScopedApiKeyRequiredErrorDetails,
            BetaOrganizationNotEligibleErrorDetails, BetaOrganizationNotEnrolledInBetaErrorDetails,
            BetaPluginLimitExceededErrorDetails, BetaPluginNotAvailableErrorDetails,
            BetaProviderNotAllowedErrorDetails, BetaRbacGroupManagedSettingsNotFoundErrorDetails,
            BetaRbacGroupNotFoundErrorDetails, BetaRbacGroupOrderLimitExceededErrorDetails,
            BetaRegionNotSupportedErrorDetails, BetaRemoteSessionsNotEnabledErrorDetails,
            BetaReportPageTooLargeErrorDetails, BetaRepositoryLimitExceededErrorDetails,
            BetaRepositoryNotAvailableErrorDetails, BetaRepositoryReadOnlyErrorDetails,
            BetaRepositoryRenamedErrorDetails, BetaRepositoryWritableErrorDetails,
            BetaRequestBodyTimeoutErrorDetails, BetaSettingsDocumentLimitExceededErrorDetails,
            BetaSettingsHistoryLimitExceededErrorDetails,
            BetaSlackChannelSetUpEnvironmentNotFoundErrorDetails,
            BetaSlackChannelSetUpSettingsConflictErrorDetails,
            BetaSlackChannelSetUpSettingsRefusedErrorDetails,
            BetaSpendLimitsAdminApiWritesNotEnabledErrorDetails,
            BetaStorageAlreadyRegisteredErrorDetails, BetaStorageAttachLimitReachedErrorDetails,
            BetaStorageCapacityReachedErrorDetails, BetaStorageChangedConcurrentlyErrorDetails,
            BetaStorageInUseErrorDetails, BetaStorageNotApprovedErrorDetails,
            BetaStorageNotAttachableErrorDetails, BetaStorageProfileStillRequiredErrorDetails,
            BetaStorageVerificationFailedErrorDetails, BetaTagKeyArchivedErrorDetails,
            BetaTagKeyNotListErrorDetails, BetaTagValueArchivedErrorDetails,
            BetaTagValueNotOnListErrorDetails, BetaTooManyConnectorRequestsErrorDetails,
            BetaTooManyConnectorsErrorDetails, BetaTooManyListedTagValuesErrorDetails,
            BetaTooManyReportGroupsErrorDetails, BetaTooManyUnlistedTagValuesErrorDetails,
            BetaTranscriptsStorageRequiredErrorDetails, BetaUnknownTagKeyErrorDetails,
            BetaUnsupportedRegionErrorDetails, BetaWorkspaceChangedConcurrentlyErrorDetails,
            user_profiles::eligibility_lists::{
                BetaEligibilityListFileRetiredErrorDetails, BetaEligibilityListNotFoundErrorDetails,
            },
        },
        files::{
            FileExpiredErrorDetails, FileNotDownloadableErrorDetails,
            StorageQuotaExceededErrorDetails,
        },
        messages::{
            AvailableToolsLimitExceededErrorDetails, CompactionBlockAmbiguousErrorDetails,
            CompactionBlockMisplacedErrorDetails, CompactionContentMismatchErrorDetails,
            CompactionIncompleteTurnErrorDetails, CompactionNothingToSummarizeErrorDetails,
            CompactionSignatureInvalidErrorDetails, CompactionTooManyToolReferencesErrorDetails,
            CompactionToolChangesMismatchErrorDetails, CompactionUnavailableErrorDetails,
            DocumentTextLimitExceededErrorDetails, ImageDimensionsTooLargeErrorDetails,
            MediaDownloadFailedErrorDetails, MediaProcessingFailedErrorDetails,
            ThreadAlreadyContinuedErrorDetails, ThreadContinueInFlightErrorDetails,
            ThreadFingerprintMismatchErrorDetails, ThreadNotFoundErrorDetails,
            ThreadUnsupportedRequestErrorDetails, ToolNameConflictErrorDetails,
            ToolReferenceUnresolvedErrorDetails,
        },
        skills::SkillReadBlockedUndecryptableErrorDetails,
        user_profiles::{
            UserProfileBillingNotAuthorizedErrorDetails, UserProfileNotBillableErrorDetails,
            UserProfileNotFoundErrorDetails, UserProfileRequiredErrorDetails,
        },
    },
    wire::Rest,
};

mod error;
mod error_details;
mod error_object;
mod workspace;

pub use error::*;
pub use error_details::*;
pub use error_object::*;
pub use workspace::*;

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

/// The API could not confirm that this request came from your organization, so it refused a change to
/// an API key. If you were updating an API key, the key did not change. If you were archiving a service
/// account, it is archived, but some of its API keys are not. If you were removing a user, they are still
/// a member, but they may be signed out and some of their API keys may be turned off. It is safe to
/// send the same request again. If the error continues, contact Anthropic support and give them the
/// `request_id` from this response.
///
/// On the wire: a JSON object with `"error_code": "api_key_requester_unconfirmed"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "api_key_requester_unconfirmed"))]
#[non_exhaustive]
pub struct ApiKeyRequesterUnconfirmedErrorDetails {
    pub(crate) rest: Rest,
}

impl ApiKeyRequesterUnconfirmedErrorDetails {
    /// Returns the `error_code` field. It is normally `api_key_requester_unconfirmed`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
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

/// The API key belongs to the Claude Code workspace, and the user who created it is no longer a member
/// of the organization or of that workspace.
///
/// On the wire: a JSON object with `"error_code": "claude_code_key_creator_not_member"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "claude_code_key_creator_not_member"))]
#[non_exhaustive]
pub struct ClaudeCodeKeyCreatorNotMemberErrorDetails {
    pub(crate) rest: Rest,
}

impl ClaudeCodeKeyCreatorNotMemberErrorDetails {
    /// Returns the `error_code` field. It is normally `claude_code_key_creator_not_member`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The request comes from a Claude Code version older than the minimum that the requested model or the
/// organization requires. Update Claude Code, then retry.
///
/// On the wire: a JSON object with `"error_code": "claude_code_version_too_old"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "claude_code_version_too_old"))]
#[non_exhaustive]
pub struct ClaudeCodeVersionTooOldErrorDetails {
    pub(crate) rest: Rest,
}

impl ClaudeCodeVersionTooOldErrorDetails {
    /// Returns the `error_code` field. It is normally `claude_code_version_too_old`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The workspace's encryption settings could not be read, so the request was refused. Retry in a few minutes.
///
/// On the wire: a JSON object with `"error_code": "cmek_context_unavailable"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cmek_context_unavailable"))]
#[non_exhaustive]
pub struct CmekContextUnavailableErrorDetails {
    pub(crate) rest: Rest,
}

impl CmekContextUnavailableErrorDetails {
    /// Returns the `error_code` field. It is normally `cmek_context_unavailable`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The workspace's customer-managed encryption key is disabled or revoked. Re-enable the key, then retry.
///
/// On the wire: a JSON object with `"error_code": "cmek_key_disabled"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cmek_key_disabled"))]
#[non_exhaustive]
pub struct CmekKeyDisabledErrorDetails {
    pub(crate) rest: Rest,
}

impl CmekKeyDisabledErrorDetails {
    /// Returns the `error_code` field. It is normally `cmek_key_disabled`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The key management service's network access controls blocked the request to the workspace's customer-managed
/// encryption key. The key itself may be healthy.
///
/// On the wire: a JSON object with `"error_code": "cmek_key_network_blocked"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cmek_key_network_blocked"))]
#[non_exhaustive]
pub struct CmekKeyNetworkBlockedErrorDetails {
    pub(crate) rest: Rest,
}

impl CmekKeyNetworkBlockedErrorDetails {
    /// Returns the `error_code` field. It is normally `cmek_key_network_blocked`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The workspace's customer-managed encryption key could not be reached. Retry the request; if this
/// continues, check that the key is available in your key management service, or contact Anthropic support.
///
/// On the wire: a JSON object with `"error_code": "cmek_key_unreachable"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cmek_key_unreachable"))]
#[non_exhaustive]
pub struct CmekKeyUnreachableErrorDetails {
    pub(crate) rest: Rest,
}

impl CmekKeyUnreachableErrorDetails {
    /// Returns the `error_code` field. It is normally `cmek_key_unreachable`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The organization has reached the spend limit of its contract.
///
/// On the wire: a JSON object with `"error_code": "contract_spend_limit_reached"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "contract_spend_limit_reached"))]
#[non_exhaustive]
pub struct ContractSpendLimitReachedErrorDetails {
    pub(crate) rest: Rest,
}

impl ContractSpendLimitReachedErrorDetails {
    /// Returns the `error_code` field. It is normally `contract_spend_limit_reached`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The organization has crossed the monthly API usage threshold of its API tier.
///
/// On the wire: a JSON object with `"error_code": "enforced_spend_limit_reached"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "enforced_spend_limit_reached"))]
#[non_exhaustive]
pub struct EnforcedSpendLimitReachedErrorDetails {
    pub(crate) rest: Rest,
}

impl EnforcedSpendLimitReachedErrorDetails {
    /// Returns the `error_code` field. It is normally `enforced_spend_limit_reached`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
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

/// The request sets no `inference_geo`, and its workspace has no default inference geo that the request
/// can use. Set `inference_geo` on the request, or set the workspace's default.
///
/// On the wire: a JSON object with `"error_code": "inference_geo_required"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "inference_geo_required"))]
#[non_exhaustive]
pub struct InferenceGeoRequiredErrorDetails {
    pub(crate) rest: Rest,
}

impl InferenceGeoRequiredErrorDetails {
    /// Returns the `error_code` field. It is normally `inference_geo_required`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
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

/// The organization can only send requests that are billed to a customer through Linked billing. This
/// request doesn't bill a user profile, or it bills one that's linked to the organization itself. Set
/// `billing_policy.bill_to` to `"user_profile"` and name the customer's user profile in the `anthropic-user-profile-id` header.
///
/// On the wire: a JSON object with `"error_code": "linked_billing_required"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "linked_billing_required"))]
#[non_exhaustive]
pub struct LinkedBillingRequiredErrorDetails {
    pub(crate) rest: Rest,
}

impl LinkedBillingRequiredErrorDetails {
    /// Returns the `error_code` field. It is normally `linked_billing_required`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Anthropic cannot currently bill the organization linked to the request's user profile, for a reason
/// that lies with that organization's own account. The response does not say what the reason is.
///
/// On the wire: a JSON object with `"error_code": "linked_organization_billing_unavailable"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "linked_organization_billing_unavailable"))]
#[non_exhaustive]
pub struct LinkedOrganizationBillingUnavailableErrorDetails {
    pub(crate) rest: Rest,
}

impl LinkedOrganizationBillingUnavailableErrorDetails {
    /// Returns the `error_code` field. It is normally `linked_organization_billing_unavailable`, but
    /// a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The organization linked to the request's user profile has reached a spend limit that it set, or lacks
/// credit for the request. The response does not say which applies.
///
/// On the wire: a JSON object with `"error_code": "linked_organization_spend_limit_reached"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "linked_organization_spend_limit_reached"))]
#[non_exhaustive]
pub struct LinkedOrganizationSpendLimitReachedErrorDetails {
    pub(crate) rest: Rest,
}

impl LinkedOrganizationSpendLimitReachedErrorDetails {
    /// Returns the `error_code` field. It is normally `linked_organization_spend_limit_reached`, but
    /// a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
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

/// The endpoint does not support the organization's type. Each endpoint's description says which organization
/// types it supports.
///
/// On the wire: a JSON object with `"error_code": "organization_type_not_supported"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "organization_type_not_supported"))]
#[non_exhaustive]
pub struct OrganizationTypeNotSupportedErrorDetails {
    pub(crate) rest: Rest,
}

impl OrganizationTypeNotSupportedErrorDetails {
    /// Returns the `error_code` field. It is normally `organization_type_not_supported`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Anthropic has turned off URL image and document sources, the `web_fetch` tool and `mcp_servers` for
/// the organization, so the request cannot use them.
///
/// On the wire: a JSON object with `"error_code": "organization_url_fetch_disabled"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "organization_url_fetch_disabled"))]
#[non_exhaustive]
pub struct OrganizationUrlFetchDisabledErrorDetails {
    pub(crate) rest: Rest,
}

impl OrganizationUrlFetchDisabledErrorDetails {
    /// Returns the `error_code` field. It is normally `organization_url_fetch_disabled`, but a newer
    /// version of the API may send another value.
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

/// The endpoint serves only organizations that belong to a parent organization, and this organization
/// belongs to none.
///
/// On the wire: a JSON object with `"error_code": "parent_organization_required"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "parent_organization_required"))]
#[non_exhaustive]
pub struct ParentOrganizationRequiredErrorDetails {
    pub(crate) rest: Rest,
}

impl ParentOrganizationRequiredErrorDetails {
    /// Returns the `error_code` field. It is normally `parent_organization_required`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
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

/// The request would exceed a ramp limit, which caps how fast usage can grow. Retry after the time in
/// the `retry-after` header.
///
/// On the wire: a JSON object with `"error_code": "ramp_limit_exceeded"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "ramp_limit_exceeded"))]
#[non_exhaustive]
pub struct RampLimitExceededErrorDetails {
    pub(crate) rest: Rest,
}

impl RampLimitExceededErrorDetails {
    /// Returns the `error_code` field. It is normally `ramp_limit_exceeded`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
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

/// The request body is not valid for its `Content-Encoding`.
///
/// On the wire: a JSON object with `"error_code": "request_body_encoding_invalid"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "request_body_encoding_invalid"))]
#[non_exhaustive]
pub struct RequestBodyEncodingInvalidErrorDetails {
    pub(crate) rest: Rest,
}

impl RequestBodyEncodingInvalidErrorDetails {
    /// Returns the `error_code` field. It is normally `request_body_encoding_invalid`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The request's `Content-Encoding` is not supported.
///
/// On the wire: a JSON object with `"error_code": "request_body_encoding_unsupported"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "request_body_encoding_unsupported"))]
#[non_exhaustive]
pub struct RequestBodyEncodingUnsupportedErrorDetails {
    pub(crate) rest: Rest,
}

impl RequestBodyEncodingUnsupportedErrorDetails {
    /// Returns the `error_code` field. It is normally `request_body_encoding_unsupported`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The compressed request body exceeds the request size limit once decoded.
///
/// On the wire: a JSON object with `"error_code": "request_body_too_large_after_decoding"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "request_body_too_large_after_decoding"))]
#[non_exhaustive]
pub struct RequestBodyTooLargeAfterDecodingErrorDetails {
    pub(crate) rest: Rest,
}

impl RequestBodyTooLargeAfterDecodingErrorDetails {
    /// Returns the `error_code` field. It is normally `request_body_too_large_after_decoding`, but a
    /// newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The request body holds more JSON values than the limit. Each string, number, boolean, null, array
/// and object counts, at any depth; object keys do not. Send a request with fewer values.
///
/// On the wire: a JSON object with `"error_code": "request_json_values_limit_exceeded"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "request_json_values_limit_exceeded"))]
#[non_exhaustive]
pub struct RequestJsonValuesLimitExceededErrorDetails {
    pub(crate) rest: Rest,
}

impl RequestJsonValuesLimitExceededErrorDetails {
    /// Returns the `error_code` field. It is normally `request_json_values_limit_exceeded`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The request came from a Claude sandbox with restricted network access, which is not allowed to make
/// this request. Send it from outside the sandbox, or from a sandbox with unrestricted network access.
///
/// On the wire: a JSON object with `"error_code": "sandbox_egress_restricted"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "sandbox_egress_restricted"))]
#[non_exhaustive]
pub struct SandboxEgressRestrictedErrorDetails {
    pub(crate) rest: Rest,
}

impl SandboxEgressRestrictedErrorDetails {
    /// Returns the `error_code` field. It is normally `sandbox_egress_restricted`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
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

/// This workspace's storage isn't ready. Try again in a minute. If it still isn't ready after 10 minutes,
/// check its status under Storage destinations in the Claude Console, then contact your Anthropic account team.
///
/// On the wire: a JSON object with `"error_code": "storage_not_ready"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_not_ready"))]
#[non_exhaustive]
pub struct StorageNotReadyErrorDetails {
    pub(crate) rest: Rest,
}

impl StorageNotReadyErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_not_ready`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The Workspace was archived, but External Storage was attached to it during the archive and is still
/// attached. To detach it, archive the Workspace again as a caller with the `data-controls:external-storage:attach` permission.
///
/// On the wire: a JSON object with `"error_code": "storage_attached_during_archive"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "storage_attached_during_archive"))]
#[non_exhaustive]
pub struct StorageAttachedDuringArchiveErrorDetails {
    pub(crate) rest: Rest,
}

impl StorageAttachedDuringArchiveErrorDetails {
    /// Returns the `error_code` field. It is normally `storage_attached_during_archive`, but a newer
    /// version of the API may send another value.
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
    #[wire(getter_name = "field_")]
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

/// The request's `Content-Type` header names a charset other than UTF-8, ISO-8859-1 or US-ASCII. Send
/// the request with no charset, or with one of these.
///
/// On the wire: a JSON object with `"error_code": "unsupported_charset"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "unsupported_charset"))]
#[non_exhaustive]
pub struct UnsupportedCharsetErrorDetails {
    pub(crate) rest: Rest,
}

impl UnsupportedCharsetErrorDetails {
    /// Returns the `error_code` field. It is normally `unsupported_charset`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Some of the request's changes may have been saved and others not. Send the same request again to
/// finish it; changes already saved aren't repeated.
///
/// On the wire: a JSON object with `"error_code": "change_outcome_unknown"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "change_outcome_unknown"))]
#[non_exhaustive]
pub struct ChangeOutcomeUnknownErrorDetails {
    pub(crate) rest: Rest,
}

impl ChangeOutcomeUnknownErrorDetails {
    /// Returns the `error_code` field. It is normally `change_outcome_unknown`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Another change to the organization's members is in progress. Retry the request once it completes.
///
/// On the wire: a JSON object with `"error_code": "concurrent_membership_change"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "concurrent_membership_change"))]
#[non_exhaustive]
pub struct ConcurrentMembershipChangeErrorDetails {
    pub(crate) rest: Rest,
}

impl ConcurrentMembershipChangeErrorDetails {
    /// Returns the `error_code` field. It is normally `concurrent_membership_change`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The organization has reached the member limit that Anthropic set for it. Pending invites count toward
/// the limit.
///
/// On the wire: a JSON object with `"error_code": "org_member_limit_exceeded"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "org_member_limit_exceeded"))]
#[non_exhaustive]
pub struct OrgMemberLimitExceededErrorDetails {
    pub(crate) rest: Rest,
}

impl OrgMemberLimitExceededErrorDetails {
    /// Returns the `error_code` field. It is normally `org_member_limit_exceeded`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The organization has reached its limit of active API keys.
///
/// On the wire: a JSON object with `"error_code": "org_api_key_limit_exceeded"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "org_api_key_limit_exceeded"))]
#[non_exhaustive]
pub struct OrgApiKeyLimitExceededErrorDetails {
    pub(crate) rest: Rest,
}

impl OrgApiKeyLimitExceededErrorDetails {
    /// Returns the `error_code` field. It is normally `org_api_key_limit_exceeded`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// No RBAC Role with this ID was found.
///
/// On the wire: a JSON object with `"error_code": "rbac_role_not_found"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "rbac_role_not_found"))]
#[non_exhaustive]
pub struct RbacRoleNotFoundErrorDetails {
    pub(crate) rest: Rest,
}

impl RbacRoleNotFoundErrorDetails {
    /// Returns the `error_code` field. It is normally `rbac_role_not_found`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// A role attached to an RBAC Group in the request grants owner access, so this API does not add members
/// to that group (directly or through an invite), remove its members, or delete it. Make the change in
/// the organization's admin settings in Claude.
///
/// On the wire: a JSON object with `"error_code": "rbac_group_grants_owner_access"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "rbac_group_grants_owner_access"))]
#[non_exhaustive]
pub struct RbacGroupGrantsOwnerAccessErrorDetails {
    pub(crate) rest: Rest,
}

impl RbacGroupGrantsOwnerAccessErrorDetails {
    /// Returns the `error_code` field. It is normally `rbac_group_grants_owner_access`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The API could not finish checking whether an RBAC Group in the request grants owner access, so it
/// made no change. Retrying the same request will not help. Make the change in the organization's admin
/// settings in Claude.
///
/// On the wire: a JSON object with `"error_code": "rbac_group_owner_access_unconfirmed"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "rbac_group_owner_access_unconfirmed"))]
#[non_exhaustive]
pub struct RbacGroupOwnerAccessUnconfirmedErrorDetails {
    pub(crate) rest: Rest,
}

impl RbacGroupOwnerAccessUnconfirmedErrorDetails {
    /// Returns the `error_code` field. It is normally `rbac_group_owner_access_unconfirmed`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The external key changed while the request was validating it. Send the request again.
///
/// On the wire: a JSON object with `"error_code": "external_key_changed"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "external_key_changed"))]
#[non_exhaustive]
pub struct ExternalKeyChangedErrorDetails {
    pub(crate) rest: Rest,
}

impl ExternalKeyChangedErrorDetails {
    /// Returns the `error_code` field. It is normally `external_key_changed`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The External Key can't be deleted or reconfigured while the organization's Workspace Policy lists
/// it as an allowed key.
///
/// On the wire: a JSON object with `"error_code": "external_key_in_workspace_policy"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "external_key_in_workspace_policy"))]
#[non_exhaustive]
pub struct ExternalKeyInWorkspacePolicyErrorDetails {
    pub(crate) rest: Rest,
}

impl ExternalKeyInWorkspacePolicyErrorDetails {
    /// Returns the `error_code` field. It is normally `external_key_in_workspace_policy`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The External Key failed Anthropic's validation, so the request was refused. The message gives the
/// reason, if there is one.
///
/// On the wire: a JSON object with `"error_code": "external_key_validation_failed"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "external_key_validation_failed"))]
#[non_exhaustive]
pub struct ExternalKeyValidationFailedErrorDetails {
    pub(crate) rest: Rest,
}

impl ExternalKeyValidationFailedErrorDetails {
    /// Returns the `error_code` field. It is normally `external_key_validation_failed`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Anthropic's validation of the External Key did not finish in time, so the request was refused. Wait
/// a moment, then send the request again.
///
/// On the wire: a JSON object with `"error_code": "external_key_validation_timed_out"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "external_key_validation_timed_out"))]
#[non_exhaustive]
pub struct ExternalKeyValidationTimedOutErrorDetails {
    pub(crate) rest: Rest,
}

impl ExternalKeyValidationTimedOutErrorDetails {
    /// Returns the `error_code` field. It is normally `external_key_validation_timed_out`, but a newer
    /// version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The email address already belongs to a user in the organization. The message names the user.
///
/// On the wire: a JSON object with `"error_code": "already_member"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "already_member"))]
#[non_exhaustive]
pub struct AlreadyMemberErrorDetails {
    pub(crate) rest: Rest,
}

impl AlreadyMemberErrorDetails {
    /// Returns the `error_code` field. It is normally `already_member`, but a newer version of the API
    /// may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The email address's domain is not one of the verified domains of the organization's parent organization.
///
/// On the wire: a JSON object with `"error_code": "cannot_invite_emails_with_unverified_domains"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cannot_invite_emails_with_unverified_domains"))]
#[non_exhaustive]
pub struct CannotInviteEmailsWithUnverifiedDomainsErrorDetails {
    pub(crate) rest: Rest,
}

impl CannotInviteEmailsWithUnverifiedDomainsErrorDetails {
    /// Returns the `error_code` field. It is normally `cannot_invite_emails_with_unverified_domains`,
    /// but a newer version of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The user is the organization's only member. Add another member before removing this one.
///
/// On the wire: a JSON object with `"error_code": "cannot_remove_last_member"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "cannot_remove_last_member"))]
#[non_exhaustive]
pub struct CannotRemoveLastMemberErrorDetails {
    pub(crate) rest: Rest,
}

impl CannotRemoveLastMemberErrorDetails {
    /// Returns the `error_code` field. It is normally `cannot_remove_last_member`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The organization restricts invites to an allowed list of email domains, and the list is empty or does
/// not include the email address's domain.
///
/// On the wire: a JSON object with `"error_code": "email_domain_not_allowed"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "email_domain_not_allowed"))]
#[non_exhaustive]
pub struct EmailDomainNotAllowedErrorDetails {
    pub(crate) rest: Rest,
}

impl EmailDomainNotAllowedErrorDetails {
    /// Returns the `error_code` field. It is normally `email_domain_not_allowed`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// A pending invite already exists for the email address. The message names the invite.
///
/// On the wire: a JSON object with `"error_code": "invite_already_exists"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "invite_already_exists"))]
#[non_exhaustive]
pub struct InviteAlreadyExistsErrorDetails {
    pub(crate) rest: Rest,
}

impl InviteAlreadyExistsErrorDetails {
    /// Returns the `error_code` field. It is normally `invite_already_exists`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The organization has a Business Associate Agreement (BAA), which does not cover Enterprise Frontier
/// Safeguards, so the request changed nothing. Make the change in the Claude Console and confirm that
/// no protected health information (PHI) will be sent to the Workspace.
///
/// On the wire: a JSON object with `"error_code": "baa_confirmation_required"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "baa_confirmation_required"))]
#[non_exhaustive]
pub struct BaaConfirmationRequiredErrorDetails {
    pub(crate) rest: Rest,
}

impl BaaConfirmationRequiredErrorDetails {
    /// Returns the `error_code` field. It is normally `baa_confirmation_required`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// After this request, the External Key and the Workspace would not have the same user profile. A key
/// and its Workspace must have the same user profile, or both have none.
///
/// On the wire: a JSON object with `"error_code": "key_profile_mismatch"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "key_profile_mismatch"))]
#[non_exhaustive]
pub struct KeyProfileMismatchErrorDetails {
    pub(crate) rest: Rest,
}

impl KeyProfileMismatchErrorDetails {
    /// Returns the `error_code` field. It is normally `key_profile_mismatch`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// An earlier delete of a user profile removed it from the Workspace, and a user profile can't be attached
/// to that Workspace again. Create a new Workspace for the user profile.
///
/// On the wire: a JSON object with `"error_code": "user_profile_cleared"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "user_profile_cleared"))]
#[non_exhaustive]
pub struct UserProfileClearedErrorDetails {
    pub(crate) rest: Rest,
}

impl UserProfileClearedErrorDetails {
    /// Returns the `error_code` field. It is normally `user_profile_cleared`, but a newer version of
    /// the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// The Compliance API can't be disabled because the organization has a feature that requires it. The
/// error message says which feature. For help, contact Anthropic support.
///
/// On the wire: a JSON object with `"error_code": "compliance_api_in_use"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "compliance_api_in_use"))]
#[non_exhaustive]
pub struct ComplianceApiInUseErrorDetails {
    pub(crate) rest: Rest,
}

impl ComplianceApiInUseErrorDetails {
    /// Returns the `error_code` field. It is normally `compliance_api_in_use`, but a newer version of
    /// the API may send another value.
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
