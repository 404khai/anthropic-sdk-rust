// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Multipart uploads.

use std::time::Duration;

use anthropic::Upload;
use futures_util::StreamExt;

use super::*;

/// The multipart boundary out of a recorded Content-Type.
fn boundary_of(recorded: &Recorded) -> String {
    let content_type = recorded.header("content-type").expect("a Content-Type");
    let Some(boundary) = content_type.strip_prefix("multipart/form-data; boundary=") else {
        panic!("not a multipart body: {content_type}");
    };
    boundary.to_owned()
}

/// The part of a recorded multipart body named `name`: its header
/// lines after Content-Disposition's name, and its contents.
fn part<'a>(recorded: &'a Recorded, boundary: &str, name: &str) -> (&'a str, &'a str) {
    let opener = format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"");
    let Some(start) = recorded.body.find(&opener) else {
        panic!("no part named {name:?} in {:?}", recorded.body);
    };
    let rest = &recorded.body[start + opener.len()..];
    let (head, rest) = rest.split_once("\r\n\r\n").expect("part headers end");
    let end = rest
        .find(&format!("\r\n--{boundary}"))
        .expect("part ends at a delimiter");
    (head, &rest[..end])
}

/// Three chunks, 19 bytes in all, produced only when polled.
fn chunked_contents()
-> impl futures_util::Stream<Item = Result<Vec<u8>, std::io::Error>> + Send + 'static {
    futures_util::stream::iter(["streamed ", "file ", "bytes"].map(|s| Ok(s.as_bytes().to_vec())))
}

#[tokio::test]
async fn an_upload_is_one_multipart_form_with_the_file_as_a_part() {
    let (base_url, handle) = serve(vec![ok()]);
    let client = wire_client(&base_url, 0);
    let upload = Upload::from_bytes("hello, world\n", "notes/hello.txt");
    let response = send_upload(&client, upload)
        .raw()
        .await
        .expect("scripted 200 exchange");
    assert_eq!(response.status(), 200);
    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 1);
    let recorded = &recorded[0];
    UPLOAD.assert_request_line(recorded);
    let boundary = boundary_of(recorded);
    assert!((32..=70).contains(&boundary.len()), "{boundary}");
    assert_eq!(
        recorded.header("content-length").map(str::to_owned),
        Some(recorded.body.len().to_string()),
        "an in-memory form announces its exact size"
    );
    assert_eq!(recorded.header("transfer-encoding"), None);
    assert!(
        recorded.body.starts_with(&format!("--{boundary}\r\n")),
        "{:?}",
        recorded.body
    );
    assert!(
        recorded.body.ends_with(&format!("\r\n--{boundary}--\r\n")),
        "the close delimiter ends the body: {:?}",
        recorded.body
    );
    let (head, contents) = part(recorded, &boundary, UPLOAD_PART);
    assert_eq!(
        head,
        "; filename=\"notes/hello.txt\"\r\nContent-Type: application/octet-stream"
    );
    assert_eq!(contents, "hello, world\n");
}

#[tokio::test]
async fn a_file_on_disk_is_read_again_for_a_retry_and_a_redirect() {
    let (base_url, handle) = serve(vec![
        busy(429),
        Exchange::new(307, "").header("location", "/v1/elsewhere"),
        ok(),
    ]);
    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("wire-upload.txt");
    let on_disk = "on disk ".repeat(50_000);
    std::fs::write(&path, &on_disk).expect("written");
    let upload = Upload::from_path(&path).await.expect("opened");
    std::fs::remove_file(&path).expect("removed");
    let _ = send_upload(&wire_client(&base_url, 1), upload)
        .raw()
        .await
        .expect("the last hop lands the 200");
    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 3);
    for request in &recorded {
        assert_eq!(
            request.header("content-length"),
            Some(request.body.len().to_string().as_str())
        );
        let (_, contents) = part(request, &boundary_of(request), UPLOAD_PART);
        assert!(contents == on_disk, "the whole file");
    }
}

#[tokio::test]
async fn a_file_on_disk_can_have_another_name_and_type() {
    let (base_url, handle) = serve(vec![ok()]);
    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("wire-renamed.txt");
    std::fs::write(&path, "{}").expect("written");
    let upload = Upload::from_path(&path).await.expect("opened");
    let upload = upload
        .filename("other.txt")
        .content_type("application/json");
    let _ = send_upload(&wire_client(&base_url, 0), upload)
        .raw()
        .await
        .expect("a 200");
    let recorded = finish(handle).await;
    let (head, _) = part(&recorded[0], &boundary_of(&recorded[0]), UPLOAD_PART);
    assert_eq!(
        head,
        "; filename=\"other.txt\"\r\nContent-Type: application/json"
    );
}

