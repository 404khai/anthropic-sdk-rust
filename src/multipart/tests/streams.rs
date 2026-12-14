// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

#[tokio::test]
async fn a_streamed_part_is_forwarded_lazily_and_matches_the_buffered_encoding() {
    let polled = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counter = polled.clone();
    let source = futures_util::stream::iter(vec!["hello, ", "wor", "ld"]).map(move |chunk| {
        counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok::<_, std::io::Error>(chunk)
    });
    let mut streamed = Form::with_boundary("B");
    streamed.text("before", "1");
    streamed.file("file", Upload::from_stream_with_length(source, 12, "n.txt"));
    streamed.text("after", "2");
    let body = streamed.into_body().expect("a valid form");
    assert_eq!(polled.load(std::sync::atomic::Ordering::SeqCst), 0);
    let (streamed_bytes, declared, was_streamed) = collect(body).await;
    assert!(was_streamed);
    assert_eq!(polled.load(std::sync::atomic::Ordering::SeqCst), 3);

    let mut buffered = Form::with_boundary("B");
    buffered.text("before", "1");
    buffered.file("file", Upload::from_bytes("hello, world", "n.txt"));
    buffered.text("after", "2");
    let (buffered_bytes, _, was_streamed) =
        collect(buffered.into_body().expect("a valid form")).await;
    assert!(!was_streamed);
    assert_eq!(streamed_bytes, buffered_bytes);
    assert_eq!(declared, Some(buffered_bytes.len() as u64));
}

#[tokio::test]
async fn a_streamed_part_without_a_declared_size_has_no_total() {
    let source = futures_util::stream::iter(vec![Ok::<_, std::io::Error>("abc")]);
    let mut form = Form::with_boundary("B");
    form.file("file", Upload::from_stream(source, "n.txt"));
    let (bytes, declared, was_streamed) = collect(form.into_body().expect("a valid form")).await;
    assert!(was_streamed);
    assert_eq!(declared, None);
    assert!(bytes.ends_with(b"abc\r\n--B--\r\n"));
}

#[tokio::test]
async fn a_failing_source_ends_the_body_without_a_close_delimiter() {
    let source = futures_util::stream::iter(vec![
        Ok::<&str, std::io::Error>("abc"),
        Err(std::io::Error::other("disk on fire")),
        Ok("never sent"),
    ]);
    let mut form = Form::with_boundary("B");
    form.file("file", Upload::from_stream(source, "n.txt"));
    form.text("after", "x");
    let FormBody::Streamed { body, .. } = form.into_body().expect("a valid form") else {
        panic!("streams");
    };
    let mut stream = body.into_stream().boxed();
    let mut seen = Vec::new();
    let mut error = None;
    while let Some(chunk) = stream.next().await {
        match chunk {
            Ok(bytes) => seen.extend_from_slice(&bytes),
            Err(e) => {
                assert!(error.is_none(), "one error, then the end");
                error = Some(e.to_string());
            }
        }
    }
    assert_eq!(error.as_deref(), Some("disk on fire"));
    let text = String::from_utf8_lossy(&seen);
    assert!(text.ends_with("abc"), "{text}");
    assert!(
        !text.contains("never sent") && !text.contains("--B--"),
        "{text}"
    );
}

