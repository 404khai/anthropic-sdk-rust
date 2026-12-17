// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

#[test]
fn a_kind_is_found_wherever_its_tag_is() {
    for text in [
        r#"{"type":"circle","radius":2.0,"later":1}"#,
        r#"{"radius":2.0,"type":"circle","later":1}"#,
        r#"{"later":1,"radius":2.0,"type":"circle"}"#,
    ] {
        let shape: Shape = serde_json::from_str(text).unwrap();
        let Shape::Circle(circle) = &shape else {
            panic!("{shape:?}");
        };
        assert_eq!((shape.kind(), circle.radius), ("circle", 2.0));
        assert_eq!(
            written(&shape),
            serde_json::from_str::<Value>(text).unwrap()
        );
    }
}

#[test]
fn only_the_tag_names_a_kind() {
    for (text, kind) in [
        (
            r#"{"later":"nested","radius":2.0,"type":"circle"}"#,
            "Circle",
        ),
        (
            r#"{"later":"circle","radius":2.0,"type":"star"}"#,
            "Unknown",
        ),
    ] {
        let shape: Shape = serde_json::from_str(text).unwrap();
        assert!(format!("{shape:?}").starts_with(kind), "{shape:?}");
        assert_eq!(
            written(&shape),
            serde_json::from_str::<Value>(text).unwrap()
        );
    }
}

#[test]
fn a_known_kind_that_does_not_fit_is_refused_or_keeps_its_kind() {
    let json = json!({ "type": "circle", "radius": { "wide": true } });
    let problem = "radius: expected a number, got an object";
    assert_eq!(refusal::<Shape>(&json), problem);
    let shape: Shape = lenient(&json);
    assert!(matches!(shape, Shape::Circle(_)));
    assert_eq!(problems(&shape), problem);
    assert_eq!(field(&shape, "radius"), Some(json!({ "wide": true })));
    assert_eq!(written(&shape), json);
}

#[test]
fn json_that_is_tried_has_to_be_known_at_any_depth() {
    let tried = crate::wire::try_from_value::<Shape>;
    let later = json!({ "type": "circle", "radius": 2.0, "inside": null, "later": 1 });
    assert_eq!(written(&tried(&later).unwrap()), later);
    for (json, path) in [
        (json!(null), ""),
        (json!({ "type": "star", "key": "hush" }), ""),
        (json!({ "type": "circle", "key": "hush" }), "radius"),
        (json!({ "type": "circle", "radius": "hush" }), "radius"),
        (
            json!({ "type": "circle", "radius": 1.0, "inside": { "type": "star" } }),
            "inside",
        ),
    ] {
        let error = tried(&json).unwrap_err();
        assert_eq!(error.invalid_fields()[0].path(), path);
        assert!(!format!("{error} {error:?}").contains("hush"));
    }
}

#[test]
fn json_that_is_tried_as_a_struct_has_to_be_an_object() {
    for json in [json!("hush"), json!(null), json!([1])] {
        let error = crate::wire::try_from_value::<Circle>(&json).unwrap_err();
        assert_eq!(error.invalid_fields()[0].path(), "");
        assert!(!format!("{error} {error:?}").contains("hush"));
    }
}

#[test]
fn a_field_of_an_unknown_kind_is_read_as_a_type() {
    use crate::wire::valid_value;
    let json = json!({
        "at": "2026-11-01T00:00:00Z",
        "tags": ["a"],
        "inside": { "type": "circle", "radius": 2.0 },
        "newer": { "type": "moon" },
        "broken": { "type": "circle", "radius": "wide" },
        "nothing": null,
    });
    let at = valid_value::<Timestamp>(&json["at"]).unwrap();
    assert_eq!(at.to_string(), "2026-11-01T00:00:00Z");
    assert_eq!(valid_value::<Vec<String>>(&json["tags"]).unwrap(), ["a"]);
    let kind = |name: &str| valid_value::<Shape>(&json[name]).map(|shape| shape.kind().to_owned());
    assert_eq!(kind("inside").as_deref(), Some("circle"));
    assert_eq!(kind("newer").as_deref(), Some("moon"));
    for name in ["broken", "nothing", "missing", "at", "tags"] {
        assert_eq!(kind(name), None, "{name}");
    }
    assert_eq!(valid_value::<i64>(&json!(3.0)), Some(3));
    assert_eq!(valid_value::<i64>(&json!(null)), None);
    assert_eq!(valid_value::<Circle>(&json["newer"]), None);
    assert_eq!(valid_value::<Vec<String>>(&json["at"]), None);
    assert_eq!(valid_value::<Timestamp>(&json["tags"]), None);
}

