// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

words!(
    invite_create_role_words,
    anthropic::types::organization::invites::InviteCreateRole
);
request!(
    invite_create_params_request,
    anthropic::types::organization::invites::InviteCreateParams,
    r#"{"email":"x","role":"billing","rbac_group_ids":[]}"#,
);
words!(
    invite_list_status_words,
    anthropic::types::organization::invites::InviteListStatus
);
words!(
    invite_status_words,
    anthropic::types::organization::invites::InviteStatus
);
reply!(
    organization_invite_reply,
    anthropic::types::organization::invites::OrganizationInvite,
    r#"{"type":"invite","id":"x","accepted_at":"2026-01-01T00:00:00Z","email":"x","expires_at":"2026-01-01T00:00:00Z","invited_at":"2026-01-01T00:00:00Z","rbac_group_ids":[],"role":"admin","status":"accepted"}"#,
);
reply!(
    invite_delete_response_reply,
    anthropic::types::organization::invites::InviteDeleteResponse,
    r#"{"type":"invite_deleted","id":"x","invite_id":"x"}"#,
);
