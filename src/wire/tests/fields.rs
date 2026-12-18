// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

#[test]
fn a_reply_that_fits_is_valid_and_goes_back_the_same() {
    let reply: Reply = read(&whole());
    assert_eq!(
        (reply.count, reply.inner.n, &reply.light),
        (3, 1, &Light::Red)
    );
    assert!(reply.rest.is_none());
    assert_eq!(problems(&reply), "");
    assert_eq!(written(&reply), whole());
}

#[test]
fn a_field_that_is_missing_or_does_not_fit_is_refused_or_left_empty_and_kept() {
    let cases = [
        ("count", None, "count: missing"),
        (
            "count",
            Some(json!(null)),
            "count: expected an integer, got null",
        ),
        (
            "count",
            Some(json!("3")),
            "count: expected an integer, got a string",
        ),
        (
            "count",
            Some(json!(3.5)),
            "count: expected an integer, got a number",
        ),
        (
            "count",
            Some(json!(u64::MAX)),
            "count: expected an integer, got a number",
        ),
        (
            "count",
            Some(json!(true)),
            "count: expected an integer, got a boolean",
        ),
        (
            "note",
            Some(json!(5)),
            "note: expected a string, got a number",
        ),
        (
            "label",
            Some(json!([1])),
            "label: expected a string, got an array",
        ),
        ("inner", None, "inner: missing"),
        (
            "inner",
            Some(json!(7)),
            "inner: expected an object, got a number",
        ),
        (
            "shapes",
            Some(json!("x")),
            "shapes: expected an array, got a string",
        ),
        (
            "tags",
            Some(json!({ "a": "x", "b": 7, "c": null })),
            "tags: expected an object of valid values, got an object",
        ),
        (
            "tags",
            Some(json!({ "a": "x", "b": "y", "c": 7 })),
            "tags: expected an object of valid values, got an object",
        ),
        (
            "shapes",
            Some(json!(null)),
            "shapes: expected an array, got null",
        ),
        ("at", None, "at: missing"),
        (
            "at",
            Some(json!("soon")),
            "at: expected a date and time such as 2026-11-01T00:00:00Z, got a string",
        ),
        (
            "type",
            Some(json!("other")),
            "type: a type that this version of the SDK does not know",
        ),
    ];
    for (key, value, problem) in cases {
        let json = with(key, value.clone());
        assert_eq!(refusal::<Reply>(&json), problem);
        let reply: Reply = lenient(&json);
        assert_eq!(problems(&reply), problem);
        assert_eq!(field(&reply, key), value, "{json}");
        assert_eq!(written(&reply), json);
        assert_eq!(written(&reply.clone()), json);
    }
    let json = with("type", Some(json!("later")));
    let reply: Reply = lenient(&json);
    let known = crate::wire::validate_known(reply.view())
        .unwrap_err()
        .to_string();
    assert_eq!(
        known,
        "type: expected the constant of its type, got a string"
    );
}

#[test]
fn every_plain_type_is_read_and_goes_back_the_same() {
    let value: Plain = read(&plain());
    assert_eq!(
        (value.flag, value.small, value.single, value.double),
        (true, -7, 4.4, 0.1)
    );
    assert_eq!(value.day, Date::from_ymd(2024, 2, 29).unwrap());
    assert_eq!(value.object["a"], json!([1]));
    assert_eq!(value.maybe_any, Some(json!([1, "two"])));
    assert_eq!(value.by_name["c"].n, 3);
    crate::wire::validate(value.view()).unwrap();
    assert_eq!(written(&value), plain());
}

#[test]
fn every_plain_type_says_what_it_expected() {
    for (key, value, expected) in [
        ("flag", json!("yes"), "a boolean, got a string"),
        ("small", json!("7"), "a 32-bit integer, got a string"),
        ("single", json!("4.4"), "a number, got a string"),
        ("double", json!([]), "a number, got an array"),
        (
            "day",
            json!(20_240_229),
            "a date such as 2026-11-01, got a number",
        ),
        (
            "day",
            json!("soon"),
            "a date such as 2026-11-01, got a string",
        ),
        (
            "numbers",
            json!([1, "two", 3]),
            "an array of valid items, got an array",
        ),
        ("object", json!([]), "an object, got an array"),
    ] {
        let mut json = plain();
        json[key] = value;
        assert_eq!(
            refusal::<Plain>(&json),
            format!("{key}: expected {expected}")
        );
        assert_eq!(written(&lenient::<Plain>(&json)), json);
    }
}

