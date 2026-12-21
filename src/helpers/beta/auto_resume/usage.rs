// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::{
    helpers::internal::json::retype,
    types::{
        beta::messages::{
            BetaIterationsUsageItem as Iteration, BetaMessageIterationUsage, BetaUsage,
        },
        messages::Model,
    },
};

#[derive(Default)]
pub(super) struct TurnUsage {
    by_model: HashMap<Model, Value>,
    iterations: Vec<Iteration>,
}

impl TurnUsage {
    pub(super) fn add(&mut self, model: &Model, mut usage: BetaUsage) -> BetaUsage {
        let iterations = usage.iterations.take();
        let mut iterations = iterations.unwrap_or_else(|| vec![to_iteration(&usage)]);
        let mut next_model = model;
        for iteration in iterations.iter_mut().rev() {
            next_model = match iteration {
                Iteration::Message(usage) => usage.model.get_or_insert_with(|| next_model.clone()),
                Iteration::FallbackMessage(usage) => &usage.model,
                _ => next_model,
            };
        }
        self.iterations.extend(iterations);

        let total = self.by_model.entry(model.clone()).or_default();
        add_counts(total, json!(usage));
        BetaUsage {
            iterations: Some(self.iterations.clone()),
            ..retype(total)
        }
    }
}

fn to_iteration(usage: &BetaUsage) -> Iteration {
    Iteration::Message(BetaMessageIterationUsage {
        input_tokens: usage.input_tokens,
        output_tokens: usage.output_tokens,
        cache_read_input_tokens: usage.cache_read_input_tokens.unwrap_or_default(),
        cache_creation_input_tokens: usage.cache_creation_input_tokens.unwrap_or_default(),
        cache_creation: usage.cache_creation.clone(),
        ..BetaMessageIterationUsage::default()
    })
}

fn add_counts(total: &mut Value, usage: Value) {
    match (total, usage) {
        (_, Value::Null) => {}
        (Value::Object(total), Value::Object(usage)) => {
            for (name, value) in usage {
                add_counts(total.entry(name).or_insert(Value::Null), value);
            }
        }
        (total, usage) => {
            let counts = total.as_i64().zip(usage.as_i64());
            *total = counts.map_or(usage, |(a, b)| a.saturating_add(b).into());
        }
    }
}
