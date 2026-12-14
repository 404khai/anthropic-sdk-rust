// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

words!(
    user_update_role_words,
    anthropic::types::beta::organization::users::UserUpdateRole
);
reply!(
    beta_organization_user_reply,
    anthropic::types::beta::organization::users::BetaOrganizationUser,
    r#"{"type":"user","id":"x","added_at":"2026-01-01T00:00:00Z","email":"x","name":"x","role":"admin"}"#,
);
reply!(
    user_remove_response_reply,
    anthropic::types::beta::organization::users::UserRemoveResponse,
    r#"{"type":"user_deleted","id":"x","user_id":"x"}"#,
);