#[test]
fn a_missing_field_of_any_plain_type_is_written_once_it_is_assigned() {
    let mut value: Plain = lenient(&json!({}));
    assert_eq!(written(&value), json!({}));
    (value.flag, value.single, value.double) = (true, 1.0, 1.0);
    value.day = "2024-02-29".parse().unwrap();
    value
        .by_name
        .insert("a".to_owned(), read(&json!({ "n": 1 })));
    assert_eq!(
        written(&value),
        json!({
            "flag": true,
            "single": 1.0,
            "double": 1.0,
            "day": "2024-02-29",
            "by_name": { "a": { "n": 1 } },
        })
    );
}

#[test]
fn a_missing_object_is_written_once_it_holds_anything() {
    #[derive(Clone)]
    struct Options {
        n: Option<i32>,
        rest: Rest,
    }
    object! { both Options { n: optional } }
    #[derive(Clone)]
    struct Holder {
        options: Options,
        inner: Inner,
        rest: Rest,
    }
    object! { reply Holder { options: required, inner: required } }

    for json in [json!({ "later": 1 }), json!({ "n": "x" })] {
        let mut holder: Holder = lenient(&json!({}));
        holder.options = lenient(&json);
        assert_eq!(written(&holder), json!({ "options": json }));
    }
    let mut holder: Holder = lenient(&json!({}));
    holder.inner = read(&json!({ "n": 0 }));
    holder.options = holder.options.extra_field("a", 1).remove_field("a");
    assert_eq!(written(&holder), json!({ "inner": { "n": 0 } }));
}

#[test]
fn a_missing_kind_is_written_once_it_is_assigned() {
    #[derive(Clone)]
    struct Holder {
        shape: Shape,
        rest: Rest,
    }
    object! { reply Holder { shape: required } }

    let circle = json!({ "type": "circle", "radius": 0.0 });
    for (mut holder, json) in [
        (lenient(&json!({})), json!({})),
        (Holder::default(), json!({ "shape": { "type": "" } })),
    ] {
        assert_eq!(written(&holder), json);
        holder.shape = read(&circle);
        assert_eq!(written(&holder), json!({ "shape": circle }));
    }
}

#[test]
fn a_field_that_came_in_another_form_is_not_lacking() {
    for (json, has_required_fields) in [
        (whole(), true),
        (with("count", Some(json!("3"))), true),
        (with("count", None), false),
    ] {
        let reply: Reply = lenient(&json);
        assert_eq!(
            crate::wire::has_required_fields(reply.view()),
            has_required_fields,
            "{json}"
        );
    }
}

#[test]
fn an_absent_or_null_field_stays_so() {
    for json in [
        with("note", None),
        with("label", Some(json!(null))),
        with("speed", None),
    ] {
        let reply: Reply = read(&json);
        assert_eq!(problems(&reply), "", "{json}");
        assert_eq!(written(&reply), json);
    }
    assert_eq!(read::<Reply>(&with("note", None)), read(&whole()));
    assert_eq!(
        size_of::<Rest>(),
        8 + size_of::<u64>().max(size_of::<usize>())
    );
}

#[test]
fn a_missing_object_names_its_own_fields() {
    let reply: Reply = lenient(&with("inner", None));
    assert_eq!(problems(&reply.inner), "n: missing");
}

#[test]
fn a_default_stands_for_what_is_absent_or_null() {
    #[derive(Clone)]
    struct Counted {
        n: i64,
        on: bool,
        inner: Inner,
        rest: Rest,
    }
    object! {
        reply Counted {
            n: required.or("0"),
            on: required.or("false"),
            inner: required.or("{\"n\":2}"),
        }
    }

    for json in [json!({}), json!({ "n": null, "on": null, "inner": null })] {
        let counted: Counted = read(&json);
        assert_eq!((counted.n, counted.on, counted.inner.n), (0, false, 2));
        assert_eq!(written(&counted), json);
    }
    assert_eq!(
        refusal::<Counted>(&json!({ "n": "0" })),
        "n: expected an integer, got a string"
    );
    for speed in [None, Some(json!(null))] {
        assert_eq!(read::<Reply>(&with("speed", speed)).speed, Light::Green);
    }
}

