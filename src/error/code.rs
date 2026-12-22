// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use wire_derive::StringEnum;

use crate::types::UnknownValue;

/// The code of a specific failure. See [`ApiError::error_code`](super::ApiError::error_code).
///
/// Compare it with a string to check for a code that has no variant.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ErrorCode {
    /// The email address already belongs to a user in the organization. The message names the user.
    ///
    /// Status 400, code `already_member`.
    AlreadyMember,
    /// The API could not confirm that this request came from your organization, so it refused a change
    /// to an API key. If you were updating an API key, the key did not change. If you were archiving
    /// a service account, it is archived, but some of its API keys are not. If you were removing a user,
    /// they are still a member, but they may be signed out and some of their API keys may be turned off.
    /// It is safe to send the same request again. If the error continues, contact Anthropic support
    /// and give them the `request_id` from this response.
    ///
    /// Status 403, code `api_key_requester_unconfirmed`.
    ApiKeyRequesterUnconfirmed,
    /// The API key lacks the scope the request needs: `read:claude_tag` for a read, `write:claude_tag`
    /// for a change.
    ///
    /// Status 403, code `api_key_scope_missing`.
    ApiKeyScopeMissing,
    /// Turning human review off needs Anthropic's approval for the organization, and the organization
    /// doesn't have it. Contact Anthropic support to request approval.
    ///
    /// Status 400, code `approval_required`.
    ApprovalRequired,
    /// One of the organization's approvals from Anthropic could not be read right now, so nothing was
    /// done. Retry, after the `Retry-After` delay if the response gives one.
    ///
    /// Status 503, code `authorization_check_unavailable`.
    AuthorizationCheckUnavailable,
    /// The tools available after a message exceed a limit on their number or their size.
    ///
    /// Status 400, code `available_tools_limit_exceeded`.
    AvailableToolsLimitExceeded,
    /// The organization has a Business Associate Agreement (BAA), which does not cover Enterprise Frontier
    /// Safeguards, so the request changed nothing. Make the change in the Claude Console and confirm
    /// that no protected health information (PHI) will be sent to the Workspace.
    ///
    /// Status 400, code `baa_confirmation_required`.
    BaaConfirmationRequired,
    /// The members waiting on the connector were denied, but the Connector Request Block could not be
    /// recorded. Repeat the request to finish.
    ///
    /// Status 503, code `block_not_recorded`.
    BlockNotRecorded,
    /// The connector was enabled and the Connector Request approved, but its Connector Request Block
    /// could not be removed. Repeat the request, or delete the block, to finish.
    ///
    /// Status 503, code `block_not_removed`.
    BlockNotRemoved,
    /// The Bundle has an attachment this API does not support editing, so the Bundle can be changed only
    /// in claude.ai.
    ///
    /// Status 400, code `bundle_attachment_not_supported`.
    BundleAttachmentNotSupported,
    /// The organization has reached the limit on Bundles.
    ///
    /// Status 400, code `bundle_limit_exceeded`.
    BundleLimitExceeded,
    /// This Bundle is managed in claude.ai and can't be changed through the API.
    ///
    /// Status 400, code `bundle_on_call`.
    BundleOnCall,
    /// The email address's domain is not one of the verified domains of the organization's parent organization.
    ///
    /// Status 400, code `cannot_invite_emails_with_unverified_domains`.
    CannotInviteEmailsWithUnverifiedDomains,
    /// The user is the organization's only member. Add another member before removing this one.
    ///
    /// Status 400, code `cannot_remove_last_member`.
    CannotRemoveLastMember,
    /// The member has the `managed` role, and this API key or token cannot sign them out. The error
    /// message says which keys and tokens can.
    ///
    /// Status 403, code `cannot_sign_out_managed_member`.
    CannotSignOutManagedMember,
    /// The member is a membership admin, and the person the API key or token belongs to is not allowed
    /// to sign out membership admins.
    ///
    /// Status 403, code `cannot_sign_out_membership_admin`.
    CannotSignOutMembershipAdmin,
    /// The member is an owner or has owner permissions, and this API key or token cannot sign them out.
    /// In a Claude Enterprise organization, an API key with the `write:members` scope can.
    ///
    /// Status 403, code `cannot_sign_out_owner`.
    CannotSignOutOwner,
    /// The member is the organization's primary owner, whom no API key or token can sign out.
    ///
    /// Status 400, code `cannot_sign_out_primary_owner`.
    CannotSignOutPrimaryOwner,
    /// This OAuth token cannot sign out a membership admin or a member whose roles grant owner, user
    /// management, or identity and access management.
    ///
    /// Status 403, code `cannot_sign_out_privileged_member`.
    CannotSignOutPrivilegedMember,
    /// The member is the user the API key or token belongs to.
    ///
    /// Status 400, code `cannot_sign_out_self`.
    CannotSignOutSelf,
    /// Some of the request's changes may have been saved and others not. Send the same request again
    /// to finish it; changes already saved aren't repeated.
    ///
    /// Status 503, code `change_outcome_unknown`.
    ChangeOutcomeUnknown,
    /// The API key belongs to the Claude Code workspace, and the user who created it is no longer a member
    /// of the organization or of that workspace.
    ///
    /// Status 400, code `claude_code_key_creator_not_member`.
    ClaudeCodeKeyCreatorNotMember,
    /// The request comes from a Claude Code version older than the minimum that the requested model
    /// or the organization requires. Update Claude Code, then retry.
    ///
    /// Status 400, code `claude_code_version_too_old`.
    ClaudeCodeVersionTooOld,
    /// Bundle Credentials are not enabled for the organization. An organization owner can delete the
    /// credential in claude.ai.
    ///
    /// Status 403, code `claude_tag_credentials_not_enabled`.
    ClaudeTagCredentialsNotEnabled,
    /// Changes through the Claude Tag API are not enabled for the organization.
    ///
    /// Status 403, code `claude_tag_writes_not_enabled`.
    ClaudeTagWritesNotEnabled,
    /// The workspace's encryption settings could not be read, so the request was refused. Retry in a
    /// few minutes.
    ///
    /// Status 503, code `cmek_context_unavailable`.
    CmekContextUnavailable,
    /// This stored settings document currently cannot be read or replaced. Contact support, or, if you
    /// no longer need these settings, delete the group's settings or clear the default.
    ///
    /// Status 400, code `cmek_feature_unsupported`.
    CmekFeatureUnsupported,
    /// The workspace's customer-managed encryption key is disabled or revoked. Re-enable the key, then retry.
    ///
    /// Status 400, code `cmek_key_disabled`.
    CmekKeyDisabled,
    /// The key management service's network access controls blocked the request to the workspace's customer-managed
    /// encryption key. The key itself may be healthy.
    ///
    /// Status 400, code `cmek_key_network_blocked`.
    CmekKeyNetworkBlocked,
    /// The workspace's customer-managed encryption key could not be reached. Retry the request; if this
    /// continues, check that the key is available in your key management service, or contact Anthropic support.
    ///
    /// Status 503, code `cmek_key_unreachable`.
    CmekKeyUnreachable,
    /// Anthropic has not approved customer-managed encryption keys for the organization, project or
    /// user profile this request applies to, or has paused or withdrawn its approval. If you did not
    /// expect this, contact Anthropic.
    ///
    /// Status 400, code `cmek_not_approved`.
    CmekNotApproved,
    /// The request is not supported for an organization that may use customer-managed encryption keys.
    ///
    /// Status 400, code `cmek_not_ruled_out`.
    CmekNotRuledOut,
    /// The request is not supported for an organization that uses customer-managed encryption keys.
    ///
    /// Status 400, code `cmek_operation_unsupported`.
    CmekOperationUnsupported,
    /// `messages` holds more than one `compaction` block with content. Send only the block the conversation
    /// returned last.
    ///
    /// Status 400, code `compaction_block_ambiguous`.
    CompactionBlockAmbiguous,
    /// The `compaction` block is not the first block of the conversation, or is in a `system` message.
    ///
    /// Status 400, code `compaction_block_misplaced`.
    CompactionBlockMisplaced,
    /// The `compaction` block's `content` differs from the text its `signature` recorded.
    ///
    /// Status 400, code `compaction_content_mismatch`.
    CompactionContentMismatch,
    /// The compaction request ends on an `assistant` turn that is not finished.
    ///
    /// Status 400, code `compaction_incomplete_turn`.
    CompactionIncompleteTurn,
    /// `messages` holds no `user` or `assistant` content to summarize or adopt.
    ///
    /// Status 400, code `compaction_nothing_to_summarize`.
    CompactionNothingToSummarize,
    /// The `compaction` block's `signature` does not verify.
    ///
    /// Status 400, code `compaction_signature_invalid`.
    CompactionSignatureInvalid,
    /// The conversation references more distinct tools than a `compaction` block can record.
    ///
    /// Status 400, code `compaction_too_many_tool_references`.
    CompactionTooManyToolReferences,
    /// The `compaction` block's `tool_changes` differs from what was returned with the block.
    ///
    /// Status 400, code `compaction_tool_changes_mismatch`.
    CompactionToolChangesMismatch,
    /// The compaction could not be completed for a transient server reason. Retry the request.
    ///
    /// Status 529, code `compaction_unavailable`.
    CompactionUnavailable,
    /// The Compliance API can't be disabled because the organization has a feature that requires it.
    /// The error message says which feature. For help, contact Anthropic support.
    ///
    /// Status 400, code `compliance_api_in_use`.
    ComplianceApiInUse,
    /// The organization's compliance configuration does not let Claude Tag store anything new.
    ///
    /// Status 403, code `compliance_configuration_restricted`.
    ComplianceConfigurationRestricted,
    /// Another change to the organization's members is in progress. Retry the request once it completes.
    ///
    /// Status 409, code `concurrent_membership_change`.
    ConcurrentMembershipChange,
    /// The organization enabled this connector earlier and has since removed it, and only an owner in
    /// claude.ai can enable it again, which approves the Connector Request.
    ///
    /// Status 400, code `connector_previously_removed`.
    ConnectorPreviouslyRemoved,
    /// The Connector Request is already approved and no member is waiting on it, so it cannot be denied.
    /// Set a Connector Request Block if members should not be able to ask for the connector again.
    ///
    /// Status 400, code `connector_request_approved`.
    ConnectorRequestApproved,
    /// The Connector Request was denied and no member is waiting on it, so it cannot be approved. Enable
    /// the connector in claude.ai's settings, or remove any Connector Request Block and approve after
    /// a member asks again.
    ///
    /// Status 400, code `connector_request_denied`.
    ConnectorRequestDenied,
    /// Enabling the connector needs input that only claude.ai's settings can take, so it cannot be enabled
    /// through this API. An owner who enables it in claude.ai approves the Connector Request.
    ///
    /// Status 400, code `connector_requires_setup`.
    ConnectorRequiresSetup,
    /// The connector cannot be enabled for the organization, through this API or in claude.ai: for example,
    /// the connector directory no longer lists it or does not offer it to the organization. Deny the
    /// Connector Request so that the members waiting on it are answered.
    ///
    /// Status 400, code `connector_unavailable`.
    ConnectorUnavailable,
    /// The organization has reached the spend limit of its contract.
    ///
    /// Status 429, code `contract_spend_limit_reached`.
    ContractSpendLimitReached,
    /// Another credential of the Bundle has the same `allowed_hosts` and `path_prefixes`.
    ///
    /// Status 409, code `credential_already_exists`.
    CredentialAlreadyExists,
    /// The update lets the credential match a request that it did not match before, or changes a setting
    /// in `auth`, and leaves the secret out.
    ///
    /// Status 400, code `credential_auth_required`.
    CredentialAuthRequired,
    /// `allowed_hosts` covers a host that a read-only credential of the Bundle also covers.
    ///
    /// Status 409, code `credential_host_in_use`.
    CredentialHostInUse,
    /// The request includes a host that no credential may reach.
    ///
    /// Status 400, code `credential_host_not_allowed`.
    CredentialHostNotAllowed,
    /// The organization has a network rule that blocks requests to a host in the request or requires
    /// approval for them.
    ///
    /// Status 400, code `credential_host_restricted`.
    CredentialHostRestricted,
    /// The Bundle holds as many credentials as it can. Only a create returns this.
    ///
    /// Status 400, code `credential_limit_exceeded`.
    CredentialLimitExceeded,
    /// The credential is read-only: it is changed in claude.ai.
    ///
    /// Status 400, code `credential_read_only`.
    CredentialReadOnly,
    /// The request's PDFs hold too much text, or its cited documents and web search results could be
    /// split into too many sentences. Send less text.
    ///
    /// Status 400, code `document_text_limit_exceeded`.
    DocumentTextLimitExceeded,
    /// Another Bundle Domain of the Bundle has the same `match` and `action`.
    ///
    /// Status 409, code `domain_already_exists`.
    DomainAlreadyExists,
    /// The Bundle holds as many Bundle Domains as it can. Only a create returns this.
    ///
    /// Status 400, code `domain_limit_exceeded`.
    DomainLimitExceeded,
    /// The Bundle Domain is read-only.
    ///
    /// Status 400, code `domain_read_only`.
    DomainReadOnly,
    /// The version's file has been retired. List the versions again and download the newest.
    ///
    /// Status 404, code `eligibility_list_file_retired`.
    EligibilityListFileRetired,
    /// No version of an eligibility list that the organization can read has this ID.
    ///
    /// Status 404, code `eligibility_list_not_found`.
    EligibilityListNotFound,
    /// The organization restricts invites to an allowed list of email domains, and the list is empty
    /// or does not include the email address's domain.
    ///
    /// Status 400, code `email_domain_not_allowed`.
    EmailDomainNotAllowed,
    /// The organization has crossed the monthly API usage threshold of its API tier.
    ///
    /// Status 429, code `enforced_spend_limit_reached`.
    EnforcedSpendLimitReached,
    /// The environment is archived, so it cannot be updated.
    ///
    /// Status 400, code `environment_archived`.
    EnvironmentArchived,
    /// Anthropic has turned off creating environments for this organization. Existing environments still work.
    ///
    /// Status 403, code `environment_create_disabled`.
    EnvironmentCreateDisabled,
    /// `settings.environment_id` names no Environment within the organization's reach.
    ///
    /// Status 404, code `environment_not_found`.
    EnvironmentNotFound,
    /// Anthropic has turned off updating environments for this organization. Existing environments still
    /// work as they are.
    ///
    /// Status 403, code `environment_update_disabled`.
    EnvironmentUpdateDisabled,
    /// The external key changed while the request was validating it. Send the request again.
    ///
    /// Status 409, code `external_key_changed`.
    ExternalKeyChanged,
    /// The External Key can't be deleted or reconfigured while the organization's Workspace Policy lists
    /// it as an allowed key.
    ///
    /// Status 400, code `external_key_in_workspace_policy`.
    ExternalKeyInWorkspacePolicy,
    /// The organization has no active External Key with this ID. The message names the field.
    ///
    /// Status 400, code `external_key_not_found`.
    ExternalKeyNotFound,
    /// The External Key is held by a key management service that this endpoint does not take. The message
    /// names the field and the service it takes.
    ///
    /// Status 400, code `external_key_provider_mismatch`.
    ExternalKeyProviderMismatch,
    /// The External Key failed Anthropic's validation, so the request was refused. The message gives
    /// the reason, if there is one.
    ///
    /// Status 400, code `external_key_validation_failed`.
    ExternalKeyValidationFailed,
    /// Anthropic's validation of the External Key did not finish in time, so the request was refused.
    /// Wait a moment, then send the request again.
    ///
    /// Status 400, code `external_key_validation_timed_out`.
    ExternalKeyValidationTimedOut,
    /// The External Storage is `active` or `draining`, so this delete didn't erase it. The message says
    /// what to do next. On `draining` storage this delete may have started a removal that can't be undone:
    /// get the storage and read `status.removal_started`.
    ///
    /// Status 400, code `external_storage_in_use`.
    ExternalStorageInUse,
    /// The External Storage can't be deleted while an Enterprise Frontier Safeguards workspace policy
    /// lists it as allowed storage.
    ///
    /// Status 400, code `external_storage_in_workspace_policy`.
    ExternalStorageInWorkspacePolicy,
    /// External Storage isn't available for this Workspace, so only `internal` storage is accepted. The
    /// error's `message` says why.
    ///
    /// Status 400, code `external_storage_not_available`.
    ExternalStorageNotAvailable,
    /// The file's `expires_at` has passed, so its content is no longer available.
    ///
    /// Status 404, code `file_expired`.
    FileExpired,
    /// The file has `downloadable: false`. Only files generated by a tool, such as the code execution
    /// tool, can be downloaded.
    ///
    /// Status 400, code `file_not_downloadable`.
    FileNotDownloadable,
    /// Another organization has data controls turned on for this Google Cloud project, or turned them
    /// off recently. The message says how long to wait.
    ///
    /// Status 409, code `gcp_project_controlled_by_another_organization`.
    GcpProjectControlledByAnotherOrganization,
    /// The organization has not proved that it owns the Google Cloud project that holds the key or bucket.
    /// The message names the field.
    ///
    /// Status 400, code `gcp_project_not_verified`.
    GcpProjectNotVerified,
    /// Anthropic has not approved External Storage for the organization, for the Workspace or, for storage
    /// bound to a user profile, for that user profile. Contact your Anthropic account team.
    ///
    /// Status 400, code `grant_required`.
    GrantRequired,
    /// `expected_last_heartbeat` does not match the stored heartbeat, so another worker may hold the lease.
    ///
    /// Status 412, code `heartbeat_precondition_failed`.
    HeartbeatPreconditionFailed,
    /// Human review can't be set as requested on this Workspace, so the request changed nothing. The
    /// error's `message` says what to do instead.
    ///
    /// Status 400, code `human_review_not_available`.
    HumanReviewNotAvailable,
    /// The request would leave the Workspace with `inference_data_privacy.safeguards_storage` set to
    /// External Storage and `inference_data_privacy.human_review` enabled. Anthropic doesn't offer human
    /// review of data in a customer's own storage. Set `human_review` to `disabled`, or `safeguards_storage`
    /// to `internal`.
    ///
    /// Status 400, code `human_review_on_with_external_storage`.
    HumanReviewOnWithExternalStorage,
    /// The longest side of one or more images in the request exceeds the image size limit. Scale each
    /// image in `paths` so that neither side exceeds `max_side_length_pixels`, or remove it, then retry.
    ///
    /// Status 400, code `image_dimensions_too_large`.
    ImageDimensionsTooLarge,
    /// The request sets no `inference_geo`, and its workspace has no default inference geo that the request
    /// can use. Set `inference_geo` on the request, or set the workspace's default.
    ///
    /// Status 400, code `inference_geo_required`.
    InferenceGeoRequired,
    /// `config.type` differs from the environment's stored type, which cannot change after creation.
    ///
    /// Status 400, code `invalid_config_type_change`.
    InvalidConfigTypeChange,
    /// `metadata` has too many keys, a key or value that is too long, or a reserved key. The message
    /// names each problem.
    ///
    /// Status 400, code `invalid_metadata`.
    InvalidMetadata,
    /// On Claude Platform on AWS, the External Storage ID in the request is neither a bucket ARN nor
    /// an `estrg_` ID, or is the `estrg_` ID of AWS storage. Name AWS storage by its bucket ARN, `arn:<partition>:s3:::<bucket_name>`,
    /// which responses return as its `id`.
    ///
    /// Status 400, code `invalid_storage_arn`.
    InvalidStorageArn,
    /// A tag value is not a string of 1 to 256 characters with no leading or trailing whitespace, no
    /// `anthropic:` prefix in any letter case, and no control, line-break, invisible or blank-looking
    /// characters. A project's tags also take `null`, which removes a key's value.
    ///
    /// Status 400, code `invalid_tag_value`.
    InvalidTagValue,
    /// A pending invite already exists for the email address. The message names the invite.
    ///
    /// Status 400, code `invite_already_exists`.
    InviteAlreadyExists,
    /// Other changes to the organization were in progress, so nothing was saved. Repeat the request.
    ///
    /// Status 409, code `ip_allowlist_busy`.
    IpAllowlistBusy,
    /// The list cannot be empty while it is enforced. Add a range, or turn enforcement off first.
    ///
    /// Status 400, code `ip_allowlist_cannot_remove_last_range`.
    IpAllowlistCannotRemoveLastRange,
    /// Anthropic sets this organization's IP allowlist, so only Anthropic support can change it.
    ///
    /// Status 403, code `ip_allowlist_changes_disabled`.
    IpAllowlistChangesDisabled,
    /// Two elements of `ip_ranges` are the same network.
    ///
    /// Status 400, code `ip_allowlist_duplicate_range`.
    IpAllowlistDuplicateRange,
    /// A range the request adds is broader than the API accepts.
    ///
    /// Status 400, code `ip_allowlist_range_too_broad`.
    IpAllowlistRangeTooBroad,
    /// The request adds and removes more ranges than one request can. Make the change over several requests.
    ///
    /// Status 400, code `ip_allowlist_too_many_changes`.
    IpAllowlistTooManyChanges,
    /// The list would grow past the most ranges it can hold.
    ///
    /// Status 400, code `ip_allowlist_too_many_ranges`.
    IpAllowlistTooManyRanges,
    /// The list has changed since `ip_ranges_version` was read, so nothing was saved. Read the list again.
    ///
    /// Status 409, code `ip_allowlist_version_mismatch`.
    IpAllowlistVersionMismatch,
    /// The list is enforced, and the new list leaves out the address the request came from.
    ///
    /// Status 400, code `ip_allowlist_would_lock_out`.
    IpAllowlistWouldLockOut,
    /// The organization's IP allowlist is enforced, and the request came from an address outside it or
    /// from an unknown address.
    ///
    /// Status 403, code `ip_not_in_allowed_range`.
    IpNotInAllowedRange,
    /// After this request, the External Key and the Workspace would not have the same user profile.
    /// A key and its Workspace must have the same user profile, or both have none.
    ///
    /// Status 400, code `key_profile_mismatch`.
    KeyProfileMismatch,
    /// The organization must accept legal terms each time it enables a connector, which only a signed-in
    /// owner can do, so the connector cannot be enabled through this API. An owner who enables it in
    /// claude.ai approves the Connector Request.
    ///
    /// Status 400, code `legal_attestation_required`.
    LegalAttestationRequired,
    /// The organization can only send requests that are billed to a customer through Linked billing.
    /// This request doesn't bill a user profile, or it bills one that's linked to the organization itself.
    /// Set `billing_policy.bill_to` to `"user_profile"` and name the customer's user profile in the
    /// `anthropic-user-profile-id` header.
    ///
    /// Status 403, code `linked_billing_required`.
    LinkedBillingRequired,
    /// Anthropic cannot currently bill the organization linked to the request's user profile, for a
    /// reason that lies with that organization's own account. The response does not say what the reason is.
    ///
    /// Status 402, code `linked_organization_billing_unavailable`.
    LinkedOrganizationBillingUnavailable,
    /// The organization linked to the request's user profile has reached a spend limit that it set,
    /// or lacks credit for the request. The response does not say which applies.
    ///
    /// Status 402, code `linked_organization_spend_limit_reached`.
    LinkedOrganizationSpendLimitReached,
    /// The model does not accept the name of an MCP server that the request names, in `mcp_servers` or
    /// in an `mcp_tool_use` block. Rename the server everywhere the request names it, then retry.
    ///
    /// Status 400, code `mcp_server_name_invalid`.
    McpServerNameInvalid,
    /// One or more images or documents in the request could not be downloaded from their URLs, and trying
    /// again is not expected to help. Fix the URL of each block in `paths`, send its content another
    /// way, or remove it, then retry.
    ///
    /// Status 400, code `media_download_failed`.
    MediaDownloadFailed,
    /// The content of one or more images or documents in the request is corrupt, is not the kind of file
    /// that the block takes, or cannot be rendered. Replace or remove each block in `paths`, then retry.
    /// Token counting stops at the first PDF that fails, and then lists only that block.
    ///
    /// Status 400, code `media_processing_failed`.
    MediaProcessingFailed,
    /// The organization has reached its limit of active API keys.
    ///
    /// Status 400, code `org_api_key_limit_exceeded`.
    OrgApiKeyLimitExceeded,
    /// The organization has reached the member limit that Anthropic set for it. Pending invites count
    /// toward the limit.
    ///
    /// Status 400, code `org_member_limit_exceeded`.
    OrgMemberLimitExceeded,
    /// The credential is not a scoped API key that is bound at the organization level.
    ///
    /// Status 403, code `organization_level_scoped_api_key_required`.
    OrganizationLevelScopedApiKeyRequired,
    /// An admin of the organization has turned off MCP servers in the Console, so the request cannot
    /// use `mcp_servers`.
    ///
    /// Status 403, code `organization_mcp_servers_disabled`.
    OrganizationMcpServersDisabled,
    /// An admin of the organization has turned off URL sources in the Console, so the request cannot
    /// give an image or document by URL.
    ///
    /// Status 403, code `organization_media_urls_disabled`.
    OrganizationMediaUrlsDisabled,
    /// The feature isn't offered to this organization. The error's `message` names the kind of organization
    /// or, when it names none, says to contact your Anthropic account team.
    ///
    /// Status 400, code `organization_not_eligible`.
    OrganizationNotEligible,
    /// The beta that the endpoint requires is not enabled for the organization. The message names the
    /// beta value.
    ///
    /// Status 400, code `organization_not_enrolled_in_beta`.
    OrganizationNotEnrolledInBeta,
    /// Anthropic has disabled the organization for trust and safety reasons. An organization disabled
    /// for any other reason, such as billing, does not get this code. `appeal_url`, when present, is
    /// where the organization can appeal.
    ///
    /// Status 400, code `organization_on_hold`.
    OrganizationOnHold,
    /// The endpoint does not support the organization's type. Each endpoint's description says which
    /// organization types it supports.
    ///
    /// Status 400, code `organization_type_not_supported`.
    OrganizationTypeNotSupported,
    /// Anthropic has turned off URL image and document sources, the `web_fetch` tool and `mcp_servers`
    /// for the organization, so the request cannot use them.
    ///
    /// Status 400, code `organization_url_fetch_disabled`.
    OrganizationUrlFetchDisabled,
    /// The endpoint serves only organizations that belong to a parent organization, and this organization
    /// belongs to none.
    ///
    /// Status 400, code `parent_organization_required`.
    ParentOrganizationRequired,
    /// The update adds an entry, and the list would hold more distinct entries than the limit.
    ///
    /// Status 400, code `plugin_limit_exceeded`.
    PluginLimitExceeded,
    /// The marketplace already holds this name. `plugin_id` is the Plugin that holds it, and can be absent.
    ///
    /// Status 409, code `plugin_name_taken`.
    PluginNameTaken,
    /// The update adds a Plugin that is not available to the organization.
    ///
    /// Status 400, code `plugin_not_available`.
    PluginNotAvailable,
    /// The request can't use External Storage on this cloud provider. The error's message says why.
    ///
    /// Status 400, code `provider_not_allowed`.
    ProviderNotAllowed,
    /// The request would exceed a ramp limit, which caps how fast usage can grow. Retry after the time
    /// in the `retry-after` header.
    ///
    /// Status 429, code `ramp_limit_exceeded`.
    RampLimitExceeded,
    /// A role attached to an RBAC Group in the request grants owner access, so this API does not add
    /// members to that group (directly or through an invite), remove its members, or delete it. Make
    /// the change in the organization's admin settings in Claude.
    ///
    /// Status 400, code `rbac_group_grants_owner_access`.
    RbacGroupGrantsOwnerAccess,
    /// This RBAC Group has no Claude Code managed settings.
    ///
    /// Status 404, code `rbac_group_managed_settings_not_found`.
    RbacGroupManagedSettingsNotFound,
    /// The RBAC Group is not one of the organization's groups.
    ///
    /// Status 404, code `rbac_group_not_found`.
    RbacGroupNotFound,
    /// The RBAC Group order already has the most groups allowed. Delete another group's settings first.
    ///
    /// Status 400, code `rbac_group_order_limit_exceeded`.
    RbacGroupOrderLimitExceeded,
    /// The API could not finish checking whether an RBAC Group in the request grants owner access, so
    /// it made no change. Retrying the same request will not help. Make the change in the organization's
    /// admin settings in Claude.
    ///
    /// Status 400, code `rbac_group_owner_access_unconfirmed`.
    RbacGroupOwnerAccessUnconfirmed,
    /// No RBAC Role with this ID was found.
    ///
    /// Status 404, code `rbac_role_not_found`.
    RbacRoleNotFound,
    /// The request names a region code that the control does not take from this organization. The message
    /// names the field.
    ///
    /// Status 400, code `region_not_supported`.
    RegionNotSupported,
    /// The Plugin version was stored but is not yet usable in claude.ai. `plugin_id` and `plugin_version_id`
    /// identify what was stored.
    ///
    /// Status 503, code `registration_pending`.
    RegistrationPending,
    /// Remote sessions are not enabled for the organization.
    ///
    /// Status 403, code `remote_sessions_not_enabled`.
    RemoteSessionsNotEnabled,
    /// The requested page of the report has more usage than one page can hold. Send a lower `limit`
    /// and page through the rest.
    ///
    /// Status 400, code `report_page_too_large`.
    ReportPageTooLarge,
    /// The update adds an entry, and the request or the Bundle would hold more than the limit.
    ///
    /// Status 400, code `repository_limit_exceeded`.
    RepositoryLimitExceeded,
    /// An added entry names nothing available to the organization.
    ///
    /// Status 400, code `repository_not_available`.
    RepositoryNotAvailable,
    /// An added entry of `repositories` would raise read-only access that the Bundle grants, and the
    /// request leaves `read_only_repositories` out.
    ///
    /// Status 400, code `repository_read_only`.
    RepositoryReadOnly,
    /// An added entry is a former name of a repository that is available to the organization.
    ///
    /// Status 400, code `repository_renamed`.
    RepositoryRenamed,
    /// An added entry of `read_only_repositories` names a repository that the Bundle grants write access
    /// to, and the request leaves `repositories` out.
    ///
    /// Status 400, code `repository_writable`.
    RepositoryWritable,
    /// The request body is not valid for its `Content-Encoding`.
    ///
    /// Status 400, code `request_body_encoding_invalid`.
    RequestBodyEncodingInvalid,
    /// The request's `Content-Encoding` is not supported.
    ///
    /// Status 400, code `request_body_encoding_unsupported`.
    RequestBodyEncodingUnsupported,
    /// The request body did not finish arriving in time, so nothing was done. Send a smaller body, or
    /// send it over a faster connection.
    ///
    /// Status 400, code `request_body_timeout`.
    RequestBodyTimeout,
    /// The compressed request body exceeds the request size limit once decoded.
    ///
    /// Status 413, code `request_body_too_large_after_decoding`.
    RequestBodyTooLargeAfterDecoding,
    /// The request body holds more JSON values than the limit. Each string, number, boolean, null, array
    /// and object counts, at any depth; object keys do not. Send a request with fewer values.
    ///
    /// Status 400, code `request_json_values_limit_exceeded`.
    RequestJsonValuesLimitExceeded,
    /// The request differs from the paused request in a field that it must keep, or the blocks you appended
    /// are not the complete blocks returned before the pause. The message names the first field that
    /// differs. Send the same value, or the complete blocks.
    ///
    /// Status 400, code `resumption_request_changed`.
    ResumptionRequestChanged,
    /// The server cannot check `resumption.token`, for a temporary reason. The token stays usable. Send
    /// the same request again.
    ///
    /// Status 529, code `resumption_token_check_unavailable`.
    ResumptionTokenCheckUnavailable,
    /// `resumption.token` is malformed or was not issued by Anthropic. Send the token from the paused
    /// response, unchanged.
    ///
    /// Status 400, code `resumption_token_invalid`.
    ResumptionTokenInvalid,
    /// With `resumption` enabled, only a token can continue this response. Send the token from the paused
    /// response. If it has no token, start a new turn or disable `resumption`.
    ///
    /// Status 400, code `resumption_token_required`.
    ResumptionTokenRequired,
    /// The request could not continue from `resumption.token`. To start a new turn, remove the token
    /// and the blocks you appended, or on a Thread, create a new Thread.
    ///
    /// Status 400, code `resumption_token_unusable`.
    ResumptionTokenUnusable,
    /// The request came from a Claude sandbox with restricted network access, which is not allowed to
    /// make this request. Send it from outside the sandbox, or from a sandbox with unrestricted network access.
    ///
    /// Status 403, code `sandbox_egress_restricted`.
    SandboxEgressRestricted,
    /// The version in `plugin_version_id` did not pass its content scan, so it cannot be served.
    ///
    /// Status 400, code `scan_failed`.
    ScanFailed,
    /// The content scan of the version in `plugin_version_id` is still running. Retry once the scan finishes.
    ///
    /// Status 409, code `scan_pending`.
    ScanPending,
    /// The request's JSON schemas can't be compiled now, usually because the organization reached its
    /// schema compilation limit. Retry after the time in the `retry-after` header.
    ///
    /// Status 429, code `schema_compilation_rate_limit_exceeded`.
    SchemaCompilationRateLimitExceeded,
    /// The organization has reached its limit of settings documents, counting unused ones. An owner
    /// can remove unused documents in claude.ai. Deleting a group's settings or clearing the default
    /// settings also frees a document, if nothing else uses it. None of these works once the organization
    /// has also reached its settings history limit.
    ///
    /// Status 400, code `settings_document_limit_exceeded`.
    SettingsDocumentLimitExceeded,
    /// The organization has reached its settings history limit, a cap on stored versions of its settings
    /// documents. Nothing in the API or claude.ai lowers the count, so contact support. Creating or deleting
    /// group settings, creating or clearing the default settings, and reordering are refused. Changing
    /// the mode still works, unless it would copy the organization settings into a new default.
    ///
    /// Status 400, code `settings_history_limit_exceeded`.
    SettingsHistoryLimitExceeded,
    /// One of the Plugin's skills has the name of an organization skill that this API does not list.
    /// `skill_name` is that name.
    ///
    /// Status 409, code `skill_name_taken`.
    SkillNameTaken,
    /// A custom skill the request names is stored under an encryption key state the workspace cannot
    /// currently decrypt.
    ///
    /// Status 409, code `skill_read_blocked_undecryptable`.
    SkillReadBlockedUndecryptable,
    /// `settings.environment_id` names no Environment within the organization's reach, and the request
    /// had set the channel up by then. The channel stays set up with every setting unset.
    ///
    /// Status 404, code `slack_channel_set_up_environment_not_found`.
    SlackChannelSetUpEnvironmentNotFound,
    /// The request set the channel up, and something else then changed the channel or removed it. Nothing
    /// of `settings` was stored.
    ///
    /// Status 409, code `slack_channel_set_up_settings_conflict`.
    SlackChannelSetUpSettingsConflict,
    /// The request set the channel up, and `settings` was then refused. The channel stays set up with
    /// every setting unset.
    ///
    /// Status 400, code `slack_channel_set_up_settings_refused`.
    SlackChannelSetUpSettingsRefused,
    /// The organization cannot retrieve, set or delete spend limits with an Admin API credential.
    ///
    /// Status 403, code `spend_limits_admin_api_writes_not_enabled`.
    SpendLimitsAdminApiWritesNotEnabled,
    /// The organization already has External Storage for this bucket that it has not deleted. List the
    /// organization's External Storage to find it.
    ///
    /// Status 409, code `storage_already_registered`.
    StorageAlreadyRegistered,
    /// The Workspace has reached its limit of 100 different External Storage resources attached over
    /// its lifetime. Detached storage counts toward the limit until it is deleted.
    ///
    /// Status 400, code `storage_attach_limit_reached`.
    StorageAttachLimitReached,
    /// The Workspace was archived, but External Storage was attached to it during the archive and is
    /// still attached. To detach it, archive the Workspace again as a caller with the `data-controls:external-storage:attach` permission.
    ///
    /// Status 409, code `storage_attached_during_archive`.
    StorageAttachedDuringArchive,
    /// Anthropic has no room for this External Storage at the moment. Contact your Anthropic account team.
    ///
    /// Status 400, code `storage_capacity_reached`.
    StorageCapacityReached,
    /// Another request changed this storage setting while this one was running, so this request left
    /// it as it is. Read the Workspace and send the request again if you still want the change.
    ///
    /// Status 409, code `storage_changed_concurrently`.
    StorageChangedConcurrently,
    /// The bucket is already in use, or was in use recently. Name a different bucket.
    ///
    /// Status 409, code `storage_in_use`.
    StorageInUse,
    /// Anthropic has not approved keeping data in a customer-owned storage bucket for the organization,
    /// project or user profile this request applies to, or has paused or withdrawn its approval. If
    /// you did not expect this, contact Anthropic.
    ///
    /// Status 400, code `storage_not_approved`.
    StorageNotApproved,
    /// This External Storage can't be attached to the setting named in `field`. The error's `message`
    /// says why.
    ///
    /// Status 400, code `storage_not_attachable`.
    StorageNotAttachable,
    /// This workspace's storage isn't ready. Try again in a minute. If it still isn't ready after 10
    /// minutes, check its status under Storage destinations in the Claude Console, then contact your
    /// Anthropic account team.
    ///
    /// Status 503, code `storage_not_ready`.
    StorageNotReady,
    /// The Workspace's storage and its user profile don't match: the Workspace and its storage must have
    /// the same user profile, or both have none.
    ///
    /// Status 400, code `storage_profile_mismatch`.
    StorageProfileMismatch,
    /// This storage is bound to a different user profile from storage the Workspace has attached, or
    /// from active or draining storage it once had for safeguards data. Detaching storage the Workspace
    /// uses only for transcripts clears this. Detaching safeguards storage doesn't, so use a new Workspace instead.
    ///
    /// Status 400, code `storage_profile_still_required`.
    StorageProfileStillRequired,
    /// The organization's file storage quota is exhausted. Delete files to free up space, then retry
    /// the upload.
    ///
    /// Status 400, code `storage_quota_exceeded`.
    StorageQuotaExceeded,
    /// The External Storage failed verification, so the request changed nothing. `failed_checks` lists
    /// what to fix.
    ///
    /// Status 400, code `storage_verification_failed`.
    StorageVerificationFailed,
    /// The tag key is archived. Values cannot be added to it, and a project's value for it can only be
    /// removed or sent back unchanged.
    ///
    /// Status 400, code `tag_key_archived`.
    TagKeyArchived,
    /// The tag key accepts any value, so this API does not list its values or add values to it. An owner
    /// can switch it to a list in claude.ai's settings.
    ///
    /// Status 400, code `tag_key_not_list`.
    TagKeyNotList,
    /// The tag key accepts any value except the archived values on its list, and this is one of them,
    /// so only a project that already has it can keep it. Use another value.
    ///
    /// Status 400, code `tag_value_archived`.
    TagValueArchived,
    /// The tag key accepts only its active listed values, or the value the project already has. Add the
    /// value to the list first; an archived value must be made active again in claude.ai's settings.
    ///
    /// Status 400, code `tag_value_not_on_list`.
    TagValueNotOnList,
    /// The response that `previous_message_id` names has already been continued, and each response can
    /// be continued only once. Continue from the Thread's most recent response `id`.
    ///
    /// Status 400, code `thread_already_continued`.
    ThreadAlreadyContinued,
    /// Another request is still continuing from the same `previous_message_id`. Wait for it to complete
    /// and continue from its response `id`, or replay the full conversation with `thread: {"type": "create"}`.
    ///
    /// Status 400, code `thread_continue_in_flight`.
    ThreadContinueInFlight,
    /// A field that must stay the same across a Thread's turns differs from the value stored with the
    /// Thread; the message names each such field. Send the stored values, or replay the full conversation
    /// with `thread: {"type": "create"}` to change them.
    ///
    /// Status 400, code `thread_fingerprint_mismatch`.
    ThreadFingerprintMismatch,
    /// No usable Thread state was found for `previous_message_id`. Replay the full conversation with
    /// `thread: {"type": "create"}` to start a new Thread.
    ///
    /// Status 404, code `thread_not_found`.
    ThreadNotFound,
    /// The request combines `thread` with a request field or an organization setting that Threads do
    /// not support; `unsupported`, when present, names it. Send the full conversation without `thread`,
    /// or change that field.
    ///
    /// Status 400, code `thread_unsupported_request`.
    ThreadUnsupportedRequest,
    /// There are more connector requests than this endpoint can read in one call, and retrying will
    /// not help. The message says which filter, if any, narrows the call.
    ///
    /// Status 400, code `too_many_connector_requests`.
    TooManyConnectorRequests,
    /// The organization has more connectors than this endpoint can list or, with the `enabled` filter,
    /// more connector tool restrictions than it can filter by, and retrying will not help. The message
    /// says whether listing without `enabled` will.
    ///
    /// Status 400, code `too_many_connectors`.
    TooManyConnectors,
    /// The tag key already has the maximum number of active values on its list. Archive values in claude.ai's
    /// settings first.
    ///
    /// Status 400, code `too_many_listed_tag_values`.
    TooManyListedTagValues,
    /// A day in the report has usage in more groups than the report can return. The error message names
    /// the endpoint to use instead.
    ///
    /// Status 400, code `too_many_report_groups`.
    TooManyReportGroups,
    /// The tag key accepts any value and has reached its limit of different values that are not on its
    /// list. Use a value it has had before, use another tag key, or have an owner switch it to a list
    /// in claude.ai's settings and add the value to the list.
    ///
    /// Status 400, code `too_many_unlisted_tag_values`.
    TooManyUnlistedTagValues,
    /// A tool made available in `messages` takes a name that an available tool of another kind, or of
    /// another MCP server, already holds.
    ///
    /// Status 400, code `tool_name_conflict`.
    ToolNameConflict,
    /// A tool change or MCP tool listing references a tool or MCP server that is not defined at that
    /// position in the conversation.
    ///
    /// Status 400, code `tool_reference_unresolved`.
    ToolReferenceUnresolved,
    /// The request would leave the Workspace with `inference_data_privacy.human_review` disabled and
    /// `inference_data_privacy.transcripts_storage` not set to External Storage. With human review disabled,
    /// the organization reviews its own flagged requests, and for this Workspace it can receive them
    /// only in that storage.
    ///
    /// Status 400, code `transcripts_storage_required`.
    TranscriptsStorageRequired,
    /// A key in `tags` does not exactly match the name of one of the organization's tag keys (case-sensitive).
    ///
    /// Status 400, code `unknown_tag_key`.
    UnknownTagKey,
    /// The request's `Content-Type` header names a charset other than UTF-8, ISO-8859-1 or US-ASCII.
    /// Send the request with no charset, or with one of these.
    ///
    /// Status 400, code `unsupported_charset`.
    UnsupportedCharset,
    /// `provider_config.region` is not a region where External Storage is available.
    ///
    /// Status 400, code `unsupported_region`.
    UnsupportedRegion,
    /// The customer that the request's user profile represents has not authorized the caller to bill
    /// them, or the authorization that the request's credential uses has ended. The response does not
    /// say which applies.
    ///
    /// Status 403, code `user_profile_billing_not_authorized`.
    UserProfileBillingNotAuthorized,
    /// An earlier delete of a user profile removed it from the Workspace, and a user profile can't be
    /// attached to that Workspace again. Create a new Workspace for the user profile.
    ///
    /// Status 400, code `user_profile_cleared`.
    UserProfileCleared,
    /// The request's user profile cannot be billed. The response gives no more specific error code and
    /// does not say what the reason is.
    ///
    /// Status 403, code `user_profile_not_billable`.
    UserProfileNotBillable,
    /// The request depends on a user profile that does not exist in the organization or is no longer
    /// active. The request either names this user profile by ID, or names a resource, such as an External
    /// Key, that is bound to it.
    ///
    /// Status 400, code `user_profile_not_found`.
    UserProfileNotFound,
    /// The request sets `billing_policy.bill_to` to `"user_profile"` but names no user profile. Name
    /// the profile to bill in the `anthropic-user-profile-id` header.
    ///
    /// Status 400, code `user_profile_required`.
    UserProfileRequired,
    /// The workspace has reached its limit of active API keys.
    ///
    /// Status 400, code `workspace_api_key_limit_exceeded`.
    WorkspaceApiKeyLimitExceeded,
    /// Another request changed the Workspace, so this request left the setting named in `field` as it
    /// is. The error's `message` says which of this request's other changes are in place. Read the Workspace
    /// and send the request again if you still want the change.
    ///
    /// Status 409, code `workspace_changed_concurrently`.
    WorkspaceChangedConcurrently,
    /// The Workspace was created, but some of what the request asked for did not take effect, or may
    /// not have. Don't send the create again. The error's `message` says what to do with the Workspace
    /// at `workspace_id`.
    ///
    /// Status 503, code `workspace_created_incomplete`.
    WorkspaceCreatedIncomplete,
    /// The request's Workspace has Human Review turned off, and this operation is not available there.
    /// Use a Workspace with Human Review on.
    ///
    /// Status 400, code `workspace_human_review_disabled`.
    WorkspaceHumanReviewDisabled,
    /// The workspace has reached the member limit that Anthropic set for it.
    ///
    /// Status 400, code `workspace_member_limit_exceeded`.
    WorkspaceMemberLimitExceeded,
    /// The request breaks the organization's Workspace Policy. The message says which rule it broke;
    /// an organization admin can see and change the policy in the Console.
    ///
    /// Status 400, code `workspace_policy_violation`.
    WorkspacePolicyViolation,
    /// A code that is newer than this version of the SDK. In a `match`, use `_` instead of
    /// `Unknown`, because a later version may add a variant for the code.
    Unknown(UnknownValue),
}

