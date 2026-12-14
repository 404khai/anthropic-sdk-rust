// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The details of an API error. See [`ApiError::details`].
///
/// [`ApiError::details`]: crate::ApiError::details
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "error_code")]
#[non_exhaustive]
pub enum ErrorDetails {
    /// The tools available after a message exceed a limit on their number or their size.
    ///
    /// `"error_code": "available_tools_limit_exceeded"`
    #[wire("available_tools_limit_exceeded")]
    AvailableToolsLimitExceeded(AvailableToolsLimitExceededErrorDetails),
    /// The API key belongs to the Claude Code workspace, and the user who created it is no longer a member
    /// of the organization or of that workspace.
    ///
    /// `"error_code": "claude_code_key_creator_not_member"`
    #[wire("claude_code_key_creator_not_member")]
    ClaudeCodeKeyCreatorNotMember(ClaudeCodeKeyCreatorNotMemberErrorDetails),
    /// The request comes from a Claude Code version older than the minimum that the requested model
    /// or the organization requires. Update Claude Code, then retry.
    ///
    /// `"error_code": "claude_code_version_too_old"`
    #[wire("claude_code_version_too_old")]
    ClaudeCodeVersionTooOld(ClaudeCodeVersionTooOldErrorDetails),
    /// The workspace's customer-managed encryption key is disabled or revoked. Re-enable the key, then retry.
    ///
    /// `"error_code": "cmek_key_disabled"`
    #[wire("cmek_key_disabled")]
    CmekKeyDisabled(CmekKeyDisabledErrorDetails),
    /// The key management service's network access controls blocked the request to the workspace's customer-managed
    /// encryption key. The key itself may be healthy.
    ///
    /// `"error_code": "cmek_key_network_blocked"`
    #[wire("cmek_key_network_blocked")]
    CmekKeyNetworkBlocked(CmekKeyNetworkBlockedErrorDetails),
    /// `messages` holds more than one `compaction` block with content. Send only the block the conversation
    /// returned last.
    ///
    /// `"error_code": "compaction_block_ambiguous"`
    #[wire("compaction_block_ambiguous")]
    CompactionBlockAmbiguous(CompactionBlockAmbiguousErrorDetails),
    /// The `compaction` block is not the first block of the conversation, or is in a `system` message.
    ///
    /// `"error_code": "compaction_block_misplaced"`
    #[wire("compaction_block_misplaced")]
    CompactionBlockMisplaced(CompactionBlockMisplacedErrorDetails),
    /// The `compaction` block's `content` differs from the text its `signature` recorded.
    ///
    /// `"error_code": "compaction_content_mismatch"`
    #[wire("compaction_content_mismatch")]
    CompactionContentMismatch(CompactionContentMismatchErrorDetails),
    /// The compaction request ends on an `assistant` turn that is not finished.
    ///
    /// `"error_code": "compaction_incomplete_turn"`
    #[wire("compaction_incomplete_turn")]
    CompactionIncompleteTurn(CompactionIncompleteTurnErrorDetails),
    /// `messages` holds no `user` or `assistant` content to summarize or adopt.
    ///
    /// `"error_code": "compaction_nothing_to_summarize"`
    #[wire("compaction_nothing_to_summarize")]
    CompactionNothingToSummarize(CompactionNothingToSummarizeErrorDetails),
    /// The `compaction` block's `signature` does not verify.
    ///
    /// `"error_code": "compaction_signature_invalid"`
    #[wire("compaction_signature_invalid")]
    CompactionSignatureInvalid(CompactionSignatureInvalidErrorDetails),
    /// The conversation references more distinct tools than a `compaction` block can record.
    ///
    /// `"error_code": "compaction_too_many_tool_references"`
    #[wire("compaction_too_many_tool_references")]
    CompactionTooManyToolReferences(CompactionTooManyToolReferencesErrorDetails),
    /// The `compaction` block's `tool_changes` differs from what was returned with the block.
    ///
    /// `"error_code": "compaction_tool_changes_mismatch"`
    #[wire("compaction_tool_changes_mismatch")]
    CompactionToolChangesMismatch(CompactionToolChangesMismatchErrorDetails),
    /// The longest side of one or more images in the request exceeds the image size limit. Scale each
    /// image in `paths` so that neither side exceeds `max_side_length_pixels`, or remove it, then retry.
    ///
    /// `"error_code": "image_dimensions_too_large"`
    #[wire("image_dimensions_too_large")]
    ImageDimensionsTooLarge(ImageDimensionsTooLargeErrorDetails),
    /// The request sets no `inference_geo`, and its workspace has no default inference geo that the request
    /// can use. Set `inference_geo` on the request, or set the workspace's default.
    ///
    /// `"error_code": "inference_geo_required"`
    #[wire("inference_geo_required")]
    InferenceGeoRequired(InferenceGeoRequiredErrorDetails),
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
    /// Anthropic has turned off URL image and document sources, the `web_fetch` tool and `mcp_servers`
    /// for the organization, so the request cannot use them.
    ///
    /// `"error_code": "organization_url_fetch_disabled"`
    #[wire("organization_url_fetch_disabled")]
    OrganizationUrlFetchDisabled(OrganizationUrlFetchDisabledErrorDetails),
    /// The request body is not valid for its `Content-Encoding`.
    ///
    /// `"error_code": "request_body_encoding_invalid"`
    #[wire("request_body_encoding_invalid")]
    RequestBodyEncodingInvalid(RequestBodyEncodingInvalidErrorDetails),
    /// The request's `Content-Encoding` is not supported.
    ///
    /// `"error_code": "request_body_encoding_unsupported"`
    #[wire("request_body_encoding_unsupported")]
    RequestBodyEncodingUnsupported(RequestBodyEncodingUnsupportedErrorDetails),
    /// The request body holds more JSON values than the limit. Each string, number, boolean, null, array
    /// and object counts, at any depth; object keys do not. Send a request with fewer values.
    ///
    /// `"error_code": "request_json_values_limit_exceeded"`
    #[wire("request_json_values_limit_exceeded")]
    RequestJsonValuesLimitExceeded(RequestJsonValuesLimitExceededErrorDetails),
    /// The response that `previous_message_id` names has already been continued, and each response can
    /// be continued only once. Continue from the Thread's most recent response `id`.
    ///
    /// `"error_code": "thread_already_continued"`
    #[wire("thread_already_continued")]
    ThreadAlreadyContinued(ThreadAlreadyContinuedErrorDetails),
    /// Another request is still continuing from the same `previous_message_id`. Wait for it to complete
    /// and continue from its response `id`, or replay the full conversation with `thread: {"type": "create"}`.
    ///
    /// `"error_code": "thread_continue_in_flight"`
    #[wire("thread_continue_in_flight")]
    ThreadContinueInFlight(ThreadContinueInFlightErrorDetails),
    /// A field that must stay the same across a Thread's turns differs from the value stored with the
    /// Thread; the message names each such field. Send the stored values, or replay the full conversation
    /// with `thread: {"type": "create"}` to change them.
    ///
    /// `"error_code": "thread_fingerprint_mismatch"`
    #[wire("thread_fingerprint_mismatch")]
    ThreadFingerprintMismatch(ThreadFingerprintMismatchErrorDetails),
    /// The request combines `thread` with a request field or an organization setting that Threads do
    /// not support; `unsupported`, when present, names it. Send the full conversation without `thread`,
    /// or change that field.
    ///
    /// `"error_code": "thread_unsupported_request"`
    #[wire("thread_unsupported_request")]
    ThreadUnsupportedRequest(ThreadUnsupportedRequestErrorDetails),
    /// A tool made available in `messages` takes a name that an available tool of another kind, or of
    /// another MCP server, already holds.
    ///
    /// `"error_code": "tool_name_conflict"`
    #[wire("tool_name_conflict")]
    ToolNameConflict(ToolNameConflictErrorDetails),
    /// A tool change or MCP tool listing references a tool or MCP server that is not defined at that
    /// position in the conversation.
    ///
    /// `"error_code": "tool_reference_unresolved"`
    #[wire("tool_reference_unresolved")]
    ToolReferenceUnresolved(ToolReferenceUnresolvedErrorDetails),
    /// The request sets `billing_policy.bill_to` to `"user_profile"` but names no user profile. Name
    /// the profile to bill in the `anthropic-user-profile-id` header.
    ///
    /// `"error_code": "user_profile_required"`
    #[wire("user_profile_required")]
    UserProfileRequired(UserProfileRequiredErrorDetails),
    /// Anthropic cannot currently bill the organization linked to the request's user profile, for a
    /// reason that lies with that organization's own account. The response does not say what the reason is.
    ///
    /// `"error_code": "linked_organization_billing_unavailable"`
    #[wire("linked_organization_billing_unavailable")]
    LinkedOrganizationBillingUnavailable(LinkedOrganizationBillingUnavailableErrorDetails),
    /// The organization linked to the request's user profile has reached a spend limit that it set,
    /// or lacks credit for the request. The response does not say which applies.
    ///
    /// `"error_code": "linked_organization_spend_limit_reached"`
    #[wire("linked_organization_spend_limit_reached")]
    LinkedOrganizationSpendLimitReached(LinkedOrganizationSpendLimitReachedErrorDetails),
    /// The organization can only send requests that are billed to a customer through Linked billing.
    /// This request doesn't bill a user profile, or it bills one that's linked to the organization itself.
    /// Set `billing_policy.bill_to` to `"user_profile"` and name the customer's user profile in the
    /// `anthropic-user-profile-id` header.
    ///
    /// `"error_code": "linked_billing_required"`
    #[wire("linked_billing_required")]
    LinkedBillingRequired(LinkedBillingRequiredErrorDetails),
    /// The customer that the request's user profile represents has not authorized the caller to bill
    /// them, or the authorization that the request's credential uses has ended. The response does not
    /// say which applies.
    ///
    /// `"error_code": "user_profile_billing_not_authorized"`
    #[wire("user_profile_billing_not_authorized")]
    UserProfileBillingNotAuthorized(UserProfileBillingNotAuthorizedErrorDetails),
    /// The request's user profile cannot be billed. The response gives no more specific error code and
    /// does not say what the reason is.
    ///
    /// `"error_code": "user_profile_not_billable"`
    #[wire("user_profile_not_billable")]
    UserProfileNotBillable(UserProfileNotBillableErrorDetails),
    /// No usable Thread state was found for `previous_message_id`. Replay the full conversation with
    /// `thread: {"type": "create"}` to start a new Thread.
    ///
    /// `"error_code": "thread_not_found"`
    #[wire("thread_not_found")]
    ThreadNotFound(ThreadNotFoundErrorDetails),
    /// A custom skill the request names is stored under an encryption key state the workspace cannot
    /// currently decrypt.
    ///
    /// `"error_code": "skill_read_blocked_undecryptable"`
    #[wire("skill_read_blocked_undecryptable")]
    SkillReadBlockedUndecryptable(SkillReadBlockedUndecryptableErrorDetails),
    /// The compressed request body exceeds the request size limit once decoded.
    ///
    /// `"error_code": "request_body_too_large_after_decoding"`
    #[wire("request_body_too_large_after_decoding")]
    RequestBodyTooLargeAfterDecoding(RequestBodyTooLargeAfterDecodingErrorDetails),
    /// The organization has reached the spend limit of its contract.
    ///
    /// `"error_code": "contract_spend_limit_reached"`
    #[wire("contract_spend_limit_reached")]
    ContractSpendLimitReached(ContractSpendLimitReachedErrorDetails),
    /// The organization has crossed the monthly API usage threshold of its API tier.
    ///
    /// `"error_code": "enforced_spend_limit_reached"`
    #[wire("enforced_spend_limit_reached")]
    EnforcedSpendLimitReached(EnforcedSpendLimitReachedErrorDetails),
    /// The request would exceed a ramp limit, which caps how fast usage can grow. Retry after the time
    /// in the `retry-after` header.
    ///
    /// `"error_code": "ramp_limit_exceeded"`
    #[wire("ramp_limit_exceeded")]
    RampLimitExceeded(RampLimitExceededErrorDetails),
    /// The workspace's customer-managed encryption key could not be reached. Retry the request; if this
    /// continues, check that the key is available in your key management service, or contact Anthropic support.
    ///
    /// `"error_code": "cmek_key_unreachable"`
    #[wire("cmek_key_unreachable")]
    CmekKeyUnreachable(CmekKeyUnreachableErrorDetails),
    /// This workspace's storage isn't ready. Try again in a minute. If it still isn't ready after 10
    /// minutes, check its status under Storage destinations in the Claude Console, then contact your
    /// Anthropic account team.
    ///
    /// `"error_code": "storage_not_ready"`
    #[wire("storage_not_ready")]
    StorageNotReady(StorageNotReadyErrorDetails),
    /// The compaction could not be completed for a transient server reason. Retry the request.
    ///
    /// `"error_code": "compaction_unavailable"`
    #[wire("compaction_unavailable")]
    CompactionUnavailable(CompactionUnavailableErrorDetails),
    /// The request's PDFs hold too much text, or its cited documents and web search results could be
    /// split into too many sentences. Send less text.
    ///
    /// `"error_code": "document_text_limit_exceeded"`
    #[wire("document_text_limit_exceeded")]
    DocumentTextLimitExceeded(DocumentTextLimitExceededErrorDetails),
    /// The request's Workspace has Human Review turned off, and this operation is not available there.
    /// Use a Workspace with Human Review on.
    ///
    /// `"error_code": "workspace_human_review_disabled"`
    #[wire("workspace_human_review_disabled")]
    WorkspaceHumanReviewDisabled(WorkspaceHumanReviewDisabledErrorDetails),
    /// The organization's file storage quota is exhausted. Delete files to free up space, then retry
    /// the upload.
    ///
    /// `"error_code": "storage_quota_exceeded"`
    #[wire("storage_quota_exceeded")]
    StorageQuotaExceeded(StorageQuotaExceededErrorDetails),
    /// The file has `downloadable: false`. Only files generated by a tool, such as the code execution
    /// tool, can be downloaded.
    ///
    /// `"error_code": "file_not_downloadable"`
    #[wire("file_not_downloadable")]
    FileNotDownloadable(FileNotDownloadableErrorDetails),
    /// The file's `expires_at` has passed, so its content is no longer available.
    ///
    /// `"error_code": "file_expired"`
    #[wire("file_expired")]
    FileExpired(FileExpiredErrorDetails),
    /// The workspace's encryption settings could not be read, so the request was refused. Retry in a
    /// few minutes.
    ///
    /// `"error_code": "cmek_context_unavailable"`
    #[wire("cmek_context_unavailable")]
    CmekContextUnavailable(CmekContextUnavailableErrorDetails),
    /// The organization has reached its limit of active API keys.
    ///
    /// `"error_code": "org_api_key_limit_exceeded"`
    #[wire("org_api_key_limit_exceeded")]
    OrgApiKeyLimitExceeded(OrgApiKeyLimitExceededErrorDetails),
    /// The workspace has reached its limit of active API keys.
    ///
    /// `"error_code": "workspace_api_key_limit_exceeded"`
    #[wire("workspace_api_key_limit_exceeded")]
    WorkspaceApiKeyLimitExceeded(WorkspaceApiKeyLimitExceededErrorDetails),
    /// The API could not confirm that this request came from your organization, so it refused a change
    /// to an API key. If you were updating an API key, the key did not change. If you were archiving
    /// a service account, it is archived, but some of its API keys are not. If you were removing a user,
    /// they are still a member, but they may be signed out and some of their API keys may be turned off.
    /// It is safe to send the same request again. If the error continues, contact Anthropic support
    /// and give them the `request_id` from this response.
    ///
    /// `"error_code": "api_key_requester_unconfirmed"`
    #[wire("api_key_requester_unconfirmed")]
    ApiKeyRequesterUnconfirmed(ApiKeyRequesterUnconfirmedErrorDetails),
    /// The request came from a Claude sandbox with restricted network access, which is not allowed to
    /// make this request. Send it from outside the sandbox, or from a sandbox with unrestricted network access.
    ///
    /// `"error_code": "sandbox_egress_restricted"`
    #[wire("sandbox_egress_restricted")]
    SandboxEgressRestricted(SandboxEgressRestrictedErrorDetails),
    /// The request depends on a user profile that does not exist in the organization or is no longer
    /// active. The request either names this user profile by ID, or names a resource, such as an External
    /// Key, that is bound to it.
    ///
    /// `"error_code": "user_profile_not_found"`
    #[wire("user_profile_not_found")]
    UserProfileNotFound(UserProfileNotFoundErrorDetails),
    /// The External Key can't be deleted or reconfigured while the organization's Workspace Policy lists
    /// it as an allowed key.
    ///
    /// `"error_code": "external_key_in_workspace_policy"`
    #[wire("external_key_in_workspace_policy")]
    ExternalKeyInWorkspacePolicy(ExternalKeyInWorkspacePolicyErrorDetails),
    /// The email address already belongs to a user in the organization. The message names the user.
    ///
    /// `"error_code": "already_member"`
    #[wire("already_member")]
    AlreadyMember(AlreadyMemberErrorDetails),
    /// The email address's domain is not one of the verified domains of the organization's parent organization.
    ///
    /// `"error_code": "cannot_invite_emails_with_unverified_domains"`
    #[wire("cannot_invite_emails_with_unverified_domains")]
    CannotInviteEmailsWithUnverifiedDomains(CannotInviteEmailsWithUnverifiedDomainsErrorDetails),
    /// The organization restricts invites to an allowed list of email domains, and the list is empty
    /// or does not include the email address's domain.
    ///
    /// `"error_code": "email_domain_not_allowed"`
    #[wire("email_domain_not_allowed")]
    EmailDomainNotAllowed(EmailDomainNotAllowedErrorDetails),
    /// A pending invite already exists for the email address. The message names the invite.
    ///
    /// `"error_code": "invite_already_exists"`
    #[wire("invite_already_exists")]
    InviteAlreadyExists(InviteAlreadyExistsErrorDetails),
    /// The organization has reached the member limit that Anthropic set for it. Pending invites count
    /// toward the limit.
    ///
    /// `"error_code": "org_member_limit_exceeded"`
    #[wire("org_member_limit_exceeded")]
    OrgMemberLimitExceeded(OrgMemberLimitExceededErrorDetails),
    /// A role attached to an RBAC Group in the request grants owner access, so this API does not add
    /// members to that group (directly or through an invite), remove its members, or delete it. Make
    /// the change in the organization's admin settings in Claude.
    ///
    /// `"error_code": "rbac_group_grants_owner_access"`
    #[wire("rbac_group_grants_owner_access")]
    RbacGroupGrantsOwnerAccess(RbacGroupGrantsOwnerAccessErrorDetails),
    /// The API could not finish checking whether an RBAC Group in the request grants owner access, so
    /// it made no change. Retrying the same request will not help. Make the change in the organization's
    /// admin settings in Claude.
    ///
    /// `"error_code": "rbac_group_owner_access_unconfirmed"`
    #[wire("rbac_group_owner_access_unconfirmed")]
    RbacGroupOwnerAccessUnconfirmed(RbacGroupOwnerAccessUnconfirmedErrorDetails),
    /// The user is the organization's only member. Add another member before removing this one.
    ///
    /// `"error_code": "cannot_remove_last_member"`
    #[wire("cannot_remove_last_member")]
    CannotRemoveLastMember(CannotRemoveLastMemberErrorDetails),
    /// Another change to the organization's members is in progress. Retry the request once it completes.
    ///
    /// `"error_code": "concurrent_membership_change"`
    #[wire("concurrent_membership_change")]
    ConcurrentMembershipChange(ConcurrentMembershipChangeErrorDetails),
    /// The External Key failed Anthropic's validation, so the request was refused. The message gives
    /// the reason, if there is one.
    ///
    /// `"error_code": "external_key_validation_failed"`
    #[wire("external_key_validation_failed")]
    ExternalKeyValidationFailed(ExternalKeyValidationFailedErrorDetails),
    /// Anthropic's validation of the External Key did not finish in time, so the request was refused.
    /// Wait a moment, then send the request again.
    ///
    /// `"error_code": "external_key_validation_timed_out"`
    #[wire("external_key_validation_timed_out")]
    ExternalKeyValidationTimedOut(ExternalKeyValidationTimedOutErrorDetails),
    /// After this request, the External Key and the Workspace would not have the same user profile.
    /// A key and its Workspace must have the same user profile, or both have none.
    ///
    /// `"error_code": "key_profile_mismatch"`
    #[wire("key_profile_mismatch")]
    KeyProfileMismatch(KeyProfileMismatchErrorDetails),
    /// The request breaks the organization's Workspace Policy. The message says which rule it broke;
    /// an organization admin can see and change the policy in the Console.
    ///
    /// `"error_code": "workspace_policy_violation"`
    #[wire("workspace_policy_violation")]
    WorkspacePolicyViolation(WorkspacePolicyViolationErrorDetails),
    /// The external key changed while the request was validating it. Send the request again.
    ///
    /// `"error_code": "external_key_changed"`
    #[wire("external_key_changed")]
    ExternalKeyChanged(ExternalKeyChangedErrorDetails),
    /// The Workspace was created, but some of what the request asked for did not take effect, or may
    /// not have. Don't send the create again. The error's `message` says what to do with the Workspace
    /// at `workspace_id`.
    ///
    /// `"error_code": "workspace_created_incomplete"`
    #[wire("workspace_created_incomplete")]
    WorkspaceCreatedIncomplete(WorkspaceCreatedIncompleteErrorDetails),
    /// The organization has a Business Associate Agreement (BAA), which does not cover Enterprise Frontier
    /// Safeguards, so the request changed nothing. Make the change in the Claude Console and confirm
    /// that no protected health information (PHI) will be sent to the Workspace.
    ///
    /// `"error_code": "baa_confirmation_required"`
    #[wire("baa_confirmation_required")]
    BaaConfirmationRequired(BaaConfirmationRequiredErrorDetails),
    /// The Workspace's storage and its user profile don't match: the Workspace and its storage must have
    /// the same user profile, or both have none.
    ///
    /// `"error_code": "storage_profile_mismatch"`
    #[wire("storage_profile_mismatch")]
    StorageProfileMismatch(StorageProfileMismatchErrorDetails),
    /// An earlier delete of a user profile removed it from the Workspace, and a user profile can't be
    /// attached to that Workspace again. Create a new Workspace for the user profile.
    ///
    /// `"error_code": "user_profile_cleared"`
    #[wire("user_profile_cleared")]
    UserProfileCleared(UserProfileClearedErrorDetails),
    /// Some of the request's changes may have been saved and others not. Send the same request again
    /// to finish it; changes already saved aren't repeated.
    ///
    /// `"error_code": "change_outcome_unknown"`
    #[wire("change_outcome_unknown")]
    ChangeOutcomeUnknown(ChangeOutcomeUnknownErrorDetails),
    /// The Workspace was archived, but External Storage was attached to it during the archive and is
    /// still attached. To detach it, archive the Workspace again as a caller with the `data-controls:external-storage:attach` permission.
    ///
    /// `"error_code": "storage_attached_during_archive"`
    #[wire("storage_attached_during_archive")]
    StorageAttachedDuringArchive(StorageAttachedDuringArchiveErrorDetails),
    /// The workspace has reached the member limit that Anthropic set for it.
    ///
    /// `"error_code": "workspace_member_limit_exceeded"`
    #[wire("workspace_member_limit_exceeded")]
    WorkspaceMemberLimitExceeded(WorkspaceMemberLimitExceededErrorDetails),
    /// The Compliance API can't be disabled because the organization has a feature that requires it.
    /// The error message says which feature. For help, contact Anthropic support.
    ///
    /// `"error_code": "compliance_api_in_use"`
    #[wire("compliance_api_in_use")]
    ComplianceApiInUse(ComplianceApiInUseErrorDetails),
    /// The endpoint does not support the organization's type. Each endpoint's description says which
    /// organization types it supports.
    ///
    /// `"error_code": "organization_type_not_supported"`
    #[wire("organization_type_not_supported")]
    OrganizationTypeNotSupported(OrganizationTypeNotSupportedErrorDetails),
    /// The endpoint serves only organizations that belong to a parent organization, and this organization
    /// belongs to none.
    ///
    /// `"error_code": "parent_organization_required"`
    #[wire("parent_organization_required")]
    ParentOrganizationRequired(ParentOrganizationRequiredErrorDetails),
    /// No RBAC Role with this ID was found.
    ///
    /// `"error_code": "rbac_role_not_found"`
    #[wire("rbac_role_not_found")]
    RbacRoleNotFound(RbacRoleNotFoundErrorDetails),
    /// The request's `Content-Type` header names a charset other than UTF-8, ISO-8859-1 or US-ASCII.
    /// Send the request with no charset, or with one of these.
    ///
    /// `"error_code": "unsupported_charset"`
    #[wire("unsupported_charset")]
    UnsupportedCharset(UnsupportedCharsetErrorDetails),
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
    /// The model does not accept the name of an MCP server that the request names, in `mcp_servers` or
    /// in an `mcp_tool_use` block. Rename the server everywhere the request names it, then retry.
    ///
    /// `"error_code": "mcp_server_name_invalid"`
    #[wire("mcp_server_name_invalid")]
    McpServerNameInvalid(BetaMcpServerNameInvalidErrorDetails),
    /// Anthropic has turned off creating environments for this organization. Existing environments still work.
    ///
    /// `"error_code": "environment_create_disabled"`
    #[wire("environment_create_disabled")]
    EnvironmentCreateDisabled(BetaEnvironmentCreateDisabledErrorDetails),
    /// The environment is archived, so it cannot be updated.
    ///
    /// `"error_code": "environment_archived"`
    #[wire("environment_archived")]
    EnvironmentArchived(BetaEnvironmentArchivedErrorDetails),
    /// `config.type` differs from the environment's stored type, which cannot change after creation.
    ///
    /// `"error_code": "invalid_config_type_change"`
    #[wire("invalid_config_type_change")]
    InvalidConfigTypeChange(BetaInvalidConfigTypeChangeErrorDetails),
    /// Anthropic has turned off updating environments for this organization. Existing environments still
    /// work as they are.
    ///
    /// `"error_code": "environment_update_disabled"`
    #[wire("environment_update_disabled")]
    EnvironmentUpdateDisabled(BetaEnvironmentUpdateDisabledErrorDetails),
    /// `expected_last_heartbeat` does not match the stored heartbeat, so another worker may hold the lease.
    ///
    /// `"error_code": "heartbeat_precondition_failed"`
    #[wire("heartbeat_precondition_failed")]
    HeartbeatPreconditionFailed(BetaHeartbeatPreconditionFailedErrorDetails),
    /// `metadata` has too many keys, a key or value that is too long, or a reserved key. The message
    /// names each problem.
    ///
    /// `"error_code": "invalid_metadata"`
    #[wire("invalid_metadata")]
    InvalidMetadata(BetaInvalidMetadataErrorDetails),
    /// One of the organization's approvals from Anthropic could not be read right now, so nothing was
    /// done. Retry, after the `Retry-After` delay if the response gives one.
    ///
    /// `"error_code": "authorization_check_unavailable"`
    #[wire("authorization_check_unavailable")]
    AuthorizationCheckUnavailable(BetaAuthorizationCheckUnavailableErrorDetails),
    /// No version of an eligibility list that the organization can read has this ID.
    ///
    /// `"error_code": "eligibility_list_not_found"`
    #[wire("eligibility_list_not_found")]
    EligibilityListNotFound(BetaEligibilityListNotFoundErrorDetails),
    /// The version's file has been retired. List the versions again and download the newest.
    ///
    /// `"error_code": "eligibility_list_file_retired"`
    #[wire("eligibility_list_file_retired")]
    EligibilityListFileRetired(BetaEligibilityListFileRetiredErrorDetails),
    /// Anthropic has not approved External Storage for the organization, for the Workspace or, for storage
    /// bound to a user profile, for that user profile. Contact your Anthropic account team.
    ///
    /// `"error_code": "grant_required"`
    #[wire("grant_required")]
    GrantRequired(BetaGrantRequiredErrorDetails),
    /// The feature isn't offered to this organization. The error's `message` names the kind of organization
    /// or, when it names none, says to contact your Anthropic account team.
    ///
    /// `"error_code": "organization_not_eligible"`
    #[wire("organization_not_eligible")]
    OrganizationNotEligible(BetaOrganizationNotEligibleErrorDetails),
    /// The request can't use External Storage on this cloud provider. The error's message says why.
    ///
    /// `"error_code": "provider_not_allowed"`
    #[wire("provider_not_allowed")]
    ProviderNotAllowed(BetaProviderNotAllowedErrorDetails),
    /// `provider_config.region` is not a region where External Storage is available.
    ///
    /// `"error_code": "unsupported_region"`
    #[wire("unsupported_region")]
    UnsupportedRegion(BetaUnsupportedRegionErrorDetails),
    /// The organization already has External Storage for this bucket that it has not deleted. List the
    /// organization's External Storage to find it.
    ///
    /// `"error_code": "storage_already_registered"`
    #[wire("storage_already_registered")]
    StorageAlreadyRegistered(BetaStorageAlreadyRegisteredErrorDetails),
    /// On Claude Platform on AWS, the External Storage ID in the request is neither a bucket ARN nor
    /// an `estrg_` ID, or is the `estrg_` ID of AWS storage. Name AWS storage by its bucket ARN, `arn:<partition>:s3:::<bucket_name>`,
    /// which responses return as its `id`.
    ///
    /// `"error_code": "invalid_storage_arn"`
    #[wire("invalid_storage_arn")]
    InvalidStorageArn(BetaInvalidStorageArnErrorDetails),
    /// The External Storage is `active` or `draining`, so this delete didn't erase it. The message says
    /// what to do next. On `draining` storage this delete may have started a removal that can't be undone:
    /// get the storage and read `status.removal_started`.
    ///
    /// `"error_code": "external_storage_in_use"`
    #[wire("external_storage_in_use")]
    ExternalStorageInUse(BetaExternalStorageInUseErrorDetails),
    /// The External Storage can't be deleted while an Enterprise Frontier Safeguards workspace policy
    /// lists it as allowed storage.
    ///
    /// `"error_code": "external_storage_in_workspace_policy"`
    #[wire("external_storage_in_workspace_policy")]
    ExternalStorageInWorkspacePolicy(BetaExternalStorageInWorkspacePolicyErrorDetails),
    /// The External Storage failed verification, so the request changed nothing. `failed_checks` lists
    /// what to fix.
    ///
    /// `"error_code": "storage_verification_failed"`
    #[wire("storage_verification_failed")]
    StorageVerificationFailed(BetaStorageVerificationFailedErrorDetails),
    /// Anthropic has not approved customer-managed encryption keys for the organization, project or
    /// user profile this request applies to, or has paused or withdrawn its approval. If you did not
    /// expect this, contact Anthropic.
    ///
    /// `"error_code": "cmek_not_approved"`
    #[wire("cmek_not_approved")]
    CmekNotApproved(BetaCmekNotApprovedErrorDetails),
    /// The organization has no active External Key with this ID. The message names the field.
    ///
    /// `"error_code": "external_key_not_found"`
    #[wire("external_key_not_found")]
    ExternalKeyNotFound(BetaExternalKeyNotFoundErrorDetails),
    /// The External Key is held by a key management service that this endpoint does not take. The message
    /// names the field and the service it takes.
    ///
    /// `"error_code": "external_key_provider_mismatch"`
    #[wire("external_key_provider_mismatch")]
    ExternalKeyProviderMismatch(BetaExternalKeyProviderMismatchErrorDetails),
    /// The organization has not proved that it owns the Google Cloud project that holds the key or bucket.
    /// The message names the field.
    ///
    /// `"error_code": "gcp_project_not_verified"`
    #[wire("gcp_project_not_verified")]
    GcpProjectNotVerified(BetaGcpProjectNotVerifiedErrorDetails),
    /// The request names a region code that the control does not take from this organization. The message
    /// names the field.
    ///
    /// `"error_code": "region_not_supported"`
    #[wire("region_not_supported")]
    RegionNotSupported(BetaRegionNotSupportedErrorDetails),
    /// Anthropic has not approved keeping data in a customer-owned storage bucket for the organization,
    /// project or user profile this request applies to, or has paused or withdrawn its approval. If
    /// you did not expect this, contact Anthropic.
    ///
    /// `"error_code": "storage_not_approved"`
    #[wire("storage_not_approved")]
    StorageNotApproved(BetaStorageNotApprovedErrorDetails),
    /// Another organization has data controls turned on for this Google Cloud project, or turned them
    /// off recently. The message says how long to wait.
    ///
    /// `"error_code": "gcp_project_controlled_by_another_organization"`
    #[wire("gcp_project_controlled_by_another_organization")]
    GcpProjectControlledByAnotherOrganization(
        BetaGcpProjectControlledByAnotherOrganizationErrorDetails,
    ),
    /// The bucket is already in use, or was in use recently. Name a different bucket.
    ///
    /// `"error_code": "storage_in_use"`
    #[wire("storage_in_use")]
    StorageInUse(BetaStorageInUseErrorDetails),
    /// The member is the organization's primary owner, whom no API key or token can sign out.
    ///
    /// `"error_code": "cannot_sign_out_primary_owner"`
    #[wire("cannot_sign_out_primary_owner")]
    CannotSignOutPrimaryOwner(BetaCannotSignOutPrimaryOwnerErrorDetails),
    /// The member is the user the API key or token belongs to.
    ///
    /// `"error_code": "cannot_sign_out_self"`
    #[wire("cannot_sign_out_self")]
    CannotSignOutSelf(BetaCannotSignOutSelfErrorDetails),
    /// The beta that the endpoint requires is not enabled for the organization. The message names the
    /// beta value.
    ///
    /// `"error_code": "organization_not_enrolled_in_beta"`
    #[wire("organization_not_enrolled_in_beta")]
    OrganizationNotEnrolledInBeta(BetaOrganizationNotEnrolledInBetaErrorDetails),
    /// The member has the `managed` role, and this API key or token cannot sign them out. The error
    /// message says which keys and tokens can.
    ///
    /// `"error_code": "cannot_sign_out_managed_member"`
    #[wire("cannot_sign_out_managed_member")]
    CannotSignOutManagedMember(BetaCannotSignOutManagedMemberErrorDetails),
    /// The member is a membership admin, and the person the API key or token belongs to is not allowed
    /// to sign out membership admins.
    ///
    /// `"error_code": "cannot_sign_out_membership_admin"`
    #[wire("cannot_sign_out_membership_admin")]
    CannotSignOutMembershipAdmin(BetaCannotSignOutMembershipAdminErrorDetails),
    /// The member is an owner or has owner permissions, and this API key or token cannot sign them out.
    /// In a Claude Enterprise organization, an API key with the `write:members` scope can.
    ///
    /// `"error_code": "cannot_sign_out_owner"`
    #[wire("cannot_sign_out_owner")]
    CannotSignOutOwner(BetaCannotSignOutOwnerErrorDetails),
    /// This OAuth token cannot sign out a membership admin or a member whose roles grant owner, user
    /// management, or identity and access management.
    ///
    /// `"error_code": "cannot_sign_out_privileged_member"`
    #[wire("cannot_sign_out_privileged_member")]
    CannotSignOutPrivilegedMember(BetaCannotSignOutPrivilegedMemberErrorDetails),
    /// Turning human review off needs Anthropic's approval for the organization, and the organization
    /// doesn't have it. Contact Anthropic support to request approval.
    ///
    /// `"error_code": "approval_required"`
    #[wire("approval_required")]
    ApprovalRequired(BetaApprovalRequiredErrorDetails),
    /// External Storage isn't available for this Workspace, so only `internal` storage is accepted. The
    /// error's `message` says why.
    ///
    /// `"error_code": "external_storage_not_available"`
    #[wire("external_storage_not_available")]
    ExternalStorageNotAvailable(BetaExternalStorageNotAvailableErrorDetails),
    /// Human review can't be set as requested on this Workspace, so the request changed nothing. The
    /// error's `message` says what to do instead.
    ///
    /// `"error_code": "human_review_not_available"`
    #[wire("human_review_not_available")]
    HumanReviewNotAvailable(BetaHumanReviewNotAvailableErrorDetails),
    /// The request would leave the Workspace with `inference_data_privacy.safeguards_storage` set to
    /// External Storage and `inference_data_privacy.human_review` enabled. Anthropic doesn't offer human
    /// review of data in a customer's own storage. Set `human_review` to `disabled`, or `safeguards_storage`
    /// to `internal`.
    ///
    /// `"error_code": "human_review_on_with_external_storage"`
    #[wire("human_review_on_with_external_storage")]
    HumanReviewOnWithExternalStorage(BetaHumanReviewOnWithExternalStorageErrorDetails),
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
    /// In an organization managed through AWS or Google Cloud, the request would leave the Workspace
    /// with `inference_data_privacy.human_review` disabled and `inference_data_privacy.transcripts_storage`
    /// not set to External Storage. With human review disabled, the organization reviews its own flagged
    /// requests, and it receives them only in that storage.
    ///
    /// `"error_code": "transcripts_storage_required"`
    #[wire("transcripts_storage_required")]
    TranscriptsStorageRequired(BetaTranscriptsStorageRequiredErrorDetails),
    /// The Workspace has reached its limit of 100 different External Storage resources attached over
    /// its lifetime. Detached storage counts toward the limit until it is deleted.
    ///
    /// `"error_code": "storage_attach_limit_reached"`
    #[wire("storage_attach_limit_reached")]
    StorageAttachLimitReached(BetaStorageAttachLimitReachedErrorDetails),
    /// This storage is bound to a different user profile from storage the Workspace has attached, or
    /// from active or draining storage it once had for safeguards data. Detaching storage the Workspace
    /// uses only for transcripts clears this. Detaching safeguards storage doesn't, so use a new Workspace instead.
    ///
    /// `"error_code": "storage_profile_still_required"`
    #[wire("storage_profile_still_required")]
    StorageProfileStillRequired(BetaStorageProfileStillRequiredErrorDetails),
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
    /// The organization's IP allowlist is enforced, and the request came from an address outside it or
    /// from an unknown address.
    ///
    /// `"error_code": "ip_not_in_allowed_range"`
    #[wire("ip_not_in_allowed_range")]
    IpNotInAllowedRange(BetaIpNotInAllowedRangeErrorDetails),
    /// The list cannot be empty while it is enforced. Add a range, or turn enforcement off first.
    ///
    /// `"error_code": "ip_allowlist_cannot_remove_last_range"`
    #[wire("ip_allowlist_cannot_remove_last_range")]
    IpAllowlistCannotRemoveLastRange(BetaIpAllowlistCannotRemoveLastRangeErrorDetails),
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
    /// Anthropic sets this organization's IP allowlist, so only Anthropic support can change it.
    ///
    /// `"error_code": "ip_allowlist_changes_disabled"`
    #[wire("ip_allowlist_changes_disabled")]
    IpAllowlistChangesDisabled(BetaIpAllowlistChangesDisabledErrorDetails),
    /// Other changes to the organization were in progress, so nothing was saved. Repeat the request.
    ///
    /// `"error_code": "ip_allowlist_busy"`
    #[wire("ip_allowlist_busy")]
    IpAllowlistBusy(BetaIpAllowlistBusyErrorDetails),
    /// The list has changed since `ip_ranges_version` was read, so nothing was saved. Read the list again.
    ///
    /// `"error_code": "ip_allowlist_version_mismatch"`
    #[wire("ip_allowlist_version_mismatch")]
    IpAllowlistVersionMismatch(BetaIpAllowlistVersionMismatchErrorDetails),
    /// The requested page of the report has more usage than one page can hold. Send a lower `limit`
    /// and page through the rest.
    ///
    /// `"error_code": "report_page_too_large"`
    #[wire("report_page_too_large")]
    ReportPageTooLarge(BetaReportPageTooLargeErrorDetails),
    /// A day in the report has usage in more groups than the report can return. The error message names
    /// the endpoint to use instead.
    ///
    /// `"error_code": "too_many_report_groups"`
    #[wire("too_many_report_groups")]
    TooManyReportGroups(BetaTooManyReportGroupsErrorDetails),
    /// The organization cannot retrieve, set or delete spend limits with an Admin API credential.
    ///
    /// `"error_code": "spend_limits_admin_api_writes_not_enabled"`
    #[wire("spend_limits_admin_api_writes_not_enabled")]
    SpendLimitsAdminApiWritesNotEnabled(BetaSpendLimitsAdminApiWritesNotEnabledErrorDetails),
    /// The organization has more connectors than this endpoint can list or, with the `enabled` filter,
    /// more connector tool restrictions than it can filter by, and retrying will not help. The message
    /// says whether listing without `enabled` will.
    ///
    /// `"error_code": "too_many_connectors"`
    #[wire("too_many_connectors")]
    TooManyConnectors(BetaTooManyConnectorsErrorDetails),
    /// There are more connector requests than this endpoint can read in one call, and retrying will
    /// not help. The message says which filter, if any, narrows the call.
    ///
    /// `"error_code": "too_many_connector_requests"`
    #[wire("too_many_connector_requests")]
    TooManyConnectorRequests(BetaTooManyConnectorRequestsErrorDetails),
    /// The organization enabled this connector earlier and has since removed it, and only an owner in
    /// claude.ai can enable it again, which approves the Connector Request.
    ///
    /// `"error_code": "connector_previously_removed"`
    #[wire("connector_previously_removed")]
    ConnectorPreviouslyRemoved(BetaConnectorPreviouslyRemovedErrorDetails),
    /// The Connector Request was denied and no member is waiting on it, so it cannot be approved. Enable
    /// the connector in claude.ai's settings, or remove any Connector Request Block and approve after
    /// a member asks again.
    ///
    /// `"error_code": "connector_request_denied"`
    #[wire("connector_request_denied")]
    ConnectorRequestDenied(BetaConnectorRequestDeniedErrorDetails),
    /// Enabling the connector needs input that only claude.ai's settings can take, so it cannot be enabled
    /// through this API. An owner who enables it in claude.ai approves the Connector Request.
    ///
    /// `"error_code": "connector_requires_setup"`
    #[wire("connector_requires_setup")]
    ConnectorRequiresSetup(BetaConnectorRequiresSetupErrorDetails),
    /// The connector cannot be enabled for the organization, through this API or in claude.ai: for example,
    /// the connector directory no longer lists it or does not offer it to the organization. Deny the
    /// Connector Request so that the members waiting on it are answered.
    ///
    /// `"error_code": "connector_unavailable"`
    #[wire("connector_unavailable")]
    ConnectorUnavailable(BetaConnectorUnavailableErrorDetails),
    /// The organization must accept legal terms each time it enables a connector, which only a signed-in
    /// owner can do, so the connector cannot be enabled through this API. An owner who enables it in
    /// claude.ai approves the Connector Request.
    ///
    /// `"error_code": "legal_attestation_required"`
    #[wire("legal_attestation_required")]
    LegalAttestationRequired(BetaLegalAttestationRequiredErrorDetails),
    /// The connector was enabled and the Connector Request approved, but its Connector Request Block
    /// could not be removed. Repeat the request, or delete the block, to finish.
    ///
    /// `"error_code": "block_not_removed"`
    #[wire("block_not_removed")]
    BlockNotRemoved(BetaBlockNotRemovedErrorDetails),
    /// The Connector Request is already approved and no member is waiting on it, so it cannot be denied.
    /// Set a Connector Request Block if members should not be able to ask for the connector again.
    ///
    /// `"error_code": "connector_request_approved"`
    #[wire("connector_request_approved")]
    ConnectorRequestApproved(BetaConnectorRequestApprovedErrorDetails),
    /// The members waiting on the connector were denied, but the Connector Request Block could not be
    /// recorded. Repeat the request to finish.
    ///
    /// `"error_code": "block_not_recorded"`
    #[wire("block_not_recorded")]
    BlockNotRecorded(BetaBlockNotRecordedErrorDetails),
    /// The tag key accepts any value, so this API does not list its values or add values to it. An owner
    /// can switch it to a list in claude.ai's settings.
    ///
    /// `"error_code": "tag_key_not_list"`
    #[wire("tag_key_not_list")]
    TagKeyNotList(BetaTagKeyNotListErrorDetails),
    /// A tag value is not a string of 1 to 256 characters with no leading or trailing whitespace, no
    /// `anthropic:` prefix in any letter case, and no control, line-break, invisible or blank-looking
    /// characters. A project's tags also take `null`, which removes a key's value.
    ///
    /// `"error_code": "invalid_tag_value"`
    #[wire("invalid_tag_value")]
    InvalidTagValue(BetaInvalidTagValueErrorDetails),
    /// The tag key is archived. Values cannot be added to it, and a project's value for it can only be
    /// removed or sent back unchanged.
    ///
    /// `"error_code": "tag_key_archived"`
    #[wire("tag_key_archived")]
    TagKeyArchived(BetaTagKeyArchivedErrorDetails),
    /// The tag key already has the maximum number of active values on its list. Archive values in claude.ai's
    /// settings first.
    ///
    /// `"error_code": "too_many_listed_tag_values"`
    #[wire("too_many_listed_tag_values")]
    TooManyListedTagValues(BetaTooManyListedTagValuesErrorDetails),
    /// The tag key accepts any value except the archived values on its list, and this is one of them,
    /// so only a project that already has it can keep it. Use another value.
    ///
    /// `"error_code": "tag_value_archived"`
    #[wire("tag_value_archived")]
    TagValueArchived(BetaTagValueArchivedErrorDetails),
    /// The tag key accepts only its active listed values, or the value the project already has. Add the
    /// value to the list first; an archived value must be made active again in claude.ai's settings.
    ///
    /// `"error_code": "tag_value_not_on_list"`
    #[wire("tag_value_not_on_list")]
    TagValueNotOnList(BetaTagValueNotOnListErrorDetails),
    /// The tag key accepts any value and has reached its limit of different values that are not on its
    /// list. Use a value it has had before, use another tag key, or have an owner switch it to a list
    /// in claude.ai's settings and add the value to the list.
    ///
    /// `"error_code": "too_many_unlisted_tag_values"`
    #[wire("too_many_unlisted_tag_values")]
    TooManyUnlistedTagValues(BetaTooManyUnlistedTagValuesErrorDetails),
    /// A key in `tags` does not exactly match the name of one of the organization's tag keys (case-sensitive).
    ///
    /// `"error_code": "unknown_tag_key"`
    #[wire("unknown_tag_key")]
    UnknownTagKey(BetaUnknownTagKeyErrorDetails),
    /// The request body did not finish arriving in time, so nothing was done. Send a smaller body, or
    /// send it over a faster connection.
    ///
    /// `"error_code": "request_body_timeout"`
    #[wire("request_body_timeout")]
    RequestBodyTimeout(BetaRequestBodyTimeoutErrorDetails),
    /// The organization has reached its limit of settings documents, counting unused ones. An owner
    /// can remove unused documents in claude.ai. Deleting a group's settings or clearing the default
    /// settings also frees a document, if nothing else uses it. None of these works once the organization
    /// has also reached its settings history limit.
    ///
    /// `"error_code": "settings_document_limit_exceeded"`
    #[wire("settings_document_limit_exceeded")]
    SettingsDocumentLimitExceeded(BetaSettingsDocumentLimitExceededErrorDetails),
    /// The organization has reached its settings history limit, a cap on stored versions of its settings
    /// documents. Nothing in the API or claude.ai lowers the count, so contact support. Creating or deleting
    /// group settings, creating or clearing the default settings, and reordering are refused. Changing
    /// the mode still works, unless it would copy the organization settings into a new default.
    ///
    /// `"error_code": "settings_history_limit_exceeded"`
    #[wire("settings_history_limit_exceeded")]
    SettingsHistoryLimitExceeded(BetaSettingsHistoryLimitExceededErrorDetails),
    /// This stored settings document currently cannot be read or replaced. Contact support, or, if you
    /// no longer need these settings, delete the group's settings or clear the default.
    ///
    /// `"error_code": "cmek_feature_unsupported"`
    #[wire("cmek_feature_unsupported")]
    CmekFeatureUnsupported(BetaCmekFeatureUnsupportedErrorDetails),
    /// This RBAC Group has no Claude Code managed settings.
    ///
    /// `"error_code": "rbac_group_managed_settings_not_found"`
    #[wire("rbac_group_managed_settings_not_found")]
    RbacGroupManagedSettingsNotFound(BetaRbacGroupManagedSettingsNotFoundErrorDetails),
    /// The RBAC Group order already has the most groups allowed. Delete another group's settings first.
    ///
    /// `"error_code": "rbac_group_order_limit_exceeded"`
    #[wire("rbac_group_order_limit_exceeded")]
    RbacGroupOrderLimitExceeded(BetaRbacGroupOrderLimitExceededErrorDetails),
    /// The RBAC Group is not one of the organization's groups.
    ///
    /// `"error_code": "rbac_group_not_found"`
    #[wire("rbac_group_not_found")]
    RbacGroupNotFound(BetaRbacGroupNotFoundErrorDetails),
    /// The request set the channel up, and `settings` was then refused. The channel stays set up with
    /// every setting unset.
    ///
    /// `"error_code": "slack_channel_set_up_settings_refused"`
    #[wire("slack_channel_set_up_settings_refused")]
    SlackChannelSetUpSettingsRefused(BetaSlackChannelSetUpSettingsRefusedErrorDetails),
    /// The API key lacks the scope the request needs: `read:claude_tag` for a read, `write:claude_tag`
    /// for a change.
    ///
    /// `"error_code": "api_key_scope_missing"`
    #[wire("api_key_scope_missing")]
    ApiKeyScopeMissing(BetaApiKeyScopeMissingErrorDetails),
    /// Changes through the Claude Tag API are not enabled for the organization.
    ///
    /// `"error_code": "claude_tag_writes_not_enabled"`
    #[wire("claude_tag_writes_not_enabled")]
    ClaudeTagWritesNotEnabled(BetaClaudeTagWritesNotEnabledErrorDetails),
    /// The organization's compliance configuration does not let Claude Tag store anything new.
    ///
    /// `"error_code": "compliance_configuration_restricted"`
    #[wire("compliance_configuration_restricted")]
    ComplianceConfigurationRestricted(BetaComplianceConfigurationRestrictedErrorDetails),
    /// The credential is not a scoped API key that is bound at the organization level.
    ///
    /// `"error_code": "organization_level_scoped_api_key_required"`
    #[wire("organization_level_scoped_api_key_required")]
    OrganizationLevelScopedApiKeyRequired(BetaOrganizationLevelScopedApiKeyRequiredErrorDetails),
    /// `settings.environment_id` names no Environment within the organization's reach.
    ///
    /// `"error_code": "environment_not_found"`
    #[wire("environment_not_found")]
    EnvironmentNotFound(BetaEnvironmentNotFoundErrorDetails),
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
    /// The Bundle has an attachment this API does not support editing, so the Bundle can be changed only
    /// in claude.ai.
    ///
    /// `"error_code": "bundle_attachment_not_supported"`
    #[wire("bundle_attachment_not_supported")]
    BundleAttachmentNotSupported(BetaBundleAttachmentNotSupportedErrorDetails),
    /// This Bundle is managed in claude.ai and can't be changed through the API.
    ///
    /// `"error_code": "bundle_on_call"`
    #[wire("bundle_on_call")]
    BundleOnCall(BetaBundleOnCallErrorDetails),
    /// The request is not supported for an organization that may use customer-managed encryption keys.
    ///
    /// `"error_code": "cmek_not_ruled_out"`
    #[wire("cmek_not_ruled_out")]
    CmekNotRuledOut(BetaCmekNotRuledOutErrorDetails),
    /// The request is not supported for an organization that uses customer-managed encryption keys.
    ///
    /// `"error_code": "cmek_operation_unsupported"`
    #[wire("cmek_operation_unsupported")]
    CmekOperationUnsupported(BetaCmekOperationUnsupportedErrorDetails),
    /// The update adds an entry, and the list would hold more distinct entries than the limit.
    ///
    /// `"error_code": "plugin_limit_exceeded"`
    #[wire("plugin_limit_exceeded")]
    PluginLimitExceeded(BetaPluginLimitExceededErrorDetails),
    /// The update adds a Plugin that is not available to the organization.
    ///
    /// `"error_code": "plugin_not_available"`
    #[wire("plugin_not_available")]
    PluginNotAvailable(BetaPluginNotAvailableErrorDetails),
    /// Remote sessions are not enabled for the organization.
    ///
    /// `"error_code": "remote_sessions_not_enabled"`
    #[wire("remote_sessions_not_enabled")]
    RemoteSessionsNotEnabled(BetaRemoteSessionsNotEnabledErrorDetails),
    /// The update adds an entry, and the request or the Bundle would hold more than the limit.
    ///
    /// `"error_code": "repository_limit_exceeded"`
    #[wire("repository_limit_exceeded")]
    RepositoryLimitExceeded(BetaRepositoryLimitExceededErrorDetails),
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
            Self::AvailableToolsLimitExceeded(_) => "available_tools_limit_exceeded",
            Self::ClaudeCodeKeyCreatorNotMember(_) => "claude_code_key_creator_not_member",
            Self::ClaudeCodeVersionTooOld(_) => "claude_code_version_too_old",
            Self::CmekKeyDisabled(_) => "cmek_key_disabled",
            Self::CmekKeyNetworkBlocked(_) => "cmek_key_network_blocked",
            Self::CompactionBlockAmbiguous(_) => "compaction_block_ambiguous",
            Self::CompactionBlockMisplaced(_) => "compaction_block_misplaced",
            Self::CompactionContentMismatch(_) => "compaction_content_mismatch",
            Self::CompactionIncompleteTurn(_) => "compaction_incomplete_turn",
            Self::CompactionNothingToSummarize(_) => "compaction_nothing_to_summarize",
            Self::CompactionSignatureInvalid(_) => "compaction_signature_invalid",
            Self::CompactionTooManyToolReferences(_) => "compaction_too_many_tool_references",
            Self::CompactionToolChangesMismatch(_) => "compaction_tool_changes_mismatch",
            Self::ImageDimensionsTooLarge(_) => "image_dimensions_too_large",
            Self::InferenceGeoRequired(_) => "inference_geo_required",
            Self::MediaDownloadFailed(_) => "media_download_failed",
            Self::MediaProcessingFailed(_) => "media_processing_failed",
            Self::OrganizationOnHold(_) => "organization_on_hold",
            Self::OrganizationUrlFetchDisabled(_) => "organization_url_fetch_disabled",
            Self::RequestBodyEncodingInvalid(_) => "request_body_encoding_invalid",
            Self::RequestBodyEncodingUnsupported(_) => "request_body_encoding_unsupported",
            Self::RequestJsonValuesLimitExceeded(_) => "request_json_values_limit_exceeded",
            Self::ThreadAlreadyContinued(_) => "thread_already_continued",
            Self::ThreadContinueInFlight(_) => "thread_continue_in_flight",
            Self::ThreadFingerprintMismatch(_) => "thread_fingerprint_mismatch",
            Self::ThreadUnsupportedRequest(_) => "thread_unsupported_request",
            Self::ToolNameConflict(_) => "tool_name_conflict",
            Self::ToolReferenceUnresolved(_) => "tool_reference_unresolved",
            Self::UserProfileRequired(_) => "user_profile_required",
            Self::LinkedOrganizationBillingUnavailable(_) => {
                "linked_organization_billing_unavailable"
            }
            Self::LinkedOrganizationSpendLimitReached(_) => {
                "linked_organization_spend_limit_reached"
            }
            Self::LinkedBillingRequired(_) => "linked_billing_required",
            Self::UserProfileBillingNotAuthorized(_) => "user_profile_billing_not_authorized",
            Self::UserProfileNotBillable(_) => "user_profile_not_billable",
            Self::ThreadNotFound(_) => "thread_not_found",
            Self::SkillReadBlockedUndecryptable(_) => "skill_read_blocked_undecryptable",
            Self::RequestBodyTooLargeAfterDecoding(_) => "request_body_too_large_after_decoding",
            Self::ContractSpendLimitReached(_) => "contract_spend_limit_reached",
            Self::EnforcedSpendLimitReached(_) => "enforced_spend_limit_reached",
            Self::RampLimitExceeded(_) => "ramp_limit_exceeded",
            Self::CmekKeyUnreachable(_) => "cmek_key_unreachable",
            Self::StorageNotReady(_) => "storage_not_ready",
            Self::CompactionUnavailable(_) => "compaction_unavailable",
            Self::DocumentTextLimitExceeded(_) => "document_text_limit_exceeded",
            Self::WorkspaceHumanReviewDisabled(_) => "workspace_human_review_disabled",
            Self::StorageQuotaExceeded(_) => "storage_quota_exceeded",
            Self::FileNotDownloadable(_) => "file_not_downloadable",
            Self::FileExpired(_) => "file_expired",
            Self::CmekContextUnavailable(_) => "cmek_context_unavailable",
            Self::OrgApiKeyLimitExceeded(_) => "org_api_key_limit_exceeded",
            Self::WorkspaceApiKeyLimitExceeded(_) => "workspace_api_key_limit_exceeded",
            Self::ApiKeyRequesterUnconfirmed(_) => "api_key_requester_unconfirmed",
            Self::SandboxEgressRestricted(_) => "sandbox_egress_restricted",
            Self::UserProfileNotFound(_) => "user_profile_not_found",
            Self::ExternalKeyInWorkspacePolicy(_) => "external_key_in_workspace_policy",
            Self::AlreadyMember(_) => "already_member",
            Self::CannotInviteEmailsWithUnverifiedDomains(_) => {
                "cannot_invite_emails_with_unverified_domains"
            }
            Self::EmailDomainNotAllowed(_) => "email_domain_not_allowed",
            Self::InviteAlreadyExists(_) => "invite_already_exists",
            Self::OrgMemberLimitExceeded(_) => "org_member_limit_exceeded",
            Self::RbacGroupGrantsOwnerAccess(_) => "rbac_group_grants_owner_access",
            Self::RbacGroupOwnerAccessUnconfirmed(_) => "rbac_group_owner_access_unconfirmed",
            Self::CannotRemoveLastMember(_) => "cannot_remove_last_member",
            Self::ConcurrentMembershipChange(_) => "concurrent_membership_change",
            Self::ExternalKeyValidationFailed(_) => "external_key_validation_failed",
            Self::ExternalKeyValidationTimedOut(_) => "external_key_validation_timed_out",
            Self::KeyProfileMismatch(_) => "key_profile_mismatch",
            Self::WorkspacePolicyViolation(_) => "workspace_policy_violation",
            Self::ExternalKeyChanged(_) => "external_key_changed",
            Self::WorkspaceCreatedIncomplete(_) => "workspace_created_incomplete",
            Self::BaaConfirmationRequired(_) => "baa_confirmation_required",
            Self::StorageProfileMismatch(_) => "storage_profile_mismatch",
            Self::UserProfileCleared(_) => "user_profile_cleared",
            Self::ChangeOutcomeUnknown(_) => "change_outcome_unknown",
            Self::StorageAttachedDuringArchive(_) => "storage_attached_during_archive",
            Self::WorkspaceMemberLimitExceeded(_) => "workspace_member_limit_exceeded",
            Self::ComplianceApiInUse(_) => "compliance_api_in_use",
            Self::OrganizationTypeNotSupported(_) => "organization_type_not_supported",
            Self::ParentOrganizationRequired(_) => "parent_organization_required",
            Self::RbacRoleNotFound(_) => "rbac_role_not_found",
            Self::UnsupportedCharset(_) => "unsupported_charset",
            Self::PluginNameTaken(_) => "plugin_name_taken",
            Self::SkillNameTaken(_) => "skill_name_taken",
            Self::RegistrationPending(_) => "registration_pending",
            Self::ScanFailed(_) => "scan_failed",
            Self::ScanPending(_) => "scan_pending",
            Self::McpServerNameInvalid(_) => "mcp_server_name_invalid",
            Self::EnvironmentCreateDisabled(_) => "environment_create_disabled",
            Self::EnvironmentArchived(_) => "environment_archived",
            Self::InvalidConfigTypeChange(_) => "invalid_config_type_change",
            Self::EnvironmentUpdateDisabled(_) => "environment_update_disabled",
            Self::HeartbeatPreconditionFailed(_) => "heartbeat_precondition_failed",
            Self::InvalidMetadata(_) => "invalid_metadata",
            Self::AuthorizationCheckUnavailable(_) => "authorization_check_unavailable",
            Self::EligibilityListNotFound(_) => "eligibility_list_not_found",
            Self::EligibilityListFileRetired(_) => "eligibility_list_file_retired",
            Self::GrantRequired(_) => "grant_required",
            Self::OrganizationNotEligible(_) => "organization_not_eligible",
            Self::ProviderNotAllowed(_) => "provider_not_allowed",
            Self::UnsupportedRegion(_) => "unsupported_region",
            Self::StorageAlreadyRegistered(_) => "storage_already_registered",
            Self::InvalidStorageArn(_) => "invalid_storage_arn",
            Self::ExternalStorageInUse(_) => "external_storage_in_use",
            Self::ExternalStorageInWorkspacePolicy(_) => "external_storage_in_workspace_policy",
            Self::StorageVerificationFailed(_) => "storage_verification_failed",
            Self::CmekNotApproved(_) => "cmek_not_approved",
            Self::ExternalKeyNotFound(_) => "external_key_not_found",
            Self::ExternalKeyProviderMismatch(_) => "external_key_provider_mismatch",
            Self::GcpProjectNotVerified(_) => "gcp_project_not_verified",
            Self::RegionNotSupported(_) => "region_not_supported",
            Self::StorageNotApproved(_) => "storage_not_approved",
            Self::GcpProjectControlledByAnotherOrganization(_) => {
                "gcp_project_controlled_by_another_organization"
            }
            Self::StorageInUse(_) => "storage_in_use",
            Self::CannotSignOutPrimaryOwner(_) => "cannot_sign_out_primary_owner",
            Self::CannotSignOutSelf(_) => "cannot_sign_out_self",
            Self::OrganizationNotEnrolledInBeta(_) => "organization_not_enrolled_in_beta",
            Self::CannotSignOutManagedMember(_) => "cannot_sign_out_managed_member",
            Self::CannotSignOutMembershipAdmin(_) => "cannot_sign_out_membership_admin",
            Self::CannotSignOutOwner(_) => "cannot_sign_out_owner",
            Self::CannotSignOutPrivilegedMember(_) => "cannot_sign_out_privileged_member",
            Self::ApprovalRequired(_) => "approval_required",
            Self::ExternalStorageNotAvailable(_) => "external_storage_not_available",
            Self::HumanReviewNotAvailable(_) => "human_review_not_available",
            Self::HumanReviewOnWithExternalStorage(_) => "human_review_on_with_external_storage",
            Self::StorageCapacityReached(_) => "storage_capacity_reached",
            Self::StorageNotAttachable(_) => "storage_not_attachable",
            Self::TranscriptsStorageRequired(_) => "transcripts_storage_required",
            Self::StorageAttachLimitReached(_) => "storage_attach_limit_reached",
            Self::StorageProfileStillRequired(_) => "storage_profile_still_required",
            Self::StorageChangedConcurrently(_) => "storage_changed_concurrently",
            Self::WorkspaceChangedConcurrently(_) => "workspace_changed_concurrently",
            Self::IpNotInAllowedRange(_) => "ip_not_in_allowed_range",
            Self::IpAllowlistCannotRemoveLastRange(_) => "ip_allowlist_cannot_remove_last_range",
            Self::IpAllowlistDuplicateRange(_) => "ip_allowlist_duplicate_range",
            Self::IpAllowlistRangeTooBroad(_) => "ip_allowlist_range_too_broad",
            Self::IpAllowlistTooManyChanges(_) => "ip_allowlist_too_many_changes",
            Self::IpAllowlistTooManyRanges(_) => "ip_allowlist_too_many_ranges",
            Self::IpAllowlistWouldLockOut(_) => "ip_allowlist_would_lock_out",
            Self::IpAllowlistChangesDisabled(_) => "ip_allowlist_changes_disabled",
            Self::IpAllowlistBusy(_) => "ip_allowlist_busy",
            Self::IpAllowlistVersionMismatch(_) => "ip_allowlist_version_mismatch",
            Self::ReportPageTooLarge(_) => "report_page_too_large",
            Self::TooManyReportGroups(_) => "too_many_report_groups",
            Self::SpendLimitsAdminApiWritesNotEnabled(_) => {
                "spend_limits_admin_api_writes_not_enabled"
            }
            Self::TooManyConnectors(_) => "too_many_connectors",
            Self::TooManyConnectorRequests(_) => "too_many_connector_requests",
            Self::ConnectorPreviouslyRemoved(_) => "connector_previously_removed",
            Self::ConnectorRequestDenied(_) => "connector_request_denied",
            Self::ConnectorRequiresSetup(_) => "connector_requires_setup",
            Self::ConnectorUnavailable(_) => "connector_unavailable",
            Self::LegalAttestationRequired(_) => "legal_attestation_required",
            Self::BlockNotRemoved(_) => "block_not_removed",
            Self::ConnectorRequestApproved(_) => "connector_request_approved",
            Self::BlockNotRecorded(_) => "block_not_recorded",
            Self::TagKeyNotList(_) => "tag_key_not_list",
            Self::InvalidTagValue(_) => "invalid_tag_value",
            Self::TagKeyArchived(_) => "tag_key_archived",
            Self::TooManyListedTagValues(_) => "too_many_listed_tag_values",
            Self::TagValueArchived(_) => "tag_value_archived",
            Self::TagValueNotOnList(_) => "tag_value_not_on_list",
            Self::TooManyUnlistedTagValues(_) => "too_many_unlisted_tag_values",
            Self::UnknownTagKey(_) => "unknown_tag_key",
            Self::RequestBodyTimeout(_) => "request_body_timeout",
            Self::SettingsDocumentLimitExceeded(_) => "settings_document_limit_exceeded",
            Self::SettingsHistoryLimitExceeded(_) => "settings_history_limit_exceeded",
            Self::CmekFeatureUnsupported(_) => "cmek_feature_unsupported",
            Self::RbacGroupManagedSettingsNotFound(_) => "rbac_group_managed_settings_not_found",
            Self::RbacGroupOrderLimitExceeded(_) => "rbac_group_order_limit_exceeded",
            Self::RbacGroupNotFound(_) => "rbac_group_not_found",
            Self::SlackChannelSetUpSettingsRefused(_) => "slack_channel_set_up_settings_refused",
            Self::ApiKeyScopeMissing(_) => "api_key_scope_missing",
            Self::ClaudeTagWritesNotEnabled(_) => "claude_tag_writes_not_enabled",
            Self::ComplianceConfigurationRestricted(_) => "compliance_configuration_restricted",
            Self::OrganizationLevelScopedApiKeyRequired(_) => {
                "organization_level_scoped_api_key_required"
            }
            Self::EnvironmentNotFound(_) => "environment_not_found",
            Self::SlackChannelSetUpEnvironmentNotFound(_) => {
                "slack_channel_set_up_environment_not_found"
            }
            Self::SlackChannelSetUpSettingsConflict(_) => "slack_channel_set_up_settings_conflict",
            Self::BundleAttachmentNotSupported(_) => "bundle_attachment_not_supported",
            Self::BundleOnCall(_) => "bundle_on_call",
            Self::CmekNotRuledOut(_) => "cmek_not_ruled_out",
            Self::CmekOperationUnsupported(_) => "cmek_operation_unsupported",
            Self::PluginLimitExceeded(_) => "plugin_limit_exceeded",
            Self::PluginNotAvailable(_) => "plugin_not_available",
            Self::RemoteSessionsNotEnabled(_) => "remote_sessions_not_enabled",
            Self::RepositoryLimitExceeded(_) => "repository_limit_exceeded",
            Self::RepositoryNotAvailable(_) => "repository_not_available",
            Self::RepositoryReadOnly(_) => "repository_read_only",
            Self::RepositoryRenamed(_) => "repository_renamed",
            Self::RepositoryWritable(_) => "repository_writable",
            Self::Unknown(value) => value.as_json()["error_code"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `paths` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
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
    /// [`field`](method@Self::field) still has the JSON.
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
}

impl From<AvailableToolsLimitExceededErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: AvailableToolsLimitExceededErrorDetails) -> Self {
        Self::AvailableToolsLimitExceeded(value)
    }
}

