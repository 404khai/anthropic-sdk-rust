// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Splits JSON text into the text of its values.

use serde::de::{Error, IgnoredAny};

/// Splits a JSON object into its keys and raw values. serde_json's `raw_value` feature does this
/// too, but enabling it changes how every crate in the build parses a `Value`.
pub(crate) fn members(json: &str) -> serde_json::Result<Vec<(String, &str)>> {
    let broken = || Error::custom("expected a JSON object");
    let mut rest = after('{', json).ok_or_else(broken)?;
    let mut members = Vec::new();
    while after('}', rest).is_none_or(|end| !end.is_empty()) {
        if !members.is_empty() {
            rest = after(',', rest).ok_or_else(broken)?;
        }
        let (name, next) = split_first(rest)?;
        let name = super::from_str(name)?;
        let (value, next) = split_first(after(':', next).ok_or_else(broken)?)?;
        members.push((name, value));
        rest = next;
    }
    Ok(members)
}

/// Splits a JSON array into its raw items.
pub(crate) fn items(json: &str) -> serde_json::Result<Vec<&str>> {
    let broken = || Error::custom("expected a JSON array");
    let mut rest = after('[', json).ok_or_else(broken)?;
    let mut items = Vec::new();
    while after(']', rest).is_none_or(|end| !end.is_empty()) {
        if !items.is_empty() {
            rest = after(',', rest).ok_or_else(broken)?;
        }
        let (item, next) = split_first(rest)?;
        items.push(item);
        rest = next;
    }
    Ok(items)
}

fn after(mark: char, text: &str) -> Option<&str> {
    Some(text.trim_ascii_start().strip_prefix(mark)?.trim_ascii())
}

/// Splits the text into its first JSON value and the rest.
fn split_first(text: &str) -> serde_json::Result<(&str, &str)> {
    let mut values = serde_json::Deserializer::from_str(text).into_iter::<IgnoredAny>();
    values
        .next()
        .unwrap_or_else(|| Err(Error::custom("the JSON ends early")))?;
    Ok(text.split_at(values.byte_offset()))
}
