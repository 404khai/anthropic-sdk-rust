// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::streaming::sse::{Fields, Frames};

#[derive(Debug, PartialEq)]
struct SseFrame {
    event: String,
    data: String,
}

impl Frames {
    fn feed(&mut self, chunk: &[u8]) -> Vec<SseFrame> {
        self.push(chunk);
        self.drain(false)
    }

    fn finish(&mut self) -> Vec<SseFrame> {
        self.drain(true)
    }

    fn drain(&mut self, at_end: bool) -> Vec<SseFrame> {
        std::iter::from_fn(|| self.next(at_end))
            .filter_map(|raw| {
                Fields::parse(&String::from_utf8_lossy(&raw))
                    .map(|fields| frame(fields.event, &fields.data))
            })
            .collect()
    }
}

/// Every frame of the chunks, with nothing left over.
fn decode_all(chunks: &[&[u8]]) -> Vec<SseFrame> {
    let mut decoder = Frames::default();
    let mut frames = Vec::new();
    for chunk in chunks {
        frames.extend(decoder.feed(chunk));
    }
    frames.extend(decoder.finish());
    assert!(!decoder.is_truncated(), "left over after {frames:?}");
    frames
}

fn frame(event: &str, data: &str) -> SseFrame {
    SseFrame {
        event: event.to_string(),
        data: data.to_string(),
    }
}

#[test]
fn frames_are_read_as_the_standard_says() {
    let cases: &[(&str, &[(&str, &str)])] = &[
        // Unlike in the standard, an event may have no data.
        ("event: foo\n\n", &[("foo", "")]),
        ("data: {\"foo\": true}\n\n", &[("", "{\"foo\": true}")]),
        (
            "event: a\n\nevent: b\ndata: 2\n\n",
            &[("a", ""), ("b", "2")],
        ),
        (
            "event: ping\ndata: {\ndata: \ndata:\ndata: }\n\n",
            &[("ping", "{\n\n\n}")],
        ),
        ("data:\ndata: x\n\n", &[("", "\nx")]),
        ("data:none\n\n", &[("", "none")]),
        ("data:  two\n\n", &[("", " two")]),
        ("event:  e\ndata:\ttab\n\n", &[(" e", "\ttab")]),
        (
            ": comment\nid: 7\nretry: 1\nfoo: bar\nevent: e\ndata: d\n\n",
            &[("e", "d")],
        ),
        (": comment\nid: 1\n\n", &[]),
        ("data\n\n", &[("", "")]),
        ("event\ndata: x\n\n", &[("", "x")]),
        ("data: a:b: c\n\n", &[("", "a:b: c")]),
        ("event: a\nevent: b\ndata: x\n\n", &[("b", "x")]),
        ("event: e\r\ndata: 1\r\ndata: 2\r\n\r\n", &[("e", "1\n2")]),
        ("event: e\rdata: 1\rdata: 2\r\r", &[("e", "1\n2")]),
        ("event: e\rdata: 1\r\ndata: 2\n\r\n", &[("e", "1\n2")]),
        ("\n\n\r\n\r\rdata: x\n\n\n\n", &[("", "x")]),
        // Only CR and LF end a line.
        (
            "data: a\u{2028}b\u{2029}c\u{85}d\n\n",
            &[("", "a\u{2028}b\u{2029}c\u{85}d")],
        ),
    ];
    for (text, frames) in cases {
        let expected: Vec<_> = frames.iter().map(|(e, d)| frame(e, d)).collect();
        assert_eq!(decode_all(&[text.as_bytes()]), expected, "{text:?}");
    }
}

#[test]
fn a_frame_can_come_in_any_chunks() {
    let body: &[u8] =
        b"event: a\r\ndata: 1\r\n\r\nevent: b\ndata: {\"k\": \"\xe6\x97\xa5\"}\n\n: c\rdata: 3\r\r";
    let whole = [
        frame("a", "1"),
        frame("b", "{\"k\": \"日\"}"),
        frame("", "3"),
    ];
    let singles: Vec<&[u8]> = body.chunks(1).collect();
    assert_eq!(decode_all(&singles), whole);
    assert_eq!(decode_all(&[body]), whole);

    let mut decoder = Frames::default();
    let frames = decoder.feed(b"event: a\ndata: 1\n\nevent: c\ndata:");
    assert_eq!(frames, [frame("a", "1")]);
    assert!(decoder.is_truncated());
    assert_eq!(decoder.feed(b" 3\n\n"), [frame("c", "3")]);
    assert!(!decoder.is_truncated());
}

#[test]
fn one_leading_byte_order_mark_is_stripped_even_when_split() {
    assert_eq!(
        decode_all(&[b"\xef", b"\xbb\xbfdata: 1\n\n\xef\xbb\xbfdata: 2\n\n"]),
        [frame("", "1")],
        "a later U+FEFF is part of the field name, which is then unknown"
    );
}

#[test]
fn trailing_comment_or_id_lines_are_not_a_cut_off_event() {
    let mut decoder = Frames::default();
    assert_eq!(decoder.feed(b"data: 1\n\n: keepalive\nid: 7\n").len(), 1);
    assert!(decoder.finish().is_empty());
    assert!(!decoder.is_truncated());
    let mut decoder = Frames::default();
    assert!(decoder.feed(b"data: 1\n").is_empty());
    assert!(decoder.finish().is_empty());
    assert!(decoder.is_truncated(), "a data line without its blank line");
    let mut decoder = Frames::default();
    assert!(decoder.feed(b": keep").is_empty());
    let _ = decoder.finish();
    assert!(decoder.is_truncated(), "an unterminated line");
}

#[test]
fn crlf_split_across_chunks_is_one_terminator_not_two() {
    let mut decoder = Frames::default();
    assert!(decoder.feed(b"data: a\r").is_empty());
    assert!(
        decoder.feed(b"\n").is_empty(),
        "CR LF across chunks dispatched early"
    );
    assert!(decoder.feed(b"data: b\r").is_empty());
    assert_eq!(decoder.feed(b"\n\r\n"), [frame("", "a\nb")]);
}

#[test]
fn bare_cr_then_cr_across_chunks_dispatches_once_decidable() {
    let mut decoder = Frames::default();
    assert!(decoder.feed(b"data: a\r").is_empty());
    assert!(decoder.feed(b"\r").is_empty());
    assert_eq!(
        decoder.feed(b"data: b\n\n"),
        [frame("", "a"), frame("", "b")]
    );
}

#[test]
fn a_trailing_bare_cr_resolves_at_end_of_input() {
    let mut decoder = Frames::default();
    assert!(decoder.feed(b"data: a\r\r").is_empty());
    assert_eq!(decoder.finish(), [frame("", "a")]);
    assert!(!decoder.is_truncated());
}

#[test]
fn a_large_frame_takes_its_buffer_with_it() {
    let mut frames = Frames::default();
    frames.push(&[b"data: ".as_slice(), &vec![b'x'; 4 << 20], b"\n\n"].concat());
    drop(frames.next(false));
    frames.push(b"data: 1\n");
    assert!(!frames.buffer.try_reclaim(1 << 20));
}
