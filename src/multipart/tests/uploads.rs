// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn an_upload_from_a_path_has_the_files_name_and_contents() {
    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("upload.csv");
    std::fs::write(&path, "a,b\n").unwrap();
    let upload = Upload::from_path(&path).await.unwrap();
    assert_eq!(
        path.file_name(),
        Some(std::ffi::OsStr::new(&upload.filename))
    );
    assert_eq!(sent(&upload).await, b"a,b\n");
    let gone = Upload::from_path(dir.path().join("gone.csv")).await;
    let gone = gone.unwrap_err();
    assert_eq!(gone.kind(), std::io::ErrorKind::NotFound);
    assert!(gone.to_string().contains("gone.csv"), "{gone}");
    assert!(Upload::from_path("..").await.is_err(), "no file name");
}

#[cfg(all(feature = "rt-tokio", feature = "test-util"))]
#[tokio::test]
async fn a_large_file_reaches_the_mock_although_its_timer_never_waits() {
    use crate::transport::mock::{InstantSleep, MockHttpClient};

    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("big.bin");
    std::fs::write(&path, vec![7; 3 << 20]).unwrap();
    let mock = MockHttpClient::new();
    mock.push_json(200, "{}");
    let client = crate::ClientBuilder::for_tests()
        .max_retries(0)
        .http_client(mock.clone())
        .async_sleep(InstantSleep::new())
        .build()
        .expect("a client");
    let upload = Upload::from_path(&path).await.unwrap();
    let call = client.post::<serde_json::Value>("/x");
    let call = call.multipart_body(&(), [("file", upload)]);
    call.await.expect("no timeout");
    assert!(mock.last_request().body.len() > 3 << 20);
}

