// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

reply!(
    beta_connector_request_block_reply,
    anthropic::types::beta::organization::connector_request_blocks::BetaConnectorRequestBlock,
    r#"{"type":"connector_request_block","created_at":"2026-01-01T00:00:00Z","directory_connector":{"type":"directory_connector","id":"x","description":"x","directory_url":"x","name":"x","url":"x"}}"#,
);
reply!(
    beta_deleted_connector_request_block_reply,
    anthropic::types::beta::organization::connector_request_blocks::BetaDeletedConnectorRequestBlock,
    r#"{"type":"connector_request_block_deleted","directory_connector_id":"x"}"#,
);
