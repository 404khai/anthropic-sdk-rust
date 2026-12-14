// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

request!(
    memory_store_create_params_request,
    anthropic::types::beta::memory_stores::MemoryStoreCreateParams,
    r#"{"name":"x","description":"x","metadata":{}}"#,
);
reply!(
    beta_managed_agents_deleted_memory_store_reply,
    anthropic::types::beta::memory_stores::BetaManagedAgentsDeletedMemoryStore,
    r#"{"type":"memory_store_deleted","id":"x"}"#,
);
reply!(
    beta_managed_agents_memory_store_reply,
    anthropic::types::beta::memory_stores::BetaManagedAgentsMemoryStore,
    r#"{"type":"memory_store","id":"x","archived_at":"2026-01-01T00:00:00Z","created_at":"2026-01-01T00:00:00Z","description":"x","metadata":{},"name":"x","updated_at":"2026-01-01T00:00:00Z"}"#,
);
