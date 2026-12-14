// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;
use crate::dispatch::ListStyle;

#[test]
fn a_buffered_form_encodes_text_and_file_parts_byte_for_byte() {
    let mut form = Form::with_boundary("BOUNDARY");
    form.text("purpose", "import");
    form.file("file", Upload::from_bytes("hello, world", "notes.txt"));
    assert_eq!(
        form.content_type(),
        "multipart/form-data; boundary=BOUNDARY"
    );
    let FormBody::Buffered(bytes) = form.into_body().expect("a valid form") else {
        panic!("every part was in memory");
    };
    assert_eq!(
        bytes,
        concat!(
            "--BOUNDARY\r\nContent-Disposition: form-data; name=\"purpose\"\r\n\r\nimport\r\n",
            "--BOUNDARY\r\nContent-Disposition: form-data; name=\"file\"; ",
            "filename=\"notes.txt\"\r\nContent-Type: application/octet-stream\r\n\r\n",
            "hello, world\r\n--BOUNDARY--\r\n",
        )
    );
}

#[test]
fn a_blank_media_type_is_left_out() {
    let mut form = Form::with_boundary("B");
    let upload = Upload::from(b"x".to_vec()).filename("a");
    form.file("file", upload.content_type(""));
    let FormBody::Buffered(bytes) = form.into_body().expect("a valid form") else {
        panic!("every part was in memory");
    };
    assert_eq!(
        bytes,
        "--B\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a\"\r\n\r\nx\r\n--B--\r\n"
    );
}

#[test]
fn an_empty_form_is_just_the_close_delimiter() {
    let FormBody::Buffered(bytes) = Form::with_boundary("B").into_body().expect("a valid form")
    else {
        panic!("nothing streams");
    };
    assert_eq!(bytes, "--B--\r\n");
}

#[test]
fn names_and_filenames_are_escaped_like_html_forms_and_sent_as_utf8() {
    let mut form = Form::with_boundary("B");
    form.file("a\"b\r\n", Upload::from_bytes("x", "dir/q\"uo\nte é.bin"));
    let FormBody::Buffered(bytes) = form.into_body().expect("a valid form") else {
        panic!("in memory");
    };
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(
        text.contains("name=\"a%22b%0D%0A\"; filename=\"dir/q%22uo%0Ate é.bin\"\r\n"),
        "{text}"
    );
    assert!(
        text.contains("Content-Type: application/octet-stream\r\n"),
        "{text}"
    );
}

#[test]
fn a_backslash_in_a_name_does_not_escape_the_closing_quote() {
    let mut form = Form::with_boundary("B");
    form.file("a\\", Upload::from_bytes("x", "; filename=b\\"));
    let FormBody::Buffered(bytes) = form.into_body().expect("a valid form") else {
        panic!("in memory");
    };
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(
        text.contains(r#"name="a\\"; filename="; filename=b\\""#),
        "{text}"
    );
}

/// The parts of a form as (name, value) pairs in insertion order; a
/// file part shows as `<file FILENAME>`.
fn text_parts(form: &Form) -> Vec<(String, String)> {
    form.parts
        .iter()
        .map(|part| match &part.contents {
            PartContents::Text(text) => (part.name.clone(), text.clone()),
            PartContents::File(upload) => {
                (part.name.clone(), format!("<file {}>", upload.filename))
            }
        })
        .collect()
}

fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
    expected
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn fields_flatten_the_way_the_other_locations_serialize() {
    let mut form = Form::with_boundary("B");
    form.style = ParamStyle {
        lists: ListStyle::Brackets,
        dots: false,
    };
    form.fields(&serde_json::json!({
        "title": "T",
        "count": 3,
        "ratio": 0.5,
        "whole": 5.0,
        "flag": false,
        "absent": null,
        "tags": ["a", null, "b"],
        "meta": { "k": "v", "gone": null, "nested": { "deep": true }, "list": [1] },
    }));
    let parts: Vec<(String, String)> = form
        .parts
        .iter()
        .map(|part| match &part.contents {
            PartContents::Text(text) => (part.name.clone(), text.clone()),
            PartContents::File(_) => unreachable!(),
        })
        .collect();
    let expected = [
        ("count", "3"),
        ("flag", "false"),
        ("meta[k]", "v"),
        ("meta[list][]", "1"),
        ("meta[nested][deep]", "true"),
        ("ratio", "0.5"),
        ("tags[]", "a"),
        ("tags[]", "b"),
        ("title", "T"),
        ("whole", "5"),
    ];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    let mut sorted = parts.clone();
    sorted.sort();
    assert_eq!(sorted, expected);
    // A non-object root adds nothing.
    let mut form = Form::with_boundary("B");
    form.fields("scalar");
    assert!(form.parts.is_empty());
}

#[test]
fn arrays_and_objects_follow_the_configured_formats() {
    let value = serde_json::json!({
        "meta": { "inner": { "deep": true } },
        "rows": [{ "k": 1 }],
        "tags": ["a", "b"],
    });
    let encode = |lists, dots| {
        let mut form = Form::with_boundary("B");
        form.style = ParamStyle { lists, dots };
        form.fields(&value);
        form.files(
            "files",
            [
                Upload::from_bytes("1", "one.txt"),
                Upload::from_bytes("2", "two.txt"),
            ],
        );
        text_parts(&form)
    };
    assert_eq!(
        encode(ListStyle::Repeat, true),
        pairs(&[
            ("meta.inner.deep", "true"),
            ("rows.k", "1"),
            ("tags", "a"),
            ("tags", "b"),
            ("files", "<file one.txt>"),
            ("files", "<file two.txt>"),
        ])
    );
    assert_eq!(
        encode(ListStyle::Indices, false),
        pairs(&[
            ("meta[inner][deep]", "true"),
            ("rows[0][k]", "1"),
            ("tags[0]", "a"),
            ("tags[1]", "b"),
            ("files[0]", "<file one.txt>"),
            ("files[1]", "<file two.txt>"),
        ])
    );
    assert_eq!(
        encode(ListStyle::Brackets, false),
        pairs(&[
            ("meta[inner][deep]", "true"),
            ("rows[][k]", "1"),
            ("tags[]", "a"),
            ("tags[]", "b"),
            ("files[]", "<file one.txt>"),
            ("files[]", "<file two.txt>"),
        ])
    );
    // Comma joins the scalars into one part; anything else repeats.
    assert_eq!(
        encode(ListStyle::Comma, true),
        pairs(&[
            ("meta.inner.deep", "true"),
            ("rows.k", "1"),
            ("tags", "a,b"),
            ("files", "<file one.txt>"),
            ("files", "<file two.txt>"),
        ])
    );
}

#[test]
fn boundaries_are_fresh_and_well_formed() {
    let first = generate_boundary();
    let second = generate_boundary();
    assert_ne!(first, second);
    for boundary in [&first, &second] {
        let suffix = boundary.strip_prefix(BOUNDARY_PREFIX).expect("prefix");
        assert_eq!(suffix.len(), 32, "{boundary}");
        assert!(suffix.bytes().all(|b| b.is_ascii_hexdigit()), "{boundary}");
        // RFC 2046: 1..=70 characters from a restricted set.
        assert!(boundary.len() <= 70);
        assert!(
            boundary
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
            "{boundary}"
        );
    }
    assert!(
        Form::new()
            .content_type()
            .starts_with(&format!("multipart/form-data; boundary={BOUNDARY_PREFIX}"))
    );
}
