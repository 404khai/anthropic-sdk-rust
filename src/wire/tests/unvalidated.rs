// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::{Circle, Inner, Light, Reply, Shape, whole, with, written};
use crate::{
    Nullable, Unvalidated,
    error::ParseJsonError,
    unvalidated::{Head, JsonSlice},
    wire::{Rest, object},
};

#[derive(Clone)]
struct Holder {
    shape: Shape,
    counts: Vec<i64>,
    rest: Rest,
}

object! { reply Holder { shape: required => Unvalidated<Shape>, counts: required => Vec<i64> } }

fn unvalidated<T: crate::types::Reply>(json: &Value) -> Unvalidated<T> {
    json.to_string().parse().unwrap()
}

fn fault<T>(read: Result<T, ParseJsonError>) -> String {
    let error = read.err();
    let fields = error.iter().flat_map(ParseJsonError::invalid_fields);
    let fields: Vec<_> = fields.map(ToString::to_string).collect();
    fields.join("; ")
}

#[test]
fn try_into_validates() {
    let reply: Unvalidated<Reply> = unvalidated(&whole());
    assert_eq!(
        Reply::try_from(reply.clone()).unwrap(),
        reply.to_checked().unwrap()
    );
    let shape: Result<Shape, _> = unvalidated::<Shape>(&json!({ "type": "circle" })).try_into();
    assert!(fault(shape).starts_with("radius"));
}

#[test]
fn the_getter_of_a_nullable_field_tells_null_from_missing() {
    #[derive(Clone)]
    struct Limited {
        limit: Nullable<i64>,
        rest: Rest,
    }
    object! { reply Limited { limit: optional.or_null() => Nullable<i64> } }

    for (json, limit) in [
        (json!({ "limit": 3 }), Nullable::Some(3)),
        (json!({ "limit": null }), Nullable::Null),
        (json!({}), Nullable::Unset),
    ] {
        assert_eq!(unvalidated::<Limited>(&json).limit().unwrap(), limit);
    }
}

#[test]
fn a_getter_gives_what_its_field_would_hold() {
    let reply: Unvalidated<Reply> = unvalidated(&whole());
    let valid = reply.to_checked().unwrap();
    assert_eq!(reply.count().unwrap(), valid.count);
    assert_eq!(
        (reply.note().unwrap(), reply.label().unwrap()),
        (None, None)
    );
    assert_eq!(reply.inner().unwrap().n().unwrap(), 1);
    assert_eq!(reply.light().unwrap(), Light::Red);
    assert_eq!(reply.tags().unwrap(), valid.tags);
    assert_eq!(reply.at().unwrap(), valid.at);
    assert_eq!(reply.token().unwrap(), "t");
    let shapes = reply.shapes().unwrap();
    assert_eq!(shapes[0].as_json_str(), whole()["shapes"][0].to_string());
    assert_eq!(shapes[0].to_checked().unwrap(), valid.shapes[0]);
}

#[test]
fn a_getter_fails_when_its_field_is_invalid_and_the_others_do_not() {
    let others = [
        json!(null),
        json!(true),
        json!(1),
        json!(1.5),
        json!("x"),
        json!([]),
        json!({ "n": 1 }),
    ];
    for key in whole()
        .as_object()
        .unwrap()
        .keys()
        .filter(|key| *key != "type")
    {
        for other in others.iter().cloned().map(Some).chain([None]) {
            let reply: Unvalidated<Reply> = unvalidated(&with(key, other));
            let faults = [
                fault(reply.count()),
                fault(reply.note()),
                fault(reply.label()),
                fault(reply.inner()),
                fault(reply.light()),
                fault(reply.speed()),
                fault(reply.shapes()),
                fault(reply.tags()),
                fault(reply.at()),
                fault(reply.token()),
            ];
            let path = |fault: &str| fault.split([':', '.']).next().unwrap().to_owned();
            let whole = fault(reply.to_checked());
            assert_eq!(
                path(&faults.concat()),
                path(&whole),
                "{}",
                reply.as_json_str()
            );
        }
    }
}

#[test]
fn a_getter_names_the_item_that_does_not_fit() {
    let reply: Unvalidated<Reply> = unvalidated(&with("tags", Some(json!({ "a": "x", "b": 7 }))));
    assert_eq!(
        fault(reply.tags()),
        "tags.b: expected a string, got a number"
    );
    let counts: Unvalidated<Holder> = unvalidated(&json!({ "counts": [1, "two"] }));
    assert_eq!(
        fault(counts.counts()),
        "counts[1]: expected an integer, got a string"
    );
}

