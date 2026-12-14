// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Multipart uploads.

use anthropic::{
    Upload,
    middleware::from_fn,
    streaming::ByteStream,
    transport::{AttemptOptions, TransportError, client_fn},
};

use super::*;

/// Whatever was waited for was a deadline.
fn assert_no_backoff(sleep: &InstantSleep) {
    let sleeps = sleep.sleeps();
    assert!(
        sleeps.iter().all(|nap| *nap == Client::DEFAULT_TIMEOUT),
        "{sleeps:?}"
    );
}

/// Three chunks, 19 bytes in all, produced only when polled.
fn chunked_contents()
-> impl futures_util::Stream<Item = Result<Vec<u8>, std::io::Error>> + Send + 'static {
    futures_util::stream::iter(["streamed ", "file ", "bytes"].map(|s| Ok(s.as_bytes().to_vec())))
}

/// The multipart boundary out of a recorded Content-Type.
fn boundary_of(request: &anthropic::transport::mock::RecordedRequest) -> String {
    let content_type = request.header("content-type").expect("a Content-Type");
    let Some(boundary) = content_type.strip_prefix("multipart/form-data; boundary=") else {
        panic!("not a multipart body: {content_type}");
    };
    boundary.to_owned()
}

#[test]
fn an_in_memory_upload_is_handed_over_whole_and_replays_across_a_retry() {
    use std::sync::atomic::AtomicBool;

    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(503, ERROR_BODY).push_json(200, "{}");
    let client = client_on(&mock, &sleep, 1);
    let upload = Upload::from_bytes("hello, world\n", "notes/hello.txt");
    let _ = block_on(send_upload(&client, upload).raw()).expect("the retry lands the 200");
    let requests = mock.requests();
    assert_eq!(requests.len(), 2, "one retry");
    let (first, second) = (&requests[0], &requests[1]);
    let boundary = boundary_of(first);
    let body = std::str::from_utf8(&first.body).expect("a UTF-8 form");
    assert!(
        body.starts_with(&format!("--{boundary}\r\n"))
            && body.contains("filename=\"notes/hello.txt\"")
            && body.contains("hello, world\n")
            && body.ends_with(&format!("\r\n--{boundary}--\r\n")),
        "{body:?}"
    );
    assert_eq!(
        first.body, second.body,
        "the same encoding, boundary included"
    );
    assert_eq!(first.header("content-type"), second.header("content-type"));
    assert_eq!(second.header("x-stainless-retry-count"), Some("1"));

    // The transport gets it as one buffer.
    let buffered = Arc::new(AtomicBool::new(false));
    let flag = buffered.clone();
    let client = builder_with_key("k")
        .http_client(client_fn(move |request: http::Request<Body>, _| {
            let whole = request.into_body().try_into_bytes();
            flag.store(whole.is_ok_and(|bytes| !bytes.is_empty()), Ordering::SeqCst);
            async { Ok(http::Response::new(Body::from("{}"))) }
        }))
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    let upload = Upload::from_bytes("hello, world\n", "notes/hello.txt");
    let _ = block_on(send_upload(&client, upload).raw()).expect("a 200");
    assert!(
        buffered.load(Ordering::SeqCst),
        "an in-memory form is not streamed"
    );
}

#[test]
fn a_streamed_upload_is_neither_retried_nor_redirected() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(503, ERROR_BODY);
    let client = client_on(&mock, &sleep, 2);
    let upload = Upload::from_stream(chunked_contents(), "big.csv");
    let err = block_on(send_upload(&client, upload).raw())
        .expect_err("a streamed body cannot be retried");
    assert_eq!(status_of(&err), Some(503));
    assert_eq!(mock.requests().len(), 1, "exactly one attempt");
    let request = mock.last_request();
    assert_eq!(
        request.header("content-length"),
        None,
        "no length was declared"
    );
    let boundary = boundary_of(&request);
    let body = std::str::from_utf8(&request.body).expect("a UTF-8 form");
    assert!(
        body.contains("filename=\"big.csv\"")
            && body.contains("streamed file bytes")
            && body.ends_with(&format!("\r\n--{boundary}--\r\n")),
        "the transport received the whole form as one stream: {body:?}"
    );

    mock.push_response(redirect(307, "https://elsewhere.test/v1/landed"));
    let upload = Upload::from_stream(chunked_contents(), "big.csv");
    let err = block_on(send_upload(&client, upload).raw()).expect_err("the 307 is not followed");
    assert_eq!(status_of(&err), Some(307));
    assert_eq!(mock.requests().len(), 2, "no second hop");

    mock.push_json(200, "{}");
    let upload = Upload::from_stream_with_length(chunked_contents(), 19, "big.csv");
    let _ = block_on(send_upload(&client, upload).raw()).expect("scripted 200");
    let request = mock.last_request();
    assert_eq!(
        request.header("content-length").map(str::to_owned),
        Some(request.body.len().to_string())
    );
    assert_no_backoff(&sleep);
}