#[test]
fn a_word_that_is_missing_or_no_text_is_refused_like_any_field() {
    for light in [json!(null), json!(5), json!({ "a": 1 }), json!(["red"])]
        .map(Some)
        .into_iter()
        .chain([None])
    {
        let json = with("light", light.clone());
        assert!(refusal::<Reply>(&json).starts_with("light: "), "{json}");
        let reply: Reply = lenient(&json);
        assert!(matches!(reply.light, Light::Unknown(_)) && reply.light == "");
        assert_eq!(field(&reply, "light"), light);
        assert_eq!(written(&reply), json);
        crate::wire::validate(reply.view()).unwrap_err();
    }
}

#[test]
fn a_constant_other_than_the_type_may_differ() {
    let json = json!({ "type": "nested", "sub": "dot", "extra": 5 });
    assert_eq!(written(&read::<Dot>(&json)), json);
    let json = json!({ "type": "nested", "sub": "dash" });
    assert_eq!(written(&read::<Dot>(&json)), json);
    assert_eq!(
        refusal::<Dot>(&json!({ "type": 5 })),
        "type: expected the constant of its type, got a number"
    );
}

#[test]
fn a_constant_reads_as_the_text_that_came() {
    for (sub, text) in [
        (json!("dot"), "dot"),
        (json!("dash"), "dash"),
        (json!(5), "dot"),
    ] {
        let dot: Dot = read(&json!({ "sub": sub }));
        assert_eq!(dot.rest.constant(Dot::SHAPE, "sub"), text);
    }
}

#[test]
fn an_optional_constant_may_be_null() {
    let json = json!({ "type": "nested", "sub": "dot", "extra": null });
    let dot: Dot = read(&json);
    crate::wire::validate_known(dot.view()).unwrap();
    assert_eq!(written(&dot), json);
}

#[test]
fn an_option_holds_nothing_of_another_kind() {
    #[derive(Clone)]
    struct Holder {
        maybe: Option<Circle>,
        lights: Vec<Light>,
        rest: Rest,
    }
    object! { reply Holder { maybe: optional, lights: required } }

    let json = json!({ "maybe": { "type": "star" }, "lights": [null, "red", 5] });
    let holder: Holder = lenient(&json);
    assert!(holder.maybe.is_none() && matches!(holder.lights[0], Light::Unknown(_)));
    assert_eq!(written(&holder), json);
    assert_eq!(
        InvalidFields(crate::wire::reported_fields(holder.view())).to_string(),
        "maybe: a type that this version of the SDK does not know; \
         lights[0]: expected a string, got null; lights[2]: expected a string, got a number"
    );
    assert_eq!(
        refusal::<Holder>(&json!({ "maybe": { "type": "circle" }, "lights": [] })),
        "maybe.radius: missing"
    );
    let holder: Holder = read(&json!({ "maybe": { "type": "star" }, "lights": [] }));
    crate::wire::validate(holder.view()).unwrap();
    crate::wire::validate_known(holder.view()).unwrap_err();
}

#[test]
fn a_reply_made_in_code_has_all_of_its_fields() {
    let reply = Reply::default();
    assert_eq!(problems(&reply), "");
    assert_eq!((&reply.speed, reply.inner.n), (&Light::Green, 0));
    let json = written(&reply);
    assert_eq!(
        (&json["count"], &json["inner"]),
        (&json!(0), &json!({ "n": 0 }))
    );
    assert_eq!(read::<Reply>(&json), reply);
}

#[test]
fn a_missing_constant_passes_and_is_written() {
    let reply: Reply = read(&with("type", None));
    let error = crate::wire::validate(reply.view()).unwrap_err();
    assert_eq!(error.to_string(), "type: missing");
    let error = crate::wire::validate_known(reply.view()).unwrap_err();
    assert_eq!(error.to_string(), "type: missing");
    assert_eq!(written(&reply), whole());
}

