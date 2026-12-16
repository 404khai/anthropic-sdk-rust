// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    deleted_file_reply,
    anthropic::types::files::DeletedFile,
    r#"{"type":"file_deleted","id":"x"}"#,
);
reply!(
    file_metadata_reply,
    anthropic::types::files::FileMetadata,
    r#"{"type":"file","id":"x","created_at":"2026-01-01T00:00:00Z","filename":"x","mime_type":"x","size_bytes":1}"#,
);
