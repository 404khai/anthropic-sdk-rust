// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

kinds!(
    beta_user_profile_action_kinds,
    anthropic::types::beta::user_profiles::action_urls::BetaUserProfileAction,
    "type",
    r#"{"type":"enroll_end_user"}"#,
);
reply!(
    beta_user_profile_action_url_reply,
    anthropic::types::beta::user_profiles::action_urls::BetaUserProfileActionUrl,
    r#"{"type":"user_profile_action_url","expires_at":"2026-01-01T00:00:00Z","url":"x"}"#,
);
secrets!(
    beta_user_profile_action_url_secrets,
    anthropic::types::beta::user_profiles::action_urls::BetaUserProfileActionUrl,
    r#"{"expires_at":"2026-01-01T00:00:00Z","type":"user_profile_action_url","url":"hunter2"}"#,
);
request!(
    beta_user_profile_enroll_end_user_action_request,
    anthropic::types::beta::user_profiles::action_urls::BetaUserProfileEnrollEndUserAction,
    r#"{"type":"enroll_end_user"}"#,
);
