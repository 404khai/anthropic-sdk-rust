// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

#[test]
fn problems_are_named_at_any_depth() {
    let mut json = with("light", Some(json!("blue")));
    json["at"] = json!("soon");
    json["shapes"] = json!([
        { "type": "circle", "radius": 1, "inside": { "type": "circle" } },
        { "type": "star" },
    ]);
    let problems = "shapes[0].inside.radius: missing; \
        at: expected a date and time such as 2026-11-01T00:00:00Z, got a string";
    assert_eq!(refusal::<Reply>(&json), problems);
    let reply: Reply = lenient(&json);
    assert_eq!(
        crate::wire::validate(reply.view()).unwrap_err().to_string(),
        problems
    );
    assert_eq!(
        InvalidFields(crate::wire::reported_fields(reply.view())).to_string(),
        problems
    );
    let error = crate::wire::validate_known(reply.view()).unwrap_err();
    assert_eq!(
        error
            .0
            .iter()
            .map(|p| (p.path(), p.message()))
            .collect::<Vec<_>>(),
        [
            ("light", "not a listed value"),
            ("shapes[0].inside.radius", "missing"),
            ("shapes[1]", "not a known kind"),
            (
                "at",
                "expected a date and time such as 2026-11-01T00:00:00Z, got a string",
            ),
        ]
    );
}

#[test]
fn a_null_counts_as_missing_and_another_type_does_not() {
    let mut json = with("light", Some(json!(null)));
    json["count"] = json!(null);
    json["shapes"] = json!([null, 5]);
    json["api-token"] = json!(5);
    let reply: Reply = lenient(&json);
    let found = crate::wire::reported_fields(reply.view());
    assert_eq!(
        found
            .iter()
            .map(|p| (p.path(), p.is_missing()))
            .collect::<Vec<_>>(),
        [
            ("count", true),
            ("light", true),
            ("shapes[0]", true),
            ("shapes[1]", false),
            ("api-token", false),
        ]
    );
}

#[test]
fn problems_are_named_in_the_values_of_a_map_and_in_a_date() {
    let mut json = plain();
    json["day"] = json!("2023-02-29");
    json["by_name"] = json!({ "a": {}, "b": { "n": 1 }, "c": {} });
    assert_eq!(
        crate::wire::validate(lenient::<Plain>(&json).view())
            .unwrap_err()
            .to_string(),
        "day: expected a date such as 2026-11-01, got a string; by_name.a.n: missing; by_name.c.n: missing"
    );
    assert_eq!(faulty_field_names(lenient::<Plain>(&json).view()), ["day"]);
    json["by_name"] = json!({ "a": {} });
    assert_eq!(
        refusal::<Plain>(&json),
        "day: expected a date such as 2026-11-01, got a string; by_name.a.n: missing"
    );
}

#[test]
fn an_error_lists_every_problem_and_prints_the_first_few() {
    let error = crate::wire::validate(lenient::<Plain>(&json!({})).view()).unwrap_err();
    assert_eq!(error.0.len(), 9);
    let text = error.to_string();
    assert!(text.ends_with("day: missing; and 4 more"), "{text}");
}

#[test]
fn an_error_keeps_a_hundred_problems_and_then_gives_no_count() {
    for (faults, kept, end) in [(99, 99, "and 94 more"), (101, 100, "and many more")] {
        let items: Vec<Inner> = lenient(&json!(vec![json!({}); faults]));
        assert_eq!(crate::wire::invalid_fields(items.view()).len(), kept);
        assert!(problems(&items).ends_with(end), "{}", problems(&items));
    }
}

#[test]
fn a_request_is_checked_when_it_is_read() {
    let read = |text| serde_json::from_str::<Params>(text).map_err(|error| error.to_string());
    let params =
        read(r#"{"name":"a","limit":null,"shapes":[{"type":"star"}],"stream":true,"later":1}"#);
    assert_eq!(
        written(&params.unwrap()),
        json!({
            "kind": "params",
            "name": "a",
            "limit": null,
            "shapes": [{ "type": "star" }],
            "later": 1,
        })
    );
    assert_eq!(field(&read(r#"{"name":"a"}"#).unwrap(), "limit"), None);
    assert_eq!(read("{}").unwrap_err(), "name: missing");
    assert_eq!(
        read(r#"{"name":1,"shapes":[{"type":"circle"},{}]}"#).unwrap_err(),
        "name: expected a string, got a number; shapes[0].radius: missing; \
         shapes[1]: expected an object with a `type`"
    );
}

#[test]
fn what_has_no_kind_is_refused() {
    let circle = |inside| json!({ "type": "circle", "radius": 1, "inside": inside });
    for inside in [json!({}), json!({ "points": 5 }), json!(5), json!("star")] {
        assert_eq!(
            refusal::<Shape>(&circle(inside)),
            "inside: expected an object with a `type`"
        );
    }
    assert_eq!(refusal::<Shape>(&circle(json!({ "type": "star" }))), "");
    for json in [json!({}), json!(5), json!(null)] {
        assert_eq!(refusal::<Shape>(&json), "expected an object with a `type`");
    }
}
