// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    beta_deleted_file_reply,
    anthropic::types::beta::files::BetaDeletedFile,
    r#"{"type":"file_deleted","id":"x"}"#,
);
reply!(
    beta_file_metadata_reply,
    anthropic::types::beta::files::BetaFileMetadata,
    r#"{"type":"file","id":"x","created_at":"2026-01-01T00:00:00Z","filename":"x","mime_type":"x","size_bytes":1}"#,
);
reply!(
    beta_file_scope_reply,
    anthropic::types::beta::files::BetaFileScope,
    r#"{"type":"session","id":"x"}"#,
);
