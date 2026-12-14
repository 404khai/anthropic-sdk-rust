// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use serde_json::json;

use crate::{
    IntoParams,
    types::{
        messages::{Model, SkillParams, SkillParamsType},
        models::ModelRetrieveParams,
    },
    wire::from_value,
};

mod beta;

impl SkillParams {
    /// Creates a reference to a [skill](https://platform.claude.com/docs/en/build-with-claude/skills-guide) that
    /// Anthropic provides, such as `xlsx`.
    #[must_use]
    pub fn anthropic(skill_id: impl Into<String>) -> Self {
        let skill_id: String = skill_id.into();
        from_value(json!({ "type": SkillParamsType::Anthropic, "skill_id": skill_id }))
    }

    /// Creates a reference to a custom
    /// [skill](https://platform.claude.com/docs/en/build-with-claude/skills-guide) that you created.
    #[must_use]
    pub fn custom(skill_id: impl Into<String>) -> Self {
        let skill_id: String = skill_id.into();
        from_value(json!({ "type": SkillParamsType::Custom, "skill_id": skill_id }))
    }
}

/// Creates the params from the model's id, so that you can write
/// `models().retrieve(Model::ClaudeOpus5_5)`.
impl IntoParams<ModelRetrieveParams> for Model {
    fn into_params(self) -> impl Borrow<ModelRetrieveParams> {
        ModelRetrieveParams::new(self.as_str())
    }
}

/// Creates the params from the model's id, so that you can write
/// `models().retrieve(&message.model)`.
impl IntoParams<ModelRetrieveParams> for &Model {
    fn into_params(self) -> impl Borrow<ModelRetrieveParams> {
        ModelRetrieveParams::new(self.as_str())
    }
}