impl From<ClaudeCodeKeyCreatorNotMemberErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ClaudeCodeKeyCreatorNotMemberErrorDetails) -> Self {
        Self::ClaudeCodeKeyCreatorNotMember(value)
    }
}

impl From<ClaudeCodeVersionTooOldErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ClaudeCodeVersionTooOldErrorDetails) -> Self {
        Self::ClaudeCodeVersionTooOld(value)
    }
}

impl From<CmekKeyDisabledErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: CmekKeyDisabledErrorDetails) -> Self {
        Self::CmekKeyDisabled(value)
    }
}

impl From<CmekKeyNetworkBlockedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: CmekKeyNetworkBlockedErrorDetails) -> Self {
        Self::CmekKeyNetworkBlocked(value)
    }
}

impl From<CompactionBlockAmbiguousErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: CompactionBlockAmbiguousErrorDetails) -> Self {
        Self::CompactionBlockAmbiguous(value)
    }
}

impl From<CompactionBlockMisplacedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: CompactionBlockMisplacedErrorDetails) -> Self {
        Self::CompactionBlockMisplaced(value)
    }
}

impl From<CompactionContentMismatchErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: CompactionContentMismatchErrorDetails) -> Self {
        Self::CompactionContentMismatch(value)
    }
}

impl From<CompactionIncompleteTurnErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: CompactionIncompleteTurnErrorDetails) -> Self {
        Self::CompactionIncompleteTurn(value)
    }
}

impl From<CompactionNothingToSummarizeErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: CompactionNothingToSummarizeErrorDetails) -> Self {
        Self::CompactionNothingToSummarize(value)
    }
}

impl From<CompactionSignatureInvalidErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: CompactionSignatureInvalidErrorDetails) -> Self {
        Self::CompactionSignatureInvalid(value)
    }
}

impl From<CompactionTooManyToolReferencesErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: CompactionTooManyToolReferencesErrorDetails) -> Self {
        Self::CompactionTooManyToolReferences(value)
    }
}

impl From<CompactionToolChangesMismatchErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: CompactionToolChangesMismatchErrorDetails) -> Self {
        Self::CompactionToolChangesMismatch(value)
    }
}

impl From<ImageDimensionsTooLargeErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ImageDimensionsTooLargeErrorDetails) -> Self {
        Self::ImageDimensionsTooLarge(value)
    }
}

impl From<InferenceGeoRequiredErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: InferenceGeoRequiredErrorDetails) -> Self {
        Self::InferenceGeoRequired(value)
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

impl From<OrganizationUrlFetchDisabledErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: OrganizationUrlFetchDisabledErrorDetails) -> Self {
        Self::OrganizationUrlFetchDisabled(value)
    }
}

impl From<RequestBodyEncodingInvalidErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: RequestBodyEncodingInvalidErrorDetails) -> Self {
        Self::RequestBodyEncodingInvalid(value)
    }
}

impl From<RequestBodyEncodingUnsupportedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: RequestBodyEncodingUnsupportedErrorDetails) -> Self {
        Self::RequestBodyEncodingUnsupported(value)
    }
}

impl From<RequestJsonValuesLimitExceededErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: RequestJsonValuesLimitExceededErrorDetails) -> Self {
        Self::RequestJsonValuesLimitExceeded(value)
    }
}

impl From<ThreadAlreadyContinuedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ThreadAlreadyContinuedErrorDetails) -> Self {
        Self::ThreadAlreadyContinued(value)
    }
}

impl From<ThreadContinueInFlightErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ThreadContinueInFlightErrorDetails) -> Self {
        Self::ThreadContinueInFlight(value)
    }
}

impl From<ThreadFingerprintMismatchErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ThreadFingerprintMismatchErrorDetails) -> Self {
        Self::ThreadFingerprintMismatch(value)
    }
}

impl From<ThreadUnsupportedRequestErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ThreadUnsupportedRequestErrorDetails) -> Self {
        Self::ThreadUnsupportedRequest(value)
    }
}

