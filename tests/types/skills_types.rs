// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    deleted_skill_reply,
    anthropic::types::skills::DeletedSkill,
    r#"{"type":"skill_deleted","id":"x"}"#,
);
reply!(
    skill_reply,
    anthropic::types::skills::Skill,
    r#"{"type":"skill","id":"x","created_at":"2026-01-01T00:00:00Z","display_name":"x","latest_version_id":"x","source":{"type":"custom"},"updated_at":"2026-01-01T00:00:00Z"}"#,
);
reply!(
    skill_read_blocked_undecryptable_error_details_reply,
    anthropic::types::skills::SkillReadBlockedUndecryptableErrorDetails,
    r#"{"error_code":"skill_read_blocked_undecryptable"}"#,
);
reply!(
    skill_source_reply,
    anthropic::types::skills::SkillSource,
    r#"{"type":"custom"}"#
);
words!(
    skill_source_type_words,
    anthropic::types::skills::SkillSourceType
);
