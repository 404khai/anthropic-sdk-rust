// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

/// Params and responses of `anthropic::resources::beta::bedrock::Bedrock::new(client.clone()).agents()`.
///
/// - [`create`](crate::resources::beta::bedrock::agents::Agents::create) takes [`BedrockAgentCreateParams`](crate::types::beta::bedrock::agents::BedrockAgentCreateParams) and returns [`BetaManagedAgentsBedrockAgent`](crate::types::beta::bedrock::agents::BetaManagedAgentsBedrockAgent).
/// - [`retrieve`](crate::resources::beta::bedrock::agents::Agents::retrieve) takes [`BedrockAgentRetrieveParams`](crate::types::beta::bedrock::agents::BedrockAgentRetrieveParams) and returns [`BetaManagedAgentsBedrockAgent`](crate::types::beta::bedrock::agents::BetaManagedAgentsBedrockAgent).
/// - [`update`](crate::resources::beta::bedrock::agents::Agents::update) takes [`BedrockAgentUpdateParams`](crate::types::beta::bedrock::agents::BedrockAgentUpdateParams) and returns [`BetaManagedAgentsBedrockAgent`](crate::types::beta::bedrock::agents::BetaManagedAgentsBedrockAgent).
/// - [`list`](crate::resources::beta::bedrock::agents::Agents::list) takes [`BedrockAgentListParams`](crate::types::beta::bedrock::agents::BedrockAgentListParams) and returns pages of [`BetaManagedAgentsBedrockAgentListItem`](crate::types::beta::bedrock::agents::BetaManagedAgentsBedrockAgentListItem).
/// - [`archive`](crate::resources::beta::bedrock::agents::Agents::archive) takes [`BedrockAgentArchiveParams`](crate::types::beta::bedrock::agents::BedrockAgentArchiveParams) and returns [`BetaManagedAgentsBedrockAgent`](crate::types::beta::bedrock::agents::BetaManagedAgentsBedrockAgent).
#[doc(hidden)]
pub mod agents;
/// Params and responses of `anthropic::resources::beta::bedrock::Bedrock::new(client.clone()).memory_stores()`.
///
/// - [`create`](crate::resources::beta::bedrock::memory_stores::MemoryStores::create) takes [`BedrockMemoryStoreCreateParams`](crate::types::beta::bedrock::memory_stores::BedrockMemoryStoreCreateParams) and returns [`BetaManagedAgentsBedrockMemoryStore`](crate::types::beta::bedrock::memory_stores::BetaManagedAgentsBedrockMemoryStore).
/// - [`retrieve`](crate::resources::beta::bedrock::memory_stores::MemoryStores::retrieve) takes [`BedrockMemoryStoreRetrieveParams`](crate::types::beta::bedrock::memory_stores::BedrockMemoryStoreRetrieveParams) and returns [`BetaManagedAgentsBedrockMemoryStore`](crate::types::beta::bedrock::memory_stores::BetaManagedAgentsBedrockMemoryStore).
/// - [`update`](crate::resources::beta::bedrock::memory_stores::MemoryStores::update) takes [`BedrockMemoryStoreUpdateParams`](crate::types::beta::bedrock::memory_stores::BedrockMemoryStoreUpdateParams) and returns [`BetaManagedAgentsBedrockMemoryStore`](crate::types::beta::bedrock::memory_stores::BetaManagedAgentsBedrockMemoryStore).
/// - [`list`](crate::resources::beta::bedrock::memory_stores::MemoryStores::list) takes [`BedrockMemoryStoreListParams`](crate::types::beta::bedrock::memory_stores::BedrockMemoryStoreListParams) and returns pages of [`BetaManagedAgentsBedrockMemoryStoreListItem`](crate::types::beta::bedrock::memory_stores::BetaManagedAgentsBedrockMemoryStoreListItem).
/// - [`delete`](crate::resources::beta::bedrock::memory_stores::MemoryStores::delete) takes [`BedrockMemoryStoreDeleteParams`](crate::types::beta::bedrock::memory_stores::BedrockMemoryStoreDeleteParams) and returns [`BetaManagedAgentsDeletedMemoryStore`](crate::types::beta::memory_stores::BetaManagedAgentsDeletedMemoryStore).
/// - [`archive`](crate::resources::beta::bedrock::memory_stores::MemoryStores::archive) takes [`BedrockMemoryStoreArchiveParams`](crate::types::beta::bedrock::memory_stores::BedrockMemoryStoreArchiveParams) and returns [`BetaManagedAgentsBedrockMemoryStore`](crate::types::beta::bedrock::memory_stores::BetaManagedAgentsBedrockMemoryStore).
#[doc(hidden)]
pub mod memory_stores;
/// Params and responses of `anthropic::resources::beta::bedrock::Bedrock::new(client.clone()).sessions()`.
///
/// - [`create`](crate::resources::beta::bedrock::sessions::Sessions::create) takes [`BedrockSessionCreateParams`](crate::types::beta::bedrock::sessions::BedrockSessionCreateParams) and returns [`BetaManagedAgentsBedrockSession`](crate::types::beta::bedrock::sessions::BetaManagedAgentsBedrockSession).
/// - [`retrieve`](crate::resources::beta::bedrock::sessions::Sessions::retrieve) takes [`BedrockSessionRetrieveParams`](crate::types::beta::bedrock::sessions::BedrockSessionRetrieveParams) and returns [`BetaManagedAgentsBedrockSession`](crate::types::beta::bedrock::sessions::BetaManagedAgentsBedrockSession).
/// - [`update`](crate::resources::beta::bedrock::sessions::Sessions::update) takes [`BedrockSessionUpdateParams`](crate::types::beta::bedrock::sessions::BedrockSessionUpdateParams) and returns [`BetaManagedAgentsBedrockSession`](crate::types::beta::bedrock::sessions::BetaManagedAgentsBedrockSession).
/// - [`list`](crate::resources::beta::bedrock::sessions::Sessions::list) takes [`BedrockSessionListParams`](crate::types::beta::bedrock::sessions::BedrockSessionListParams) and returns pages of [`BetaManagedAgentsBedrockSessionListItem`](crate::types::beta::bedrock::sessions::BetaManagedAgentsBedrockSessionListItem).
/// - [`delete`](crate::resources::beta::bedrock::sessions::Sessions::delete) takes [`BedrockSessionDeleteParams`](crate::types::beta::bedrock::sessions::BedrockSessionDeleteParams) and returns [`BetaManagedAgentsDeletedSession`](crate::types::beta::sessions::BetaManagedAgentsDeletedSession).
/// - [`archive`](crate::resources::beta::bedrock::sessions::Sessions::archive) takes [`BedrockSessionArchiveParams`](crate::types::beta::bedrock::sessions::BedrockSessionArchiveParams) and returns [`BetaManagedAgentsBedrockSession`](crate::types::beta::bedrock::sessions::BetaManagedAgentsBedrockSession).
#[doc(hidden)]
pub mod sessions;
