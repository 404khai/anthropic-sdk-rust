// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What is asked of every generated type.
#![allow(dead_code, unused_macros)] // an API may have no type of some sort

use std::fmt::Debug;

use anthropic::{Unvalidated, types::Reply};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

pub(crate) const LATER: &str = "added in a later version";
pub(crate) const SECRET: &str = "hunter2";

pub(crate) fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

pub(crate) fn with_later_field(example: &str) -> Value {
    let mut example = json(example);
    example[LATER] = json!({ "n": 1 });
    example
}

pub(crate) fn read<T: DeserializeOwned>(json: &Value) -> T {
    serde_json::from_str(&json.to_string()).unwrap_or_else(|error| panic!("{error}: {json}"))
}

pub(crate) fn written(value: &impl Serialize) -> Value {
    let text = serde_json::to_string(value).unwrap();
    let json = json(&text);
    assert_eq!(
        text.len(),
        json.to_string().len(),
        "a key is written twice: {text}"
    );
    json
}

pub(crate) fn reads_back<T>(json: &Value) -> T
where
    T: DeserializeOwned + Serialize + Clone + PartialEq + Debug + Send + Sync + 'static,
{
    let value: T = read(json);
    assert_eq!(written(&value), *json);
    assert_eq!(value.clone(), serde_json::from_value(json.clone()).unwrap());
    value
}

/// The example with each of its fields left out, then replaced by JSON of each sort.
pub(crate) fn variations(example: &Value) -> Vec<(String, Option<Value>, Value)> {
    let fields = example.as_object().unwrap();
    let others = [
        json!(null),
        json!(true),
        json!(1.5),
        json!("x"),
        json!([[]]),
        json!({ "a": {} }),
    ];
    let mut variations = Vec::new();
    for key in fields.keys() {
        for other in std::iter::once(None).chain(others.iter().cloned().map(Some)) {
            let mut changed = fields.clone();
            changed.retain(|name, _| name != key);
            changed.extend(other.clone().map(|other| (key.clone(), other)));
            variations.push((key.clone(), other, changed.into()));
        }
    }
    variations
}

/// Whether all that was read is written, whatever constants are written besides.
pub(crate) fn keeps(read: &Value, written: &Value) -> bool {
    match (read, written) {
        (Value::Object(read), Value::Object(written)) => {
            read.iter()
                .all(|(key, value)| written.get(key).is_some_and(|w| keeps(value, w)))
                && written
                    .iter()
                    .all(|(key, value)| read.contains_key(key) || value.is_string())
        }
        _ => read == written,
    }
}

/// The value of JSON in which only `key` may be at fault, if it is valid.
pub(crate) fn checked<T>(key: &str, changed: &Value) -> Option<T>
where
    T: Reply + DeserializeOwned + Serialize + PartialEq + Debug,
{
    let text = changed.to_string();
    let unvalidated: Unvalidated<T> = text.parse().unwrap();
    match (serde_json::from_str::<T>(&text), T::try_from(&unvalidated)) {
        (Ok(read), Ok(validated)) => {
            assert!(read == validated, "{changed}");
            assert!(
                keeps(changed, &written(&read)),
                "{changed} came back as {read:?}"
            );
            Some(read)
        }
        (Err(error), Err(invalid)) => {
            let error = error.to_string();
            assert!(error.starts_with(key), "{error}: {changed}");
            let fields = invalid.invalid_fields();
            assert!(error.starts_with(&fields[0].to_string()), "{error}");
            assert!(fields.iter().all(|field| field.path().starts_with(key)));
            None
        }
        (read, validated) => panic!("{read:?} but {validated:?}: {changed}"),
    }
}

/// Whether Debug prints `expected` and not the secret.
pub(crate) fn hides(value: &impl Debug, expected: &str) -> bool {
    let shown = format!("{value:?} {value:#?}");
    shown.contains(expected) && !shown.contains(SECRET)
}

/// A struct that the API sends: what does not fit is refused.
macro_rules! reply {
    ($test:ident, $type:ty, $example:literal $(,)?) => {
        #[test]
        fn $test() {
            use crate::support::*;
            let example = with_later_field($example);
            let value: $type = reads_back(&example);
            assert_eq!(value.extra_fields().keys().collect::<Vec<_>>(), [LATER]);
            for (key, other, changed) in variations(&example) {
                if let (Some(value), Some(_)) = (checked::<$type>(&key, &changed), other) {
                    assert!(value.field(&key).is_some(), "{changed}");
                }
            }
        }
    };
}

/// A struct that only callers write: what does not fit is refused.
macro_rules! request {
    ($test:ident, $type:ty, $example:literal $(,)?) => {
        #[test]
        fn $test() {
            use crate::support::*;
            let example = with_later_field($example);
            let value: $type = reads_back(&example);
            assert_eq!(value.extra_fields().keys().collect::<Vec<_>>(), [LATER]);
            assert_eq!(written(&value.extra_field(LATER, 1))[LATER], 1);
            for (key, _, changed) in variations(&example) {
                match serde_json::from_value::<$type>(changed.clone()) {
                    Ok(value) => assert!(keeps(&changed, &written(&value)), "{changed}"),
                    Err(error) => {
                        assert!(error.to_string().starts_with(&key), "{error}: {changed}")
                    }
                }
            }
        }
    };
}

