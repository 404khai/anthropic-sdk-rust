// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Checks the ranges and lengths in the schema of a type.

use std::{cmp::Ordering, marker::PhantomData};

use schemars::{JsonSchema, SchemaGenerator};
use serde::de::{Deserialize, Deserializer, Error};
use serde_json::{Number, Value};

/// JSON that keeps within the limits in the schema of `T`.
pub(super) struct WithinLimits<T>(PhantomData<T>);

impl<'de, T: JsonSchema> Deserialize<'de> for WithinLimits<T> {
    fn deserialize<D: Deserializer<'de>>(json: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(json)?;
        let schema = SchemaGenerator::default().into_root_schema_for::<T>();
        let root = schema.as_value();
        check(&value, root, "", root, &[]).map_err(D::Error::custom)?;
        Ok(Self(PhantomData))
    }
}

/// Returns an error only if the value breaks a limit for certain. `refs` are the references already
/// followed for this value, so that a type that only wraps itself doesn't recurse forever.
fn check(
    value: &Value,
    schema: &Value,
    path: &str,
    root: &Value,
    refs: &[&str],
) -> Result<(), String> {
    check_size(value, schema, path)?;
    match value {
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                let first = schema["prefixItems"].get(index);
                let schema = first.unwrap_or(&schema["items"]);
                check(item, schema, &format!("{path}[{index}]"), root, &[])?;
            }
        }
        Value::Object(fields) => {
            for (name, field) in fields {
                if let Some(schema) = schema["properties"].get(name) {
                    let dot = if path.is_empty() { "" } else { "." };
                    check(field, schema, &format!("{path}{dot}{name}"), root, &[])?;
                }
            }
        }
        _ => {}
    }
    if let Some(reference) = schema["$ref"].as_str()
        && !refs.contains(&reference)
        && let Some(definition) = definition(schema, root)
    {
        let refs = [refs, &[reference]].concat();
        check(value, definition, path, root, &refs)?;
    }
    for key in ["anyOf", "oneOf"] {
        let variants = schema[key].as_array().into_iter().flatten();
        let mut fitting = variants.filter(|variant| {
            may_fit(value, variant)
                && definition(variant, root).is_none_or(|definition| may_fit(value, definition))
        });
        // If several variants may fit, the one that `T` chose is unknown.
        if let (Some(variant), None) = (fitting.next(), fitting.next()) {
            check(value, variant, path, root, refs)?;
        }
    }
    Ok(())
}

/// Checks a number itself, and the length of a string or an array.
fn check_size(value: &Value, schema: &Value, path: &str) -> Result<(), String> {
    type Limit = (&'static str, fn(Ordering) -> bool, &'static str);
    let (size, limits): (Number, &[Limit]) = match value {
        Value::Number(number) => (
            number.clone(),
            &[
                ("minimum", Ordering::is_ge, "be at least"),
                ("maximum", Ordering::is_le, "be at most"),
                ("exclusiveMinimum", Ordering::is_gt, "be more than"),
                ("exclusiveMaximum", Ordering::is_lt, "be less than"),
            ],
        ),
        Value::String(text) => (
            text.chars().count().into(),
            &[
                ("minLength", Ordering::is_ge, "have a length of at least"),
                ("maxLength", Ordering::is_le, "have a length of at most"),
            ],
        ),
        Value::Array(items) => (
            items.len().into(),
            &[
                ("minItems", Ordering::is_ge, "have a length of at least"),
                ("maxItems", Ordering::is_le, "have a length of at most"),
            ],
        ),
        _ => return Ok(()),
    };
    for (keyword, is_kept, rule) in limits {
        if let Value::Number(limit) = &schema[keyword]
            && compare(&size, limit).is_some_and(|order| !is_kept(order))
        {
            return Err(match path {
                "" => format!("it must {rule} {limit}, not {size}"),
                path => format!("`{path}` must {rule} {limit}, not {size}"),
            });
        }
    }
    Ok(())
}

/// Compares integers exactly, also those that an `f64` cannot represent.
fn compare(a: &Number, b: &Number) -> Option<Ordering> {
    match (a.as_i128(), b.as_i128()) {
        (Some(a), Some(b)) => Some(a.cmp(&b)),
        _ => a.as_f64()?.partial_cmp(&b.as_f64()?),
    }
}

/// Whether the value can be of this variant, going by its type, its tag and its required fields.
fn may_fit(value: &Value, schema: &Value) -> bool {
    let is_of = |name: &Value| match value {
        Value::Null => name == "null",
        Value::Bool(_) => name == "boolean",
        Value::Number(number) => name == "number" || (name == "integer" && !number.is_f64()),
        Value::String(_) => name == "string",
        Value::Array(_) => name == "array",
        Value::Object(_) => name == "object",
    };
    let has_type = match &schema["type"] {
        Value::Null => true,
        Value::Array(names) => names.iter().any(is_of),
        name => is_of(name),
    };
    let mut required = schema["required"].as_array().into_iter().flatten();
    let mut properties = schema["properties"].as_object().into_iter().flatten();
    has_type
        && required.all(|name| value.get(name.as_str().unwrap_or_default()).is_some())
        && properties.all(|(name, property)| match property.get("const") {
            Some(tag) => value.get(name).is_none_or(|value| value == tag),
            None => true,
        })
}

fn definition<'a>(schema: &Value, root: &'a Value) -> Option<&'a Value> {
    root.pointer(schema["$ref"].as_str()?.strip_prefix('#')?)
}