impl ErrorCode {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::AlreadyMember => "already_member",
            Self::ApiKeyRequesterUnconfirmed => "api_key_requester_unconfirmed",
            Self::ApiKeyScopeMissing => "api_key_scope_missing",
            Self::ApprovalRequired => "approval_required",
            Self::AuthorizationCheckUnavailable => "authorization_check_unavailable",
            Self::AvailableToolsLimitExceeded => "available_tools_limit_exceeded",
            Self::BaaConfirmationRequired => "baa_confirmation_required",
            Self::BlockNotRecorded => "block_not_recorded",
            Self::BlockNotRemoved => "block_not_removed",
            Self::BundleAttachmentNotSupported => "bundle_attachment_not_supported",
            Self::BundleLimitExceeded => "bundle_limit_exceeded",
            Self::BundleOnCall => "bundle_on_call",
            Self::CannotInviteEmailsWithUnverifiedDomains => {
                "cannot_invite_emails_with_unverified_domains"
            }
            Self::CannotRemoveLastMember => "cannot_remove_last_member",
            Self::CannotSignOutManagedMember => "cannot_sign_out_managed_member",
            Self::CannotSignOutMembershipAdmin => "cannot_sign_out_membership_admin",
            Self::CannotSignOutOwner => "cannot_sign_out_owner",
            Self::CannotSignOutPrimaryOwner => "cannot_sign_out_primary_owner",
            Self::CannotSignOutPrivilegedMember => "cannot_sign_out_privileged_member",
            Self::CannotSignOutSelf => "cannot_sign_out_self",
            Self::ChangeOutcomeUnknown => "change_outcome_unknown",
            Self::ClaudeCodeKeyCreatorNotMember => "claude_code_key_creator_not_member",
            Self::ClaudeCodeVersionTooOld => "claude_code_version_too_old",
            Self::ClaudeTagCredentialsNotEnabled => "claude_tag_credentials_not_enabled",
            Self::ClaudeTagWritesNotEnabled => "claude_tag_writes_not_enabled",
            Self::CmekContextUnavailable => "cmek_context_unavailable",
            Self::CmekFeatureUnsupported => "cmek_feature_unsupported",
            Self::CmekKeyDisabled => "cmek_key_disabled",
            Self::CmekKeyNetworkBlocked => "cmek_key_network_blocked",
            Self::CmekKeyUnreachable => "cmek_key_unreachable",
            Self::CmekNotApproved => "cmek_not_approved",
            Self::CmekNotRuledOut => "cmek_not_ruled_out",
            Self::CmekOperationUnsupported => "cmek_operation_unsupported",
            Self::CompactionBlockAmbiguous => "compaction_block_ambiguous",
            Self::CompactionBlockMisplaced => "compaction_block_misplaced",
            Self::CompactionContentMismatch => "compaction_content_mismatch",
            Self::CompactionIncompleteTurn => "compaction_incomplete_turn",
            Self::CompactionNothingToSummarize => "compaction_nothing_to_summarize",
            Self::CompactionSignatureInvalid => "compaction_signature_invalid",
            Self::CompactionTooManyToolReferences => "compaction_too_many_tool_references",
            Self::CompactionToolChangesMismatch => "compaction_tool_changes_mismatch",
            Self::CompactionUnavailable => "compaction_unavailable",
            Self::ComplianceApiInUse => "compliance_api_in_use",
            Self::ComplianceConfigurationRestricted => "compliance_configuration_restricted",
            Self::ConcurrentMembershipChange => "concurrent_membership_change",
            Self::ConnectorPreviouslyRemoved => "connector_previously_removed",
            Self::ConnectorRequestApproved => "connector_request_approved",
            Self::ConnectorRequestDenied => "connector_request_denied",
            Self::ConnectorRequiresSetup => "connector_requires_setup",
            Self::ConnectorUnavailable => "connector_unavailable",
            Self::ContractSpendLimitReached => "contract_spend_limit_reached",
            Self::CredentialAlreadyExists => "credential_already_exists",
            Self::CredentialAuthRequired => "credential_auth_required",
            Self::CredentialHostInUse => "credential_host_in_use",
            Self::CredentialHostNotAllowed => "credential_host_not_allowed",
            Self::CredentialHostRestricted => "credential_host_restricted",
            Self::CredentialLimitExceeded => "credential_limit_exceeded",
            Self::CredentialReadOnly => "credential_read_only",
            Self::DocumentTextLimitExceeded => "document_text_limit_exceeded",
            Self::DomainAlreadyExists => "domain_already_exists",
            Self::DomainLimitExceeded => "domain_limit_exceeded",
            Self::DomainReadOnly => "domain_read_only",
            Self::EligibilityListFileRetired => "eligibility_list_file_retired",
            Self::EligibilityListNotFound => "eligibility_list_not_found",
            Self::EmailDomainNotAllowed => "email_domain_not_allowed",
            Self::EnforcedSpendLimitReached => "enforced_spend_limit_reached",
            Self::EnvironmentArchived => "environment_archived",
            Self::EnvironmentCreateDisabled => "environment_create_disabled",
            Self::EnvironmentNotFound => "environment_not_found",
            Self::EnvironmentUpdateDisabled => "environment_update_disabled",
            Self::ExternalKeyChanged => "external_key_changed",
            Self::ExternalKeyInWorkspacePolicy => "external_key_in_workspace_policy",
            Self::ExternalKeyNotFound => "external_key_not_found",
            Self::ExternalKeyProviderMismatch => "external_key_provider_mismatch",
            Self::ExternalKeyValidationFailed => "external_key_validation_failed",
            Self::ExternalKeyValidationTimedOut => "external_key_validation_timed_out",
            Self::ExternalStorageInUse => "external_storage_in_use",
            Self::ExternalStorageInWorkspacePolicy => "external_storage_in_workspace_policy",
            Self::ExternalStorageNotAvailable => "external_storage_not_available",
            Self::FileExpired => "file_expired",
            Self::FileNotDownloadable => "file_not_downloadable",
            Self::GcpProjectControlledByAnotherOrganization => {
                "gcp_project_controlled_by_another_organization"
            }
            Self::GcpProjectNotVerified => "gcp_project_not_verified",
            Self::GrantRequired => "grant_required",
            Self::HeartbeatPreconditionFailed => "heartbeat_precondition_failed",
            Self::HumanReviewNotAvailable => "human_review_not_available",
            Self::HumanReviewOnWithExternalStorage => "human_review_on_with_external_storage",
            Self::ImageDimensionsTooLarge => "image_dimensions_too_large",
            Self::InferenceGeoRequired => "inference_geo_required",
            Self::InvalidConfigTypeChange => "invalid_config_type_change",
            Self::InvalidMetadata => "invalid_metadata",
            Self::InvalidStorageArn => "invalid_storage_arn",
            Self::InvalidTagValue => "invalid_tag_value",
            Self::InviteAlreadyExists => "invite_already_exists",
            Self::IpAllowlistBusy => "ip_allowlist_busy",
            Self::IpAllowlistCannotRemoveLastRange => "ip_allowlist_cannot_remove_last_range",
            Self::IpAllowlistChangesDisabled => "ip_allowlist_changes_disabled",
            Self::IpAllowlistDuplicateRange => "ip_allowlist_duplicate_range",
            Self::IpAllowlistRangeTooBroad => "ip_allowlist_range_too_broad",
            Self::IpAllowlistTooManyChanges => "ip_allowlist_too_many_changes",
            Self::IpAllowlistTooManyRanges => "ip_allowlist_too_many_ranges",
            Self::IpAllowlistVersionMismatch => "ip_allowlist_version_mismatch",
            Self::IpAllowlistWouldLockOut => "ip_allowlist_would_lock_out",
            Self::IpNotInAllowedRange => "ip_not_in_allowed_range",
            Self::KeyProfileMismatch => "key_profile_mismatch",
            Self::LegalAttestationRequired => "legal_attestation_required",
            Self::LinkedBillingRequired => "linked_billing_required",
            Self::LinkedOrganizationBillingUnavailable => "linked_organization_billing_unavailable",
            Self::LinkedOrganizationSpendLimitReached => "linked_organization_spend_limit_reached",
            Self::McpServerNameInvalid => "mcp_server_name_invalid",
            Self::MediaDownloadFailed => "media_download_failed",
            Self::MediaProcessingFailed => "media_processing_failed",
            Self::OrgApiKeyLimitExceeded => "org_api_key_limit_exceeded",
            Self::OrgMemberLimitExceeded => "org_member_limit_exceeded",
            Self::OrganizationLevelScopedApiKeyRequired => {
                "organization_level_scoped_api_key_required"
            }
            Self::OrganizationMcpServersDisabled => "organization_mcp_servers_disabled",
            Self::OrganizationMediaUrlsDisabled => "organization_media_urls_disabled",
            Self::OrganizationNotEligible => "organization_not_eligible",
            Self::OrganizationNotEnrolledInBeta => "organization_not_enrolled_in_beta",
            Self::OrganizationOnHold => "organization_on_hold",
            Self::OrganizationTypeNotSupported => "organization_type_not_supported",
            Self::OrganizationUrlFetchDisabled => "organization_url_fetch_disabled",
            Self::ParentOrganizationRequired => "parent_organization_required",
            Self::PluginLimitExceeded => "plugin_limit_exceeded",
            Self::PluginNameTaken => "plugin_name_taken",
            Self::PluginNotAvailable => "plugin_not_available",
            Self::ProviderNotAllowed => "provider_not_allowed",
            Self::RampLimitExceeded => "ramp_limit_exceeded",
            Self::RbacGroupGrantsOwnerAccess => "rbac_group_grants_owner_access",
            Self::RbacGroupManagedSettingsNotFound => "rbac_group_managed_settings_not_found",
            Self::RbacGroupNotFound => "rbac_group_not_found",
            Self::RbacGroupOrderLimitExceeded => "rbac_group_order_limit_exceeded",
            Self::RbacGroupOwnerAccessUnconfirmed => "rbac_group_owner_access_unconfirmed",
            Self::RbacRoleNotFound => "rbac_role_not_found",
            Self::RegionNotSupported => "region_not_supported",
            Self::RegistrationPending => "registration_pending",
            Self::RemoteSessionsNotEnabled => "remote_sessions_not_enabled",
            Self::ReportPageTooLarge => "report_page_too_large",
            Self::RepositoryLimitExceeded => "repository_limit_exceeded",
            Self::RepositoryNotAvailable => "repository_not_available",
            Self::RepositoryReadOnly => "repository_read_only",
            Self::RepositoryRenamed => "repository_renamed",
            Self::RepositoryWritable => "repository_writable",
            Self::RequestBodyEncodingInvalid => "request_body_encoding_invalid",
            Self::RequestBodyEncodingUnsupported => "request_body_encoding_unsupported",
            Self::RequestBodyTimeout => "request_body_timeout",
            Self::RequestBodyTooLargeAfterDecoding => "request_body_too_large_after_decoding",
            Self::RequestJsonValuesLimitExceeded => "request_json_values_limit_exceeded",
            Self::ResumptionRequestChanged => "resumption_request_changed",
            Self::ResumptionTokenCheckUnavailable => "resumption_token_check_unavailable",
            Self::ResumptionTokenInvalid => "resumption_token_invalid",
            Self::ResumptionTokenRequired => "resumption_token_required",
            Self::ResumptionTokenUnusable => "resumption_token_unusable",
            Self::SandboxEgressRestricted => "sandbox_egress_restricted",
            Self::ScanFailed => "scan_failed",
            Self::ScanPending => "scan_pending",
            Self::SchemaCompilationRateLimitExceeded => "schema_compilation_rate_limit_exceeded",
            Self::SettingsDocumentLimitExceeded => "settings_document_limit_exceeded",
            Self::SettingsHistoryLimitExceeded => "settings_history_limit_exceeded",
            Self::SkillNameTaken => "skill_name_taken",
            Self::SkillReadBlockedUndecryptable => "skill_read_blocked_undecryptable",
            Self::SlackChannelSetUpEnvironmentNotFound => {
                "slack_channel_set_up_environment_not_found"
            }
            Self::SlackChannelSetUpSettingsConflict => "slack_channel_set_up_settings_conflict",
            Self::SlackChannelSetUpSettingsRefused => "slack_channel_set_up_settings_refused",
            Self::SpendLimitsAdminApiWritesNotEnabled => {
                "spend_limits_admin_api_writes_not_enabled"
            }
            Self::StorageAlreadyRegistered => "storage_already_registered",
            Self::StorageAttachLimitReached => "storage_attach_limit_reached",
            Self::StorageAttachedDuringArchive => "storage_attached_during_archive",
            Self::StorageCapacityReached => "storage_capacity_reached",
            Self::StorageChangedConcurrently => "storage_changed_concurrently",
            Self::StorageInUse => "storage_in_use",
            Self::StorageNotApproved => "storage_not_approved",
            Self::StorageNotAttachable => "storage_not_attachable",
            Self::StorageNotReady => "storage_not_ready",
            Self::StorageProfileMismatch => "storage_profile_mismatch",
            Self::StorageProfileStillRequired => "storage_profile_still_required",
            Self::StorageQuotaExceeded => "storage_quota_exceeded",
            Self::StorageVerificationFailed => "storage_verification_failed",
            Self::TagKeyArchived => "tag_key_archived",
            Self::TagKeyNotList => "tag_key_not_list",
            Self::TagValueArchived => "tag_value_archived",
            Self::TagValueNotOnList => "tag_value_not_on_list",
            Self::ThreadAlreadyContinued => "thread_already_continued",
            Self::ThreadContinueInFlight => "thread_continue_in_flight",
            Self::ThreadFingerprintMismatch => "thread_fingerprint_mismatch",
            Self::ThreadNotFound => "thread_not_found",
            Self::ThreadUnsupportedRequest => "thread_unsupported_request",
            Self::TooManyConnectorRequests => "too_many_connector_requests",
            Self::TooManyConnectors => "too_many_connectors",
            Self::TooManyListedTagValues => "too_many_listed_tag_values",
            Self::TooManyReportGroups => "too_many_report_groups",
            Self::TooManyUnlistedTagValues => "too_many_unlisted_tag_values",
            Self::ToolNameConflict => "tool_name_conflict",
            Self::ToolReferenceUnresolved => "tool_reference_unresolved",
            Self::TranscriptsStorageRequired => "transcripts_storage_required",
            Self::UnknownTagKey => "unknown_tag_key",
            Self::UnsupportedCharset => "unsupported_charset",
            Self::UnsupportedRegion => "unsupported_region",
            Self::UserProfileBillingNotAuthorized => "user_profile_billing_not_authorized",
            Self::UserProfileCleared => "user_profile_cleared",
            Self::UserProfileNotBillable => "user_profile_not_billable",
            Self::UserProfileNotFound => "user_profile_not_found",
            Self::UserProfileRequired => "user_profile_required",
            Self::WorkspaceApiKeyLimitExceeded => "workspace_api_key_limit_exceeded",
            Self::WorkspaceChangedConcurrently => "workspace_changed_concurrently",
            Self::WorkspaceCreatedIncomplete => "workspace_created_incomplete",
            Self::WorkspaceHumanReviewDisabled => "workspace_human_review_disabled",
            Self::WorkspaceMemberLimitExceeded => "workspace_member_limit_exceeded",
            Self::WorkspacePolicyViolation => "workspace_policy_violation",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "already_member",
            "api_key_requester_unconfirmed",
            "api_key_scope_missing",
            "approval_required",
            "authorization_check_unavailable",
            "available_tools_limit_exceeded",
            "baa_confirmation_required",
            "block_not_recorded",
            "block_not_removed",
            "bundle_attachment_not_supported",
            "bundle_limit_exceeded",
            "bundle_on_call",
            "cannot_invite_emails_with_unverified_domains",
            "cannot_remove_last_member",
            "cannot_sign_out_managed_member",
            "cannot_sign_out_membership_admin",
            "cannot_sign_out_owner",
            "cannot_sign_out_primary_owner",
            "cannot_sign_out_privileged_member",
            "cannot_sign_out_self",
            "change_outcome_unknown",
            "claude_code_key_creator_not_member",
            "claude_code_version_too_old",
            "claude_tag_credentials_not_enabled",
            "claude_tag_writes_not_enabled",
            "cmek_context_unavailable",
            "cmek_feature_unsupported",
            "cmek_key_disabled",
            "cmek_key_network_blocked",
            "cmek_key_unreachable",
            "cmek_not_approved",
            "cmek_not_ruled_out",
            "cmek_operation_unsupported",
            "compaction_block_ambiguous",
            "compaction_block_misplaced",
            "compaction_content_mismatch",
            "compaction_incomplete_turn",
            "compaction_nothing_to_summarize",
            "compaction_signature_invalid",
            "compaction_too_many_tool_references",
            "compaction_tool_changes_mismatch",
            "compaction_unavailable",
            "compliance_api_in_use",
            "compliance_configuration_restricted",
            "concurrent_membership_change",
            "connector_previously_removed",
            "connector_request_approved",
            "connector_request_denied",
            "connector_requires_setup",
            "connector_unavailable",
            "contract_spend_limit_reached",
            "credential_already_exists",
            "credential_auth_required",
            "credential_host_in_use",
            "credential_host_not_allowed",
            "credential_host_restricted",
            "credential_limit_exceeded",
            "credential_read_only",
            "document_text_limit_exceeded",
            "domain_already_exists",
            "domain_limit_exceeded",
            "domain_read_only",
            "eligibility_list_file_retired",
            "eligibility_list_not_found",
            "email_domain_not_allowed",
            "enforced_spend_limit_reached",
            "environment_archived",
            "environment_create_disabled",
            "environment_not_found",
            "environment_update_disabled",
            "external_key_changed",
            "external_key_in_workspace_policy",
            "external_key_not_found",
            "external_key_provider_mismatch",
            "external_key_validation_failed",
            "external_key_validation_timed_out",
            "external_storage_in_use",
            "external_storage_in_workspace_policy",
            "external_storage_not_available",
            "file_expired",
            "file_not_downloadable",
            "gcp_project_controlled_by_another_organization",
            "gcp_project_not_verified",
            "grant_required",
            "heartbeat_precondition_failed",
            "human_review_not_available",
            "human_review_on_with_external_storage",
            "image_dimensions_too_large",
            "inference_geo_required",
            "invalid_config_type_change",
            "invalid_metadata",
            "invalid_storage_arn",
            "invalid_tag_value",
            "invite_already_exists",
            "ip_allowlist_busy",
            "ip_allowlist_cannot_remove_last_range",
            "ip_allowlist_changes_disabled",
            "ip_allowlist_duplicate_range",
            "ip_allowlist_range_too_broad",
            "ip_allowlist_too_many_changes",
            "ip_allowlist_too_many_ranges",
            "ip_allowlist_version_mismatch",
            "ip_allowlist_would_lock_out",
            "ip_not_in_allowed_range",
            "key_profile_mismatch",
            "legal_attestation_required",
            "linked_billing_required",
            "linked_organization_billing_unavailable",
            "linked_organization_spend_limit_reached",
            "mcp_server_name_invalid",
            "media_download_failed",
            "media_processing_failed",
            "org_api_key_limit_exceeded",
            "org_member_limit_exceeded",
            "organization_level_scoped_api_key_required",
            "organization_mcp_servers_disabled",
            "organization_media_urls_disabled",
            "organization_not_eligible",
            "organization_not_enrolled_in_beta",
            "organization_on_hold",
            "organization_type_not_supported",
            "organization_url_fetch_disabled",
            "parent_organization_required",
            "plugin_limit_exceeded",
            "plugin_name_taken",
            "plugin_not_available",
            "provider_not_allowed",
            "ramp_limit_exceeded",
            "rbac_group_grants_owner_access",
            "rbac_group_managed_settings_not_found",
            "rbac_group_not_found",
            "rbac_group_order_limit_exceeded",
            "rbac_group_owner_access_unconfirmed",
            "rbac_role_not_found",
            "region_not_supported",
            "registration_pending",
            "remote_sessions_not_enabled",
            "report_page_too_large",
            "repository_limit_exceeded",
            "repository_not_available",
            "repository_read_only",
            "repository_renamed",
            "repository_writable",
            "request_body_encoding_invalid",
            "request_body_encoding_unsupported",
            "request_body_timeout",
            "request_body_too_large_after_decoding",
            "request_json_values_limit_exceeded",
            "resumption_request_changed",
            "resumption_token_check_unavailable",
            "resumption_token_invalid",
            "resumption_token_required",
            "resumption_token_unusable",
            "sandbox_egress_restricted",
            "scan_failed",
            "scan_pending",
            "schema_compilation_rate_limit_exceeded",
            "settings_document_limit_exceeded",
            "settings_history_limit_exceeded",
            "skill_name_taken",
            "skill_read_blocked_undecryptable",
            "slack_channel_set_up_environment_not_found",
            "slack_channel_set_up_settings_conflict",
            "slack_channel_set_up_settings_refused",
            "spend_limits_admin_api_writes_not_enabled",
            "storage_already_registered",
            "storage_attach_limit_reached",
            "storage_attached_during_archive",
            "storage_capacity_reached",
            "storage_changed_concurrently",
            "storage_in_use",
            "storage_not_approved",
            "storage_not_attachable",
            "storage_not_ready",
            "storage_profile_mismatch",
            "storage_profile_still_required",
            "storage_quota_exceeded",
            "storage_verification_failed",
            "tag_key_archived",
            "tag_key_not_list",
            "tag_value_archived",
            "tag_value_not_on_list",
            "thread_already_continued",
            "thread_continue_in_flight",
            "thread_fingerprint_mismatch",
            "thread_not_found",
            "thread_unsupported_request",
            "too_many_connector_requests",
            "too_many_connectors",
            "too_many_listed_tag_values",
            "too_many_report_groups",
            "too_many_unlisted_tag_values",
            "tool_name_conflict",
            "tool_reference_unresolved",
            "transcripts_storage_required",
            "unknown_tag_key",
            "unsupported_charset",
            "unsupported_region",
            "user_profile_billing_not_authorized",
            "user_profile_cleared",
            "user_profile_not_billable",
            "user_profile_not_found",
            "user_profile_required",
            "workspace_api_key_limit_exceeded",
            "workspace_changed_concurrently",
            "workspace_created_incomplete",
            "workspace_human_review_disabled",
            "workspace_member_limit_exceeded",
            "workspace_policy_violation",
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
            "already_member" => Some(Self::AlreadyMember),
            "api_key_requester_unconfirmed" => Some(Self::ApiKeyRequesterUnconfirmed),
            "api_key_scope_missing" => Some(Self::ApiKeyScopeMissing),
            "approval_required" => Some(Self::ApprovalRequired),
            "authorization_check_unavailable" => Some(Self::AuthorizationCheckUnavailable),
            "available_tools_limit_exceeded" => Some(Self::AvailableToolsLimitExceeded),
            "baa_confirmation_required" => Some(Self::BaaConfirmationRequired),
            "block_not_recorded" => Some(Self::BlockNotRecorded),
            "block_not_removed" => Some(Self::BlockNotRemoved),
            "bundle_attachment_not_supported" => Some(Self::BundleAttachmentNotSupported),
            "bundle_limit_exceeded" => Some(Self::BundleLimitExceeded),
            "bundle_on_call" => Some(Self::BundleOnCall),
            "cannot_invite_emails_with_unverified_domains" => {
                Some(Self::CannotInviteEmailsWithUnverifiedDomains)
            }
            "cannot_remove_last_member" => Some(Self::CannotRemoveLastMember),
            "cannot_sign_out_managed_member" => Some(Self::CannotSignOutManagedMember),
            "cannot_sign_out_membership_admin" => Some(Self::CannotSignOutMembershipAdmin),
            "cannot_sign_out_owner" => Some(Self::CannotSignOutOwner),
            "cannot_sign_out_primary_owner" => Some(Self::CannotSignOutPrimaryOwner),
            "cannot_sign_out_privileged_member" => Some(Self::CannotSignOutPrivilegedMember),
            "cannot_sign_out_self" => Some(Self::CannotSignOutSelf),
            "change_outcome_unknown" => Some(Self::ChangeOutcomeUnknown),
            "claude_code_key_creator_not_member" => Some(Self::ClaudeCodeKeyCreatorNotMember),
            "claude_code_version_too_old" => Some(Self::ClaudeCodeVersionTooOld),
            "claude_tag_credentials_not_enabled" => Some(Self::ClaudeTagCredentialsNotEnabled),
            "claude_tag_writes_not_enabled" => Some(Self::ClaudeTagWritesNotEnabled),
            "cmek_context_unavailable" => Some(Self::CmekContextUnavailable),
            "cmek_feature_unsupported" => Some(Self::CmekFeatureUnsupported),
            "cmek_key_disabled" => Some(Self::CmekKeyDisabled),
            "cmek_key_network_blocked" => Some(Self::CmekKeyNetworkBlocked),
            "cmek_key_unreachable" => Some(Self::CmekKeyUnreachable),
            "cmek_not_approved" => Some(Self::CmekNotApproved),
            "cmek_not_ruled_out" => Some(Self::CmekNotRuledOut),
            "cmek_operation_unsupported" => Some(Self::CmekOperationUnsupported),
            "compaction_block_ambiguous" => Some(Self::CompactionBlockAmbiguous),
            "compaction_block_misplaced" => Some(Self::CompactionBlockMisplaced),
            "compaction_content_mismatch" => Some(Self::CompactionContentMismatch),
            "compaction_incomplete_turn" => Some(Self::CompactionIncompleteTurn),
            "compaction_nothing_to_summarize" => Some(Self::CompactionNothingToSummarize),
            "compaction_signature_invalid" => Some(Self::CompactionSignatureInvalid),
            "compaction_too_many_tool_references" => Some(Self::CompactionTooManyToolReferences),
            "compaction_tool_changes_mismatch" => Some(Self::CompactionToolChangesMismatch),
            "compaction_unavailable" => Some(Self::CompactionUnavailable),
            "compliance_api_in_use" => Some(Self::ComplianceApiInUse),
            "compliance_configuration_restricted" => Some(Self::ComplianceConfigurationRestricted),
            "concurrent_membership_change" => Some(Self::ConcurrentMembershipChange),
            "connector_previously_removed" => Some(Self::ConnectorPreviouslyRemoved),
            "connector_request_approved" => Some(Self::ConnectorRequestApproved),
            "connector_request_denied" => Some(Self::ConnectorRequestDenied),
            "connector_requires_setup" => Some(Self::ConnectorRequiresSetup),
            "connector_unavailable" => Some(Self::ConnectorUnavailable),
            "contract_spend_limit_reached" => Some(Self::ContractSpendLimitReached),
            "credential_already_exists" => Some(Self::CredentialAlreadyExists),
            "credential_auth_required" => Some(Self::CredentialAuthRequired),
            "credential_host_in_use" => Some(Self::CredentialHostInUse),
            "credential_host_not_allowed" => Some(Self::CredentialHostNotAllowed),
            "credential_host_restricted" => Some(Self::CredentialHostRestricted),
            "credential_limit_exceeded" => Some(Self::CredentialLimitExceeded),
            "credential_read_only" => Some(Self::CredentialReadOnly),
            "document_text_limit_exceeded" => Some(Self::DocumentTextLimitExceeded),
            "domain_already_exists" => Some(Self::DomainAlreadyExists),
            "domain_limit_exceeded" => Some(Self::DomainLimitExceeded),
            "domain_read_only" => Some(Self::DomainReadOnly),
            "eligibility_list_file_retired" => Some(Self::EligibilityListFileRetired),
            "eligibility_list_not_found" => Some(Self::EligibilityListNotFound),
            "email_domain_not_allowed" => Some(Self::EmailDomainNotAllowed),
            "enforced_spend_limit_reached" => Some(Self::EnforcedSpendLimitReached),
            "environment_archived" => Some(Self::EnvironmentArchived),
            "environment_create_disabled" => Some(Self::EnvironmentCreateDisabled),
            "environment_not_found" => Some(Self::EnvironmentNotFound),
            "environment_update_disabled" => Some(Self::EnvironmentUpdateDisabled),
            "external_key_changed" => Some(Self::ExternalKeyChanged),
            "external_key_in_workspace_policy" => Some(Self::ExternalKeyInWorkspacePolicy),
            "external_key_not_found" => Some(Self::ExternalKeyNotFound),
            "external_key_provider_mismatch" => Some(Self::ExternalKeyProviderMismatch),
            "external_key_validation_failed" => Some(Self::ExternalKeyValidationFailed),
            "external_key_validation_timed_out" => Some(Self::ExternalKeyValidationTimedOut),
            "external_storage_in_use" => Some(Self::ExternalStorageInUse),
            "external_storage_in_workspace_policy" => Some(Self::ExternalStorageInWorkspacePolicy),
            "external_storage_not_available" => Some(Self::ExternalStorageNotAvailable),
            "file_expired" => Some(Self::FileExpired),
            "file_not_downloadable" => Some(Self::FileNotDownloadable),
            "gcp_project_controlled_by_another_organization" => {
                Some(Self::GcpProjectControlledByAnotherOrganization)
            }
            "gcp_project_not_verified" => Some(Self::GcpProjectNotVerified),
            "grant_required" => Some(Self::GrantRequired),
            "heartbeat_precondition_failed" => Some(Self::HeartbeatPreconditionFailed),
            "human_review_not_available" => Some(Self::HumanReviewNotAvailable),
            "human_review_on_with_external_storage" => Some(Self::HumanReviewOnWithExternalStorage),
            "image_dimensions_too_large" => Some(Self::ImageDimensionsTooLarge),
            "inference_geo_required" => Some(Self::InferenceGeoRequired),
            "invalid_config_type_change" => Some(Self::InvalidConfigTypeChange),
            "invalid_metadata" => Some(Self::InvalidMetadata),
            "invalid_storage_arn" => Some(Self::InvalidStorageArn),
            "invalid_tag_value" => Some(Self::InvalidTagValue),
            "invite_already_exists" => Some(Self::InviteAlreadyExists),
            "ip_allowlist_busy" => Some(Self::IpAllowlistBusy),
            "ip_allowlist_cannot_remove_last_range" => Some(Self::IpAllowlistCannotRemoveLastRange),
            "ip_allowlist_changes_disabled" => Some(Self::IpAllowlistChangesDisabled),
            "ip_allowlist_duplicate_range" => Some(Self::IpAllowlistDuplicateRange),
            "ip_allowlist_range_too_broad" => Some(Self::IpAllowlistRangeTooBroad),
            "ip_allowlist_too_many_changes" => Some(Self::IpAllowlistTooManyChanges),
            "ip_allowlist_too_many_ranges" => Some(Self::IpAllowlistTooManyRanges),
            "ip_allowlist_version_mismatch" => Some(Self::IpAllowlistVersionMismatch),
            "ip_allowlist_would_lock_out" => Some(Self::IpAllowlistWouldLockOut),
            "ip_not_in_allowed_range" => Some(Self::IpNotInAllowedRange),
            "key_profile_mismatch" => Some(Self::KeyProfileMismatch),
            "legal_attestation_required" => Some(Self::LegalAttestationRequired),
            "linked_billing_required" => Some(Self::LinkedBillingRequired),
            "linked_organization_billing_unavailable" => {
                Some(Self::LinkedOrganizationBillingUnavailable)
            }
            "linked_organization_spend_limit_reached" => {
                Some(Self::LinkedOrganizationSpendLimitReached)
            }
            "mcp_server_name_invalid" => Some(Self::McpServerNameInvalid),
            "media_download_failed" => Some(Self::MediaDownloadFailed),
            "media_processing_failed" => Some(Self::MediaProcessingFailed),
            "org_api_key_limit_exceeded" => Some(Self::OrgApiKeyLimitExceeded),
            "org_member_limit_exceeded" => Some(Self::OrgMemberLimitExceeded),
            "organization_level_scoped_api_key_required" => {
                Some(Self::OrganizationLevelScopedApiKeyRequired)
            }
            "organization_mcp_servers_disabled" => Some(Self::OrganizationMcpServersDisabled),
            "organization_media_urls_disabled" => Some(Self::OrganizationMediaUrlsDisabled),
            "organization_not_eligible" => Some(Self::OrganizationNotEligible),
            "organization_not_enrolled_in_beta" => Some(Self::OrganizationNotEnrolledInBeta),
            "organization_on_hold" => Some(Self::OrganizationOnHold),
            "organization_type_not_supported" => Some(Self::OrganizationTypeNotSupported),
            "organization_url_fetch_disabled" => Some(Self::OrganizationUrlFetchDisabled),
            "parent_organization_required" => Some(Self::ParentOrganizationRequired),
            "plugin_limit_exceeded" => Some(Self::PluginLimitExceeded),
            "plugin_name_taken" => Some(Self::PluginNameTaken),
            "plugin_not_available" => Some(Self::PluginNotAvailable),
            "provider_not_allowed" => Some(Self::ProviderNotAllowed),
            "ramp_limit_exceeded" => Some(Self::RampLimitExceeded),
            "rbac_group_grants_owner_access" => Some(Self::RbacGroupGrantsOwnerAccess),
            "rbac_group_managed_settings_not_found" => Some(Self::RbacGroupManagedSettingsNotFound),
            "rbac_group_not_found" => Some(Self::RbacGroupNotFound),
            "rbac_group_order_limit_exceeded" => Some(Self::RbacGroupOrderLimitExceeded),
            "rbac_group_owner_access_unconfirmed" => Some(Self::RbacGroupOwnerAccessUnconfirmed),
            "rbac_role_not_found" => Some(Self::RbacRoleNotFound),
            "region_not_supported" => Some(Self::RegionNotSupported),
            "registration_pending" => Some(Self::RegistrationPending),
            "remote_sessions_not_enabled" => Some(Self::RemoteSessionsNotEnabled),
            "report_page_too_large" => Some(Self::ReportPageTooLarge),
            "repository_limit_exceeded" => Some(Self::RepositoryLimitExceeded),
            "repository_not_available" => Some(Self::RepositoryNotAvailable),
            "repository_read_only" => Some(Self::RepositoryReadOnly),
            "repository_renamed" => Some(Self::RepositoryRenamed),
            "repository_writable" => Some(Self::RepositoryWritable),
            "request_body_encoding_invalid" => Some(Self::RequestBodyEncodingInvalid),
            "request_body_encoding_unsupported" => Some(Self::RequestBodyEncodingUnsupported),
            "request_body_timeout" => Some(Self::RequestBodyTimeout),
            "request_body_too_large_after_decoding" => Some(Self::RequestBodyTooLargeAfterDecoding),
            "request_json_values_limit_exceeded" => Some(Self::RequestJsonValuesLimitExceeded),
            "resumption_request_changed" => Some(Self::ResumptionRequestChanged),
            "resumption_token_check_unavailable" => Some(Self::ResumptionTokenCheckUnavailable),
            "resumption_token_invalid" => Some(Self::ResumptionTokenInvalid),
            "resumption_token_required" => Some(Self::ResumptionTokenRequired),
            "resumption_token_unusable" => Some(Self::ResumptionTokenUnusable),
            "sandbox_egress_restricted" => Some(Self::SandboxEgressRestricted),
            "scan_failed" => Some(Self::ScanFailed),
            "scan_pending" => Some(Self::ScanPending),
            "schema_compilation_rate_limit_exceeded" => {
                Some(Self::SchemaCompilationRateLimitExceeded)
            }
            "settings_document_limit_exceeded" => Some(Self::SettingsDocumentLimitExceeded),
            "settings_history_limit_exceeded" => Some(Self::SettingsHistoryLimitExceeded),
            "skill_name_taken" => Some(Self::SkillNameTaken),
            "skill_read_blocked_undecryptable" => Some(Self::SkillReadBlockedUndecryptable),
            "slack_channel_set_up_environment_not_found" => {
                Some(Self::SlackChannelSetUpEnvironmentNotFound)
            }
            "slack_channel_set_up_settings_conflict" => {
                Some(Self::SlackChannelSetUpSettingsConflict)
            }
            "slack_channel_set_up_settings_refused" => Some(Self::SlackChannelSetUpSettingsRefused),
            "spend_limits_admin_api_writes_not_enabled" => {
                Some(Self::SpendLimitsAdminApiWritesNotEnabled)
            }
            "storage_already_registered" => Some(Self::StorageAlreadyRegistered),
            "storage_attach_limit_reached" => Some(Self::StorageAttachLimitReached),
            "storage_attached_during_archive" => Some(Self::StorageAttachedDuringArchive),
            "storage_capacity_reached" => Some(Self::StorageCapacityReached),
            "storage_changed_concurrently" => Some(Self::StorageChangedConcurrently),
            "storage_in_use" => Some(Self::StorageInUse),
            "storage_not_approved" => Some(Self::StorageNotApproved),
            "storage_not_attachable" => Some(Self::StorageNotAttachable),
            "storage_not_ready" => Some(Self::StorageNotReady),
            "storage_profile_mismatch" => Some(Self::StorageProfileMismatch),
            "storage_profile_still_required" => Some(Self::StorageProfileStillRequired),
            "storage_quota_exceeded" => Some(Self::StorageQuotaExceeded),
            "storage_verification_failed" => Some(Self::StorageVerificationFailed),
            "tag_key_archived" => Some(Self::TagKeyArchived),
            "tag_key_not_list" => Some(Self::TagKeyNotList),
            "tag_value_archived" => Some(Self::TagValueArchived),
            "tag_value_not_on_list" => Some(Self::TagValueNotOnList),
            "thread_already_continued" => Some(Self::ThreadAlreadyContinued),
            "thread_continue_in_flight" => Some(Self::ThreadContinueInFlight),
            "thread_fingerprint_mismatch" => Some(Self::ThreadFingerprintMismatch),
            "thread_not_found" => Some(Self::ThreadNotFound),
            "thread_unsupported_request" => Some(Self::ThreadUnsupportedRequest),
            "too_many_connector_requests" => Some(Self::TooManyConnectorRequests),
            "too_many_connectors" => Some(Self::TooManyConnectors),
            "too_many_listed_tag_values" => Some(Self::TooManyListedTagValues),
            "too_many_report_groups" => Some(Self::TooManyReportGroups),
            "too_many_unlisted_tag_values" => Some(Self::TooManyUnlistedTagValues),
            "tool_name_conflict" => Some(Self::ToolNameConflict),
            "tool_reference_unresolved" => Some(Self::ToolReferenceUnresolved),
            "transcripts_storage_required" => Some(Self::TranscriptsStorageRequired),
            "unknown_tag_key" => Some(Self::UnknownTagKey),
            "unsupported_charset" => Some(Self::UnsupportedCharset),
            "unsupported_region" => Some(Self::UnsupportedRegion),
            "user_profile_billing_not_authorized" => Some(Self::UserProfileBillingNotAuthorized),
            "user_profile_cleared" => Some(Self::UserProfileCleared),
            "user_profile_not_billable" => Some(Self::UserProfileNotBillable),
            "user_profile_not_found" => Some(Self::UserProfileNotFound),
            "user_profile_required" => Some(Self::UserProfileRequired),
            "workspace_api_key_limit_exceeded" => Some(Self::WorkspaceApiKeyLimitExceeded),
            "workspace_changed_concurrently" => Some(Self::WorkspaceChangedConcurrently),
            "workspace_created_incomplete" => Some(Self::WorkspaceCreatedIncomplete),
            "workspace_human_review_disabled" => Some(Self::WorkspaceHumanReviewDisabled),
            "workspace_member_limit_exceeded" => Some(Self::WorkspaceMemberLimitExceeded),
            "workspace_policy_violation" => Some(Self::WorkspacePolicyViolation),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ErrorCode {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ErrorCode {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ErrorCode {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl ErrorCode {
    /// Returns the HTTP status that the API sends with this code, or `None` for an unknown code.
    #[must_use]
    pub fn status(&self) -> Option<http::StatusCode> {
        let status = match self {
            Self::AlreadyMember
            | Self::ApprovalRequired
            | Self::AvailableToolsLimitExceeded
            | Self::BaaConfirmationRequired
            | Self::BundleAttachmentNotSupported
            | Self::BundleLimitExceeded
            | Self::BundleOnCall
            | Self::CannotInviteEmailsWithUnverifiedDomains
            | Self::CannotRemoveLastMember
            | Self::CannotSignOutPrimaryOwner
            | Self::CannotSignOutSelf
            | Self::ClaudeCodeKeyCreatorNotMember
            | Self::ClaudeCodeVersionTooOld
            | Self::CmekFeatureUnsupported
            | Self::CmekKeyDisabled
            | Self::CmekKeyNetworkBlocked
            | Self::CmekNotApproved
            | Self::CmekNotRuledOut
            | Self::CmekOperationUnsupported
            | Self::CompactionBlockAmbiguous
            | Self::CompactionBlockMisplaced
            | Self::CompactionContentMismatch
            | Self::CompactionIncompleteTurn
            | Self::CompactionNothingToSummarize
            | Self::CompactionSignatureInvalid
            | Self::CompactionTooManyToolReferences
            | Self::CompactionToolChangesMismatch
            | Self::ComplianceApiInUse
            | Self::ConnectorPreviouslyRemoved
            | Self::ConnectorRequestApproved
            | Self::ConnectorRequestDenied
            | Self::ConnectorRequiresSetup
            | Self::ConnectorUnavailable
            | Self::CredentialAuthRequired
            | Self::CredentialHostNotAllowed
            | Self::CredentialHostRestricted
            | Self::CredentialLimitExceeded
            | Self::CredentialReadOnly
            | Self::DocumentTextLimitExceeded
            | Self::DomainLimitExceeded
            | Self::DomainReadOnly
            | Self::EmailDomainNotAllowed
            | Self::EnvironmentArchived
            | Self::ExternalKeyInWorkspacePolicy
            | Self::ExternalKeyNotFound
            | Self::ExternalKeyProviderMismatch
            | Self::ExternalKeyValidationFailed
            | Self::ExternalKeyValidationTimedOut
            | Self::ExternalStorageInUse
            | Self::ExternalStorageInWorkspacePolicy
            | Self::ExternalStorageNotAvailable
            | Self::FileNotDownloadable
            | Self::GcpProjectNotVerified
            | Self::GrantRequired
            | Self::HumanReviewNotAvailable
            | Self::HumanReviewOnWithExternalStorage
            | Self::ImageDimensionsTooLarge
            | Self::InferenceGeoRequired
            | Self::InvalidConfigTypeChange
            | Self::InvalidMetadata
            | Self::InvalidStorageArn
            | Self::InvalidTagValue
            | Self::InviteAlreadyExists
            | Self::IpAllowlistCannotRemoveLastRange
            | Self::IpAllowlistDuplicateRange
            | Self::IpAllowlistRangeTooBroad
            | Self::IpAllowlistTooManyChanges
            | Self::IpAllowlistTooManyRanges
            | Self::IpAllowlistWouldLockOut
            | Self::KeyProfileMismatch
            | Self::LegalAttestationRequired
            | Self::McpServerNameInvalid
            | Self::MediaDownloadFailed
            | Self::MediaProcessingFailed
            | Self::OrgApiKeyLimitExceeded
            | Self::OrgMemberLimitExceeded
            | Self::OrganizationNotEligible
            | Self::OrganizationNotEnrolledInBeta
            | Self::OrganizationOnHold
            | Self::OrganizationTypeNotSupported
            | Self::OrganizationUrlFetchDisabled
            | Self::ParentOrganizationRequired
            | Self::PluginLimitExceeded
            | Self::PluginNotAvailable
            | Self::ProviderNotAllowed
            | Self::RbacGroupGrantsOwnerAccess
            | Self::RbacGroupOrderLimitExceeded
            | Self::RbacGroupOwnerAccessUnconfirmed
            | Self::RegionNotSupported
            | Self::ReportPageTooLarge
            | Self::RepositoryLimitExceeded
            | Self::RepositoryNotAvailable
            | Self::RepositoryReadOnly
            | Self::RepositoryRenamed
            | Self::RepositoryWritable
            | Self::RequestBodyEncodingInvalid
            | Self::RequestBodyEncodingUnsupported
            | Self::RequestBodyTimeout
            | Self::RequestJsonValuesLimitExceeded
            | Self::ResumptionRequestChanged
            | Self::ResumptionTokenInvalid
            | Self::ResumptionTokenRequired
            | Self::ResumptionTokenUnusable
            | Self::ScanFailed
            | Self::SettingsDocumentLimitExceeded
            | Self::SettingsHistoryLimitExceeded
            | Self::SlackChannelSetUpSettingsRefused
            | Self::StorageAttachLimitReached
            | Self::StorageCapacityReached
            | Self::StorageNotApproved
            | Self::StorageNotAttachable
            | Self::StorageProfileMismatch
            | Self::StorageProfileStillRequired
            | Self::StorageQuotaExceeded
            | Self::StorageVerificationFailed
            | Self::TagKeyArchived
            | Self::TagKeyNotList
            | Self::TagValueArchived
            | Self::TagValueNotOnList
            | Self::ThreadAlreadyContinued
            | Self::ThreadContinueInFlight
            | Self::ThreadFingerprintMismatch
            | Self::ThreadUnsupportedRequest
            | Self::TooManyConnectorRequests
            | Self::TooManyConnectors
            | Self::TooManyListedTagValues
            | Self::TooManyReportGroups
            | Self::TooManyUnlistedTagValues
            | Self::ToolNameConflict
            | Self::ToolReferenceUnresolved
            | Self::TranscriptsStorageRequired
            | Self::UnknownTagKey
            | Self::UnsupportedCharset
            | Self::UnsupportedRegion
            | Self::UserProfileCleared
            | Self::UserProfileNotFound
            | Self::UserProfileRequired
            | Self::WorkspaceApiKeyLimitExceeded
            | Self::WorkspaceHumanReviewDisabled
            | Self::WorkspaceMemberLimitExceeded
            | Self::WorkspacePolicyViolation => 400,
            Self::LinkedOrganizationBillingUnavailable
            | Self::LinkedOrganizationSpendLimitReached => 402,
            Self::ApiKeyRequesterUnconfirmed
            | Self::ApiKeyScopeMissing
            | Self::CannotSignOutManagedMember
            | Self::CannotSignOutMembershipAdmin
            | Self::CannotSignOutOwner
            | Self::CannotSignOutPrivilegedMember
            | Self::ClaudeTagCredentialsNotEnabled
            | Self::ClaudeTagWritesNotEnabled
            | Self::ComplianceConfigurationRestricted
            | Self::EnvironmentCreateDisabled
            | Self::EnvironmentUpdateDisabled
            | Self::IpAllowlistChangesDisabled
            | Self::IpNotInAllowedRange
            | Self::LinkedBillingRequired
            | Self::OrganizationLevelScopedApiKeyRequired
            | Self::OrganizationMcpServersDisabled
            | Self::OrganizationMediaUrlsDisabled
            | Self::RemoteSessionsNotEnabled
            | Self::SandboxEgressRestricted
            | Self::SpendLimitsAdminApiWritesNotEnabled
            | Self::UserProfileBillingNotAuthorized
            | Self::UserProfileNotBillable => 403,
            Self::EligibilityListFileRetired
            | Self::EligibilityListNotFound
            | Self::EnvironmentNotFound
            | Self::FileExpired
            | Self::RbacGroupManagedSettingsNotFound
            | Self::RbacGroupNotFound
            | Self::RbacRoleNotFound
            | Self::SlackChannelSetUpEnvironmentNotFound
            | Self::ThreadNotFound => 404,
            Self::ConcurrentMembershipChange
            | Self::CredentialAlreadyExists
            | Self::CredentialHostInUse
            | Self::DomainAlreadyExists
            | Self::ExternalKeyChanged
            | Self::GcpProjectControlledByAnotherOrganization
            | Self::IpAllowlistBusy
            | Self::IpAllowlistVersionMismatch
            | Self::PluginNameTaken
            | Self::ScanPending
            | Self::SkillNameTaken
            | Self::SkillReadBlockedUndecryptable
            | Self::SlackChannelSetUpSettingsConflict
            | Self::StorageAlreadyRegistered
            | Self::StorageAttachedDuringArchive
            | Self::StorageChangedConcurrently
            | Self::StorageInUse
            | Self::WorkspaceChangedConcurrently => 409,
            Self::HeartbeatPreconditionFailed => 412,
            Self::RequestBodyTooLargeAfterDecoding => 413,
            Self::ContractSpendLimitReached
            | Self::EnforcedSpendLimitReached
            | Self::RampLimitExceeded
            | Self::SchemaCompilationRateLimitExceeded => 429,
            Self::AuthorizationCheckUnavailable
            | Self::BlockNotRecorded
            | Self::BlockNotRemoved
            | Self::ChangeOutcomeUnknown
            | Self::CmekContextUnavailable
            | Self::CmekKeyUnreachable
            | Self::RegistrationPending
            | Self::StorageNotReady
            | Self::WorkspaceCreatedIncomplete => 503,
            Self::CompactionUnavailable | Self::ResumptionTokenCheckUnavailable => 529,
            Self::Unknown(_) => return None,
        };
        http::StatusCode::from_u16(status).ok()
    }
}
