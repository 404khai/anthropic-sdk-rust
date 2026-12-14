// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Bodies of custom requests.

use super::*;

#[tokio::test]
async fn an_invalid_request_fails_when_awaited() {
    let (client, mock, _) = mocked(builder());
    let not_json = std::collections::BTreeMap::from([((1, 2), 3)]);
    assert!(is_refused(
        client.get::<()>("/x").header("x a", "1").await,
        "InvalidHeaderName"
    ));
    assert!(is_refused(
        client.get::<()>("/x").append_header("x-a", "a\nb").await,
        "InvalidHeaderValue"
    ));
    assert!(is_refused(
        client.post::<()>("/x").json_body(&not_json).await,
        "InvalidBody"
    ));
    assert!(is_refused(
        client.post::<()>("/x").json_body(&not_json).raw().await,
        "InvalidBody"
    ));
    let refused = client.post::<()>("/x").body("a\nb", "x").await;
    assert!(is_refused_for(
        &refused.expect_err("not sent"),
        "InvalidHeaderValue",
        "content-type"
    ));
    let no_files: [(&str, Upload); 0] = [];
    assert!(is_refused(
        client
            .post::<()>("/x")
            .multipart_body(&not_json, no_files)
            .await,
        "InvalidBody"
    ));
    assert!(is_refused(
        client.post::<()>("/x").multipart_body("text", []).await,
        "InvalidBody"
    ));
    assert!(mock.requests().is_empty());
}