impl From<ToolNameConflictErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ToolNameConflictErrorDetails) -> Self {
        Self::ToolNameConflict(value)
    }
}

impl From<ToolReferenceUnresolvedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ToolReferenceUnresolvedErrorDetails) -> Self {
        Self::ToolReferenceUnresolved(value)
    }
}

impl From<UserProfileRequiredErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: UserProfileRequiredErrorDetails) -> Self {
        Self::UserProfileRequired(value)
    }
}

impl From<LinkedOrganizationBillingUnavailableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: LinkedOrganizationBillingUnavailableErrorDetails) -> Self {
        Self::LinkedOrganizationBillingUnavailable(value)
    }
}

impl From<LinkedOrganizationSpendLimitReachedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: LinkedOrganizationSpendLimitReachedErrorDetails) -> Self {
        Self::LinkedOrganizationSpendLimitReached(value)
    }
}

impl From<LinkedBillingRequiredErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: LinkedBillingRequiredErrorDetails) -> Self {
        Self::LinkedBillingRequired(value)
    }
}

impl From<UserProfileBillingNotAuthorizedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: UserProfileBillingNotAuthorizedErrorDetails) -> Self {
        Self::UserProfileBillingNotAuthorized(value)
    }
}

impl From<UserProfileNotBillableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: UserProfileNotBillableErrorDetails) -> Self {
        Self::UserProfileNotBillable(value)
    }
}