#[cfg(all(feature = "rt-tokio", feature = "test-util"))]
#[tokio::test]
async fn a_file_that_fails_while_it_is_sent_is_not_sent_again() {
    use crate::transport::{
        HttpClient, client_fn,
        mock::{InstantSleep, MockHttpClient},
    };

    let dir = tempfile::tempdir().expect("a directory");
    let write_only = std::fs::File::create(dir.path().join("n.txt")).expect("a file");
    let upload = Upload {
        contents: Contents::File(FileRange {
            file: write_only.into(),
            start: 0,
            end: 3,
        }),
        ..Upload::from_bytes("", "n.txt")
    };
    let sends = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = sends.clone();
    let http = client_fn(move |request, options| async move {
        count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        MockHttpClient::new().send(request, options).await
    });
    let client = crate::ClientBuilder::for_tests()
        .http_client(http)
        .async_sleep(InstantSleep::new())
        .build()
        .expect("a client");
    let call = client.put::<serde_json::Value>("/x");
    let error = call
        .multipart_body(&(), [("file", upload)])
        .await
        .expect_err("not sent");
    assert!(
        matches!(
            &error,
            crate::CallError::Request(crate::error::RequestError::UploadRead { .. })
        ),
        "{error:?}"
    );
    assert_eq!(sends.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn a_media_type_that_is_not_one_header_line_is_refused_before_encoding() {
    for accepted in [
        "text/plain",
        "text/plain; charset=utf-8",
        "application/vnd.api+json",
        "application/octet-stream;name=\"x y\"",
    ] {
        assert!(is_media_type(accepted), "{accepted:?}");
        let mut form = Form::with_boundary("B");
        form.file("file", Upload::from_bytes("x", "f").content_type(accepted));
        assert!(form.into_body().is_ok(), "{accepted:?}");
    }
    for left_to_the_api in ["", "text", "text/", "/plain", "text plain/x"] {
        assert!(!is_media_type(left_to_the_api), "{left_to_the_api:?}");
        let mut form = Form::with_boundary("B");
        let upload = Upload::from_bytes("x", "f").content_type(left_to_the_api);
        form.file("file", upload);
        assert!(form.into_body().is_ok(), "{left_to_the_api:?}");
    }
    for refused in [
        "text/plain\r\nX-Injected: 1",
        "text/plain\n",
        "text/plain; a=\0",
        "text/plain\u{7f}",
        "text/plain; a=\u{7f}",
    ] {
        assert!(!is_media_type(refused), "{refused:?}");
        let mut form = Form::with_boundary("B");
        form.text("kept", "out");
        form.file(
            "file",
            Upload::from_bytes("x", "evil.txt").content_type(refused),
        );
        match form.into_body() {
            Err(error) => {
                assert!(
                    matches!(&error, crate::error::RequestError::InvalidMediaType { filename, .. } if filename == "evil.txt"),
                    "{error:?}"
                );
            }
            other => panic!("{refused:?} was encoded: {}", other.is_ok()),
        }
    }
    assert!(is_media_type(DEFAULT_MEDIA_TYPE));
}

/// Drives a streamed form whose one part declares `declared` bytes
/// and produces `chunks`; returns the bytes forwarded before the
/// error, and the error's text.
async fn drive_mismatch(declared: u64, chunks: &[&'static str]) -> (String, String) {
    let source = futures_util::stream::iter(
        chunks
            .iter()
            .map(|chunk| Ok::<_, std::io::Error>(*chunk))
            .collect::<Vec<_>>(),
    );
    let mut form = Form::with_boundary("B");
    form.file(
        "file",
        Upload::from_stream_with_length(source, declared, "sized.bin"),
    );
    form.text("after", "x");
    let FormBody::Streamed {
        body,
        length,
        aborted,
    } = form.into_body().expect("a valid form")
    else {
        panic!("streams");
    };
    let mut stream = body.into_stream().boxed();
    assert!(length.is_some(), "a declared part size gives a total");
    assert!(aborted.get().is_none(), "nothing recorded before polling");
    let mut seen = Vec::new();
    let mut error = None;
    while let Some(chunk) = stream.next().await {
        match chunk {
            Ok(bytes) => {
                assert!(error.is_none(), "nothing follows the error");
                seen.extend_from_slice(&bytes);
            }
            Err(e) => {
                assert!(error.is_none(), "one error");
                assert!(e.downcast_ref::<LengthMismatch>().is_some(), "typed: {e}");
                error = Some(e.to_string());
            }
        }
    }
    let error = error.expect("the mismatch is an error");
    let Some(Aborted::Length(recorded)) = aborted.get() else {
        panic!("recorded for the transport");
    };
    assert_eq!(recorded.to_string(), error, "the slot and the stream agree");
    assert_eq!(
        (recorded.filename.as_str(), recorded.declared),
        ("sized.bin", declared)
    );
    (String::from_utf8_lossy(&seen).into_owned(), error)
}

#[tokio::test]
async fn a_streamed_part_longer_than_declared_aborts_instead_of_overrunning() {
    let (seen, error) = drive_mismatch(5, &["abc", "def", "ghi"]).await;
    assert!(
        seen.ends_with("abc"),
        "the offending chunk is withheld: {seen:?}"
    );
    assert!(
        !seen.contains("--B--") && !seen.contains("after"),
        "{seen:?}"
    );
    assert_eq!(
        error,
        "streamed upload \"sized.bin\" produced more than the 5 bytes it declared, so the request was aborted; a declared length must be exact"
    );
}

#[tokio::test]
async fn the_chunk_that_reaches_the_declared_length_waits_for_the_end_of_the_source() {
    let (seen, error) = drive_mismatch(5, &["ab", "cde", "", "f"]).await;
    assert!(seen.ends_with("ab"), "{seen:?}");
    assert!(error.contains("more than the 5 bytes"), "{error}");
}

#[tokio::test]
async fn a_streamed_part_shorter_than_declared_aborts_instead_of_closing_the_form() {
    let (seen, error) = drive_mismatch(40, &["abc", "def"]).await;
    assert!(seen.ends_with("abcdef"), "{seen:?}");
    assert!(
        !seen.contains("--B--") && !seen.contains("after"),
        "{seen:?}"
    );
    assert_eq!(
        error,
        "streamed upload \"sized.bin\" ended after 6 of the 40 bytes it declared, so the request was aborted; a declared length must be exact"
    );
    let source = futures_util::stream::iter(vec![Ok::<_, std::io::Error>("abcdef")]);
    let mut form = Form::with_boundary("B");
    form.file(
        "file",
        Upload::from_stream_with_length(source, 6, "sized.bin"),
    );
    let (bytes, _, _) = collect(form.into_body().expect("a valid form")).await;
    assert!(bytes.ends_with(b"abcdef\r\n--B--\r\n"));
}