#[cfg(feature = "rt-tokio")]
async fn sent(upload: &Upload) -> Vec<u8> {
    match &upload.contents {
        Contents::File(file) => file
            .clone()
            .chunks()
            .map(Result::unwrap)
            .collect::<Vec<_>>()
            .await
            .concat(),
        Contents::Bytes(bytes) => bytes.to_vec(),
        Contents::Stream { .. } => panic!("a stream"),
    }
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn an_open_file_is_read_from_its_position_each_time() {
    use std::io::{Seek, SeekFrom, Write};

    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("upload.bin");
    let write_only = std::fs::File::create(&path).unwrap();
    write_only.set_len(1 << 20).unwrap();
    assert!(Upload::from_file(write_only, "").await.is_err());

    let contents: Vec<u8> = (0..=255).cycle().take(600 * 1024).collect();
    std::fs::write(&path, &contents).unwrap();
    let mut file = std::fs::File::open(&path).unwrap();
    file.seek(SeekFrom::Start(10)).unwrap();
    let other = Upload::from_file(file.try_clone().unwrap(), "")
        .await
        .unwrap();
    let upload = Upload::from_file(file, "big.bin").await.unwrap();
    assert!(format!("{upload:?}").ends_with("file_length: 614390, .. }"));
    let copy = upload.try_clone().unwrap();
    let (first, second) = futures_util::future::join(sent(&upload), sent(&other)).await;
    assert!(first == contents[10..] && second == first);
    let off_runtime =
        std::thread::spawn(move || futures_util::FutureExt::now_or_never(sent(&copy)));
    assert!(
        off_runtime.join().unwrap().unwrap() == first,
        "off the runtime"
    );

    let mut writer = std::fs::File::options().append(true).open(&path).unwrap();
    writer.write_all(b"more").unwrap();
    assert!(sent(&upload).await == first, "held to the length it had");

    let writer = std::fs::File::options().write(true).open(&path).unwrap();
    writer.set_len(20).unwrap();
    let mut form = Form::new();
    form.file("file", upload);
    let FormBody::Streamed { body, aborted, .. } = form.into_body().unwrap() else {
        panic!("streams");
    };
    assert!(body.try_clone().is_some());
    assert!(body.bytes().await.is_err());
    assert!(
        aborted
            .get()
            .unwrap()
            .to_string()
            .contains("only 10 of 614390 bytes could be read")
    );
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn a_small_file_leaves_the_position_of_other_handles() {
    use std::io::Seek;

    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("upload.small");
    std::fs::write(&path, "small").unwrap();
    let mut file = std::fs::File::open(&path).unwrap();
    let upload = Upload::from_file(file.try_clone().unwrap(), "")
        .await
        .unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(sent(&upload).await, b"small");
    assert_eq!(file.stream_position().unwrap(), 0);
}

#[cfg(all(feature = "rt-tokio", target_os = "linux"))]
#[tokio::test]
async fn a_file_without_a_length_is_read_at_once() {
    let upload = Upload::from_path("/proc/self/status").await.unwrap();
    assert!(matches!(upload.contents, Contents::Bytes(bytes) if !bytes.is_empty()));
}

#[test]
fn bytes_are_taken_in_the_forms_that_callers_hold_them_in() {
    let uploads = [
        Upload::from_bytes("abc", "a"),
        Upload::from_bytes(b"abc", "a"),
        Upload::from_bytes(*b"abc", "a"),
        Upload::from_bytes(&b"abc"[..], "a"),
        Upload::from_bytes(vec![97, 98, 99], "a"),
        Upload::from_bytes(String::from("abc"), "a"),
        Upload::from_bytes(Box::<[u8]>::from(*b"abc"), "a"),
        Upload::from_bytes(std::sync::Arc::<[u8]>::from(*b"abc"), "a"),
        Upload::from_bytes(bytes::Bytes::from("abc"), "a"),
        Upload::from_bytes(bytes::BytesMut::from("abc"), "a"),
    ];
    for upload in uploads {
        assert!(matches!(upload.contents, Contents::Bytes(bytes) if bytes == "abc"));
    }
}

#[test]
fn only_a_stream_cannot_be_copied() {
    let copy = Upload::from_bytes("x", "a.txt")
        .content_type("text/x")
        .try_clone()
        .unwrap();
    assert_eq!(
        (copy.get_filename(), copy.get_content_type()),
        ("a.txt", "text/x")
    );
    let stream = futures_util::stream::iter([Ok::<_, std::io::Error>("x")]);
    assert!(Upload::from_stream(stream, "s").try_clone().is_none());
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn uploads_from_a_directory_are_named_from_the_directory_down() {
    let dir = tempfile::tempdir().expect("a directory");
    let parent = dir.path().join("uploads");
    let directory = parent.join("greeting");
    std::fs::create_dir_all(directory.join("scripts/empty")).unwrap();
    for name in ["scripts/run.py", "scripts.md", "SKILL.md", ".hidden"] {
        std::fs::write(directory.join(name), name).unwrap();
    }
    let named = Upload::from_dir(&directory).await;
    let unnamed = Upload::from_dir(directory.join("scripts/..")).await;
    let not_a_directory = Upload::from_dir(directory.join("SKILL.md")).await;
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("..", directory.join("scripts/up")).unwrap();
        let error = Upload::from_dir(&directory).await.unwrap_err();
        assert!(
            error.to_string().contains("scripts/up: a symlink"),
            "{error}"
        );
    }

    for uploads in [named.unwrap(), unnamed.unwrap()] {
        let names: Vec<_> = uploads.iter().map(Upload::get_filename).collect();
        assert_eq!(
            names,
            [
                "greeting/.hidden",
                "greeting/SKILL.md",
                "greeting/scripts.md",
                "greeting/scripts/run.py"
            ]
        );
        assert!(
            matches!(&uploads[3].contents, Contents::Bytes(bytes) if bytes == "scripts/run.py")
        );
    }
    assert!(
        not_a_directory
            .unwrap_err()
            .to_string()
            .contains("SKILL.md")
    );
}

#[cfg(all(unix, feature = "rt-tokio"))]
#[tokio::test]
async fn links_in_a_directory_are_followed_only_inside_it() {
    use std::os::unix::fs::symlink;

    let dir = tempfile::tempdir().expect("a directory");
    let parent = dir.path().join("upload-links");
    let directory = parent.join("greeting");
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::create_dir_all(parent.join("greeting-private")).unwrap();
    std::fs::write(parent.join("greeting-private/key"), "secret").unwrap();
    std::fs::write(directory.join("SKILL.md"), "skill").unwrap();
    symlink("SKILL.md", directory.join("README.md")).unwrap();
    symlink("greeting", parent.join("linked")).unwrap();
    let inside = Upload::from_dir(parent.join("linked")).await;
    let mut outside = Vec::new();
    for target in ["../greeting-private/key", "../greeting-private"] {
        symlink(target, directory.join("notes")).unwrap();
        outside.push(Upload::from_dir(&directory).await);
        std::fs::remove_file(directory.join("notes")).unwrap();
    }

    let inside = inside.unwrap();
    let names: Vec<_> = inside.iter().map(Upload::get_filename).collect();
    assert_eq!(names, ["linked/README.md", "linked/SKILL.md"]);
    for uploads in outside {
        let error = uploads.unwrap_err().to_string();
        assert!(error.contains("notes: a symlink points outside"), "{error}");
    }
}

#[cfg(all(unix, feature = "rt-tokio"))]
#[tokio::test]
async fn the_error_for_a_link_to_a_directory_names_the_link() {
    use std::os::unix::fs::symlink;

    // Both orders, since the order of a listing is up to the file system.
    let (first, second) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::fs::create_dir(first.path().join("a")).unwrap();
    symlink("a", first.path().join("b")).unwrap();
    symlink("b", second.path().join("a")).unwrap();
    std::fs::create_dir(second.path().join("b")).unwrap();

    for (directory, link) in [(first, "b"), (second, "a")] {
        let error = Upload::from_dir(directory.path()).await.unwrap_err();
        let link = directory.path().join(link);
        assert_eq!(
            error.to_string(),
            format!("{}: a symlink leads to a directory", link.display())
        );
    }
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn an_upload_from_a_reader_streams_all_of_it() {
    let contents = vec![7; 150 * 1024];
    let upload = Upload::from_reader(std::io::Cursor::new(contents.clone()), "big.bin");
    let Contents::Stream {
        stream,
        length: None,
    } = upload.contents
    else {
        panic!("a stream of unknown length");
    };
    let chunks: Vec<_> = stream.map(Result::unwrap).collect().await;
    assert_eq!(chunks.len(), 3);
    assert_eq!(chunks.concat(), contents);
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn an_upload_from_a_reader_can_declare_its_length() {
    let upload = Upload::from_reader_with_length(&b"abc"[..], 3, "a.txt");
    assert_eq!(upload.get_filename(), "a.txt");
    let Contents::Stream {
        stream,
        length: Some(3),
    } = upload.contents
    else {
        panic!("a stream of three bytes");
    };
    let chunks: Vec<Bytes> = stream.map(Result::unwrap).collect().await;
    assert_eq!(chunks.concat(), b"abc");
}

#[test]
fn the_media_type_is_not_guessed_from_the_name() {
    let upload = Upload::from_bytes("x", "report.pdf");
    assert_eq!(upload.get_content_type(), "application/octet-stream");
    let upload = upload.content_type("application/x-custom");
    assert_eq!(upload.get_content_type(), "application/x-custom");
}

#[test]
fn debug_shows_metadata_never_contents() {
    for unnamed in [
        Upload::from(b"x".to_vec()),
        Upload::from(Bytes::from_static(b"x")),
    ] {
        assert_eq!(
            (unnamed.get_filename(), unnamed.get_content_type()),
            ("", DEFAULT_MEDIA_TYPE)
        );
        let named = unnamed.filename("report.pdf");
        assert_eq!(
            (named.get_filename(), named.get_content_type()),
            ("report.pdf", DEFAULT_MEDIA_TYPE)
        );
    }
    let shown = format!("{:?}", Upload::from_bytes("top secret", "s.txt"));
    assert_eq!(
        shown,
        "Upload { filename: \"s.txt\", content_type: \"application/octet-stream\", bytes: 10, .. }"
    );
    assert!(!shown.contains("top secret"));
    let stream = futures_util::stream::iter(vec![Ok::<_, std::io::Error>("top secret")]);
    let shown = format!("{:?}", Upload::from_stream_with_length(stream, 10, "s.bin"));
    assert_eq!(
        shown,
        "Upload { filename: \"s.bin\", content_type: \"application/octet-stream\", stream_length: 10, .. }"
    );
    let stream = futures_util::stream::iter(vec![Ok::<_, std::io::Error>("?")]);
    let shown = format!("{:?}", Upload::from_stream(stream, "s.bin"));
    assert!(shown.ends_with("stream_length: unknown, .. }"), "{shown}");
}