impl From<ThreadNotFoundErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ThreadNotFoundErrorDetails) -> Self {
        Self::ThreadNotFound(value)
    }
}

impl From<SkillReadBlockedUndecryptableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: SkillReadBlockedUndecryptableErrorDetails) -> Self {
        Self::SkillReadBlockedUndecryptable(value)
    }
}

impl From<RequestBodyTooLargeAfterDecodingErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: RequestBodyTooLargeAfterDecodingErrorDetails) -> Self {
        Self::RequestBodyTooLargeAfterDecoding(value)
    }
}

impl From<ContractSpendLimitReachedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ContractSpendLimitReachedErrorDetails) -> Self {
        Self::ContractSpendLimitReached(value)
    }
}

impl From<EnforcedSpendLimitReachedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: EnforcedSpendLimitReachedErrorDetails) -> Self {
        Self::EnforcedSpendLimitReached(value)
    }
}

impl From<RampLimitExceededErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: RampLimitExceededErrorDetails) -> Self {
        Self::RampLimitExceeded(value)
    }
}

impl From<CmekKeyUnreachableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: CmekKeyUnreachableErrorDetails) -> Self {
        Self::CmekKeyUnreachable(value)
    }
}

impl From<StorageNotReadyErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: StorageNotReadyErrorDetails) -> Self {
        Self::StorageNotReady(value)
    }
}

