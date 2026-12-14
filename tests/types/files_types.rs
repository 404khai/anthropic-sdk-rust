// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    deleted_file_reply,
    anthropic::types::files::DeletedFile,
    r#"{"type":"file_deleted","id":"x"}"#
);
reply!(
    file_expired_error_details_reply,
    anthropic::types::files::FileExpiredErrorDetails,
    r#"{"error_code":"file_expired"}"#,
);
reply!(
    file_metadata_reply,
    anthropic::types::files::FileMetadata,
    r#"{"type":"file","id":"x","created_at":"2026-01-01T00:00:00Z","filename":"x","mime_type":"x","size_bytes":1}"#,
);
reply!(
    file_not_downloadable_error_details_reply,
    anthropic::types::files::FileNotDownloadableErrorDetails,
    r#"{"error_code":"file_not_downloadable"}"#,
);
reply!(
    storage_quota_exceeded_error_details_reply,
    anthropic::types::files::StorageQuotaExceededErrorDetails,
    r#"{"error_code":"storage_quota_exceeded"}"#,
);