#[tokio::test]
async fn a_streamed_body_is_sent_once() {
    let (client, mock, _) = mocked(builder());
    mock.push_json(500, "{}");
    assert!(
        client
            .put::<()>("/x")
            .body("text/plain", chunks(&["a", "b"]))
            .await
            .is_err()
    );
    let request = mock.last_request();
    assert_eq!((mock.requests().len(), &request.body[..]), (1, &b"ab"[..]));
    assert_eq!(request.header("content-type"), Some("text/plain"));
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn a_file_is_sent_whole_after_an_attempt_that_read_part_of_it() {
    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("call-upload.txt");
    let on_disk = "on disk ".repeat(100_000);
    std::fs::write(&path, &on_disk).expect("written");
    let file = Upload::from_path(&path).await.expect("opened");
    std::fs::remove_file(&path).expect("removed");
    let broke = Arc::new(AtomicBool::new(false));
    let breaks_once = from_fn(move |request, next| async move {
        if broke.swap(true, Ordering::SeqCst) {
            return next.run(request).await;
        }
        let read = request.into_body().into_stream().take(2).count().await;
        Err(CallError::retryable(format!("broke after {read} chunks")))
    });
    let (client, mock) = on_the_clock(builder().initial_retry_delay(Duration::ZERO));
    mock.push_json(200, "null");
    client
        .post::<()>("/x")
        .multipart_body(&json!({}), [("file", file)])
        .middleware(breaks_once)
        .await
        .expect("retried");
    let request = mock.last_request();
    assert_eq!(request.options.retries_taken, 1);
    assert!(String::from_utf8_lossy(&request.body).contains(&on_disk));
}

#[tokio::test]
async fn a_streamed_body_states_the_length_it_knows_unless_the_header_is_removed() {
    let (client, mock, _) = mocked(builder());
    for removed in [false, true] {
        mock.push_json(200, "null");
        let pieces = stream::iter([Ok::<_, std::io::Error>("abc")]);
        let file = Upload::from_stream_with_length(pieces, 3, "a.txt");
        let call = client
            .post::<()>("/x")
            .multipart_body(&json!({}), [("file", file)]);
        if removed {
            call.remove_header("Content-Length").await.expect("sent");
        } else {
            call.await.expect("sent");
        }
        let request = mock.last_request();
        let length = request.body.len().to_string();
        assert_eq!(
            request.header("content-length"),
            (!removed).then_some(&*length)
        );
    }
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn a_streamed_body_keeps_its_length_behind_middleware() {
    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("call-upload.txt");
    std::fs::write(&path, "on disk ".repeat(100_000)).expect("written");
    let file = Upload::from_path(&path).await.expect("opened");
    let stream = Upload::from_stream_with_length(chunks(&["abc"]).into_stream(), 3, "a.txt");
    let passes = from_fn(|request, next| next.run(request));
    let (client, mock) = on_the_clock(builder().middleware(passes));
    let form = |upload| {
        let call = client.post::<()>("/x");
        call.multipart_body(&json!({}), [("file", upload)])
    };
    let stated = client.put("/x").body("text/plain", chunks(&["a", "b"]));
    mock.push_response(response(307, &[("location", "/y")], ""));
    for call in [
        form(file),
        form(stream),
        stated.header("content-length", "2"),
    ] {
        mock.push_json(200, "null");
        call.await.expect("sent");
    }
    let requests = mock.requests();
    assert_eq!(requests.len(), 4);
    for request in requests {
        let length = request.body.len().to_string();
        assert_eq!(request.header("content-length"), Some(&*length));
    }
}

#[tokio::test]
async fn a_multipart_body_has_its_fields_and_files_and_is_retried() {
    let (client, mock, _) = mocked(builder());
    mock.push_json(500, "{}").push_json(200, "null");
    let file = Upload::from_bytes("hello", "a.txt");
    client
        .post::<()>("/x")
        .multipart_body(&json!({ "name": "n" }), [("file", file)])
        .await
        .expect("retried");
    let request = mock.last_request();
    assert!(
        request
            .header("content-type")
            .is_some_and(|value| value.starts_with("multipart/form-data; boundary="))
    );
    let body = String::from_utf8_lossy(&request.body);
    let (field, file) = (
        body.find("name=\"name\"\r\n\r\nn\r\n"),
        body.find("name=\"file\"; filename=\"a.txt\""),
    );
    assert!(
        field.is_some() && field < file && body.contains("hello"),
        "{body}"
    );
}

#[tokio::test]
async fn a_default_content_type_holds_only_for_json() {
    let (client, mock, _) = mocked(builder().default_header("content-type", "application/x+json"));
    let form = || {
        let file = Upload::from_bytes("a", "a.txt");
        client
            .post::<()>("/x")
            .multipart_body(&json!({}), [("file", file)])
    };
    let boundary = "multipart/form-data; boundary=----formdata-";
    for (call, expected) in [
        (client.post("/x").json_body(&1), "application/x+json"),
        (client.post("/x").body("text/plain", "a"), "text/plain"),
        (
            client
                .post("/x")
                .header("content-type", "text/csv")
                .body("text/plain", "a"),
            "text/csv",
        ),
        (
            client
                .post("/x")
                .append_header("x-a", "1")
                .body("text/plain", "a"),
            "text/plain",
        ),
        (
            client
                .post("/x")
                .remove_header("content-type")
                .append_header("content-type", "text/csv")
                .body("text/plain", "a"),
            "text/csv",
        ),
        (form(), boundary),
        (form().remove_header("content-type"), boundary),
        (
            form().header("content-type", "multipart/form-data"),
            boundary,
        ),
        (
            form().header("content-type", "multipart/form-data; boundary=b"),
            boundary,
        ),
    ] {
        mock.push_json(200, "null");
        call.await.expect("sent");
        let request = mock.last_request();
        let sent = request.header("content-type").expect("a type");
        assert!(sent.starts_with(expected), "{sent}");
    }
}

#[tokio::test]
async fn the_last_body_is_the_one_sent() {
    let (client, mock, _) = mocked(builder());
    mock.push_json(200, "null");
    client
        .post::<()>("/x")
        .body("text/plain", "a")
        .json_body(&[1])
        .await
        .expect("sent");
    let request = mock.last_request();
    assert_eq!(
        (request.header("content-type"), request.json()),
        (Some("application/json"), json!([1]))
    );
}

#[tokio::test]
async fn a_media_type_goes_out_as_given_if_it_fits_one_header_line() {
    let (client, mock, _) = mocked(builder());
    for media_type in [
        "text/plain ; charset=utf-8",
        "text/plain\t; charset=utf-8",
        "text/plain;\tcharset=utf-8",
        "x/!#$%&'*+-.^_`|~",
    ] {
        mock.push_json(200, "null");
        let file = Upload::from_bytes("x", "a").content_type(media_type);
        let form = form_with(&client, &mock, file).await;
        assert!(
            form.contains(&format!("\r\nContent-Type: {media_type}\r\n\r\nx\r\n")),
            "{form:?}"
        );
    }
}

#[tokio::test]
async fn a_number_in_a_form_has_an_exponent_from_1e21() {
    let (client, mock, _) = mocked(builder());
    for (number, text) in [(9e20, "900000000000000000000"), (1e21, "1e+21")] {
        mock.push_json(200, "null");
        let file = Upload::from_bytes("x", "a");
        let call = client.post::<()>("/x");
        let call = call.multipart_body(&json!({ "n": number }), [("file", file)]);
        call.await.expect("sent");
        let form = String::from_utf8_lossy(&mock.last_request().body).into_owned();
        assert!(form.contains(&format!("\r\n\r\n{text}\r\n")), "{form:?}");
    }
}

/// The form that is sent for this file alone.
async fn form_with(client: &Client, mock: &MockHttpClient, file: Upload) -> String {
    client
        .post::<()>("/x")
        .multipart_body(&json!({}), [("file", file)])
        .await
        .expect("sent");
    String::from_utf8_lossy(&mock.last_request().body).into_owned()
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn an_empty_file_is_a_part_without_contents() {
    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("calls-empty.txt");
    std::fs::write(&path, "").expect("written");
    let file = Upload::from_path(&path).await.expect("opened");
    let (client, mock, _) = mocked(builder());
    mock.push_json(200, "null");
    let form = form_with(&client, &mock, file).await;
    assert!(
        form.contains("Content-Type: application/octet-stream\r\n\r\n\r\n--"),
        "{form:?}"
    );
}

#[cfg(all(feature = "rt-tokio", unix))]
#[tokio::test]
async fn a_pipe_is_read_to_its_end_and_can_be_sent_again() {
    let (reader, mut writer) = std::io::pipe().expect("a pipe");
    std::io::Write::write_all(&mut writer, b"piped").expect("written");
    drop(writer);
    let pipe = std::fs::File::from(std::os::fd::OwnedFd::from(reader));
    let file = Upload::from_file(pipe, "a.txt").await.expect("read");
    let (client, mock, _) = mocked(builder());
    mock.push_json(500, "{}").push_json(200, "null");
    let form = form_with(&client, &mock, file).await;
    assert!(form.contains("\r\n\r\npiped\r\n--"), "{form:?}");
    assert_eq!(mock.requests().len(), 2);
}

#[cfg(all(feature = "rt-tokio", target_os = "linux"))]
#[tokio::test]
async fn a_file_that_comes_in_several_reads_is_read_whole() {
    // The kernel hands it out a page at a time, and the stack is near its end.
    let file = Upload::from_path("/proc/self/smaps").await.expect("read");
    let (client, mock, _) = mocked(builder());
    mock.push_json(200, "null");
    assert!(form_with(&client, &mock, file).await.contains("[stack]"));
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn a_file_error_names_the_path_and_keeps_the_os_error() {
    let error = Upload::from_path("no-such-directory/a.txt")
        .await
        .expect_err("not there");
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    let message = error.to_string();
    assert!(message.starts_with("no-such-directory/a.txt: ") && message.contains("os error"));
    let cause = std::error::Error::source(&error).and_then(|cause| cause.downcast_ref());
    assert!(cause.and_then(std::io::Error::raw_os_error).is_some());
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn the_files_of_a_directory_are_sorted_by_their_whole_name() {
    let dir = tempfile::tempdir().expect("a directory");
    let directory = dir.path();
    std::fs::create_dir_all(directory.join("top/b")).expect("made");
    for name in ["a", "b/x", "c"] {
        std::fs::write(directory.join("top").join(name), "").expect("written");
    }
    let uploads = Upload::from_dir(directory.join("top")).await;
    let uploads = uploads.expect("read");
    let names: Vec<_> = uploads.iter().map(Upload::get_filename).collect();
    assert_eq!(names, ["top/a", "top/b/x", "top/c"]);
}

#[tokio::test]
async fn a_stream_is_read_to_its_end_after_its_stated_length() {
    let (client, mock, _) = mocked(builder());
    mock.push_json(200, "null");
    let pieces = stream::iter([Ok::<_, std::io::Error>("ab"), Ok("c"), Ok("")]);
    let file = Upload::from_stream_with_length(pieces, 3, "a.txt");
    let form = form_with(&client, &mock, file).await;
    assert!(form.contains("\r\n\r\nabc\r\n--"), "{form:?}");

    let pieces = stream::iter([Ok("ab"), Ok("c"), Err(std::io::Error::other("broken"))]);
    let file = Upload::from_stream_with_length(pieces, 3, "a.txt");
    let sent = client
        .post::<()>("/x")
        .multipart_body(&json!({}), [("file", file)])
        .await;
    assert!(
        sent.is_err(),
        "a read error after the stated length was ignored"
    );
}

#[tokio::test]
async fn a_streamed_body_that_passes_its_stated_length_fails_the_call() {
    let (client, mock, _) = mocked(builder());
    mock.push_json(200, "null");
    let call = client.put::<()>("/x").header("content-length", "3");
    let call = call.body("text/plain", chunks(&["ab", "cd"]));
    let error = call.await.expect_err("a byte too many");
    assert!(
        error.to_string().contains("longer than its content-length"),
        "{error}"
    );
}

#[tokio::test]
async fn a_streamed_body_hints_the_length_it_has_left() {
    let hints = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&hints);
    let reads_a_frame = from_fn(move |mut request, _next| {
        let seen = Arc::clone(&seen);
        async move {
            let body = request.body_mut();
            let first = http_body::Body::size_hint(body).exact();
            let frame = http_body_util::BodyExt::frame(body).await;
            let read = frame
                .and_then(Result::ok)
                .and_then(|frame| frame.into_data().ok());
            let then = http_body::Body::size_hint(body).exact();
            seen.lock()
                .unwrap()
                .push((first, read.map(|data| data.len()), then));
            Err(CallError::retryable("stopped after one frame"))
        }
    });
    let (client, _mock, _) = mocked(builder().middleware(reads_a_frame));
    let pieces = stream::iter([Ok::<_, std::io::Error>("ab"), Ok("c")]);
    let file = Upload::from_stream_with_length(pieces, 3, "a.txt");
    let sent = client
        .post::<()>("/x")
        .multipart_body(&json!({}), [("file", file)])
        .max_retries(0)
        .await;
    assert!(sent.is_err());
    let (first, read, then) = hints.lock().unwrap()[0];
    let (first, read) = (
        first.expect("a known length"),
        read.expect("a frame") as u64,
    );
    assert_eq!(then, Some(first - read));
}