#[test]
fn an_upload_goes_through_middleware_which_is_told_if_it_can_be_retried() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, "{}").push_json(200, "{}");
    let client = client_on(&mock, &sleep, 2)
        .to_builder()
        .middleware(from_fn(|mut request, next| async move {
            let options: &AttemptOptions = request.extensions().get().expect("the options");
            let retries = options.max_retries.into();
            request.headers_mut().insert("x-retries", retries);
            next.run(request).await
        }))
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    for (upload, retries) in [
        (Upload::from_bytes("streamed file bytes", "a.txt"), "2"),
        (Upload::from_stream(chunked_contents(), "a.txt"), "0"),
    ] {
        let _ = block_on(send_upload(&client, upload).raw()).expect("a 200");
        let request = mock.last_request();
        assert_eq!(request.header("x-retries"), Some(retries));
        assert!(String::from_utf8_lossy(&request.body).contains("streamed file bytes"));
    }
}

#[test]
fn only_an_in_memory_upload_is_retried_after_a_transport_error() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = client_on(&mock, &sleep, 3);
    mock.push_error(TransportError::connect(std::io::Error::other("refused")));
    let upload = Upload::from_stream(chunked_contents(), "big.csv");
    let err = block_on(send_upload(&client, upload).raw())
        .expect_err("a streamed body is not retried after a transport failure");
    assert!(err.is_connect(), "{err:?}");
    assert_eq!(mock.requests().len(), 1);
    mock.push_stall();
    let upload = Upload::from_stream(chunked_contents(), "big.csv");
    let err = block_on(send_upload(&client, upload).raw())
        .expect_err("nor after the attempt's deadline passed");
    assert!(err.is_timeout(), "{err:?}");
    assert_eq!(mock.requests().len(), 2);
    assert_no_backoff(&sleep);
    // A form in memory is retried.
    mock.push_error(TransportError::connect(std::io::Error::other("refused")));
    mock.push_json(200, "{}");
    let upload = Upload::from_bytes("abc", "a.txt");
    let _ = block_on(send_upload(&client, upload).raw()).expect("retried to the 200");
    assert_eq!(mock.requests().len(), 4, "a failure, then the retry");
}

#[test]
fn a_spent_body_goes_out_once_whatever_the_server_hints() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = client_on(&mock, &sleep, 5);
    mock.push_response(response(
        500,
        &[
            ("x-should-retry", "true"),
            ("content-type", "application/json"),
        ],
        ERROR_BODY,
    ));
    let upload = Upload::from_stream(chunked_contents(), "big.csv");
    let err = block_on(send_upload(&client, upload).raw())
        .expect_err("x-should-retry cannot conjure up a second body");
    assert_eq!(status_of(&err), Some(500));
    mock.push_json(429, ERROR_BODY);
    let upload = Upload::from_stream_with_length(chunked_contents(), 19, "big.csv");
    let err = block_on(send_upload(&client, upload).raw()).expect_err("neither can a 429");
    assert_eq!(status_of(&err), Some(429));
    assert_eq!(mock.requests().len(), 2, "one attempt each");
    assert_no_backoff(&sleep);
}

#[test]
fn a_source_that_fails_mid_upload_is_the_error_and_is_never_polled_again() {
    let polled = Arc::new(AtomicUsize::new(0));
    let count = polled.clone();
    let source = futures_util::stream::iter([
        Ok(b"first chunk ".to_vec()),
        Err(std::io::Error::other("the disk went away")),
        Ok(b"never read".to_vec()),
    ])
    .inspect(move |_| {
        count.fetch_add(1, Ordering::SeqCst);
    });
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, "{}");
    let client = client_on(&mock, &sleep, 3);
    let upload = Upload::from_stream(source, "big.csv");
    let err =
        block_on(send_upload(&client, upload).raw()).expect_err("a failing source fails the call");
    assert!(
        is_refused_for(&err, "UploadRead", "big.csv") && !err.is_retryable(),
        "{err:?}"
    );
    let cause = err.downcast_ref::<std::io::Error>().expect("the source's");
    assert_eq!(cause.to_string(), "the disk went away");
    assert_eq!(
        polled.load(Ordering::SeqCst),
        2,
        "read up to its error and never restarted"
    );
    assert_eq!(mock.remaining(), 1, "the scripted 200 was never reached");
    assert_no_backoff(&sleep);
}