#[test]
fn a_value_that_is_assigned_is_the_one_written() {
    let mut reply: Reply = lenient(&with("count", Some(json!("many"))));
    reply.count = 4;
    assert_eq!(written(&reply)["count"], 4);
    assert_eq!(problems(&reply), "");
    let mut reply: Reply = lenient(&with("inner", None));
    reply.inner.n = 2;
    assert_eq!(written(&reply)["inner"], json!({ "n": 2 }));
    let mut reply: Reply = read(&with("label", Some(json!(null))));
    reply.label = Some(String::new());
    assert_eq!(written(&reply)["label"], "");
    let mut reply: Reply = read(&with("speed", None));
    reply.speed = Light::Red;
    assert_eq!(written(&reply)["speed"], "red");
}

#[test]
fn fields_without_a_name_are_kept_and_found() {
    let json = with("later", Some(json!({ "n": [1] })));
    let reply: Reply = read(&json);
    assert_eq!(problems(&reply), "");
    assert_eq!(reply.rest.unknown_fields().len(), 1);
    assert_eq!(field(&reply, "later"), Some(json!({ "n": [1] })));
    assert_eq!(field(&reply, "inner"), Some(json!({ "n": 1 })));
    assert_eq!(field(&reply, "type"), Some(json!("reply")));
    assert_eq!(field(&reply, "note"), Some(json!(null)));
    assert_eq!(
        (field(&reply, "label"), field(&reply, "nothing")),
        (None, None)
    );
    assert_eq!(written(&reply), json);
    assert_ne!(reply, read(&whole()));
    assert_ne!(read::<Reply>(&whole()), reply);
}

#[test]
fn an_option_that_holds_a_value_differs_from_one_that_holds_none() {
    let (none, some) = (
        read::<Reply>(&whole()),
        read(&with("label", Some(json!("")))),
    );
    assert_ne!(none, some);
    assert_ne!(some, none);
}

#[test]
fn members_of_other_kinds_differ_whatever_their_fields_hold() {
    let [dot, circle] = [
        json!({ "type": "nested", "sub": "dot" }),
        json!({ "type": "circle", "radius": 0.0 }),
    ]
    .map(|shape| read::<Reply>(&with("shapes", Some(json!([shape])))));
    assert_ne!(dot, circle);
}

