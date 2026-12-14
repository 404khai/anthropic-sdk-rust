// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;
use crate::{error::BodyError, streaming::bytes::capacity_for};

#[test]
fn a_declared_length_sizes_the_collection_buffer_only_up_to_a_limit() {
    assert_eq!(capacity_for(Some(10_000), 12), 10_000);
    assert_eq!(capacity_for(None, 12), 12);
    assert_eq!(capacity_for(Some(3), 12), 12, "never below what arrived");
    assert_eq!(
        capacity_for(Some(u64::MAX), 12),
        4 * 1024 * 1024,
        "a hostile Content-Length cannot demand more than the limit up front"
    );
}

#[tokio::test]
async fn a_stalled_body_yields_the_read_timeout_once_and_ends() {
    let chunks = futures_util::stream::iter([Ok::<_, std::io::Error>(b"abc".to_vec())])
        .chain(futures_util::stream::pending());
    let fires_at_once =
        SharedAsyncSleep::new(crate::transport::sleep_fn(|_| std::future::ready(())));
    let items: Vec<Result<Bytes, BodyError>> =
        ByteStream::from_response(http::Response::new(BodyChunks::new(
            Body::from_stream(chunks),
            fires_at_once,
            Duration::from_secs(60),
        )))
        .collect()
        .await;
    assert_eq!(items.len(), 2, "{items:?}");
    assert_eq!(items[0].as_ref().unwrap(), "abc");
    let error = items[1].as_ref().unwrap_err();
    assert!(matches!(error, BodyError::Timeout(_)), "{error:?}");
    assert!(error.to_string().contains("read_timeout"), "{error}");
}

#[tokio::test]
async fn a_transport_timeout_mid_body_stays_a_timeout() {
    let chunks = futures_util::stream::iter([Err::<Vec<u8>, _>(
        crate::transport::TransportError::timeout("the transport's own body deadline"),
    )]);
    let items: Vec<Result<Bytes, BodyError>> =
        ByteStream::from_response(http::Response::new(BodyChunks::new(
            Body::from_stream(chunks),
            no_timer(),
            Duration::from_secs(60),
        )))
        .collect()
        .await;
    assert!(
        matches!(&items[..], [Err(BodyError::Timeout(_))]),
        "{items:?}"
    );
}

#[tokio::test]
async fn a_byte_stream_exposes_its_envelope_then_yields_the_body_undecoded() {
    let mut response = http::Response::new(chunked_response(vec![b"PK\x03\x04", &[0u8, 255, 10]]));
    response
        .headers_mut()
        .insert(REQUEST_ID, http::HeaderValue::from_static("req_bin"));
    response.headers_mut().insert(
        "content-type",
        http::HeaderValue::from_static("application/zip"),
    );
    response
        .headers_mut()
        .insert("content-length", http::HeaderValue::from_static(" 7 "));
    let mut stream = ByteStream::from_response(response);
    assert_eq!(stream.status(), 200);
    assert_eq!(stream.request_id(), Some("req_bin"));
    assert_eq!(stream.content_type(), Some("application/zip"));
    assert_eq!(stream.content_length(), Some(7));
    assert_eq!(stream.header("Content-Type"), Some("application/zip"));
    let shown = format!("{stream:?}");
    assert!(shown.contains("ByteStream"), "{shown}");
    assert!(shown.contains("req_bin"), "{shown}");
    assert_eq!(
        stream.next().await.unwrap().unwrap().as_ref(),
        b"PK\x03\x04"
    );
    assert_eq!(
        stream.next().await.unwrap().unwrap().as_ref(),
        [0u8, 255, 10]
    );
    assert!(stream.next().await.is_none());
    assert!(stream.is_terminated());
    assert!(stream.next().await.is_none());
}

