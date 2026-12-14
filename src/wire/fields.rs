// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Reads a few top-level fields of JSON text, without parsing the others.

use std::fmt;

use serde::{
    Deserializer as _,
    de::{IgnoredAny, MapAccess, Visitor},
};
use serde_json::{Map, Value};

use super::surrogates::replace_lone_surrogates;

/// Parses only the fields for whose names `wanted` returns `true`. Returns null if the input is
/// not a valid JSON object.
pub(crate) fn fields(json: &[u8], wanted: impl Fn(&str) -> bool) -> Value {
    fields_up_to(usize::MAX, json, wanted)
}

/// Like [`fields`], but stops parsing once the number of matching fields reaches `most`.
pub(crate) fn fields_up_to(most: usize, json: &[u8], wanted: impl Fn(&str) -> bool) -> Value {
    struct Fields<'a, F> {
        wanted: F,
        most: usize,
        found: &'a mut Map<String, Value>,
    }

    impl<'de, F: Fn(&str) -> bool> Visitor<'de> for Fields<'_, F> {
        type Value = ();

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("an object")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
            while self.found.len() < self.most
                && let Some(name) = map.next_key::<String>()?
            {
                if (self.wanted)(&name) {
                    self.found.insert(name, map.next_value::<super::Json>()?.0);
                } else {
                    map.next_value::<IgnoredAny>()?;
                }
            }
            Ok(())
        }
    }

    let read = |json: &[u8]| {
        let mut found = Map::new();
        let read = serde_json::Deserializer::from_slice(json).deserialize_map(Fields {
            wanted: &wanted,
            most,
            found: &mut found,
        });
        // Stopping early makes serde_json return an error, which is ignored.
        (read.is_ok() || found.len() >= most).then_some(found)
    };
    // As in any response, a byte order mark, invalid UTF-8 and lone surrogates are tolerated.
    let read_mended = || {
        let text = String::from_utf8_lossy(json);
        let text = text.trim_start_matches('\u{feff}');
        let whole = replace_lone_surrogates(text);
        read(whole.as_deref().unwrap_or(text).as_bytes())
    };
    read(json).or_else(read_mended).into()
}