#[test]
fn an_unknown_kind_is_kept_whole() {
    let cases = [
        (
            json!({ "type": "star", "points": 5 }),
            "star",
            "not a known kind",
        ),
        (
            json!({ "points": 5, "type": "star", "z": [1] }),
            "star",
            "not a known kind",
        ),
        (
            json!({ "points": 5 }),
            "",
            "expected an object with a `type`",
        ),
        (json!({ "type": 5 }), "", "expected an object with a `type`"),
        (json!({}), "", "expected an object with a `type`"),
        (json!("star"), "", "expected an object with a `type`"),
        (json!([1]), "", "expected an object with a `type`"),
        (json!(null), "", "expected an object with a `type`"),
    ];
    for (json, kind, problem) in cases {
        let shape: Shape = lenient(&json);
        assert!(matches!(shape, Shape::Unknown(_)), "{json}");
        assert_eq!(shape.kind(), kind);
        assert_eq!(field(&shape, "points"), json.get("points").cloned());
        assert_eq!(
            crate::wire::validate(shape.view()).is_ok(),
            !kind.is_empty()
        );
        assert_eq!(
            crate::wire::validate_known(shape.view())
                .unwrap_err()
                .to_string(),
            problem
        );
        assert_eq!(written(&shape), json);
        assert_eq!(from_value::<Shape>(json), shape);
    }
}

#[test]
fn a_field_whose_kind_cannot_be_told_is_faulty() {
    #[derive(Clone)]
    struct Holder {
        loose: Loose,
        rest: Rest,
    }
    object! { reply Holder { loose: required } }

    for (inside, invalid) in [
        (json!({ "points": 5 }), &["inside"][..]),
        (json!({ "type": 5 }), &["inside"]),
        (json!({ "type": "star" }), &[]),
    ] {
        let json = json!({ "type": "circle", "radius": 1.0, "inside": inside });
        assert_eq!(
            faulty_field_names(lenient::<Circle>(&json).view()),
            invalid,
            "{json}"
        );
    }
    for (loose, invalid) in [
        (json!(null), &["loose"][..]),
        (json!(true), &["loose"]),
        (json!(1), &[]),
    ] {
        let json = json!({ "loose": loose });
        assert_eq!(
            faulty_field_names(lenient::<Holder>(&json).view()),
            invalid,
            "{json}"
        );
    }
}

#[test]
fn a_union_without_a_tag_is_invalid_for_what_no_newer_form_can_be() {
    #[derive(Clone, Debug, PartialEq)]
    enum Single {
        Text(String),
        Unknown(UnknownVariant),
    }
    union_enum! { request Single { Text } }

    for (json, passes) in [
        (json!({ "later": 1 }), true),
        (json!([5]), true),
        (json!(null), true),
        (json!(true), false),
    ] {
        assert_eq!(refusal::<Single>(&json).is_empty(), passes, "{json}");
    }
    let has_its_list = from_value::<Loose>(json!([5]));
    crate::wire::validate(has_its_list.view()).unwrap_err();
}

#[test]
fn a_newer_kind_is_not_read_as_the_member_without_a_constant() {
    #[derive(Clone, Debug, PartialEq)]
    enum OneKind {
        Circle(Circle),
        Pair(Pair),
        Unknown(UnknownVariant),
    }
    union_enum! { both OneKind { Circle, Pair } }
    #[derive(Clone, Debug, PartialEq)]
    enum Kinds {
        Shape(Shape),
        Pair(Pair),
        Unknown(UnknownVariant),
    }
    union_enum! { both Kinds { Shape, Pair } }

    let star = json!({ "type": "star", "points": 5, "m": 1 });
    assert!(matches!(read(&star), OneKind::Unknown(_)));
    assert!(matches!(read(&star), Kinds::Unknown(_)));
    assert_eq!(written(&read::<Kinds>(&star)), star);
    let pair = json!({ "type": "star", "n": 1 });
    assert!(matches!(read(&pair), OneKind::Pair(_)));
    assert_eq!(refusal::<OneKind>(&json!({ "m": 1 })), "n: missing");
}