#[test]
fn a_getter_of_a_list_or_a_map_says_what_came_in_its_place() {
    let shapes: Unvalidated<Reply> = unvalidated(&with("shapes", Some(json!({}))));
    assert_eq!(fault(shapes.shapes()), fault(shapes.to_checked()));
    let tags: Unvalidated<Reply> = unvalidated(&with("tags", Some(json!([]))));
    assert_eq!(fault(tags.tags()), fault(tags.to_checked()));
}

#[test]
fn a_getter_fails_for_a_kind_that_is_missing() {
    let holder: Unvalidated<Holder> = unvalidated(&json!({ "counts": [] }));
    assert_eq!(fault(holder.shape()), "shape: missing");
    for shape in [json!(null), json!(5)] {
        let holder: Unvalidated<Holder> = unvalidated(&json!({ "shape": shape, "counts": [] }));
        holder.shape().unwrap().to_checked().unwrap_err();
    }
}

#[test]
fn an_optional_list_or_map_with_a_newer_kind_is_none() {
    #[derive(Clone)]
    struct Circles {
        list: Option<Vec<Circle>>,
        map: Option<BTreeMap<String, Circle>>,
        rest: Rest,
    }
    object! {
        reply Circles {
            list: optional => Option<Vec<Unvalidated<Circle>>>,
            map: optional => Option<BTreeMap<String, Unvalidated<Circle>>>,
        }
    }

    let json = json!({ "list": [{ "type": "star" }], "map": { "a": { "type": "star" } } });
    let circles: Unvalidated<Circles> = unvalidated(&json);
    let valid = circles.to_checked().unwrap();
    assert!(valid.list.is_none() && valid.map.is_none());
    assert_eq!(written(&valid), json);
    assert!(circles.list().unwrap().is_none() && circles.map().unwrap().is_none());
}

#[test]
fn a_getter_leaves_what_is_inside_for_later() {
    let reply: Unvalidated<Reply> = unvalidated(&with("inner", Some(json!({}))));
    assert_eq!(fault(reply.to_checked()), "inner.n: missing");
    let inner = reply.inner().unwrap();
    assert_eq!(fault(inner.n()), "n: missing");
    let error = inner.to_checked().unwrap_err();
    assert_eq!(error.raw_text(), "{}");
    assert!(error.unvalidated::<Inner>().is_some() && error.unvalidated::<Reply>().is_none());
}

#[test]
fn a_getter_takes_the_default_and_the_unknown_word() {
    for nothing in [None, Some(json!(null))] {
        let reply: Unvalidated<Reply> = unvalidated(&with("speed", nothing.clone()));
        assert_eq!(reply.speed().unwrap(), Light::Green);
        let reply: Unvalidated<Reply> = unvalidated(&with("light", nothing));
        assert!(fault(reply.light()).starts_with("light: "));
    }
    let reply: Unvalidated<Reply> = unvalidated(&with("speed", Some(json!("blue"))));
    assert_eq!(reply.speed().unwrap(), reply.to_checked().unwrap().speed);
    let reply: Unvalidated<Reply> = unvalidated(&with("speed", Some(json!(5))));
    assert!(fault(reply.speed()).starts_with("speed: "));
}

#[test]
fn a_kind_is_told_without_reading_the_rest() {
    let shape: Unvalidated<Shape> = unvalidated(&json!({ "radius": "wide", "type": "circle" }));
    assert_eq!(shape.kind(), "circle");
    let circle = shape.as_circle().unwrap();
    assert_eq!(
        fault(circle.radius()),
        "radius: expected a number, got a string"
    );
    assert!(circle.inside().unwrap().is_none());
    for (json, kind) in [
        (json!({ "type": "star" }), "star"),
        (json!({ "type": 5 }), ""),
        (json!({}), ""),
        (json!("circle"), ""),
        (json!(null), ""),
    ] {
        let shape: Unvalidated<Shape> = unvalidated(&json);
        assert_eq!(shape.kind(), kind);
        assert!(shape.as_circle().is_none());
        assert!(matches!(shape.lenient(), Shape::Unknown(_)));
        assert_eq!(shape.to_checked().is_err(), kind.is_empty());
    }
}

