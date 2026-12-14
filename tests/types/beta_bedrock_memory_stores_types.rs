// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

request!(
    bedrock_memory_store_create_params_request,
    anthropic::types::beta::bedrock::memory_stores::BedrockMemoryStoreCreateParams,
    r#"{"name":"x","backend":{"type":"managed"},"description":"x","metadata":{}}"#,
);
reply!(
    beta_managed_agents_bedrock_memory_store_reply,
    anthropic::types::beta::bedrock::memory_stores::BetaManagedAgentsBedrockMemoryStore,
    r#"{"type":"memory_store","id":"x","archived_at":"2026-01-01T00:00:00Z","backend":{"type":"managed"},"created_at":"2026-01-01T00:00:00Z","created_by":{"type":"person_actor","issuer":"x","subject":"x"},"description":"x","metadata":{},"name":"x","resource_arn":"x","updated_at":"2026-01-01T00:00:00Z"}"#,
);
reply!(
    beta_managed_agents_bedrock_memory_store_list_item_reply,
    anthropic::types::beta::bedrock::memory_stores::BetaManagedAgentsBedrockMemoryStoreListItem,
    r#"{"type":"memory_store","id":"x","archived_at":"2026-01-01T00:00:00Z","created_at":"2026-01-01T00:00:00Z","created_by_me":true,"name":"x","resource_arn":"x","updated_at":"2026-01-01T00:00:00Z"}"#,
);
reply!(
    beta_managed_agents_managed_memory_store_backend_reply,
    anthropic::types::beta::bedrock::memory_stores::BetaManagedAgentsManagedMemoryStoreBackend,
    r#"{"type":"managed"}"#,
);
kinds!(
    beta_managed_agents_memory_store_backend_kinds,
    anthropic::types::beta::bedrock::memory_stores::BetaManagedAgentsMemoryStoreBackend,
    "type",
    r#"{"type":"managed"}"#,
);
