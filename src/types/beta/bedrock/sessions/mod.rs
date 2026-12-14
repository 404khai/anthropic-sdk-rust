// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, collections::BTreeMap, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownValue, UnknownVariant,
        beta::{
            AnthropicBeta,
            agents::BetaManagedAgentsModelConfig,
            bedrock::{
                agents::{
                    BetaManagedAgentsBedrockAgentTool, BetaManagedAgentsBedrockAgentToolParams,
                    BetaManagedAgentsBedrockExecutionIdentity,
                    BetaManagedAgentsBedrockExecutionIdentityParams,
                    BetaManagedAgentsCallerIdentity, BetaManagedAgentsGatewayMcpServer,
                    BetaManagedAgentsGatewayMcpServerParams, BetaManagedAgentsSandboxSkill,
                    BetaManagedAgentsSandboxSkillParams,
                },
                sessions::events::{
                    BetaManagedAgentsBedrockUserContentBlock,
                    BetaManagedAgentsBedrockUserMessageEventParams,
                },
            },
            sessions::{
                BetaManagedAgentsAgentParams, BetaManagedAgentsMemoryStoreResourceParam,
                BetaManagedAgentsOutcomeEvaluationResource, BetaManagedAgentsSessionStats,
                BetaManagedAgentsSessionUsage, BetaManagedAgentsSystemContentBlock,
            },
        },
    },
    wire::{Rest, Wire},
};

/// Params and responses of `anthropic::resources::beta::bedrock::Bedrock::new(client.clone()).sessions().events()`.
///
/// - [`list`](crate::resources::beta::bedrock::sessions::events::Events::list) takes [`BedrockEventListParams`](crate::types::beta::bedrock::sessions::events::BedrockEventListParams) and returns pages of [`BetaManagedAgentsBedrockSessionEvent`](crate::types::beta::bedrock::sessions::events::BetaManagedAgentsBedrockSessionEvent).
/// - [`send`](crate::resources::beta::bedrock::sessions::events::Events::send) takes [`BedrockEventSendParams`](crate::types::beta::bedrock::sessions::events::BedrockEventSendParams) and returns [`BetaManagedAgentsSendBedrockSessionEvents`](crate::types::beta::bedrock::sessions::events::BetaManagedAgentsSendBedrockSessionEvents).
/// - [`stream`](crate::resources::beta::bedrock::sessions::events::Events::stream) takes [`BedrockEventStreamParams`](crate::types::beta::bedrock::sessions::events::BedrockEventStreamParams) and returns a stream of [`BetaManagedAgentsStreamBedrockSessionEvents`](crate::types::beta::bedrock::sessions::events::BetaManagedAgentsStreamBedrockSessionEvents).
#[doc(hidden)]
pub mod events;
/// Params and responses of `anthropic::resources::beta::bedrock::Bedrock::new(client.clone()).sessions().threads()`.
///
/// - [`retrieve`](crate::resources::beta::bedrock::sessions::threads::Threads::retrieve) takes [`BedrockThreadRetrieveParams`](crate::types::beta::bedrock::sessions::threads::BedrockThreadRetrieveParams) and returns [`BetaManagedAgentsBedrockSessionThread`](crate::types::beta::bedrock::sessions::threads::BetaManagedAgentsBedrockSessionThread).
/// - [`list`](crate::resources::beta::bedrock::sessions::threads::Threads::list) takes [`BedrockThreadListParams`](crate::types::beta::bedrock::sessions::threads::BedrockThreadListParams) and returns pages of [`BetaManagedAgentsBedrockSessionThread`](crate::types::beta::bedrock::sessions::threads::BetaManagedAgentsBedrockSessionThread).
/// - [`archive`](crate::resources::beta::bedrock::sessions::threads::Threads::archive) takes [`BedrockThreadArchiveParams`](crate::types::beta::bedrock::sessions::threads::BedrockThreadArchiveParams) and returns [`BetaManagedAgentsBedrockSessionThread`](crate::types::beta::bedrock::sessions::threads::BetaManagedAgentsBedrockSessionThread).
#[doc(hidden)]
pub mod threads;

mod bedrock;
mod managed;

pub use bedrock::*;
pub use managed::*;

#[doc(no_inline)]
pub use crate::types::beta::sessions::BetaManagedAgentsBudget;

#[doc(no_inline)]
pub use crate::types::beta::sessions::BetaManagedAgentsListOrder;

#[doc(no_inline)]
pub use crate::types::beta::sessions::BetaManagedAgentsSessionStatus;

#[doc(no_inline)]
pub use crate::types::beta::sessions::BetaManagedAgentsMountMode;

#[doc(no_inline)]
pub use crate::types::beta::bedrock::agents::BetaManagedAgentsBedrockModelParams;
