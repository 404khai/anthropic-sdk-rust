// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Deprecation warnings, logged once per client and model.

#[cfg(all(test, feature = "test-util"))]
mod tests;

use crate::{
    data::{DEPRECATED_MODELS, MODELS_TO_WARN_WITH_THINKING_ENABLED},
    dispatch::RequestParts,
    telemetry::{Warned, WarningKind},
    types::{
        beta::{self, messages::BetaThinkingConfigParam},
        messages::{MessageCreateParams, Model, ThinkingConfigParam},
    },
};

/// What is deprecated in the params of a call. The warnings are logged when the call is sent.
#[derive(Clone, Copy, Default)]
pub(crate) struct Deprecations {
    /// A deprecated model and its end-of-life date.
    model: Option<(&'static str, &'static str)>,
    /// A model for which `thinking.type=enabled` is set and deprecated.
    thinking_enabled: Option<&'static str>,
}

impl Deprecations {
    pub(crate) fn warn(self, warned: &Warned) {
        if let Some((model, end_of_life)) = self.model
            && !warned.contains(WarningKind::DeprecatedModel, model)
        {
            tracing::warn!(
                target: "anthropic",
                model = warned.mark(WarningKind::DeprecatedModel, model),
                "The model '{model}' is deprecated and will reach end-of-life on {end_of_life}. \
                 Please migrate to a newer model. Visit \
                 https://docs.anthropic.com/en/docs/resources/model-deprecations for more information."
            );
        }
        if let Some(model) = self.thinking_enabled
            && !warned.contains(WarningKind::ThinkingEnabled, model)
        {
            tracing::warn!(
                target: "anthropic",
                model = warned.mark(WarningKind::ThinkingEnabled, model),
                "Using Claude with {model} and 'thinking.type=enabled' is deprecated. Use \
                 'thinking.type=adaptive' instead which results in better model performance in our \
                 testing: https://platform.claude.com/docs/en/build-with-claude/adaptive-thinking"
            );
        }
    }

    fn new(model: &Model, thinking_enabled: bool) -> Self {
        let model = model.as_str();
        let mut deprecated = DEPRECATED_MODELS.iter().copied();
        let mut adaptive = MODELS_TO_WARN_WITH_THINKING_ENABLED.iter().copied();
        Self {
            model: deprecated.find(|(name, _)| *name == model),
            thinking_enabled: adaptive.find(|name| thinking_enabled && *name == model),
        }
    }
}

impl From<&MessageCreateParams> for Deprecations {
    fn from(params: &MessageCreateParams) -> Self {
        let enabled = matches!(params.thinking, Some(ThinkingConfigParam::Enabled(_)));
        Self::new(&params.model, enabled)
    }
}

impl From<&beta::messages::MessageCreateParams> for Deprecations {
    fn from(params: &beta::messages::MessageCreateParams) -> Self {
        let enabled = matches!(params.thinking, Some(BetaThinkingConfigParam::Enabled(_)));
        Self::new(&params.model, enabled)
    }
}

impl RequestParts {
    pub(crate) fn deprecations(mut self, deprecations: impl Into<Deprecations>) -> Self {
        self.deprecations = deprecations.into();
        self
    }
}