#[tokio::test]
async fn byte_stream_bytes_collects_every_shape_of_body() {
    for chunks in [
        vec![],
        vec![&b"whole"[..]],
        vec![&b"ab"[..], b"", b"cd", b"e"],
    ] {
        let expected: Vec<u8> = chunks.concat();
        let got = ByteStream::from_response(http::Response::new(chunked_response(chunks)))
            .bytes()
            .await
            .expect("no transport error");
        assert_eq!(got.as_ref(), expected.as_slice());
    }
    #[cfg(feature = "rt-tokio")]
    {
        let dir = tempfile::tempdir().expect("a directory");
        let path = dir.path().join("sdk-save-to");
        std::fs::write(&path, "longer than what comes").unwrap();
        let chunks = vec![&b"ab"[..], b"", b"cd"];
        ByteStream::from_response(http::Response::new(chunked_response(chunks)))
            .save_to(&path)
            .await
            .expect("no error");
        assert_eq!(std::fs::read(&path).unwrap(), b"abcd");
    }
    // No numeric Content-Length: absent, then unparsable.
    let stream = ByteStream::from_response(http::Response::new(chunked_response(vec![b"x"])));
    assert_eq!(stream.content_length(), None);
    assert_eq!(stream.content_type(), None);
    let mut response = http::Response::new(response_from(""));
    response
        .headers_mut()
        .insert("content-length", http::HeaderValue::from_static("lots"));
    let stream = ByteStream::from_response(response);
    assert_eq!(stream.content_length(), None);
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn a_file_that_cannot_be_saved_is_named() {
    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("gone").join("report.csv");
    let error = ByteStream::from_body("a").save_to(&path).await.unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    assert!(error.to_string().contains("report.csv"), "{error}");
}

#[tokio::test]
async fn a_transport_error_mid_body_is_yielded_once_and_ends_the_byte_stream() {
    let response = || http::Response::new(test_bytes(broken_after(b"abc")));
    let mut stream = ByteStream::from_response(response());
    assert_eq!(stream.next().await.unwrap().unwrap().as_ref(), b"abc");
    assert!(matches!(
        stream.next().await,
        Some(Err(BodyError::Connection(error))) if error.is_incomplete_body()
    ));
    assert!(stream.next().await.is_none(), "nothing after the error");
    assert!(stream.is_terminated());
    #[cfg(feature = "rt-tokio")]
    {
        // save_to() reports the failure and keeps the partial file.
        let dir = tempfile::tempdir().expect("a directory");
        let path = dir.path().join("sdk-save-to-broken");
        let error = ByteStream::from_response(response())
            .save_to(&path)
            .await
            .unwrap_err();
        let inner = error
            .get_ref()
            .and_then(|inner| inner.downcast_ref::<BodyError>());
        assert!(
            matches!(inner, Some(BodyError::Connection { .. })),
            "{error:?}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"abc");
    }
    // bytes() reports the failure and drops the partial body.
    assert!(matches!(
        ByteStream::from_response(response()).bytes().await,
        Err(BodyError::Connection(error)) if error.is_incomplete_body()
    ));
}

#[cfg(feature = "rt-tokio")]
#[tokio::test(start_paused = true)]
async fn one_timer_serves_many_chunks_and_a_wait_gets_the_whole_limit() {
    let started = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = started.clone();
    let sleep = SharedAsyncSleep::new(crate::transport::sleep_fn(move |duration| {
        counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        tokio::time::sleep(duration)
    }));
    let pause = |ms| tokio::time::sleep(Duration::from_millis(ms));
    let steady = futures_util::stream::iter(0..20)
        .then(move |_| pause(10))
        .map(|()| Ok::<_, std::io::Error>("a"));
    let body = Body::from_stream(steady.chain(futures_util::stream::pending()));
    let limit = Duration::from_millis(120);
    let mut stream =
        ByteStream::from_response(http::Response::new(BodyChunks::new(body, sleep, limit)));
    for _ in 0..20 {
        stream.try_next().await.expect("in time").expect("a chunk");
    }
    assert_eq!(started.load(std::sync::atomic::Ordering::SeqCst), 2);
    // The reader is away for longer than the limit, which is not the server's silence.
    pause(150).await;
    let waiting = tokio::time::Instant::now();
    assert!(matches!(
        stream.try_next().await,
        Err(BodyError::Timeout(_))
    ));
    assert_eq!(waiting.elapsed(), limit);
}
