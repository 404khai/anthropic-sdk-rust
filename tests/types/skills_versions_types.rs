// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    deleted_skill_version_reply,
    anthropic::types::skills::versions::DeletedSkillVersion,
    r#"{"type":"skill_version_deleted","id":"x"}"#,
);
reply!(
    skill_version_reply,
    anthropic::types::skills::versions::SkillVersion,
    r#"{"type":"skill_version","id":"x","created_at":"2026-01-01T00:00:00Z","description":"x","name":"x","skill_id":"x"}"#,
);
