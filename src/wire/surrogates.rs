// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Replaces lone surrogates (unpaired UTF-16 escapes, such as `\ud800`) in JSON strings, because
//! serde_json rejects them.

/// Parses JSON, and on failure retries with each lone surrogate replaced by U+FFFD.
pub(crate) fn read<T>(
    json: &str,
    read: impl Fn(&str) -> serde_json::Result<T>,
) -> serde_json::Result<T> {
    read(json).or_else(|error| match replace_lone_surrogates(json) {
        Some(json) => read(&json),
        None => Err(error),
    })
}

/// Returns the JSON with lone surrogates replaced, or `None` if it has none.
pub(super) fn replace_lone_surrogates(json: &str) -> Option<String> {
    let mut whole = String::new();
    let mut rest = json;
    let mut replaced = false;
    while let Some(at) = rest.find('\\') {
        let (before, escape) = rest.split_at(at);
        whole.push_str(before);
        let length = match code_unit(escape) {
            Some(0xD800..=0xDBFF) if matches!(code_unit(&escape[6..]), Some(0xDC00..=0xDFFF)) => 12,
            Some(0xD800..=0xDFFF) => {
                replaced = true;
                whole.push(char::REPLACEMENT_CHARACTER);
                rest = &escape[6..];
                continue;
            }
            Some(_) => 6,
            None => escape
                .char_indices()
                .nth(2)
                .map_or(escape.len(), |(at, _)| at),
        };
        let (escape, after) = escape.split_at(length);
        whole.push_str(escape);
        rest = after;
    }
    replaced.then(|| whole + rest)
}

/// Parses a leading `\uXXXX` escape.
fn code_unit(text: &str) -> Option<u16> {
    let digits = text.strip_prefix("\\u")?.get(..4)?;
    u16::from_str_radix(digits, 16).ok()
}