#[test]
fn a_source_that_cannot_reach_its_own_server_is_the_error() {
    let source = futures_util::stream::iter([Err::<Vec<u8>, _>("the bucket refused")]);
    // reqwest reports a failure to connect if the source's error has such a cause.
    let http = client_fn(|request: http::Request<Body>, _| async move {
        let error = request.into_body().bytes().await.expect_err("no source");
        Err::<http::Response<Body>, _>(TransportError::connect(error.to_string()))
    });
    let client = builder_with_key("transport-test-key").http_client(http);
    let client = client.async_sleep(InstantSleep::new()).build();
    let source = ByteStream::from_body(Body::from_stream(source));
    let upload = Upload::from(source).filename("big.csv");
    let err =
        block_on(send_upload(&client.expect("a client"), upload).raw()).expect_err("no source");
    assert!(
        is_refused_for(&err, "UploadRead", "big.csv") && !err.is_connect(),
        "{err:?}"
    );
}

#[test]
fn a_name_is_sent_as_given_and_none_is_made_up() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = client_on(&mock, &sleep, 0);
    for (upload, name) in [
        (Upload::from(b"abc".to_vec()), ""),
        (Upload::from_bytes("abc", ""), ""),
        (Upload::from_bytes("abc", "a.txt").filename("b/c"), "b/c"),
    ] {
        mock.push_json(200, "{}");
        let _ = block_on(send_upload(&client, upload).raw()).expect("a 200");
        let head =
            format!("filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\nabc");
        let body = mock.last_request().body;
        assert!(String::from_utf8_lossy(&body).contains(&head), "{body:?}");
    }
}

#[test]
fn a_download_is_uploaded_with_its_type_and_length() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = client_on(&mock, &sleep, 0);
    for (encoding, has_length) in [(None, true), (Some("br"), false)] {
        let mut response = http::Response::builder()
            .header("content-type", "image/png")
            .header("content-length", "3");
        if let Some(encoding) = encoding {
            response = response.header("content-encoding", encoding);
        }
        mock.push_response(response.body("abc").expect("a valid response"))
            .push_json(200, "{}");
        let download: ByteStream = block_on(client.get("/v1/x")).expect("a download");
        let _ = block_on(send_upload(&client, Upload::from(download).filename("copy")).raw())
            .expect("a 200");
        let request = mock.last_request();
        let head = "filename=\"copy\"\r\nContent-Type: image/png\r\n\r\nabc";
        assert!(String::from_utf8_lossy(&request.body).contains(head));
        assert_eq!(request.header("content-length").is_some(), has_length);
    }
}

#[test]
fn a_download_whose_type_is_no_media_type_is_uploaded_without() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let response = http::Response::builder().header("content-type", "binary");
    mock.push_response(response.body("abc").expect("a valid response"));
    let client = client_on(&mock, &sleep, 0);
    let download: ByteStream = block_on(client.get("/v1/x")).expect("a download");
    let upload = Upload::from(download);
    assert_eq!(upload.get_content_type(), "application/octet-stream");
}

#[test]
fn a_download_keeps_any_type_that_is_a_media_type() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = client_on(&mock, &sleep, 0);
    for media_type in [
        "text/plain ; charset=utf-8",
        "text/plain\t; charset=utf-8",
        "text/plain;\tcharset=utf-8",
        "x/!#$%&'*+-.^_`|~",
    ] {
        let response = http::Response::builder().header("content-type", media_type);
        mock.push_response(response.body("abc").expect("a valid response"));
        let download: ByteStream = block_on(client.get("/v1/x")).expect("a download");
        assert_eq!(Upload::from(download).get_content_type(), media_type);
    }
}

#[test]
fn a_wrong_declared_length_is_an_upload_length_mismatch() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, "{}");
    let client = client_on(&mock, &sleep, 3);
    let upload = Upload::from_stream_with_length(chunked_contents(), 12, "big.csv");
    let err =
        block_on(send_upload(&client, upload).raw()).expect_err("19 bytes against 12 declared");
    assert!(is_refused(&err, "UploadLengthMismatch"), "{err:?}");
    let upload = Upload::from_stream_with_length(chunked_contents(), 64, "big.csv");
    let err =
        block_on(send_upload(&client, upload).raw()).expect_err("19 bytes against 64 declared");
    assert!(is_refused(&err, "UploadLengthMismatch"), "{err:?}");
    assert!(
        err.to_string().contains("ended after 19 of the 64 bytes"),
        "{err}"
    );
    assert_eq!(mock.remaining(), 1, "the scripted 200 was never reached");
    assert_no_backoff(&sleep);
}

