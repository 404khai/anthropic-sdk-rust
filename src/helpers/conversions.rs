// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Conversions between types that describe the same thing.

#[cfg(feature = "managed-agents")]
use crate::types::beta::agents;
use crate::{
    helpers::internal::json::retype,
    types::{beta::messages as beta, messages as stable},
    wire::{Rest, Shape},
};

#[cfg(feature = "managed-agents")]
impl From<agents::BetaManagedAgentsAgentTool> for agents::BetaManagedAgentsAgentToolParams {
    #[inline]
    fn from(value: agents::BetaManagedAgentsAgentTool) -> Self {
        retype(&value)
    }
}

#[cfg(feature = "managed-agents")]
impl From<agents::BetaManagedAgentsSkill> for agents::BetaManagedAgentsSkillParams {
    #[inline]
    fn from(value: agents::BetaManagedAgentsSkill) -> Self {
        retype(&value)
    }
}

#[cfg(feature = "managed-agents")]
impl From<agents::BetaManagedAgentsMcpServer> for agents::BetaManagedAgentsMcpServerParams {
    #[inline]
    fn from(value: agents::BetaManagedAgentsMcpServer) -> Self {
        retype(&value)
    }
}

#[cfg(feature = "managed-agents")]
impl From<agents::BetaManagedAgentsEffort> for agents::BetaManagedAgentsEffortParams {
    #[inline]
    fn from(value: agents::BetaManagedAgentsEffort) -> Self {
        retype(&value)
    }
}

#[cfg(feature = "managed-agents")]
impl From<agents::BetaManagedAgentsModelConfig> for agents::BetaManagedAgentsModelConfigParams {
    #[inline]
    fn from(value: agents::BetaManagedAgentsModelConfig) -> Self {
        retype(&value)
    }
}

#[cfg(feature = "managed-agents")]
impl From<agents::BetaManagedAgentsModelConfig> for agents::BetaManagedAgentsModelParams {
    #[inline]
    fn from(value: agents::BetaManagedAgentsModelConfig) -> Self {
        Self::Config(value.into())
    }
}

/// Copies the fields that both types have, and those set with `extra_field`.
///
/// Drops the fields that `count_tokens` does not have: `max_tokens`, `container`,
/// `diagnostics`, `inference_geo`, `metadata`, `service_tier` and `stop_sequences`.
impl From<&stable::MessageCreateParams> for stable::MessageCountTokensParams {
    #[inline]
    fn from(value: &stable::MessageCreateParams) -> Self {
        let mut converted: Self = retype(value);
        keep_extra_fields(
            &value.rest,
            stable::MessageCreateParams::SHAPE,
            &mut converted.rest,
        );
        converted.user_profile_id.clone_from(&value.user_profile_id);
        converted.workspace_id.clone_from(&value.workspace_id);
        converted
    }
}

/// Copies the fields that both types have, and those set with `extra_field`.
///
/// Drops the fields that `count_tokens` does not have: `max_tokens`, `container`,
/// `diagnostics`, `inference_geo`, `metadata`, `service_tier` and `stop_sequences`.
impl From<stable::MessageCreateParams> for stable::MessageCountTokensParams {
    #[inline]
    fn from(value: stable::MessageCreateParams) -> Self {
        Self::from(&value)
    }
}

/// Copies the fields that both types have, and those set with `extra_field`.
///
/// Drops the fields that `count_tokens` does not have: `max_tokens`, `container`,
/// `diagnostics`, `fallback_credit_token`, `fallbacks`, `inference_geo`, `metadata`,
/// `server_timeout_minutes`, `service_tier`, `stop_sequences` and `thread`.
impl From<&beta::MessageCreateParams> for beta::MessageCountTokensParams {
    #[inline]
    fn from(value: &beta::MessageCreateParams) -> Self {
        let mut converted: Self = retype(value);
        keep_extra_fields(
            &value.rest,
            beta::MessageCreateParams::SHAPE,
            &mut converted.rest,
        );
        converted.betas.clone_from(&value.betas);
        converted.user_profile_id.clone_from(&value.user_profile_id);
        converted.workspace_id.clone_from(&value.workspace_id);
        converted
    }
}

/// Copies the fields that both types have, and those set with `extra_field`.
///
/// Drops the fields that `count_tokens` does not have: `max_tokens`, `container`,
/// `diagnostics`, `fallback_credit_token`, `fallbacks`, `inference_geo`, `metadata`,
/// `server_timeout_minutes`, `service_tier`, `stop_sequences` and `thread`.
impl From<beta::MessageCreateParams> for beta::MessageCountTokensParams {
    #[inline]
    fn from(value: beta::MessageCreateParams) -> Self {
        Self::from(&value)
    }
}

/// Removes the unknown fields of `to` that were known fields of the type it was converted from.
fn keep_extra_fields(from: &Rest, shape: &Shape, to: &mut Rest) {
    let extra = from.unknown_fields();
    to.unknown_fields_mut()
        .retain(|name, _| extra.contains_key(name) && !shape.declares(name));
}