#[test]
fn a_key_is_found_however_it_is_written() {
    let text = " {\t\"\\u006e\"\n:\r\n1 , \"}\" : \"n\" , \"later\":[ {\"n\":3} ] }\n";
    let inner: Unvalidated<Inner> = text.parse().unwrap();
    assert_eq!(inner.as_json_str(), text.trim());
    assert_eq!(inner.n().unwrap(), 1);
    let json = serde_json::to_value(&inner).unwrap();
    assert_eq!(json["later"], json!([{ "n": 3 }]));
    assert_eq!((&json["}"], &json["m"]), (&json!("n"), &Value::Null));
}

#[test]
fn of_a_key_that_comes_twice_the_last_value_holds() {
    let inner: Unvalidated<Inner> = r#"{"n":"x","n":2}"#.parse().unwrap();
    assert_eq!((inner.n().unwrap(), inner.to_checked().unwrap().n), (2, 2));
    assert_eq!(written(&inner), json!({ "n": 2 }));
}

#[test]
fn what_is_not_an_object_has_no_fields() {
    for (text, found) in [
        ("[1]", "an array"),
        ("\"n\"", "a string"),
        ("null", "null"),
        ("-3", "a number"),
        ("false", "a boolean"),
    ] {
        let inner: Unvalidated<Inner> = text.parse().unwrap();
        let problem = format!("expected an object, got {found}");
        assert_eq!(
            (fault(inner.n()), fault(inner.to_checked())),
            (problem.clone(), problem)
        );
        assert_eq!(inner.lenient().n, 0);
    }
}

#[test]
fn what_is_not_json_is_refused() {
    for text in ["", " ", "{", "{} {}", "{\"n\":1,}", "nul"] {
        let error = text.parse::<Unvalidated<Inner>>().unwrap_err();
        assert!(error.invalid_fields().is_empty() && error.unvalidated::<Inner>().is_none());
        assert_eq!(error.raw_text(), text);
        let says_empty = error.to_string() == "could not parse the JSON: it is empty";
        assert_eq!(says_empty, text.trim().is_empty(), "{error}");
    }
}