#[tokio::test]
async fn a_streamed_upload_goes_out_chunked_once_and_is_not_retried() {
    let (base_url, handle) = serve(vec![Exchange::new(503, ERROR_BODY)]);
    let client = wire_client(&base_url, 2);
    let upload = Upload::from_stream(chunked_contents(), "big.csv");
    let err = send_upload(&client, upload)
        .raw()
        .await
        .expect_err("a streamed body cannot be retried");
    assert_eq!(status_of(&err), Some(503));
    drop(client);
    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 1, "exactly one attempt");
    let recorded = &recorded[0];
    assert_eq!(recorded.header("transfer-encoding"), Some("chunked"));
    assert_eq!(recorded.header("content-length"), None);
    let boundary = boundary_of(recorded);
    let (head, contents) = part(recorded, &boundary, UPLOAD_PART);
    assert_eq!(
        head,
        "; filename=\"big.csv\"\r\nContent-Type: application/octet-stream"
    );
    assert_eq!(contents, "streamed file bytes");
    assert!(
        recorded.body.ends_with(&format!("\r\n--{boundary}--\r\n")),
        "{:?}",
        recorded.body
    );
}

/// Reads what arrives until the client hangs up, and answers nothing.
fn absorb_one_request() -> (String, std::thread::JoinHandle<String>) {
    let (listener, base_url) = bind();
    listener
        .set_nonblocking(true)
        .expect("nonblocking test listener");
    let handle = std::thread::spawn(move || {
        use std::io::Read;
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    if std::time::Instant::now() > deadline {
                        return String::new();
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(e) => panic!("accept failed: {e}"),
            }
        };
        stream.set_nonblocking(false).expect("blocking stream");
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .expect("read timeout");
        let mut received = Vec::new();
        let mut chunk = [0_u8; 4096];
        // Until EOF, a reset, or the timeout: all mean the client is done.
        while let Ok(n) = stream.read(&mut chunk) {
            if n == 0 {
                break;
            }
            received.extend_from_slice(&chunk[..n]);
        }
        String::from_utf8_lossy(&received).into_owned()
    });
    (base_url, handle)
}

#[tokio::test]
async fn a_streamed_upload_with_a_declared_length_announces_the_exact_total() {
    let (base_url, handle) = serve(vec![ok()]);
    let client = wire_client(&base_url, 0);
    let upload = Upload::from_stream_with_length(chunked_contents(), 19, "big.csv");
    let _ = send_upload(&client, upload)
        .raw()
        .await
        .expect("scripted 200 exchange");
    let request = &finish(handle).await[0];
    assert_eq!(request.header("transfer-encoding"), None);
    assert_eq!(
        request.header("content-length").map(str::to_owned),
        Some(request.body.len().to_string())
    );
}

#[tokio::test]
async fn a_streamed_upload_longer_than_declared_is_aborted_not_truncated() {
    let (base_url, handle) = absorb_one_request();
    let client = wire_client(&base_url, 2);
    // The pause lets the first chunk reach the server before the second one overruns.
    let contents = chunked_contents().then(|chunk| async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        chunk
    });
    let upload = Upload::from_stream_with_length(contents, 12, "big.csv");
    let err = send_upload(&client, upload)
        .raw()
        .await
        .expect_err("the overrun aborts the request");
    assert!(is_refused(&err, "UploadLengthMismatch"), "{err:?}");
    assert!(
        err.to_string()
            .contains("\"big.csv\" produced more than the 12 bytes it declared"),
        "{err}"
    );
    drop(client);
    let received = tokio::task::spawn_blocking(move || handle.join().expect("server thread"))
        .await
        .expect("join task");
    assert!(received.contains("streamed "), "{received:?}");
    assert!(
        !received.contains("file ") && !received.contains("--\r\n"),
        "the overrunning chunk is withheld and no delimiter closes the form: {received:?}"
    );
}

#[tokio::test]
async fn several_files_under_one_field_are_a_part_each_in_order() {
    let (base_url, handle) = serve(vec![ok()]);
    let client = wire_client(&base_url, 0);
    let uploads = vec![
        Upload::from_bytes("---\nname: first\n", "bundle/SKILL.md"),
        Upload::from_bytes(br#"{"name":"first"}"#.to_vec(), "bundle/manifest.json"),
    ];
    let _ = send_uploads(&client, uploads)
        .raw()
        .await
        .expect("scripted 200 exchange");
    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 1);
    let recorded = &recorded[0];
    UPLOADS.assert_request_line(recorded);
    let boundary = boundary_of(recorded);
    let (first_head, first) = part(recorded, &boundary, UPLOADS_PARTS[0]);
    assert_eq!(
        first_head,
        "; filename=\"bundle/SKILL.md\"\r\nContent-Type: application/octet-stream"
    );
    assert_eq!(first, "---\nname: first\n");
    // The second part of the same name starts after the first.
    let after_first = recorded.body.find(first).expect("first contents") + first.len();
    let second_opener = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"{}\"; filename=\"bundle/manifest.json\"\r\nContent-Type: application/octet-stream\r\n\r\n{{\"name\":\"first\"}}\r\n",
        UPLOADS_PARTS[1]
    );
    assert!(
        recorded.body[after_first..].contains(&second_opener),
        "the second file follows as its own part: {:?}",
        recorded.body
    );
    assert_eq!(
        recorded.body.matches("filename=").count(),
        2,
        "exactly the two files"
    );
    if let Some((name, value)) = UPLOADS_TEXT_PART {
        assert_eq!(part(recorded, &boundary, name), ("", value));
    }
    assert!(
        recorded.body.ends_with(&format!("\r\n--{boundary}--\r\n")),
        "{:?}",
        recorded.body
    );
}
