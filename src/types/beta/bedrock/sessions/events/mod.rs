// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    borrow::{Borrow, Cow},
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
            bedrock::{
                agents::BetaManagedAgentsCallerIdentity,
                sessions::{
                    BetaManagedAgentsBedrockDeltaType, BetaManagedAgentsBedrockSessionUpdatedEvent,
                    BetaManagedAgentsBedrockSystemMessageEvent,
                    threads::BetaManagedAgentsStreamBedrockSessionThreadEvents,
                },
            },
            sessions::{
                BetaManagedAgentsBudget, BetaManagedAgentsDeltaEvent,
                BetaManagedAgentsSessionUsageEvent, BetaManagedAgentsStartEvent,
                BetaManagedAgentsSystemContentBlock, BetaManagedAgentsUserToolResultEvent,
                events::{
                    BetaManagedAgentsAgentCustomToolUseEvent,
                    BetaManagedAgentsAgentEvaluatedPermission,
                    BetaManagedAgentsAgentMcpToolUseEvent, BetaManagedAgentsAgentMessageEvent,
                    BetaManagedAgentsAgentThinkingEvent,
                    BetaManagedAgentsAgentThreadContextCompactedEvent,
                    BetaManagedAgentsAgentThreadMessageReceivedEvent,
                    BetaManagedAgentsAgentThreadMessageSentEvent,
                    BetaManagedAgentsAgentToolEvaluation, BetaManagedAgentsAgentToolUseEvent,
                    BetaManagedAgentsBase64DocumentSource, BetaManagedAgentsBase64ImageSource,
                    BetaManagedAgentsCompactionLimitReachedErrorObject,
                    BetaManagedAgentsMcpAuthenticationFailedErrorObject,
                    BetaManagedAgentsMcpConnectionFailedErrorObject,
                    BetaManagedAgentsModelOverloadedErrorObject,
                    BetaManagedAgentsModelRateLimitedErrorObject,
                    BetaManagedAgentsModelRequestFailedErrorObject,
                    BetaManagedAgentsPlainTextDocumentSource, BetaManagedAgentsSessionDeletedEvent,
                    BetaManagedAgentsSessionStatusIdleEvent,
                    BetaManagedAgentsSessionStatusRescheduledEvent,
                    BetaManagedAgentsSessionStatusRunningEvent,
                    BetaManagedAgentsSessionStatusTerminatedEvent,
                    BetaManagedAgentsSessionStopDetails,
                    BetaManagedAgentsSessionThreadCreatedEvent,
                    BetaManagedAgentsSessionThreadStatusIdleEvent,
                    BetaManagedAgentsSessionThreadStatusRescheduledEvent,
                    BetaManagedAgentsSessionThreadStatusRunningEvent,
                    BetaManagedAgentsSessionThreadStatusTerminatedEvent,
                    BetaManagedAgentsSpanModelRequestEndEvent,
                    BetaManagedAgentsSpanModelRequestStartEvent,
                    BetaManagedAgentsSpanOutcomeEvaluationEndEvent,
                    BetaManagedAgentsSpanOutcomeEvaluationOngoingEvent,
                    BetaManagedAgentsSpanOutcomeEvaluationStartEvent,
                    BetaManagedAgentsSystemMessageEventParams, BetaManagedAgentsTextBlock,
                    BetaManagedAgentsToolUseLimitReachedErrorObject,
                    BetaManagedAgentsUnknownErrorObject,
                    BetaManagedAgentsUserCustomToolResultEventParams,
                    BetaManagedAgentsUserInterruptEventParams,
                    BetaManagedAgentsUserToolConfirmationEventParams,
                },
            },
        },
    },
    wire::{Rest, Wire},
};

#[doc(no_inline)]
pub use crate::types::beta::sessions::BetaManagedAgentsListOrder;

#[doc(no_inline)]
pub use crate::types::beta::sessions::BetaManagedAgentsToolResultContentBlock;

#[doc(no_inline)]
pub use crate::types::beta::sessions::events::BetaManagedAgentsRetryStatus;

#[doc(no_inline)]
pub use crate::types::beta::sessions::events::BetaManagedAgentsRubric;

#[doc(no_inline)]
pub use crate::types::beta::sessions::events::BetaManagedAgentsUserContentBlock;

#[doc(no_inline)]
pub use crate::types::beta::sessions::events::BetaManagedAgentsUserToolConfirmationResult;

mod bedrock;
mod managed_agents;
mod managed_agents_bedrock;
mod managed_agents_stream;

pub use bedrock::*;
pub use managed_agents::*;
pub use managed_agents_bedrock::*;
pub use managed_agents_stream::*;