/// A union told apart by a field: an example of each kind.
macro_rules! kinds {
    ($test:ident, $type:ty, $tag:literal $(, $example:literal)* $(,)?) => {
        #[test]
        fn $test() {
            use crate::support::*;
            type Union = $type;
            let examples: &[&str] = &[$($example),*];
            for example in examples {
                let example = with_later_field(example);
                let value: Union = reads_back(&example);
                assert!(!matches!(value, Union::Unknown(_)), "{example}");
                assert_eq!(value.kind(), example[$tag]);
                assert_eq!(value.field(LATER).as_ref(), example.get(LATER));
            }
            let later = serde_json::json!({ $tag: LATER, "detail": { "n": 1 } });
            let value: Union = reads_back(&later);
            assert!(matches!(value, Union::Unknown(_)), "{value:?}");
            assert_eq!((value.kind(), value.field("detail").as_ref()), (LATER, later.get("detail")));
        }
    };
}

/// A union told apart by shape: an example of each member.
macro_rules! shapes {
    ($test:ident, $type:ty $(, $example:literal)* $(,)?) => {
        #[test]
        fn $test() {
            use crate::support::*;
            type Union = $type;
            let examples: &[&str] = &[$($example),*];
            for example in examples {
                let value: Union = reads_back(&json(example));
                assert!(!matches!(value, Union::Unknown(_)), "{example}");
            }
        }
    };
}

/// An enum of strings. With `open`, any string converts into it.
macro_rules! words {
    ($test:ident, $type:ty, open $(,)?) => {
        words!(@all $test, $type, Other, from, |text| Some(<$type>::from(text)), true);
    };
    ($test:ident, $type:ty $(,)?) => {
        words!(@all $test, $type, Unknown, from_raw, |text| <$type>::try_from(text).ok(), false);
    };
    (@all $test:ident, $type:ty, $unlisted:ident, $any:ident, $convert:expr, $open:literal) => {
        #[test]
        fn $test() {
            use crate::support::*;
            type Word = $type;
            let convert: fn(&str) -> Option<Word> = $convert;
            for text in Word::values() {
                let word: Word = reads_back(&serde_json::json!(text));
                assert!(!matches!(word, Word::$unlisted(_)) && word == *text);
                assert_eq!(Word::$any(*text), word);
                assert_eq!(convert(text), Some(word));
            }
            let word: Word = reads_back(&serde_json::json!(LATER));
            assert!(matches!(word, Word::$unlisted(_)) && word == LATER);
            assert_eq!(Word::$any(LATER), word);
            assert_eq!(convert(LATER).is_some(), $open);
            for text in Word::values().iter().chain([&LATER]) {
                let owned = (*text).to_owned();
                assert_eq!(Word::try_from(&owned).ok(), convert(text));
                assert_eq!(Word::try_from(owned).ok(), convert(text));
            }
            assert_eq!(format!("{word:>80}"), format!("{:>80}", word.as_ref()));
            assert_eq!(Word::from(&word), word);
        }
    };
}

/// Each JSON, read as the type before it and converted, is written as the JSON after it.
macro_rules! converts {
    ($test:ident, $type:ty $(, ($from:ty, $given:literal, $expected:literal $(,)?))* $(,)?) => {
        #[test]
        fn $test() {
            use crate::support::*;
            $(
                let converted = <$type>::from(read::<$from>(&json($given)));
                assert_eq!(written(&converted), json($expected), "from {}", $given);
            )*
        }
    };
}

/// Each JSON has fields that the type before it does not name, and that the converted value holds as its own.
macro_rules! adopts {
    ($test:ident, $type:ty $(, ($from:ty, $given:literal $(,)?))* $(,)?) => {
        #[test]
        fn $test() {
            use crate::support::*;
            $(
                let converted = <$type>::from(read::<$from>(&json($given)));
                assert!(converted.extra_fields().is_empty(), "{converted:?}");
            )*
        }
    };
}

/// A union with a list of text blocks: the strings "a" and "b" become this JSON.
macro_rules! collects {
    ($test:ident, $type:ty, $expected:literal $(,)?) => {
        #[test]
        fn $test() {
            use crate::support::*;
            let texts = ["a", "b"];
            let lists: [$type; 3] = [
                texts.into(),
                texts.to_vec().into(),
                texts.into_iter().collect(),
            ];
            for list in lists {
                assert_eq!(written(&list), json($expected));
            }
        }
    };
}

/// A field that is absent reads as if it were given its default.
macro_rules! defaults {
    ($test:ident, $type:ty $(, ($absent:literal, $given:literal $(,)?))* $(,)?) => {
        #[test]
        fn $test() {
            use crate::support::*;
            $(
                let absent: $type = reads_back(&json($absent));
                let given: $type = read(&json($given));
                assert_eq!(format!("{absent:?}"), format!("{given:?}"));
            )*
        }
    };
}

/// Debug hides each secret field, also when the same JSON arrives as an unknown field.
macro_rules! secrets {
    ($test:ident, $type:ty, $example:literal $(,)?) => {
        #[test]
        fn $test() {
            use crate::support::*;
            let mut example = json($example);
            let value: $type = reads_back(&example);
            assert!(hides(&value, "REDACTED"), "{value:?}");
            example[LATER] = serde_json::json!([example]);
            let value: $type = reads_back(&example);
            assert!(hides(&value, LATER), "{value:?}");
        }
    };
}

/// Debug hides each secret param.
macro_rules! secret_params {
    ($test:ident, $type:ty, $params:expr $(,)?) => {
        #[test]
        fn $test() {
            let params: $type = $params;
            assert!(crate::support::hides(&params, "REDACTED"), "{params:?}");
        }
    };
}
