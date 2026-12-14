// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

kinds!(
    user_profile_action_kinds,
    anthropic::types::user_profiles::action_urls::UserProfileAction,
    "type",
    r#"{"type":"enroll_end_user"}"#,
);
reply!(
    user_profile_action_url_reply,
    anthropic::types::user_profiles::action_urls::UserProfileActionUrl,
    r#"{"type":"user_profile_action_url","expires_at":"2026-01-01T00:00:00Z","url":"x"}"#,
);
secrets!(
    user_profile_action_url_secrets,
    anthropic::types::user_profiles::action_urls::UserProfileActionUrl,
    r#"{"expires_at":"2026-01-01T00:00:00Z","type":"user_profile_action_url","url":"hunter2"}"#,
);
request!(
    user_profile_enroll_end_user_action_request,
    anthropic::types::user_profiles::action_urls::UserProfileEnrollEndUserAction,
    r#"{"type":"enroll_end_user"}"#,
);
