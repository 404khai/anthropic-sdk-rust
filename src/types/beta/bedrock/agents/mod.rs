// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    borrow::{Borrow, Cow},
    collections::BTreeMap,
    marker::PhantomData,
};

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
            agents::{
                BetaManagedAgentsAgentReference, BetaManagedAgentsAgentToolset20260401,
                BetaManagedAgentsAgentToolset20260401Params,
                BetaManagedAgentsAgentToolsetDefaultConfig,
                BetaManagedAgentsAgentToolsetDefaultConfigParams,
                BetaManagedAgentsAwsRoleExecutionIdentity,
                BetaManagedAgentsAwsRoleExecutionIdentityParams, BetaManagedAgentsCustomTool,
                BetaManagedAgentsCustomToolParams, BetaManagedAgentsMcpToolset,
                BetaManagedAgentsMcpToolsetParams, BetaManagedAgentsModel,
                BetaManagedAgentsModelConfig, BetaManagedAgentsMultiagentSelfParams,
            },
            sessions::BetaManagedAgentsAgentParams,
        },
    },
    wire::{Rest, Wire},
};

/// Params and responses of `anthropic::resources::beta::bedrock::Bedrock::new(client.clone()).agents().versions()`.
///
/// - [`list`](crate::resources::beta::bedrock::agents::versions::Versions::list) takes [`BedrockVersionListParams`](crate::types::beta::bedrock::agents::versions::BedrockVersionListParams) and returns pages of [`BetaManagedAgentsBedrockAgentListItem`](crate::types::beta::bedrock::agents::BetaManagedAgentsBedrockAgentListItem).
#[doc(hidden)]
pub mod versions;

mod bedrock;
mod managed;

pub use bedrock::*;
pub use managed::*;

#[doc(no_inline)]
pub use crate::types::beta::agents::BetaManagedAgentsEffort;

#[doc(no_inline)]
pub use crate::types::beta::agents::BetaManagedAgentsPermissionPolicy;

#[doc(no_inline)]
pub use crate::types::beta::agents::BetaManagedAgentsEffortParams;

#[doc(no_inline)]
pub use crate::types::beta::agents::BetaManagedAgentsEffortLevel;