#[test]
fn a_content_length_the_caller_set_goes_out_as_given() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, "{}");
    let client = client_on(&mock, &sleep, 0);
    let upload = Upload::from_stream_with_length(chunked_contents(), 19, "big.csv");
    let _ = block_on(
        send_upload(&client, upload)
            .header("content-length", "999")
            .raw(),
    )
    .expect("the scripted 200");
    assert_eq!(mock.last_request().header("content-length"), Some("999"));
}

#[test]
fn a_307_after_a_streamed_upload_is_the_response() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let sleep = InstantSleep::new();
    let client = builder_with_key("k")
        .base_url("https://api.test/")
        .max_retries(2)
        .http_client(client_fn(move |request: http::Request<Body>, _| {
            count.fetch_add(1, Ordering::SeqCst);
            async move {
                let body = request.into_body();
                assert!(
                    body.is_streaming(),
                    "a streamed form crosses the seam as a stream"
                );
                let mut chunks = Box::pin(body.into_stream());
                let first = chunks
                    .next()
                    .await
                    .expect("a first chunk")
                    .expect("read cleanly");
                assert!(!first.is_empty());
                drop(chunks);
                Ok(redirect(308, "https://api.test/v1/elsewhere"))
            }
        }))
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    let upload = Upload::from_stream(chunked_contents(), "big.csv");
    let err = block_on(send_upload(&client, upload).raw()).expect_err("the 308 is the response");
    assert_eq!(status_of(&err), Some(308), "{err:?}");
    assert_eq!(calls.load(Ordering::SeqCst), 1, "no hop, no retry");
}

#[test]
fn a_redirect_that_drops_the_body_is_followed_even_after_a_streamed_upload() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = client_on(&mock, &sleep, 0);
    let statuses = [303, 302, 301];
    for status in statuses {
        mock.push_response(redirect(status, "/prefix/v1/landed"))
            .push_json(200, "{}");
        let upload = Upload::from_stream_with_length(chunked_contents(), 19, "big.csv");
        let _ = block_on(send_upload(&client, upload).raw()).expect("followed to the 200");
        let requests = mock.requests();
        let (sent, hop) = (&requests[requests.len() - 2], &requests[requests.len() - 1]);
        assert_eq!(sent.method.as_str(), UPLOAD.method);
        assert_eq!(
            sent.header("content-length").map(str::to_owned),
            Some(sent.body.len().to_string()),
            "the one upload announced its exact size"
        );
        assert_eq!(hop.method, http::Method::GET, "after a {status}");
        assert!(hop.body.is_empty(), "after a {status}");
        assert_eq!(hop.header("content-type"), None, "after a {status}");
        assert_eq!(hop.header("content-length"), None, "after a {status}");
        assert_eq!(hop.uri.path(), "/prefix/v1/landed");
        assert_eq!(
            hop.header(CREDENTIAL_HEADER),
            Some(as_sent("transport-test-key")),
            "same origin keeps the key"
        );
    }
}

#[test]
fn a_form_is_redirected_across_origins_without_credentials() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_response(redirect(307, "https://uploads.elsewhere.test/v1/files"))
        .push_json(200, "{}");
    let client = client_on(&mock, &sleep, 0);
    let upload = Upload::from_bytes("hello, world\n", "notes/hello.txt");
    let _ = block_on(
        send_upload(&client, upload)
            .header("cookie", "session=secret")
            .raw(),
    )
    .expect("followed to the 200");
    let requests = mock.requests();
    assert_eq!(requests.len(), 2, "one hop");
    let (first, hop) = (&requests[0], &requests[1]);
    assert_eq!(
        first.header(CREDENTIAL_HEADER),
        Some(as_sent("transport-test-key"))
    );
    assert_eq!(first.header("cookie"), Some("session=secret"));
    assert_eq!(hop.uri.host(), Some("uploads.elsewhere.test"));
    assert_eq!(hop.method, first.method, "a 307 keeps the method");
    assert_eq!(hop.body, first.body, "the same encoding, boundary included");
    assert_eq!(boundary_of(hop), boundary_of(first));
    for name in [CREDENTIAL_HEADER, "cookie"] {
        assert_eq!(hop.header(name), None, "{name} crossed the origin");
    }
    assert!(sleep.sleeps().is_empty(), "no backoff between hops");
}