impl From<CompactionUnavailableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: CompactionUnavailableErrorDetails) -> Self {
        Self::CompactionUnavailable(value)
    }
}

impl From<DocumentTextLimitExceededErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: DocumentTextLimitExceededErrorDetails) -> Self {
        Self::DocumentTextLimitExceeded(value)
    }
}

impl From<WorkspaceHumanReviewDisabledErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: WorkspaceHumanReviewDisabledErrorDetails) -> Self {
        Self::WorkspaceHumanReviewDisabled(value)
    }
}

impl From<StorageQuotaExceededErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: StorageQuotaExceededErrorDetails) -> Self {
        Self::StorageQuotaExceeded(value)
    }
}

impl From<FileNotDownloadableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: FileNotDownloadableErrorDetails) -> Self {
        Self::FileNotDownloadable(value)
    }
}

impl From<FileExpiredErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: FileExpiredErrorDetails) -> Self {
        Self::FileExpired(value)
    }
}

impl From<CmekContextUnavailableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: CmekContextUnavailableErrorDetails) -> Self {
        Self::CmekContextUnavailable(value)
    }
}

impl From<OrgApiKeyLimitExceededErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: OrgApiKeyLimitExceededErrorDetails) -> Self {
        Self::OrgApiKeyLimitExceeded(value)
    }
}

impl From<WorkspaceApiKeyLimitExceededErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: WorkspaceApiKeyLimitExceededErrorDetails) -> Self {
        Self::WorkspaceApiKeyLimitExceeded(value)
    }
}

impl From<ApiKeyRequesterUnconfirmedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ApiKeyRequesterUnconfirmedErrorDetails) -> Self {
        Self::ApiKeyRequesterUnconfirmed(value)
    }
}

impl From<SandboxEgressRestrictedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: SandboxEgressRestrictedErrorDetails) -> Self {
        Self::SandboxEgressRestricted(value)
    }
}

impl From<UserProfileNotFoundErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: UserProfileNotFoundErrorDetails) -> Self {
        Self::UserProfileNotFound(value)
    }
}

impl From<ExternalKeyInWorkspacePolicyErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ExternalKeyInWorkspacePolicyErrorDetails) -> Self {
        Self::ExternalKeyInWorkspacePolicy(value)
    }
}

impl From<AlreadyMemberErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: AlreadyMemberErrorDetails) -> Self {
        Self::AlreadyMember(value)
    }
}

impl From<CannotInviteEmailsWithUnverifiedDomainsErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: CannotInviteEmailsWithUnverifiedDomainsErrorDetails) -> Self {
        Self::CannotInviteEmailsWithUnverifiedDomains(value)
    }
}

impl From<EmailDomainNotAllowedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: EmailDomainNotAllowedErrorDetails) -> Self {
        Self::EmailDomainNotAllowed(value)
    }
}

impl From<InviteAlreadyExistsErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: InviteAlreadyExistsErrorDetails) -> Self {
        Self::InviteAlreadyExists(value)
    }
}

impl From<OrgMemberLimitExceededErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: OrgMemberLimitExceededErrorDetails) -> Self {
        Self::OrgMemberLimitExceeded(value)
    }
}

impl From<RbacGroupGrantsOwnerAccessErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: RbacGroupGrantsOwnerAccessErrorDetails) -> Self {
        Self::RbacGroupGrantsOwnerAccess(value)
    }
}

impl From<RbacGroupOwnerAccessUnconfirmedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: RbacGroupOwnerAccessUnconfirmedErrorDetails) -> Self {
        Self::RbacGroupOwnerAccessUnconfirmed(value)
    }
}

impl From<CannotRemoveLastMemberErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: CannotRemoveLastMemberErrorDetails) -> Self {
        Self::CannotRemoveLastMember(value)
    }
}

impl From<ConcurrentMembershipChangeErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ConcurrentMembershipChangeErrorDetails) -> Self {
        Self::ConcurrentMembershipChange(value)
    }
}

impl From<ExternalKeyValidationFailedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ExternalKeyValidationFailedErrorDetails) -> Self {
        Self::ExternalKeyValidationFailed(value)
    }
}

impl From<ExternalKeyValidationTimedOutErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ExternalKeyValidationTimedOutErrorDetails) -> Self {
        Self::ExternalKeyValidationTimedOut(value)
    }
}

impl From<KeyProfileMismatchErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: KeyProfileMismatchErrorDetails) -> Self {
        Self::KeyProfileMismatch(value)
    }
}

impl From<WorkspacePolicyViolationErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: WorkspacePolicyViolationErrorDetails) -> Self {
        Self::WorkspacePolicyViolation(value)
    }
}

impl From<ExternalKeyChangedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ExternalKeyChangedErrorDetails) -> Self {
        Self::ExternalKeyChanged(value)
    }
}

impl From<WorkspaceCreatedIncompleteErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: WorkspaceCreatedIncompleteErrorDetails) -> Self {
        Self::WorkspaceCreatedIncomplete(value)
    }
}

impl From<BaaConfirmationRequiredErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BaaConfirmationRequiredErrorDetails) -> Self {
        Self::BaaConfirmationRequired(value)
    }
}

impl From<StorageProfileMismatchErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: StorageProfileMismatchErrorDetails) -> Self {
        Self::StorageProfileMismatch(value)
    }
}

impl From<UserProfileClearedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: UserProfileClearedErrorDetails) -> Self {
        Self::UserProfileCleared(value)
    }
}

impl From<ChangeOutcomeUnknownErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ChangeOutcomeUnknownErrorDetails) -> Self {
        Self::ChangeOutcomeUnknown(value)
    }
}

impl From<StorageAttachedDuringArchiveErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: StorageAttachedDuringArchiveErrorDetails) -> Self {
        Self::StorageAttachedDuringArchive(value)
    }
}

impl From<WorkspaceMemberLimitExceededErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: WorkspaceMemberLimitExceededErrorDetails) -> Self {
        Self::WorkspaceMemberLimitExceeded(value)
    }
}

impl From<ComplianceApiInUseErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ComplianceApiInUseErrorDetails) -> Self {
        Self::ComplianceApiInUse(value)
    }
}

impl From<OrganizationTypeNotSupportedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: OrganizationTypeNotSupportedErrorDetails) -> Self {
        Self::OrganizationTypeNotSupported(value)
    }
}

impl From<ParentOrganizationRequiredErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: ParentOrganizationRequiredErrorDetails) -> Self {
        Self::ParentOrganizationRequired(value)
    }
}

impl From<RbacRoleNotFoundErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: RbacRoleNotFoundErrorDetails) -> Self {
        Self::RbacRoleNotFound(value)
    }
}

impl From<UnsupportedCharsetErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: UnsupportedCharsetErrorDetails) -> Self {
        Self::UnsupportedCharset(value)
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

impl From<BetaMcpServerNameInvalidErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaMcpServerNameInvalidErrorDetails) -> Self {
        Self::McpServerNameInvalid(value)
    }
}

impl From<BetaEnvironmentCreateDisabledErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaEnvironmentCreateDisabledErrorDetails) -> Self {
        Self::EnvironmentCreateDisabled(value)
    }
}

impl From<BetaEnvironmentArchivedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaEnvironmentArchivedErrorDetails) -> Self {
        Self::EnvironmentArchived(value)
    }
}

impl From<BetaInvalidConfigTypeChangeErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaInvalidConfigTypeChangeErrorDetails) -> Self {
        Self::InvalidConfigTypeChange(value)
    }
}

impl From<BetaEnvironmentUpdateDisabledErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaEnvironmentUpdateDisabledErrorDetails) -> Self {
        Self::EnvironmentUpdateDisabled(value)
    }
}

impl From<BetaHeartbeatPreconditionFailedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaHeartbeatPreconditionFailedErrorDetails) -> Self {
        Self::HeartbeatPreconditionFailed(value)
    }
}

impl From<BetaInvalidMetadataErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaInvalidMetadataErrorDetails) -> Self {
        Self::InvalidMetadata(value)
    }
}

impl From<BetaAuthorizationCheckUnavailableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaAuthorizationCheckUnavailableErrorDetails) -> Self {
        Self::AuthorizationCheckUnavailable(value)
    }
}

impl From<BetaEligibilityListNotFoundErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaEligibilityListNotFoundErrorDetails) -> Self {
        Self::EligibilityListNotFound(value)
    }
}

impl From<BetaEligibilityListFileRetiredErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaEligibilityListFileRetiredErrorDetails) -> Self {
        Self::EligibilityListFileRetired(value)
    }
}

impl From<BetaGrantRequiredErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaGrantRequiredErrorDetails) -> Self {
        Self::GrantRequired(value)
    }
}

impl From<BetaOrganizationNotEligibleErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaOrganizationNotEligibleErrorDetails) -> Self {
        Self::OrganizationNotEligible(value)
    }
}

impl From<BetaProviderNotAllowedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaProviderNotAllowedErrorDetails) -> Self {
        Self::ProviderNotAllowed(value)
    }
}

impl From<BetaUnsupportedRegionErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaUnsupportedRegionErrorDetails) -> Self {
        Self::UnsupportedRegion(value)
    }
}

impl From<BetaStorageAlreadyRegisteredErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaStorageAlreadyRegisteredErrorDetails) -> Self {
        Self::StorageAlreadyRegistered(value)
    }
}

impl From<BetaInvalidStorageArnErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaInvalidStorageArnErrorDetails) -> Self {
        Self::InvalidStorageArn(value)
    }
}

impl From<BetaExternalStorageInUseErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaExternalStorageInUseErrorDetails) -> Self {
        Self::ExternalStorageInUse(value)
    }
}

impl From<BetaExternalStorageInWorkspacePolicyErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaExternalStorageInWorkspacePolicyErrorDetails) -> Self {
        Self::ExternalStorageInWorkspacePolicy(value)
    }
}

impl From<BetaStorageVerificationFailedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaStorageVerificationFailedErrorDetails) -> Self {
        Self::StorageVerificationFailed(value)
    }
}