#[test]
fn the_error_for_a_type_of_the_caller_holds_the_reply_only_if_it_is_json() {
    for (text, is_json) in [(r#"{"n":1}"#, true), (r#"{"n":"#, false)] {
        let source = serde_json::from_str::<u8>(text).unwrap_err();
        let error = ParseJsonError::custom(source, JsonSlice::new(text.to_owned(), None));
        assert_eq!(error.unvalidated::<Inner>().is_some(), is_json, "{text}");
    }
}

#[test]
fn what_is_nested_too_deeply_fails_where_it_is_read() {
    let depth = 100_000;
    let deep = format!("{}{}", "[".repeat(depth), "]".repeat(depth));
    let circle: Unvalidated<Circle> = format!(r#"{{"inside":{deep},"radius":1}}"#)
        .parse()
        .unwrap();
    assert!((circle.radius().unwrap() - 1.0).abs() < f64::EPSILON);
    let inside = circle.inside().unwrap().unwrap();
    assert_eq!((inside.kind().as_str(), inside.as_json_str()), ("", &*deep));
    circle.to_checked().unwrap_err();
    drop((circle.lenient(), inside.lenient()));
    serde_json::to_string(&circle).unwrap_err();
}

#[test]
fn the_error_says_why_serde_json_refused_the_text() {
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for (later, reason) in [("1e999", "out of range"), (&*deep, "recursion limit")] {
        let text = format!(r#"{{"type":"circle","radius":1,"later":{later}}}"#);
        let circle: Unvalidated<Circle> = text.parse().unwrap();
        let error = circle.to_checked().unwrap_err();
        assert!(error.invalid_fields().is_empty());
        assert!(error.to_string().contains(reason), "{error}");
        assert_eq!(error.raw_text(), text);
        assert_eq!(circle.invalid_fields().len(), 1);
    }

    let (head, ()) = http::Response::new(()).into_parts();
    let text = r#"{"shape":{"type":"circle","radius":1,"later":1e999},"counts":[]}"#;
    let json = JsonSlice::new(text.to_owned(), Some(Head::of(&head)));
    let reply: Unvalidated<Holder> = json.body().unvalidated();
    let errors = [
        reply.to_checked().unwrap_err(),
        reply.shape().unwrap().to_checked().unwrap_err(),
    ];
    for (error, subject) in errors.into_iter().zip(["the response", "the JSON"]) {
        assert!(error.to_string().contains(subject), "{error}");
    }
}

/// Circles inside each other.
fn circles(depth: usize) -> String {
    let circle = r#"{"type":"circle","radius":1,"inside":"#;
    format!("{}null{}", circle.repeat(depth), "}".repeat(depth))
}

#[test]
fn a_type_that_holds_itself_too_deeply_is_an_error() {
    let deep = circles(100_000);
    serde_json::from_str::<Circle>(&deep).unwrap_err();
    crate::wire::from_str::<Circle>(&deep).unwrap_err();
}

#[test]
fn the_deepest_json_that_is_allowed_fits_a_small_stack() {
    let deep = format!("{}1{}", r#"{"a":"#.repeat(120), "}".repeat(120));
    for (shape, mebibytes, is_valid) in [
        (
            format!(r#"{{"type":"circle","radius":1,"later":{deep}}}"#),
            1,
            true,
        ),
        (format!(r#"{{"type":"later","later":{deep}}}"#), 1, true),
        (format!(r#"{{"type":"circle","radius":{deep}}}"#), 1, false),
        (circles(120), 2, true),
    ] {
        let work = move || {
            let read: Unvalidated<Shape> = shape.parse().unwrap();
            let value = read.lenient();
            drop((format!("{value:#?}"), value.clone() == value, json!(value)));
            read.to_checked().is_ok()
        };

        let thread = std::thread::Builder::new().stack_size(mebibytes << 20);

        assert_eq!(thread.spawn(work).unwrap().join().unwrap(), is_valid);
    }
}

#[test]
fn it_is_made_of_a_value_and_goes_through_serde() {
    let json = with("count", Some(json!("many")));
    let reply: Unvalidated<Reply> = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(written(&reply), json);
    let again = Unvalidated::from(&reply.lenient());
    assert_eq!(written(&again), json);
    assert_eq!(fault(again.to_checked()), fault(reply.count()));
}

#[test]
fn neither_it_nor_its_error_shows_a_value() {
    let json = with("api-token", Some(json!(["hunter2"])));
    let reply: Unvalidated<Reply> = unvalidated(&json);
    let size = json.to_string().len();
    assert_eq!(
        format!("{reply:?}"),
        format!("Unvalidated<Reply>({size} bytes)")
    );
    for error in [reply.token().unwrap_err(), reply.to_checked().unwrap_err()] {
        let shown = format!("{error} {error:?} {:?}", error.invalid_fields());
        assert!(
            shown.starts_with("not a valid Reply: api-token: expected a string, got an array")
                && !shown.contains("hunter2"),
            "{shown}"
        );
    }
}

#[test]
fn invalid_fields_include_the_tolerated_ones() {
    let mut json = with("count", Some(json!("many")));
    json["light"] = json!(5);
    for (json, expected) in [
        (whole(), &[][..]),
        (json, &["count", "light"][..]),
        (json!([1]), &[""][..]),
    ] {
        let fields = unvalidated::<Reply>(&json).invalid_fields();
        let paths: Vec<_> = fields
            .iter()
            .map(crate::error::InvalidField::path)
            .collect();
        assert_eq!(paths, expected, "{json}");
    }
}

#[test]
fn the_error_for_an_object_without_its_kind_holds_the_reply() {
    let shape: Unvalidated<Shape> = unvalidated(&json!({ "radius": 1 }));
    let error = shape.to_checked().unwrap_err();
    let again = error.unvalidated::<Shape>().expect("the reply");
    assert_eq!(written(&again.lenient()), json!({ "radius": 1 }));

    let reply: Unvalidated<Reply> = unvalidated(&json!([]));
    assert!(
        reply
            .to_checked()
            .unwrap_err()
            .unvalidated::<Reply>()
            .is_none()
    );
}

#[test]
fn a_body_whose_error_is_text_is_an_error_body() {
    let json = json!({ "type": "error", "error": "Down" }).to_string();
    let body: Unvalidated<Shape> = JsonSlice::new(json, None).body().unvalidated();
    assert_eq!(
        fault(body.to_checked()),
        "the value is an API error response"
    );

    let json = json!({ "type": "error", "error": null }).to_string();
    let body: Unvalidated<Shape> = JsonSlice::new(json, None).body().unvalidated();
    assert!(body.to_checked().is_ok());
}
