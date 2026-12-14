// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The schemas of structured outputs and tools, as they are sent.

#[cfg(feature = "schemars")]
mod from_types;

use anthropic::json_schema::transform;
use serde_json::{Value, json};

#[track_caller]
fn assert_becomes(schema: Value, expected: Value) {
    assert_eq!(transform(schema.clone()), expected, "{schema}");
}

#[test]
fn supported_keywords_stay() {
    for schema in [
        json!({ "type": "boolean" }),
        json!({ "type": ["string", "null"] }),
        json!({ "type": "string", "title": "Name", "description": "Whose" }),
        json!({ "type": "string", "pattern": "^a+$" }),
        json!({ "type": "string", "format": "date-time" }),
        json!({ "type": "array", "items": { "type": "string" }, "minItems": 0 }),
        json!({ "type": "array", "items": { "type": "string" }, "minItems": 1 }),
        json!({ "type": "string", "enum": ["1", "2"] }),
        json!({ "enum": ["a", 1, true, null] }),
        json!({ "type": "string", "const": "a" }),
        json!({ "const": null }),
        json!({ "type": "object", "properties": {}, "additionalProperties": false }),
    ] {
        assert_becomes(schema.clone(), schema);
    }
}

#[test]
fn unsupported_keywords_move_into_the_description() {
    for (schema, expected) in [
        (
            json!({
                "type": "integer",
                "default": 100,
                "minimum": 100,
                "title": "Bonus",
                "description": "In USD",
            }),
            json!({
                "type": "integer",
                "title": "Bonus",
                "description": "In USD\n\n{default: 100, minimum: 100}",
            }),
        ),
        (
            json!({ "type": "array", "items": { "type": "string" }, "minItems": 3 }),
            json!({
                "type": "array",
                "items": { "type": "string" },
                "description": "{minItems: 3}",
            }),
        ),
        (
            json!({ "type": "array", "items": false, "prefixItems": [{ "type": "string" }] }),
            json!({
                "type": "array",
                "description": r#"{items: false, prefixItems: [{"type":"string"}]}"#,
            }),
        ),
        (
            json!({ "type": "string", "format": "password" }),
            json!({ "type": "string", "description": r#"{format: "password"}"# }),
        ),
        (
            json!({ "type": "string", "enum": [] }),
            json!({ "type": "string", "description": "{enum: []}" }),
        ),
        (
            json!({ "type": "array", "enum": [[1], [2]] }),
            json!({ "type": "array", "description": "{enum: [[1],[2]]}" }),
        ),
        (
            json!({ "type": "object", "const": { "a": 1 } }),
            json!({
                "type": "object",
                "properties": {},
                "additionalProperties": false,
                "description": r#"{const: {"a":1}}"#,
            }),
        ),
    ] {
        assert_becomes(schema, expected);
    }
}

#[test]
fn objects_are_closed_at_every_depth() {
    let open = json!({
        "type": "object",
        "properties": { "n": { "type": "integer", "minimum": 0 } },
        "required": ["n"],
    });
    let closed = json!({
        "type": "object",
        "properties": { "n": { "type": "integer", "description": "{minimum: 0}" } },
        "required": ["n"],
        "additionalProperties": false,
    });
    for outer in [
        |inner: &Value| inner.clone(),
        |inner: &Value| json!({ "type": "array", "items": inner }),
        |inner: &Value| json!({ "anyOf": [inner, { "type": "null" }] }),
        |inner: &Value| json!({ "allOf": [inner] }),
        |inner: &Value| json!({ "$ref": "#/$defs/A", "$defs": { "A": inner } }),
        |inner: &Value| json!({ "$ref": "#/definitions/A", "definitions": { "A": inner } }),
        |inner: &Value| {
            json!({
                "type": ["object", "null"],
                "properties": { "inner": inner },
                "additionalProperties": false,
            })
        },
    ] {
        assert_becomes(outer(&open), outer(&closed));
    }
}

#[test]
fn an_object_with_properties_allows_no_others() {
    let closed = json!({ "type": "object", "properties": {}, "additionalProperties": false });
    for open in [
        json!({ "type": "object" }),
        json!({ "type": "object", "properties": {}, "additionalProperties": true }),
        json!({ "type": "object", "properties": {}, "additionalProperties": { "type": "null" } }),
    ] {
        assert_becomes(open, closed.clone());
    }
}

// Closed, a map would always come back empty. The API rejects it instead.
#[test]
fn maps_stay_open() {
    for (key, value) in [
        ("additionalProperties", json!({ "type": "string" })),
        ("patternProperties", json!({ "^a": { "type": "string" } })),
    ] {
        let schema = transform(json!({ "type": "object", key: value }));
        assert_eq!(schema[key], value);
    }
}

#[test]
fn one_of_becomes_any_of() {
    let variants = json!([{ "type": "string" }, { "type": "null" }]);
    assert_becomes(json!({ "oneOf": variants }), json!({ "anyOf": variants }));
    assert_becomes(
        json!({ "anyOf": variants, "oneOf": [] }),
        json!({ "anyOf": variants, "description": "{oneOf: []}" }),
    );
}

#[test]
fn types_beside_variants_and_in_them_are_dropped() {
    let variants = json!([{ "$ref": "#/$defs/A" }]);
    for combined in ["anyOf", "allOf"] {
        assert_becomes(
            json!({ "type": "object", combined: variants, "additionalProperties": false }),
            json!({ combined: variants }),
        );
    }
    assert_becomes(
        json!({ "type": ["string", "null"], "enum": ["a", null] }),
        json!({ "enum": ["a", null] }),
    );
    assert_becomes(
        json!({ "oneOf": [{ "type": "string", "const": "a", "description": "Alpha" }] }),
        json!({ "anyOf": [{ "const": "a", "description": "Alpha" }] }),
    );
}

#[test]
fn only_a_description_stays_beside_a_reference() {
    assert_becomes(
        json!({ "$ref": "#/$defs/A", "description": "An A", "minimum": 1, "type": "object" }),
        json!({ "$ref": "#/$defs/A", "description": "An A" }),
    );
}

#[test]
fn the_dialect_is_dropped() {
    assert_becomes(
        json!({ "$schema": "https://json-schema.org/draft/2020-12/schema", "type": "null" }),
        json!({ "type": "null" }),
    );
}

#[test]
fn a_property_may_be_named_like_a_keyword() {
    let schema = json!({
        "type": "object",
        "properties": { "minimum": { "type": "integer" }, "$ref": { "type": "string" } },
        "additionalProperties": false,
    });
    assert_becomes(schema.clone(), schema);
}