#[test]
fn of_a_key_that_comes_twice_the_last_value_holds() {
    let text = r#"{"count":"x","count":2,"shapes":[1],"shapes":[2,3],"inner":{"n":1,"a":1},"inner":{},"b":1,"b":2}"#;
    let reply: Reply = crate::wire::from_str(text).unwrap();
    let json: Value = serde_json::from_str(text).unwrap();
    assert_eq!(reply, lenient(&json));
    assert_eq!((reply.count, reply.shapes.len(), reply.inner.n), (2, 2, 0));

    let text =
        r#"{"count":2,"count":"x","light":"red","light":1,"at":"2026-01-01T00:00:00Z","at":1}"#;
    let reply: Reply = crate::wire::from_str(text).unwrap();
    assert_eq!(reply, lenient(&serde_json::from_str(text).unwrap()));
    let text = r#"{"flag":true,"flag":1,"single":2,"single":"x","double":2,"double":"x",
        "day":"2024-02-29","day":1,"by_name":{"a":{"n":1,"later":1},"a":{}}}"#;
    let value: Plain = crate::wire::from_str(text).unwrap();
    assert_eq!(value, lenient(&serde_json::from_str(text).unwrap()));
    assert_eq!(
        serde_json::from_str::<Inner>(r#"{"n":"x","n":1}"#)
            .unwrap()
            .n,
        1
    );
    serde_json::from_str::<Inner>(r#"{"n":1,"n":"x"}"#).unwrap_err();
}

#[test]
fn the_order_of_keys_that_do_not_fit_makes_no_difference() {
    let read = |text| crate::wire::from_str::<Reply>(text).unwrap();
    assert_eq!(
        read(r#"{"count":"x","light":1}"#),
        read(r#"{"light":1,"count":"x"}"#)
    );
}

#[test]
fn a_float_goes_back_digit_for_digit() {
    let text = r#"{"type":"circle","radius":-100.29490799796011,"later":-100.29490799796011}"#;
    let circle: Circle = serde_json::from_str(text).unwrap();
    assert_eq!(serde_json::to_string(&circle).unwrap(), text);
}

#[test]
fn what_is_not_an_object_is_not_a_struct() {
    for text in ["[1]", "\"a\"", "null", "3"] {
        let error = serde_json::from_str::<Reply>(text).unwrap_err().to_string();
        assert!(error.starts_with("expected an object, got "), "{error}");
    }
    assert!(
        serde_json::from_str::<Reply>(r#"{"shapes":[{"type":"circle","#)
            .unwrap_err()
            .is_eof()
    );
    assert!(crate::wire::fill_from_str(&mut <Reply as Wire>::empty(), "{} x").is_err());
    assert!(crate::wire::from_slice::<Reply>(b"{} x").is_err());
}

#[test]
fn one_item_that_does_not_fit_makes_the_list_invalid() {
    let json = json!([{ "n": 1, "later": true }, {}, 5, { "n": 2 }]);
    assert_eq!(refusal::<Loose>(&json), "does not match any variant");
    let Loose::Unknown(unknown) = lenient(&json) else {
        panic!("no member holds it")
    };
    assert_eq!(*unknown.as_json(), json);
}

#[test]
fn a_list_with_an_item_of_another_kind_makes_its_union_unknown() {
    #[derive(Clone, Debug, PartialEq)]
    enum Found {
        Circles(Vec<Circle>),
        Text(String),
        Unknown(UnknownVariant),
    }
    union_enum! { reply Found { Circles, Text } }

    let json = json!([{ "type": "circle", "radius": 1.0 }, { "type": "star" }]);
    let found: Found = read(&json);
    assert!(matches!(found, Found::Unknown(_)), "{found:?}");
    assert_eq!(written(&found), json);
    assert_eq!(
        refusal::<Found>(&json!([{ "type": "circle" }])),
        "[0].radius: missing"
    );
}

#[test]
fn a_field_or_a_value_of_another_kind_makes_its_union_unknown() {
    #[derive(Clone)]
    struct Frame {
        one: Circle,
        named: BTreeMap<String, Circle>,
        rest: Rest,
    }
    object! { reply Frame ["type" = "frame"] { one: required, named: required } }
    #[derive(Clone, Debug, PartialEq)]
    enum Framed {
        Frame(Frame),
        Unknown(UnknownVariant),
    }
    kind!(Framed, "type");
    union_enum! { reply Framed by "type" { Frame = "frame" } }

    let circle = json!({ "type": "circle", "radius": 1.0 });
    let star = json!({ "type": "star" });
    for (one, named, expected) in [
        (&circle, json!({ "a": circle }), "Frame"),
        (
            &json!({ "type": "circle" }),
            json!({ "a": circle }),
            "Frame",
        ),
        (&star, json!({}), "Unknown"),
        (&circle, json!({ "a": star }), "Unknown"),
    ] {
        let json = json!({ "type": "frame", "one": one, "named": named });
        assert_eq!(variant::<Framed>(&json), expected, "{json}");
    }

    let framed: Framed = read(&json!({ "type": "frame", "one": star, "named": {} }));
    crate::wire::validate(framed.view()).unwrap();
    assert_eq!(
        InvalidFields(crate::wire::reported_fields(framed.view())).to_string(),
        "contains a type that this version of the SDK does not know"
    );
}

#[test]
fn an_optional_reply_of_another_kind_is_kept_when_it_is_read_leniently() {
    let json = json!({ "type": "star", "points": 5 });
    for is_lenient in [false, true] {
        let mut reply: Option<Circle> = None;
        let decoded = crate::wire::fill_from_str(&mut reply, &json.to_string()).unwrap();
        let result = decoded.into_result(is_lenient, "Circle", || None);
        assert_eq!(result.is_ok(), is_lenient);
        assert_eq!(written(&reply), json);
    }
}
