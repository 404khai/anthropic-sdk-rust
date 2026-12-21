// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! JSON schemas for structured outputs and strict tools.
//!
//! The API makes a structured output match its schema, and the input of a strict tool match the
//! tool's schema. A reply that ends with a refusal, at `max_tokens` or with
//! `schema_enforcement_failed` may not match.
//!
//! With the `schemars` Cargo feature, [`JsonOutputFormat::for_type`] and [`Tool::strict_for_type`]
//! derive the schema from a Rust type. For a schema from another source, use [`transform`].
//!
//! # From Rust types to schemas
//!
//! Derive [`schemars::JsonSchema`], from `schemars` 1.2.3 or newer in your own dependencies. Doc
//! comments become descriptions. These types need care:
//!
//! - The API rejects a map and a `serde_json::Value`. Use a `Vec` of structs. A flattened map stays
//!   empty.
//! - The range of a number and the length of a string or a list are only hints for the model. The
//!   API enforces only that a list is not empty. [`parse`] checks the reply against them, except in
//!   a map, or in an enum if several variants may fit. `parse_output` and `parse_input` do not.
//! - A time without an offset is only a hint too, so other text can arrive.
//! - The API rejects a recursive type, except as an output type that contains itself directly.
//! - The items of a tuple have no types. Use a struct.
//! - A struct can have only one enum field with `#[serde(flatten)]`. The API rejects a tool whose
//!   input type has one, so give the enum a field of its own there.
//! - The format of a number, such as `int32`, is left out.
//! - A unit struct is the input of a tool without arguments. Read it with `parse_input`, because
//!   `serde_json` does not accept `{}` for a unit struct.
//! - Each `Option` field, and each enum with data or doc comments, counts toward the API's [limits].
//!
//! [limits]: https://platform.claude.com/docs/en/build-with-claude/structured-outputs
//! [`parse`]: crate::resources::messages::Messages::parse
//! [`JsonOutputFormat::for_type`]: crate::types::messages::JsonOutputFormat::for_type
//! [`Tool::strict_for_type`]: crate::types::messages::Tool::strict_for_type

#[cfg(feature = "schemars")]
mod derived;

use serde_json::{Map, Value};

const STRING_FORMATS: [&str; 10] = [
    "date-time",
    "time",
    "date",
    "duration",
    "email",
    "hostname",
    "uri",
    "ipv4",
    "ipv6",
    "uuid",
];

/// Rewrites a schema so that the API can enforce it.
///
/// - Objects get `additionalProperties: false`.
/// - `oneOf` becomes `anyOf`.
/// - Beside a `$ref`, only `description` and `$defs` stay.
/// - Keywords that the API cannot enforce, such as `minimum`, move into the description, as a hint
///   for the model.
///
/// The API still rejects an object that takes any key instead of listing `properties`, and a
/// `pattern` that it does not support, such as one with a lookahead.
///
/// ```
/// use anthropic::json_schema;
/// use anthropic::types::messages::JsonOutputFormat;
/// use serde_json::json;
///
/// let schema = json_schema::transform(json!({
///     "type": "object",
///     "properties": { "age": { "type": "integer", "minimum": 0 } },
/// }));
/// assert_eq!(schema["additionalProperties"], false);
/// assert_eq!(schema["properties"]["age"]["description"], "{minimum: 0}");
///
/// let format = JsonOutputFormat::new(schema);
/// ```
#[doc(alias = "transform_schema")]
#[must_use]
pub fn transform(schema: Value) -> Value {
    let Value::Object(mut schema) = schema else {
        return schema;
    };
    if schema.contains_key("$ref") {
        let allowed = ["$ref", "$defs", "definitions", "description"];
        schema.retain(|key, _| allowed.contains(&key.as_str()));
    }
    if !schema.contains_key("anyOf")
        && let Some(variants) = schema.remove("oneOf")
    {
        schema.insert("anyOf".into(), variants);
    }
    let has = |key| schema.contains_key(key);
    let is_combined = has("anyOf") || has("allOf");
    let has_enum = has("enum");
    let is_object = schema.get("type").is_some_and(|types| match types {
        Value::Array(types) => types.iter().any(|one| one == "object"),
        one => one == "object",
    });
    let is_map = is_object && !is_combined && !has("properties");

    let mut strict = Map::new();
    let mut hints = Vec::new();
    for (key, value) in schema {
        let value = match (key.as_str(), value) {
            // The API rejects a type beside variants, and a list of types beside an `enum`.
            ("type", types) if is_combined || (has_enum && types.is_array()) => continue,
            ("$ref" | "type" | "title" | "description" | "pattern", value) => value,
            ("enum", Value::Array(values))
                if !values.is_empty() && values.iter().all(is_literal) =>
            {
                values.into()
            }
            ("const", value) if is_literal(&value) => value,
            ("format", format) if STRING_FORMATS.iter().any(|known| format == *known) => format,
            ("minItems", count) if count == 0 || count == 1 => count,
            ("items", items @ Value::Object(_)) => transform(items),
            ("anyOf" | "allOf", Value::Array(schemas)) => {
                schemas.into_iter().map(transform_variant).collect()
            }
            ("$defs" | "definitions", Value::Object(schemas)) => transform_values(schemas),
            ("properties", Value::Object(schemas)) if is_object => transform_values(schemas),
            ("required", names) if is_object => names,
            ("additionalProperties" | "patternProperties", entries) if is_map => entries,
            ("additionalProperties" | "$schema", _) => continue,
            (_, value) => {
                hints.push(format!("{key}: {value}"));
                continue;
            }
        };
        strict.insert(key, value);
    }

    if is_object && !is_combined {
        strict
            .entry("properties")
            .or_insert_with(|| Map::new().into());
        strict.entry("additionalProperties").or_insert(false.into());
    }
    if !hints.is_empty() {
        let mut description = format!("{{{}}}", hints.join(", "));
        if let Some(text) = strict.get("description").and_then(Value::as_str) {
            description = format!("{text}\n\n{description}");
        }
        strict.insert("description".into(), description.into());
    }
    strict.into()
}

/// Drops the type beside listed values. If a variant has the type `string`, the API lets the model
/// put any text into that field of a strict tool.
fn transform_variant(schema: Value) -> Value {
    let mut variant = transform(schema);
    if let Value::Object(keywords) = &mut variant
        && (keywords.contains_key("enum") || keywords.contains_key("const"))
    {
        keywords.remove("type");
    }
    variant
}

fn transform_values(schemas: Map<String, Value>) -> Value {
    let transformed = |(name, schema)| (name, transform(schema));
    schemas.into_iter().map(transformed).collect()
}

fn is_literal(value: &Value) -> bool {
    !value.is_object() && !value.is_array()
}
