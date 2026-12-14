// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Responses that share an HTTP/2 connection.

use std::io::{self, Read};

use super::*;
use anthropic::error::BodyError;

const DATA: u8 = 0;
const HEADERS: u8 = 1;
const RESET: u8 = 3;
const SETTINGS: u8 = 4;
const PING: u8 = 6;
const WINDOW_UPDATE: u8 = 8;

const ACK: u8 = 1;
const END_STREAM: u8 = 1;
const END_HEADERS: u8 = 4;

const INITIAL_WINDOW_SIZE: u8 = 4;

// Header fields in HPACK.
const STATUS_200: &[u8] = b"\x88";
const STATUS_204: &[u8] = b"\x89";
const LENGTH_10: &[u8] = b"\x0f\x0d\x0210";

fn frame(kind: u8, flags: u8, stream: u32, payload: &[u8]) -> Vec<u8> {
    let length = u32::try_from(payload.len()).unwrap().to_be_bytes();
    [&length[1..], &[kind, flags], &stream.to_be_bytes(), payload].concat()
}

/// Returns the kind, flags, stream and payload of the next frame.
fn read_frame(socket: &mut TcpStream) -> io::Result<(u8, u8, u32, Vec<u8>)> {
    let mut head = [0; 9];
    socket.read_exact(&mut head)?;
    let mut payload = vec![0; number(&[0, head[0], head[1], head[2]])];
    socket.read_exact(&mut payload)?;
    let stream = u32::from_be_bytes(head[5..].try_into().unwrap());
    Ok((head[3], head[4], stream, payload))
}

fn number(bytes: &[u8]) -> usize {
    u32::from_be_bytes(bytes.try_into().unwrap()) as usize
}

/// Returns a client of a server that runs `serve` after the connection's preface.
fn client(serve: impl FnOnce(TcpStream) -> io::Result<()> + Send + 'static) -> Client {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        let (mut socket, _) = listener.accept()?;
        socket.read_exact(&mut [0; 24])?;
        socket.write_all(&frame(SETTINGS, 0, 0, &[]))?;
        serve(socket)
    });
    let http = ReqwestClient::configure(|builder| {
        builder
            .http2_prior_knowledge()
            .http2_keep_alive_interval(Duration::from_secs(30))
            .http2_keep_alive_timeout(Duration::from_secs(10))
            .no_proxy()
    });
    let builder = builder(&url).http_client(http.unwrap()).max_retries(0);
    builder.timeout(Duration::from_secs(5)).build().unwrap()
}

#[tokio::test]
async fn a_body_that_ends_before_its_length_is_an_incomplete_body() {
    let client = client(|mut socket| {
        while read_frame(&mut socket)?.0 != HEADERS {}
        let head = [STATUS_200, LENGTH_10].concat();
        socket.write_all(&frame(SETTINGS, ACK, 0, &[]))?;
        socket.write_all(&frame(HEADERS, END_HEADERS, 1, &head))?;
        socket.write_all(&frame(DATA, 0, 1, b"01234"))?;
        std::thread::sleep(Duration::from_millis(50));
        socket.write_all(&frame(RESET, 0, 1, &[0; 4]))?;
        socket.read_to_end(&mut Vec::new()).map(drop)
    });

    let download: ByteStream = client.get("/x").await.unwrap();

    assert_eq!(download.content_length(), Some(10));
    let error = download.bytes().await.unwrap_err();
    assert!(
        matches!(&error, BodyError::Connection(e) if e.is_incomplete_body()),
        "{error:?}"
    );
}

#[tokio::test]
async fn a_reply_that_has_no_body_may_state_a_length() {
    for (method, status) in [
        (http::Method::HEAD, STATUS_200),
        (http::Method::DELETE, STATUS_204),
    ] {
        let client = client(move |mut socket| {
            while read_frame(&mut socket)?.0 != HEADERS {}
            let head = [status, LENGTH_10].concat();
            socket.write_all(&frame(SETTINGS, ACK, 0, &[]))?;
            socket.write_all(&frame(HEADERS, END_HEADERS | END_STREAM, 1, &head))?;
            socket.read_to_end(&mut Vec::new()).map(drop)
        });

        let reply: ByteStream = client.request(method, "/x").await.unwrap();

        assert!(reply.bytes().await.unwrap().is_empty());
    }
}

#[tokio::test]
async fn the_length_of_a_reply_without_a_body_is_not_held_against_the_size_limit() {
    let client = client(|mut socket| {
        while read_frame(&mut socket)?.0 != HEADERS {}
        let head = [STATUS_200, LENGTH_10].concat();
        socket.write_all(&frame(SETTINGS, ACK, 0, &[]))?;
        socket.write_all(&frame(HEADERS, END_HEADERS | END_STREAM, 1, &head))?;
        socket.read_to_end(&mut Vec::new()).map(drop)
    });
    let client = client.to_builder().max_response_bytes(5).build().unwrap();

    let head = client.request::<()>(http::Method::HEAD, "/x");

    head.await.unwrap();
}

#[tokio::test]
async fn an_unread_stream_leaves_room_for_other_calls() {
    let client = client(|mut socket| {
        // The bytes that the connection and the first stream may still be sent.
        let (mut connection, mut first) = (65_535, 65_535);
        let mut waiting = None;
        loop {
            let (kind, flags, stream, payload) = read_frame(&mut socket)?;
            match (kind, flags, stream) {
                (SETTINGS, 0, _) => {
                    let mut settings = payload.chunks(6);
                    let window = settings.find(|setting| setting[1] == INITIAL_WINDOW_SIZE);
                    first = window.map_or(first, |setting| number(&setting[2..]));
                    socket.write_all(&frame(SETTINGS, ACK, 0, &[]))?;
                }
                (PING, 0, _) => socket.write_all(&frame(PING, ACK, 0, &payload))?,
                (WINDOW_UPDATE, _, 0) => connection += number(&payload),
                (HEADERS, ..) => {
                    socket.write_all(&frame(HEADERS, END_HEADERS, stream, STATUS_200))?;
                    waiting = (stream != 1).then_some(stream);
                    while stream == 1 && first.min(connection) > 0 {
                        let length = first.min(connection).min(16_384);
                        socket.write_all(&frame(DATA, 0, 1, &vec![b'x'; length]))?;
                        (first, connection) = (first - length, connection - length);
                    }
                }
                _ => {}
            }
            if connection > 0
                && let Some(stream) = waiting.take()
            {
                socket.write_all(&frame(DATA, END_STREAM, stream, b"1"))?;
            }
        }
    });

    let _unread: ByteStream = client.get("/download").await.unwrap();

    assert_eq!(get(&client).await.unwrap(), 1);
}
