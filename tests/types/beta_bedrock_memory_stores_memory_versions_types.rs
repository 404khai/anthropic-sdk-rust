// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

kinds!(
    beta_managed_agents_bedrock_memory_actor_kinds,
    anthropic::types::beta::bedrock::memory_stores::memory_versions::BetaManagedAgentsBedrockMemoryActor,
    "type",
    r#"{"type":"session_actor","session_id":"x","session_thread_id":"x","tool_use_id":"x"}"#,
    r#"{"type":"person_actor","issuer":"x","subject":"x"}"#,
    r#"{"type":"role_actor","arn":"x","role_id":"x"}"#,
    r#"{"type":"iam_user_actor","arn":"x","iam_user_id":"x"}"#,
    r#"{"type":"root_user_actor","arn":"x"}"#,
);
reply!(
    beta_managed_agents_bedrock_memory_version_reply,
    anthropic::types::beta::bedrock::memory_stores::memory_versions::BetaManagedAgentsBedrockMemoryVersion,
    r#"{"type":"memory_version","id":"x","content":"x","content_sha256":"x","content_size_bytes":1,"created_at":"2026-01-01T00:00:00Z","created_by":{"type":"session_actor","session_id":"x","session_thread_id":"x","tool_use_id":"x"},"memory_id":"x","memory_store_id":"x","operation":"created","path":"x","redacted_at":"2026-01-01T00:00:00Z","redacted_by":{"type":"person_actor","issuer":"x","subject":"x"}}"#,
);
reply!(
    beta_managed_agents_bedrock_session_actor_reply,
    anthropic::types::beta::bedrock::memory_stores::memory_versions::BetaManagedAgentsBedrockSessionActor,
    r#"{"type":"session_actor","session_id":"x","session_thread_id":"x","tool_use_id":"x"}"#,
);