#[test]
fn a_newer_kind_is_not_read_as_the_member_that_lists_its_kinds() {
    #[derive(Clone)]
    struct Lamp {
        r#type: Light,
        watts: i32,
        volts: Option<f64>,
        rest: Rest,
    }
    object! { both Lamp { r#type: required, watts: required, volts: optional } }
    #[derive(Clone, Debug, PartialEq)]
    enum Thing {
        Circle(Circle),
        Lamp(Lamp),
        Unknown(UnknownVariant),
    }
    union_enum! { both Thing { Circle, Lamp } }

    let star = json!({ "type": "star", "volts": 5 });
    assert!(matches!(read(&star), Thing::Unknown(kind) if *kind.as_json() == star));
    let blue = json!({ "type": "blue", "watts": 5 });
    assert!(matches!(read(&blue), Thing::Lamp(_)));
    assert_eq!(
        refusal::<Thing>(&json!({ "type": "red" })),
        "watts: missing"
    );
}

#[test]
fn a_request_may_hold_a_list_with_an_item_of_a_newer_kind() {
    #[derive(Clone, Debug, PartialEq)]
    enum Found {
        Circles(Vec<Circle>),
        Unknown(UnknownVariant),
    }
    union_enum! { request Found { Circles } }

    let json = json!([{ "type": "circle", "radius": 1.0 }, { "type": "star" }]);
    let found: Found = read(&json);
    assert_eq!(written(&found), json);
    crate::wire::validate(found.view()).unwrap();
    crate::wire::validate_known(found.view()).unwrap_err();
    assert_eq!(refusal::<Found>(&json!([5])), "does not match any variant");
}

#[test]
fn a_kind_whose_member_cannot_hold_the_object_is_kept_whole() {
    #[derive(Clone, Debug, PartialEq)]
    enum Tagged {
        Labels(BTreeMap<String, String>),
        Unknown(UnknownVariant),
    }
    kind!(Tagged, "type");
    union_enum! { reply Tagged by "type" { Labels = "labels" } }

    for (json, expected) in [
        (json!({ "type": "labels", "a": "x" }), "Labels"),
        (json!({ "type": "labels", "a": 1 }), "Unknown"),
    ] {
        assert_eq!(variant::<Tagged>(&json), expected, "{json}");
    }
}

#[test]
fn an_unknown_kind_is_added_to_as_a_list() {
    for (json, expected) in [
        (json!([1]), json!([1, 2])),
        (json!(null), json!([2])),
        (json!({ "a": 1 }), json!([{ "a": 1 }, 2])),
    ] {
        let mut unknown = UnknownVariant::new(json);
        unknown.push(&2_i64);
        assert_eq!(*unknown.as_json(), expected);
    }
}

#[test]
fn a_union_inside_a_union_sees_both_tags() {
    for json in [
        json!({ "type": "nested", "sub": "dot" }),
        json!({ "sub": "dot", "extra": "x", "type": "nested" }),
    ] {
        let shape: Shape = read(&json);
        assert!(matches!(shape, Shape::Nested(Nested::Dot(_))));
        assert_eq!(written(&shape), json);
    }
    let json = json!({ "type": "nested", "sub": "dash" });
    let shape: Shape = read(&json);
    assert!(matches!(shape, Shape::Nested(Nested::Unknown(_))));
    assert_eq!((shape.kind(), written(&shape)), ("nested", json));
    assert_eq!(variant::<Nested>(&json!({ "type": "nested" })), "Unknown");
}

#[test]
fn a_member_may_have_several_tags() {
    #[derive(Clone)]
    struct Lamp {
        r#type: Light,
        rest: Rest,
    }
    object! { reply Lamp { r#type: required } }
    #[derive(Clone, Debug, PartialEq)]
    enum Thing {
        Shape(Shape),
        Lamp(Lamp),
        Unknown(UnknownVariant),
    }
    kind!(Thing, "type");
    union_enum! {
        reply Thing by "type" {
            Shape(Shape, as_shape) = "circle" | "nested",
            Lamp(Lamp, as_lamp) = "red" | "green",
        }
    }

    for (json, expected) in [
        (json!({ "type": "circle", "radius": 1.5 }), "Shape"),
        (json!({ "type": "nested", "sub": "later" }), "Shape"),
        (json!({ "type": "green" }), "Lamp"),
        (json!({ "type": "blue" }), "Unknown"),
    ] {
        assert_eq!(variant::<Thing>(&json), expected, "{json}");
        assert_eq!(read::<Thing>(&json).kind(), json["type"]);
        let later: Unvalidated<Thing> = json.to_string().parse().unwrap();
        assert_eq!(later.as_shape().is_some(), expected == "Shape", "{json}");
        assert_eq!(later.as_lamp().is_some(), expected == "Lamp", "{json}");
    }
}

#[test]
fn a_member_that_may_leave_its_tag_out_is_found_by_its_other_constants() {
    #[derive(Clone)]
    struct Read {
        rest: Rest,
    }
    object! { request Read ["type": optional = "read", "name" = "read"] {} }
    #[derive(Clone, Debug, PartialEq)]
    enum Config {
        Read(Read),
        Unknown(UnknownVariant),
    }
    union_enum! { request Config by "type" { Read = "read" } }

    for json in [
        json!({ "name": "read" }),
        json!({ "type": "read", "name": "read" }),
    ] {
        let config: Config = read(&json);
        assert!(matches!(config, Config::Read(_)));
        assert_eq!(written(&config), json);
    }
    assert!(serde_json::from_str::<Config>(r#"{"name":"write"}"#).is_err());
    let other: Config = from_value(json!({ "name": "write" }));
    assert!(matches!(other, Config::Unknown(_)));
    assert_eq!(
        written(&Read { rest: Rest::NONE }),
        json!({ "name": "read" })
    );
    let rest = Rest::with_constant(Read::SHAPE, "type");
    assert_eq!(
        written(&Read { rest }),
        json!({ "type": "read", "name": "read" })
    );
    let rest = Rest::with_constant(Dot::SHAPE, "extra");
    assert_eq!(
        written(&Dot { rest }),
        json!({ "type": "nested", "sub": "dot", "extra": "x" })
    );
}

#[test]
fn a_member_without_other_constants_is_not_found_without_its_tag() {
    #[derive(Clone)]
    struct Bare {
        rest: Rest,
    }
    object! { reply Bare ["type": optional = "bare"] {} }
    #[derive(Clone, Debug, PartialEq)]
    enum Config {
        Bare(Bare),
        Unknown(UnknownVariant),
    }
    kind!(Config, "type");
    union_enum! { reply Config by "type" { Bare = "bare" } }

    assert_eq!(variant::<Config>(&json!({ "type": "bare" })), "Bare");
    assert_eq!(variant::<Config>(&json!({ "a": 1 })), "Unknown");
}

#[test]
fn a_tag_that_its_member_cannot_hold_is_a_fault_of_that_member() {
    #[derive(Clone)]
    struct First {
        version: i64,
        rest: Rest,
    }
    object! { reply First { version: required } }
    #[derive(Clone, Debug, PartialEq)]
    enum Versioned {
        First(First),
        Unknown(UnknownVariant),
    }
    kind!(Versioned, "version");
    union_enum! { reply Versioned by "version" { First = "First" } }

    assert_eq!(
        refusal::<Versioned>(&json!({ "version": "First" })),
        "version: expected an integer, got a string"
    );
}

#[test]
fn a_tag_that_comes_twice_counts_as_any_key_does() {
    for json in [
        r#"{"type":"circle","radius":1.5,"type":"star"}"#,
        r#"{"type":"star","radius":1.5,"type":"circle"}"#,
    ] {
        let shape: Shape = serde_json::from_str(json).unwrap();
        let value: Value = serde_json::from_str(json).unwrap();
        assert_eq!(shape.kind(), value["type"], "{json}");
        assert_eq!(shape, read(&value), "{json}");
        assert_eq!(written(&shape), value);
    }
}

#[test]
fn secrets_in_json_are_not_shown() {
    let unknown: Shape =
        read(&json!({ "type": "later", "auth": [{ "client_secret": "hunter2" }], "tokens": 5 }));
    let params = super::requests::params_of("a").extra_field("token", "hunter2");
    let shown = format!("{unknown:?} {params:?}");
    assert!(!shown.contains("hunter2") && shown.contains('5'), "{shown}");
}

#[test]
fn an_extra_field_in_place_of_a_secret_is_not_shown() {
    #[derive(Clone)]
    struct Login {
        word: String,
        inner: Option<Value>,
        rest: Rest,
    }
    object! { request Login { word: required.secret(), inner: optional } }

    let login = read::<Login>(&json!({ "word": "a" }))
        .extra_field("word", "hunter2")
        .extra_field("inner", json!([{ "word": "hunter2" }]));
    assert!(!format!("{login:?}").contains("hunter2"), "{login:?}");
}

#[test]
fn a_secret_is_told_by_its_name_and_a_cursor_is_none() {
    for (name, is_secret) in [
        ("client_assertion", true),
        ("set-cookie", true),
        ("refresh_token", true),
        ("context_token", true),
        ("APIKey", true),
        ("AWS_SECRET_ACCESS_KEY", true),
        ("secretKey", true),
        ("key_passphrase", true),
        ("access_key_id", false),
        ("page_token", false),
        ("next_token", false),
        ("prev_token", false),
        ("previousToken", false),
        ("continuation_token", false),
        ("cursor_token", false),
    ] {
        let shown = format!(
            "{:?}",
            super::requests::params_of("a").extra_field(name, "hunter2")
        );
        assert_eq!(shown.contains("hunter2"), !is_secret, "{shown}");
    }
}

#[test]
fn a_union_without_a_tag_takes_the_best_fit() {
    for (json, expected) in [
        (json!("red"), "Light"),
        (json!("blue"), "Text"),
        (json!(1), "Whole"),
        (json!(1.5), "Number"),
        (json!([{ "n": 1 }]), "List"),
        (json!([{}]), "List"),
        (json!({ "n": 1 }), "Inner"),
        (json!({ "n": 1, "m": 2 }), "Pair"),
        (json!({ "n": 1, "m": null }), "Pair"),
        (json!({ "n": "x", "m": 2 }), "Pair"),
        (json!({ "n": "x" }), "Unknown"),
        (json!({ "type": "circle" }), "Circle"),
        (json!({ "sub": "dot", "type": "nested" }), "Shape"),
        (
            json!({ "sub": "dot", "type": "nested", "n": 1, "m": 2 }),
            "Shape",
        ),
        (json!({ "a": true }), "Map"),
        (json!({ "a": 1 }), "Unknown"),
        (json!({ "radius": 1.5 }), "Unknown"),
        (json!(true), "Unknown"),
        (json!(null), "Unknown"),
    ] {
        assert_eq!(variant::<Loose>(&json), expected, "{json}");
    }
}

#[test]
fn a_member_with_faults_is_taken_for_the_fields_that_it_names() {
    #[derive(Clone)]
    struct Noted {
        note: Option<String>,
        x: i32,
        rest: Rest,
    }
    object! { reply Noted { note: nullable, x: required } }
    #[derive(Clone)]
    struct Both {
        n: i32,
        k: i32,
        rest: Rest,
    }
    object! { reply Both { n: required, k: required } }
    #[derive(Clone, Debug, PartialEq)]
    enum Either {
        Noted(Noted),
        Both(Both),
        Unknown(UnknownVariant),
    }
    union_enum! { reply Either { Noted, Both } }

    for (json, expected) in [
        (json!({ "n": 1 }), "Both"),
        (json!({ "k": 1 }), "Both"),
        (json!({ "note": null }), "Noted"),
        (json!({ "other": 1 }), "Unknown"),
    ] {
        assert_eq!(variant::<Either>(&json), expected, "{json}");
    }
}

#[test]
fn a_fault_inside_a_field_counts_against_a_member() {
    #[derive(Clone)]
    struct Typed {
        inner: Inner,
        rest: Rest,
    }
    object! { reply Typed { inner: required } }
    #[derive(Clone)]
    struct Free {
        inner: BTreeMap<String, i64>,
        rest: Rest,
    }
    object! { reply Free { inner: required } }
    #[derive(Clone, Debug, PartialEq)]
    enum Either {
        Typed(Typed),
        Free(Free),
        Unknown(UnknownVariant),
    }
    union_enum! { reply Either { Typed, Free } }

    assert_eq!(variant::<Either>(&json!({ "inner": { "n": 1 } })), "Typed");
    assert_eq!(variant::<Either>(&json!({ "inner": { "k": 1 } })), "Free");
}

#[test]
fn the_one_member_for_a_kind_of_json_takes_what_it_can_hold() {
    #[derive(Clone, Debug, PartialEq)]
    enum Round {
        Light(Light),
        Whole(i64),
        Circle(Circle),
        Unknown(UnknownVariant),
    }
    union_enum! { reply Round { Light, Whole, Circle } }
    #[derive(Clone, Debug, PartialEq)]
    enum Shaped {
        Text(String),
        Shape(Shape),
        Unknown(UnknownVariant),
    }
    union_enum! { reply Shaped { Text, Shape } }
    #[derive(Clone, Debug, PartialEq)]
    enum Flags {
        Text(String),
        Map(BTreeMap<String, bool>),
        Unknown(UnknownVariant),
    }
    union_enum! { reply Flags { Text, Map } }

    for (json, expected) in [
        (json!("blue"), "Light"),
        (json!(1), "Whole"),
        (json!(1.5), "Unknown"),
        (json!({ "type": "circle", "radius": "x" }), "Circle"),
        (json!({ "type": "square", "radius": 1.5 }), "Unknown"),
    ] {
        assert_eq!(variant::<Round>(&json), expected, "{json}");
    }
    let round: Round = read(&json!({ "radius": 1.5 }));
    assert!(matches!(round, Round::Circle(_)), "{round:?}");
    assert_eq!(faulty_field_names(round.view()), ["type"]);
    assert_eq!(variant::<Shaped>(&json!({ "type": "circle" })), "Shape");
    assert_eq!(variant::<Shaped>(&json!({ "type": "star" })), "Unknown");
    assert_eq!(variant::<Flags>(&json!({ "a": true })), "Map");
    assert_eq!(variant::<Flags>(&json!({ "a": true, "b": 1 })), "Unknown");
}

#[test]
fn a_union_without_a_tag_is_a_member_by_what_its_own_members_take() {
    #[derive(Clone, Debug, PartialEq)]
    enum WordOrTime {
        Light(Light),
        Time(Timestamp),
        Circle(Circle),
        Unknown(UnknownVariant),
    }
    union_enum! { reply WordOrTime { Light, Time, Circle } }
    #[derive(Clone, Debug, PartialEq)]
    enum Outer {
        Inner(Inner),
        Nested(WordOrTime),
        Unknown(UnknownVariant),
    }
    union_enum! { reply Outer { Inner, Nested } }

    for (json, own, outer) in [
        (json!("red"), "Light", "Nested"),
        (json!("2026-01-01T00:00:00Z"), "Time", "Nested"),
        (json!("blue"), "Unknown", "Unknown"),
        (json!({ "type": "circle", "n": 1 }), "Circle", "Nested"),
        (json!({ "type": "square", "n": 1 }), "Unknown", "Inner"),
    ] {
        assert_eq!(variant::<WordOrTime>(&json), own, "{json}");
        assert_eq!(variant::<Outer>(&json), outer, "{json}");
    }
}

#[test]
fn a_member_may_be_null_or_any_json() {
    #[derive(Clone, Debug, PartialEq)]
    enum Maybe {
        Inner(Inner),
        Count(Option<i64>),
        Circle(Option<Circle>),
        Unknown(UnknownVariant),
    }
    union_enum! { reply Maybe { Inner, Count, Circle } }
    #[derive(Clone, Debug, PartialEq)]
    enum Free {
        Text(String),
        Any(Value),
        Unknown(UnknownVariant),
    }
    union_enum! { reply Free { Text, Any } }
    #[derive(Clone, Debug, PartialEq)]
    enum Open {
        Object(Map<String, Value>),
        Unknown(UnknownVariant),
    }
    union_enum! { reply Open { Object } }

    for (json, expected) in [
        (json!(null), "Count"),
        (json!(5), "Count"),
        (json!(true), "Unknown"),
        (json!({ "n": 1 }), "Inner"),
        (json!({ "type": "circle", "n": 1 }), "Circle"),
    ] {
        assert_eq!(variant::<Maybe>(&json), expected, "{json}");
    }
    for (json, expected) in [
        (json!("x"), "Text"),
        (json!(true), "Any"),
        (json!([1]), "Any"),
        (json!({ "a": 1 }), "Any"),
    ] {
        assert_eq!(variant::<Free>(&json), expected, "{json}");
    }
    let json = json!({ "a": 1 });
    assert_eq!(field(&read::<Free>(&json), "a"), Some(json!(1)));
    assert_eq!(variant::<Open>(&json), "Object");
    assert_eq!(field(&read::<Open>(&json), "a"), Some(json!(1)));
}

#[test]
fn a_flag_or_a_number_with_one_value_tells_members_apart() {
    macro_rules! member {
        ($name:ident, $on:literal, $version:literal) => {
            #[derive(Clone)]
            struct $name {
                on: Option<bool>,
                version: Option<i64>,
                rest: Rest,
            }
            object! { reply $name { on: optional.only($on), version: optional.only($version) } }
        };
    }
    member!(Old, "false", "1");
    member!(New, "true", "2");
    #[derive(Clone, Debug, PartialEq)]
    enum Versioned {
        Old(Old),
        New(New),
        Unknown(UnknownVariant),
    }
    union_enum! { reply Versioned { Old, New } }

    for (json, expected) in [
        (json!({ "on": false }), "Old"),
        (json!({ "on": true }), "New"),
        (json!({ "version": 1 }), "Old"),
        (json!({ "version": 2 }), "New"),
        (json!({ "version": 3 }), "Unknown"),
        (json!({ "on": true, "version": 1 }), "Unknown"),
    ] {
        assert_eq!(variant::<Versioned>(&json), expected, "{json}");
    }
}

#[test]
fn a_text_with_one_value_tells_members_apart() {
    macro_rules! member {
        ($name:ident, $mode:literal) => {
            #[derive(Clone)]
            struct $name {
                mode: Option<String>,
                rest: Rest,
            }
            object! { reply $name { mode: nullable.only($mode) } }
        };
    }
    member!(Fast, r#""fast""#);
    member!(Slow, r#""slow""#);
    #[derive(Clone, Debug, PartialEq)]
    enum Mode {
        Fast(Fast),
        Slow(Slow),
        Unknown(UnknownVariant),
    }
    union_enum! { reply Mode { Fast, Slow } }

    for (json, expected) in [
        (json!({ "mode": "fast" }), "Fast"),
        (json!({ "mode": "slow" }), "Slow"),
        (json!({ "mode": "still" }), "Unknown"),
        (json!({ "mode": null }), "Fast"),
    ] {
        assert_eq!(variant::<Mode>(&json), expected, "{json}");
    }
}

#[test]
fn a_member_of_a_union_without_a_tag_may_leave_an_optional_constant_out() {
    #[derive(Clone)]
    struct Named {
        name: String,
        rest: Rest,
    }
    object! { reply Named ["type": optional = "named"] { name: required } }
    #[derive(Clone, Debug, PartialEq)]
    enum Either {
        Circle(Circle),
        Named(Named),
        Unknown(UnknownVariant),
    }
    union_enum! { reply Either { Circle, Named } }

    for (json, expected) in [
        (json!({ "name": "a" }), "Named"),
        (json!({ "type": "named", "name": "a" }), "Named"),
        (json!({ "type": "later", "name": "a" }), "Unknown"),
    ] {
        assert_eq!(variant::<Either>(&json), expected, "{json}");
    }
}

#[test]
fn an_optional_constant_that_is_left_out_gives_its_member_no_claim() {
    #[derive(Clone)]
    struct Named {
        n: i32,
        rest: Rest,
    }
    object! { reply Named ["type": optional = "named"] { n: required } }
    #[derive(Clone, Debug, PartialEq)]
    enum Either {
        Named(Named),
        Pair(Pair),
        Unknown(UnknownVariant),
    }
    union_enum! { reply Either { Named, Pair } }

    for (json, expected) in [
        (json!({ "n": 1, "m": 2 }), "Pair"),
        (json!({ "type": "named", "n": 1, "m": 2 }), "Named"),
    ] {
        assert_eq!(variant::<Either>(&json), expected, "{json}");
    }
}

#[test]
fn an_array_before_the_tag_is_kept_whole() {
    for json in [
        json!({ "radius": [1, 2], "type": "circle" }),
        json!({ "inside": [1, 2], "radius": 1.5, "type": "circle" }),
    ] {
        assert_eq!(written(&lenient::<Shape>(&json)), json);
    }
}