impl From<BetaCmekNotApprovedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaCmekNotApprovedErrorDetails) -> Self {
        Self::CmekNotApproved(value)
    }
}

impl From<BetaExternalKeyNotFoundErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaExternalKeyNotFoundErrorDetails) -> Self {
        Self::ExternalKeyNotFound(value)
    }
}

impl From<BetaExternalKeyProviderMismatchErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaExternalKeyProviderMismatchErrorDetails) -> Self {
        Self::ExternalKeyProviderMismatch(value)
    }
}

impl From<BetaGcpProjectNotVerifiedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaGcpProjectNotVerifiedErrorDetails) -> Self {
        Self::GcpProjectNotVerified(value)
    }
}

impl From<BetaRegionNotSupportedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaRegionNotSupportedErrorDetails) -> Self {
        Self::RegionNotSupported(value)
    }
}

impl From<BetaStorageNotApprovedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaStorageNotApprovedErrorDetails) -> Self {
        Self::StorageNotApproved(value)
    }
}

impl From<BetaGcpProjectControlledByAnotherOrganizationErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaGcpProjectControlledByAnotherOrganizationErrorDetails) -> Self {
        Self::GcpProjectControlledByAnotherOrganization(value)
    }
}

impl From<BetaStorageInUseErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaStorageInUseErrorDetails) -> Self {
        Self::StorageInUse(value)
    }
}

impl From<BetaCannotSignOutPrimaryOwnerErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaCannotSignOutPrimaryOwnerErrorDetails) -> Self {
        Self::CannotSignOutPrimaryOwner(value)
    }
}

impl From<BetaCannotSignOutSelfErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaCannotSignOutSelfErrorDetails) -> Self {
        Self::CannotSignOutSelf(value)
    }
}

impl From<BetaOrganizationNotEnrolledInBetaErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaOrganizationNotEnrolledInBetaErrorDetails) -> Self {
        Self::OrganizationNotEnrolledInBeta(value)
    }
}

impl From<BetaCannotSignOutManagedMemberErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaCannotSignOutManagedMemberErrorDetails) -> Self {
        Self::CannotSignOutManagedMember(value)
    }
}

impl From<BetaCannotSignOutMembershipAdminErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaCannotSignOutMembershipAdminErrorDetails) -> Self {
        Self::CannotSignOutMembershipAdmin(value)
    }
}

impl From<BetaCannotSignOutOwnerErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaCannotSignOutOwnerErrorDetails) -> Self {
        Self::CannotSignOutOwner(value)
    }
}

impl From<BetaCannotSignOutPrivilegedMemberErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaCannotSignOutPrivilegedMemberErrorDetails) -> Self {
        Self::CannotSignOutPrivilegedMember(value)
    }
}

impl From<BetaApprovalRequiredErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaApprovalRequiredErrorDetails) -> Self {
        Self::ApprovalRequired(value)
    }
}

impl From<BetaExternalStorageNotAvailableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaExternalStorageNotAvailableErrorDetails) -> Self {
        Self::ExternalStorageNotAvailable(value)
    }
}

impl From<BetaHumanReviewNotAvailableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaHumanReviewNotAvailableErrorDetails) -> Self {
        Self::HumanReviewNotAvailable(value)
    }
}

impl From<BetaHumanReviewOnWithExternalStorageErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaHumanReviewOnWithExternalStorageErrorDetails) -> Self {
        Self::HumanReviewOnWithExternalStorage(value)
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

impl From<BetaTranscriptsStorageRequiredErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaTranscriptsStorageRequiredErrorDetails) -> Self {
        Self::TranscriptsStorageRequired(value)
    }
}

impl From<BetaStorageAttachLimitReachedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaStorageAttachLimitReachedErrorDetails) -> Self {
        Self::StorageAttachLimitReached(value)
    }
}

impl From<BetaStorageProfileStillRequiredErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaStorageProfileStillRequiredErrorDetails) -> Self {
        Self::StorageProfileStillRequired(value)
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

impl From<BetaIpNotInAllowedRangeErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaIpNotInAllowedRangeErrorDetails) -> Self {
        Self::IpNotInAllowedRange(value)
    }
}

impl From<BetaIpAllowlistCannotRemoveLastRangeErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaIpAllowlistCannotRemoveLastRangeErrorDetails) -> Self {
        Self::IpAllowlistCannotRemoveLastRange(value)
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

impl From<BetaIpAllowlistChangesDisabledErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaIpAllowlistChangesDisabledErrorDetails) -> Self {
        Self::IpAllowlistChangesDisabled(value)
    }
}

impl From<BetaIpAllowlistBusyErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaIpAllowlistBusyErrorDetails) -> Self {
        Self::IpAllowlistBusy(value)
    }
}

impl From<BetaIpAllowlistVersionMismatchErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaIpAllowlistVersionMismatchErrorDetails) -> Self {
        Self::IpAllowlistVersionMismatch(value)
    }
}

impl From<BetaReportPageTooLargeErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaReportPageTooLargeErrorDetails) -> Self {
        Self::ReportPageTooLarge(value)
    }
}

impl From<BetaTooManyReportGroupsErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaTooManyReportGroupsErrorDetails) -> Self {
        Self::TooManyReportGroups(value)
    }
}

impl From<BetaSpendLimitsAdminApiWritesNotEnabledErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaSpendLimitsAdminApiWritesNotEnabledErrorDetails) -> Self {
        Self::SpendLimitsAdminApiWritesNotEnabled(value)
    }
}

impl From<BetaTooManyConnectorsErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaTooManyConnectorsErrorDetails) -> Self {
        Self::TooManyConnectors(value)
    }
}

impl From<BetaTooManyConnectorRequestsErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaTooManyConnectorRequestsErrorDetails) -> Self {
        Self::TooManyConnectorRequests(value)
    }
}

impl From<BetaConnectorPreviouslyRemovedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaConnectorPreviouslyRemovedErrorDetails) -> Self {
        Self::ConnectorPreviouslyRemoved(value)
    }
}

impl From<BetaConnectorRequestDeniedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaConnectorRequestDeniedErrorDetails) -> Self {
        Self::ConnectorRequestDenied(value)
    }
}

impl From<BetaConnectorRequiresSetupErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaConnectorRequiresSetupErrorDetails) -> Self {
        Self::ConnectorRequiresSetup(value)
    }
}

impl From<BetaConnectorUnavailableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaConnectorUnavailableErrorDetails) -> Self {
        Self::ConnectorUnavailable(value)
    }
}

impl From<BetaLegalAttestationRequiredErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaLegalAttestationRequiredErrorDetails) -> Self {
        Self::LegalAttestationRequired(value)
    }
}

impl From<BetaBlockNotRemovedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaBlockNotRemovedErrorDetails) -> Self {
        Self::BlockNotRemoved(value)
    }
}

impl From<BetaConnectorRequestApprovedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaConnectorRequestApprovedErrorDetails) -> Self {
        Self::ConnectorRequestApproved(value)
    }
}

impl From<BetaBlockNotRecordedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaBlockNotRecordedErrorDetails) -> Self {
        Self::BlockNotRecorded(value)
    }
}

impl From<BetaTagKeyNotListErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaTagKeyNotListErrorDetails) -> Self {
        Self::TagKeyNotList(value)
    }
}

impl From<BetaInvalidTagValueErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaInvalidTagValueErrorDetails) -> Self {
        Self::InvalidTagValue(value)
    }
}

impl From<BetaTagKeyArchivedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaTagKeyArchivedErrorDetails) -> Self {
        Self::TagKeyArchived(value)
    }
}

impl From<BetaTooManyListedTagValuesErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaTooManyListedTagValuesErrorDetails) -> Self {
        Self::TooManyListedTagValues(value)
    }
}

impl From<BetaTagValueArchivedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaTagValueArchivedErrorDetails) -> Self {
        Self::TagValueArchived(value)
    }
}

impl From<BetaTagValueNotOnListErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaTagValueNotOnListErrorDetails) -> Self {
        Self::TagValueNotOnList(value)
    }
}

impl From<BetaTooManyUnlistedTagValuesErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaTooManyUnlistedTagValuesErrorDetails) -> Self {
        Self::TooManyUnlistedTagValues(value)
    }
}

impl From<BetaUnknownTagKeyErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaUnknownTagKeyErrorDetails) -> Self {
        Self::UnknownTagKey(value)
    }
}

impl From<BetaRequestBodyTimeoutErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaRequestBodyTimeoutErrorDetails) -> Self {
        Self::RequestBodyTimeout(value)
    }
}

impl From<BetaSettingsDocumentLimitExceededErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaSettingsDocumentLimitExceededErrorDetails) -> Self {
        Self::SettingsDocumentLimitExceeded(value)
    }
}

impl From<BetaSettingsHistoryLimitExceededErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaSettingsHistoryLimitExceededErrorDetails) -> Self {
        Self::SettingsHistoryLimitExceeded(value)
    }
}

impl From<BetaCmekFeatureUnsupportedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaCmekFeatureUnsupportedErrorDetails) -> Self {
        Self::CmekFeatureUnsupported(value)
    }
}

impl From<BetaRbacGroupManagedSettingsNotFoundErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaRbacGroupManagedSettingsNotFoundErrorDetails) -> Self {
        Self::RbacGroupManagedSettingsNotFound(value)
    }
}

impl From<BetaRbacGroupOrderLimitExceededErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaRbacGroupOrderLimitExceededErrorDetails) -> Self {
        Self::RbacGroupOrderLimitExceeded(value)
    }
}

impl From<BetaRbacGroupNotFoundErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaRbacGroupNotFoundErrorDetails) -> Self {
        Self::RbacGroupNotFound(value)
    }
}

impl From<BetaSlackChannelSetUpSettingsRefusedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaSlackChannelSetUpSettingsRefusedErrorDetails) -> Self {
        Self::SlackChannelSetUpSettingsRefused(value)
    }
}

impl From<BetaApiKeyScopeMissingErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaApiKeyScopeMissingErrorDetails) -> Self {
        Self::ApiKeyScopeMissing(value)
    }
}

impl From<BetaClaudeTagWritesNotEnabledErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaClaudeTagWritesNotEnabledErrorDetails) -> Self {
        Self::ClaudeTagWritesNotEnabled(value)
    }
}

impl From<BetaComplianceConfigurationRestrictedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaComplianceConfigurationRestrictedErrorDetails) -> Self {
        Self::ComplianceConfigurationRestricted(value)
    }
}

impl From<BetaOrganizationLevelScopedApiKeyRequiredErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaOrganizationLevelScopedApiKeyRequiredErrorDetails) -> Self {
        Self::OrganizationLevelScopedApiKeyRequired(value)
    }
}

impl From<BetaEnvironmentNotFoundErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaEnvironmentNotFoundErrorDetails) -> Self {
        Self::EnvironmentNotFound(value)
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

impl From<BetaBundleAttachmentNotSupportedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaBundleAttachmentNotSupportedErrorDetails) -> Self {
        Self::BundleAttachmentNotSupported(value)
    }
}

impl From<BetaBundleOnCallErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaBundleOnCallErrorDetails) -> Self {
        Self::BundleOnCall(value)
    }
}

impl From<BetaCmekNotRuledOutErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaCmekNotRuledOutErrorDetails) -> Self {
        Self::CmekNotRuledOut(value)
    }
}

impl From<BetaCmekOperationUnsupportedErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaCmekOperationUnsupportedErrorDetails) -> Self {
        Self::CmekOperationUnsupported(value)
    }
}

impl From<BetaPluginLimitExceededErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaPluginLimitExceededErrorDetails) -> Self {
        Self::PluginLimitExceeded(value)
    }
}

impl From<BetaPluginNotAvailableErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaPluginNotAvailableErrorDetails) -> Self {
        Self::PluginNotAvailable(value)
    }
}

impl From<BetaRemoteSessionsNotEnabledErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaRemoteSessionsNotEnabledErrorDetails) -> Self {
        Self::RemoteSessionsNotEnabled(value)
    }
}

impl From<BetaRepositoryLimitExceededErrorDetails> for ErrorDetails {
    #[inline]
    fn from(value: BetaRepositoryLimitExceededErrorDetails) -> Self {
        Self::RepositoryLimitExceeded(value)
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
