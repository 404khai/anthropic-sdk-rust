// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Connections, compression, proxies and TLS of the default transport.
#![cfg(feature = "reqwest")]

#[cfg(all(feature = "http2", feature = "reqwest-0_13"))]
mod http2;
mod proxies;
#[cfg(not(any(feature = "rustls", feature = "native-tls")))]
mod tls;

use std::{
    io::{BufRead, BufReader, Write, copy, sink},
    net::{TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, channel},
    },
    time::Duration,
};

use anthropic::{
    CallError, Client, ClientBuilder,
    error::BodyError,
    streaming::{ByteStream, EventStream},
    transport::{Body, ReqwestClient, client_fn, http, sleep_fn},
};
use flate2::{Compression, write::GzEncoder};
use serde_json::{Value, json};

use crate::support::{self, builder_with_key, event};

fn tick(data: u8) -> String {
    event("tick", &data.to_string())
}

/// A request's head, and the number of the connection it came over.
#[derive(Clone, Debug)]
struct Seen {
    connection: usize,
    lines: Vec<String>,
}

impl Seen {
    fn header(&self, name: &str) -> Option<&str> {
        self.lines.iter().skip(1).find_map(|line| {
            let (given, value) = line.split_once(':')?;
            given.eq_ignore_ascii_case(name).then(|| value.trim())
        })
    }
}

type Answer = Box<dyn FnOnce(&mut TcpStream) + Send>;

/// A server that keeps connections open and gives one answer per bodiless request.
fn serve(answers: Vec<Answer>) -> (String, Arc<Mutex<Vec<Seen>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let answers = Arc::new(Mutex::new(answers.into_iter()));
    let record = Arc::clone(&seen);
    std::thread::spawn(move || {
        for (connection, stream) in listener.incoming().enumerate() {
            let (record, answers) = (Arc::clone(&record), Arc::clone(&answers));
            std::thread::spawn(move || {
                let mut stream = stream.unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap()).lines();
                loop {
                    let lines: Vec<String> = reader
                        .by_ref()
                        .map_while(Result::ok)
                        .take_while(|line| !line.is_empty())
                        .collect();
                    if lines.is_empty() {
                        return;
                    }
                    record.lock().unwrap().push(Seen { connection, lines });
                    let Some(answer) = answers.lock().unwrap().next() else {
                        return;
                    };
                    answer(&mut stream);
                }
            });
        }
    });
    (url, seen)
}

fn answer(status: u16, headers: &'static str, body: impl Into<Vec<u8>>) -> Answer {
    let body = body.into();
    Box::new(move |stream| {
        let mut bytes = format!(
            "HTTP/1.1 {status} X\r\ncontent-length: {}\r\n{headers}\r\n",
            body.len()
        )
        .into_bytes();
        bytes.extend(body);
        stream.write_all(&bytes).unwrap();
    })
}

fn chunk(stream: &mut TcpStream, bytes: &[u8]) {
    write!(stream, "{:x}\r\n", bytes.len()).unwrap();
    stream.write_all(bytes).unwrap();
    stream.write_all(b"\r\n").unwrap();
}

fn gzip(text: &str) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(text.as_bytes()).unwrap();
    encoder.finish().unwrap()
}

fn builder(base_url: &str) -> ClientBuilder {
    builder_with_key("unit-test-key").base_url(base_url)
}

async fn get(client: &Client) -> Result<Value, CallError> {
    client.get("/x").await
}

fn connections(seen: &Mutex<Vec<Seen>>) -> Vec<usize> {
    seen.lock()
        .unwrap()
        .iter()
        .map(|request| request.connection)
        .collect()
}

#[tokio::test]
async fn calls_retries_and_redirects_share_a_connection() {
    let (url, seen) = serve(vec![
        answer(200, "", "1"),
        answer(
            503,
            "retry-after-ms: 1\r\n",
            r#"{"error":{"message":"later"}}"#,
        ),
        answer(307, "location: /y\r\n", "moved"),
        answer(200, "", "2"),
        answer(400, "", "no"),
        answer(200, "", "3"),
    ]);
    let client = builder(&url).max_retries(1).build().unwrap();
    assert_eq!(get(&client).await.unwrap(), 1);
    assert_eq!(get(&client.clone()).await.unwrap(), 2);
    get(&client).await.unwrap_err();
    let copy = client.to_builder().max_retries(0).build().unwrap();
    assert_eq!(get(&copy).await.unwrap(), 3);
    assert_eq!(connections(&seen), [0; 6]);
}

#[cfg(feature = "reqwest-0_13")]
#[tokio::test]
async fn a_reqwest_client_of_the_program_shares_its_connections() {
    let (url, seen) = serve(vec![answer(200, "", "1"), answer(200, "", "1")]);
    let own = anthropic::transport::reqwest::Client::new();
    own.get(&url).send().await.unwrap().bytes().await.unwrap();
    get(&builder(&url).http_client(own).build().unwrap())
        .await
        .unwrap();
    assert_eq!(connections(&seen), [0, 0]);
}

#[tokio::test]
async fn a_stream_read_to_its_end_frees_its_connection_and_a_dropped_one_closes_it() {
    let events = |end: bool| -> Answer {
        Box::new(move |stream| {
            let head = "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\ntransfer-encoding: chunked\r\n\r\n";
            stream.write_all(head.as_bytes()).unwrap();
            chunk(stream, tick(1).as_bytes());
            if end {
                chunk(stream, b"");
            }
        })
    };
    let (url, seen) = serve(vec![events(true), events(false), answer(200, "", "1")]);
    let client = builder(&url).build().unwrap();
    let mut whole = client.get::<EventStream<Value>>("/x").await.unwrap();
    while whole.try_next().await.unwrap().is_some() {}
    // The connection goes back to the pool in a task of its own.
    tokio::time::sleep(Duration::from_millis(50)).await;
    let mut dropped = client.get::<EventStream<Value>>("/x").await.unwrap();
    assert_eq!(dropped.try_next().await.unwrap(), Some(json!(1)));
    drop(dropped);
    get(&client).await.unwrap();
    assert_eq!(connections(&seen), [0, 0, 1]);
}

#[test]
fn an_answered_call_can_be_dropped_outside_its_runtime() {
    let (may_answer, wait) = channel();
    let (url, _) = serve(vec![Box::new(move |stream| {
        wait.recv().unwrap();
        answer(200, "", "1")(stream);
    })]);
    let mut call = builder(&url).build().unwrap().get::<Value>("/x").send();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let waited = async { tokio::time::timeout(Duration::from_millis(200), &mut call).await };
    assert!(runtime.block_on(waited).is_err());
    may_answer.send(()).unwrap();
    std::thread::sleep(Duration::from_millis(200));
    drop(call);
}

#[test]
fn a_body_whose_connection_ends_with_its_runtime_is_an_incomplete_body() {
    let (url, _) = serve(vec![Box::new(|stream| {
        stream
            .write_all(b"HTTP/1.1 200 X\r\ntransfer-encoding: chunked\r\n\r\n")
            .unwrap();
        chunk(stream, b"half");
    })]);
    let client = builder(&url).build().unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let download = runtime.block_on(client.get::<ByteStream>("/x").send());
    drop(runtime);

    let runtime = tokio::runtime::Runtime::new().unwrap();
    let read = runtime.block_on(download.unwrap().bytes());
    assert!(matches!(read, Err(BodyError::Connection(e)) if e.is_incomplete_body()));
}

/// Posts 32 MiB to a server that gives `first` and reads on only once the call is over. Returns
/// the call's error and the bytes that arrived.
async fn posted_after(first: Answer, timeout: Duration) -> (anthropic::CallError, u64) {
    let (over, is_over) = channel();
    let (report, received) = channel();
    let (url, _) = serve(vec![Box::new(move |stream| {
        first(stream);
        is_over.recv().unwrap();
        report.send(copy(stream, &mut sink()).unwrap()).unwrap();
    })]);
    let client = builder(&url).max_retries(0).build().unwrap();
    let error = client
        .post::<Value>("/x")
        .body("text/plain", vec![b'a'; 32 << 20])
        .timeout(timeout)
        .await
        .unwrap_err();
    over.send(()).unwrap();
    let received = move || received.recv_timeout(Duration::from_secs(10)).unwrap();
    (error, tokio::task::spawn_blocking(received).await.unwrap())
}

#[tokio::test]
async fn a_call_that_timed_out_stops_sending_its_body() {
    let (error, received) = posted_after(Box::new(|_| {}), Duration::from_secs(1)).await;
    assert!(error.is_timeout());
    assert!(received < 16 << 20, "{received}");
}

#[tokio::test]
async fn an_early_reply_stops_the_body() {
    let (error, received) = posted_after(answer(413, "", ""), Duration::from_secs(10)).await;
    assert_eq!(support::status_of(&error), Some(413));
    assert!(received < 16 << 20, "{received}");
}

#[tokio::test]
async fn a_large_body_arrives_whole_with_its_length() {
    let (url, server) = support::serve(vec![support::Exchange::new(200, "1")]);
    let text = "0123456789".repeat(100_000);
    let call = builder(&url).build().unwrap().post::<Value>("/x");
    call.body("text/plain", text.clone()).await.unwrap();
    let requests = support::finish(server).await;
    assert_eq!(requests[0].header("content-length"), Some("1000000"));
    assert!(requests[0].body == text);
}

#[tokio::test]
async fn a_body_is_still_sent_while_its_reply_is_read() {
    let (url, _) = serve(vec![Box::new(|stream| {
        let head = "HTTP/1.1 200 X\r\ntransfer-encoding: chunked\r\n\r\n";
        stream.write_all(head.as_bytes()).unwrap();
        let mut body = BufReader::new(stream.try_clone().unwrap()).lines();
        if body.any(|line| line.is_ok_and(|line| line == "late")) {
            chunk(stream, b"received");
            chunk(stream, b"");
        }
    })]);
    let (send, late) = tokio::sync::oneshot::channel::<&str>();
    let call = builder(&url).build().unwrap().post::<ByteStream>("/x");
    let body = Body::from_stream(futures_util::stream::once(late));
    let reply = call.body("text/plain", body).await.unwrap();
    send.send("late").unwrap();
    assert_eq!(reply.text().await.unwrap(), "received");
}

#[tokio::test]
async fn calls_at_the_same_time_do_not_wait_for_each_other() {
    let (first_may_answer, wait): (_, Receiver<()>) = channel();
    let (url, _) = serve(vec![
        Box::new(move |stream| {
            wait.recv_timeout(Duration::from_secs(10))
                .expect("the second call arrives");
            answer(200, "", "1")(stream);
        }),
        Box::new(move |stream| {
            first_may_answer.send(()).unwrap();
            answer(200, "", "1")(stream);
        }),
    ]);
    let client = builder(&url).max_retries(0).build().unwrap();
    let (one, other) = tokio::join!(get(&client), get(&client));
    assert_eq!((one.unwrap(), other.unwrap()), (json!(1), json!(1)));
}

#[tokio::test]
async fn gzip_is_asked_for_and_decoded() {
    let (url, seen) = serve(vec![
        answer(200, "content-encoding: gzip\r\n", gzip(r#"{"a":1}"#)),
        answer(400, "content-encoding: gzip\r\n", gzip("not so")),
        answer(200, "content-encoding: gzip\r\n", gzip("a file")),
        answer(200, "", "1"),
    ]);
    let client = builder(&url).build().unwrap();
    assert_eq!(get(&client).await.unwrap(), json!({ "a": 1 }));
    let error = get(&client).await.unwrap_err();
    assert_eq!(error.to_string(), "400 not so (path: /x)");
    let download = client.get::<ByteStream>("/x").await.unwrap();
    assert_eq!(download.bytes().await.unwrap(), "a file");
    let plain: Value = client
        .get("/x")
        .header("accept-encoding", "identity")
        .await
        .unwrap();
    assert_eq!(plain, 1);
    let seen = seen.lock().unwrap();
    assert!(seen[0].header("accept-encoding").unwrap().contains("gzip"));
    assert_eq!(seen[3].header("accept-encoding"), Some("identity"));
}

#[tokio::test]
async fn compressed_events_arrive_while_the_stream_is_open() {
    let (first_arrived, wait): (_, Receiver<()>) = channel();
    let (url, _) = serve(vec![Box::new(move |stream| {
        let head = "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\ncontent-encoding: gzip\r\ntransfer-encoding: chunked\r\n\r\n";
        stream.write_all(head.as_bytes()).unwrap();
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(tick(1).as_bytes()).unwrap();
        encoder.flush().unwrap();
        chunk(stream, &std::mem::take(encoder.get_mut()));
        wait.recv_timeout(Duration::from_secs(10))
            .expect("the first event arrives");
        encoder.write_all(tick(2).as_bytes()).unwrap();
        chunk(stream, &encoder.finish().unwrap());
        chunk(stream, b"");
    })]);
    let client = builder(&url).build().unwrap();
    let mut events = client.get::<EventStream<Value>>("/x").await.unwrap();
    assert_eq!(events.try_next().await.unwrap(), Some(json!(1)));
    first_arrived.send(()).unwrap();
    assert_eq!(events.try_next().await.unwrap(), Some(json!(2)));
    assert_eq!(events.try_next().await.unwrap(), None);
}

#[tokio::test]
async fn a_broken_gzip_body_is_an_incomplete_body() {
    let mut cut = gzip(&"0123456789".repeat(100));
    cut.truncate(cut.len() / 2);
    let (url, _) = serve(vec![answer(200, "content-encoding: gzip\r\n", cut)]);
    let error = get(&builder(&url).max_retries(0).build().unwrap())
        .await
        .unwrap_err();
    assert!(
        matches!(&error, CallError::Connection(e) if e.is_incomplete_body()),
        "{error:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_body_that_is_always_ready_still_times_out() {
    let endless = client_fn(|_, _| async {
        let chunks =
            futures_util::stream::repeat_with(|| Ok::<_, std::io::Error>(vec![b' '; 4096]));
        Ok(http::Response::new(Body::from_stream(chunks)))
    });
    let client = builder("http://api.example.test").http_client(endless);
    let client = client.timeout(Duration::from_millis(20)).max_retries(0);
    let client = client.build().unwrap();
    assert!(get(&client).await.unwrap_err().is_timeout());
}

#[tokio::test]
async fn a_success_that_stalls_keeps_what_its_head_said() {
    let stalled: Answer = Box::new(|stream| {
        let head = "HTTP/1.1 200 x\r\ncontent-length: 9\r\nx-should-retry: false\r\n\r\n1";
        stream.write_all(head.as_bytes()).unwrap();
        std::thread::sleep(Duration::from_secs(3));
    });
    let (url, seen) = serve(vec![stalled]);
    let client = builder(&url).max_retries(2).timeout(Duration::from_secs(1));
    let error = get(&client.build().unwrap()).await.unwrap_err();
    assert!(error.is_timeout() && !error.is_retryable(), "{error:?}");
    assert_eq!(connections(&seen), [0]);
}

#[tokio::test]
async fn a_retry_uses_the_connection_of_an_error_whose_body_came_late() {
    let late: Answer = Box::new(|stream| {
        let head = "HTTP/1.1 503 x\r\nretry-after-ms: 300\r\ncontent-length: 2\r\n\r\n";
        stream.write_all(head.as_bytes()).unwrap();
        std::thread::sleep(Duration::from_millis(50));
        stream.write_all(b"{}").unwrap();
    });
    let (url, seen) = serve(vec![late, answer(200, "", "1")]);
    get(&builder(&url).max_retries(1).build().unwrap())
        .await
        .unwrap();
    assert_eq!(connections(&seen), [0, 0]);
}

#[tokio::test]
async fn a_redirect_to_another_host_drops_the_host_header_and_may_be_utf8() {
    let (other, seen) = serve(vec![answer(200, "", "1")]);
    let moved: Answer = Box::new(move |stream| {
        let head = format!("HTTP/1.1 307 x\r\nlocation: {other}/é\r\ncontent-length: 0\r\n\r\n");
        stream.write_all(head.as_bytes()).unwrap();
    });
    let (url, _) = serve(vec![moved]);
    let client = builder(&url).default_header("host", "api.example.test");
    get(&client.build().unwrap()).await.unwrap();
    let seen = seen.lock().unwrap();
    assert_eq!(seen[0].lines[0], "GET /%C3%A9 HTTP/1.1");
    assert_ne!(seen[0].header("host"), Some("api.example.test"));
}

#[tokio::test]
async fn no_limit_never_reaches_the_timer() {
    let (url, _) = serve(vec![answer(200, "", "1")]);
    let timer = sleep_fn(|time| async move { panic!("asked to wait {time:?}") });
    let client = builder(&url)
        .timeout(None)
        .total_timeout(None)
        .connect_timeout(None);
    get(&client.async_sleep(timer).build().unwrap())
        .await
        .unwrap();
}

#[tokio::test]
async fn a_page_in_place_of_json_is_named() {
    let (url, _) = serve(vec![answer(200, "content-type: text/html\r\n", "<html>")]);
    let client = builder(&url).build().unwrap();
    let error = client.get::<u32>("/x").await.unwrap_err();
    assert_eq!(
        error.to_string(),
        "could not parse the response: expected value at line 1 column 1; its content-type is text/html"
    );
}

#[tokio::test]
async fn timeouts_are_reported_only_when_there_are_any() {
    let (url, seen) = serve(vec![answer(200, "", "1"), answer(200, "", "1")]);
    let client = builder(&url)
        .timeout(None)
        .read_timeout(None)
        .build()
        .unwrap();
    get(&client).await.unwrap();
    let limited = client
        .get::<Value>("/x")
        .read_timeout(Duration::from_secs(7));
    limited.await.unwrap();
    let seen = seen.lock().unwrap();
    assert_eq!(seen[0].header("x-stainless-timeout"), None);
    assert_eq!(seen[0].header("x-stainless-read-timeout"), None);
    assert_eq!(seen[1].header("x-stainless-read-timeout"), Some("7"));
}

#[tokio::test]
async fn a_post_without_a_body_says_its_length() {
    let (url, seen) = serve(vec![
        answer(200, "", "1"),
        answer(200, "", "1"),
        answer(200, "", "1"),
    ]);
    let client = builder(&url).build().unwrap();
    let _: Value = client.post("/x").await.unwrap();
    let _: Value = client.delete("/x").await.unwrap();
    get(&client).await.unwrap();
    let seen = seen.lock().unwrap();
    let lengths: Vec<_> = seen
        .iter()
        .map(|request| request.header("content-length"))
        .collect();
    assert_eq!(lengths, [Some("0"), None, None]);
}

#[tokio::test]
async fn a_post_without_a_body_says_its_length_behind_middleware() {
    let (url, seen) = serve(vec![answer(200, "", "1")]);
    let passing = anthropic::middleware::from_fn(|request, next| next.run(request));
    let client = builder(&url).middleware(passing).build().unwrap();
    let _: Value = client.post("/x").await.unwrap();
    assert_eq!(seen.lock().unwrap()[0].header("content-length"), Some("0"));
}

#[tokio::test]
async fn a_content_length_header_cannot_misstate_a_body_in_memory() {
    let (url, seen) = serve(vec![
        answer(200, "", "1"),
        answer(200, "", "1"),
        answer(200, "", "1"),
    ]);
    let client = builder(&url)
        .default_header("content-length", "2")
        .build()
        .unwrap();
    get(&client).await.unwrap();
    let _: Value = client.post("/x").await.unwrap();
    let _: Value = client.post("/x").json_body("four").await.unwrap();
    let seen = seen.lock().unwrap();
    let lengths: Vec<_> = seen
        .iter()
        .map(|request| request.header("content-length"))
        .collect();
    assert_eq!(lengths, [None, Some("0"), Some("6")]);
}

#[cfg(feature = "reqwest-0_13")]
#[tokio::test]
async fn a_reqwest_builder_is_adjusted_from_the_defaults() {
    let (url, seen) = serve(vec![answer(200, "", "1")]);
    // The builder tells its settings in no other way.
    let mut given = String::new();
    let adjusted = ReqwestClient::configure(|builder| {
        given = format!("{builder:?}");
        let own = (http::header::FROM, http::HeaderValue::from_static("me"));
        builder.default_headers(http::HeaderMap::from_iter([own]))
    });
    let default = format!("connect_timeout: {:?}", Client::DEFAULT_CONNECT_TIMEOUT);
    assert!(given.contains(&default), "{given}");
    let client = builder(&url).http_client(adjusted.unwrap()).build();
    get(&client.unwrap()).await.unwrap();
    assert_eq!(seen.lock().unwrap()[0].header("from"), Some("me"));
}

// Without TLS, reqwest refuses the scheme of a SOCKS proxy.
#[cfg(any(feature = "rustls", feature = "native-tls"))]
#[tokio::test]
async fn a_connection_that_is_not_made_in_time_is_given_up() {
    let silent = TcpListener::bind("127.0.0.1:0").unwrap();
    let builder = builder("http://api.invalid")
        .proxy(format!("socks5h://{}", silent.local_addr().unwrap()))
        .timeout(Duration::from_secs(60))
        .max_retries(0);
    let own = Duration::from_secs(20);
    for (builder, limit) in [
        (builder.clone(), Client::DEFAULT_CONNECT_TIMEOUT),
        (builder.connect_timeout(own), own),
    ] {
        let client = builder.build().unwrap();
        let started = tokio::time::Instant::now();
        let mut call = std::pin::pin!(get(&client));
        let proxy = silent.try_clone().unwrap();
        let (greeted, was_greeted) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            let (mut stream, _) = proxy.accept().unwrap();
            std::io::Read::read_exact(&mut stream, &mut [0]).unwrap();
            greeted.send(stream)
        });
        let _unanswered = tokio::select! {
            stream = was_greeted => stream.unwrap(),
            _ = &mut call => panic!("ended before the proxy was greeted"),
        };
        tokio::time::pause();
        let error = call.await.unwrap_err();
        tokio::time::resume();
        assert!(error.is_timeout() && error.is_connect(), "{error:?}");
        assert_eq!(started.elapsed().as_secs(), limit.as_secs());
        let hint = format!("timed out after {limit:?} (raise connect_timeout");
        assert!(error.to_string().contains(&hint), "{error}");
    }
}

#[cfg(feature = "reqwest-0_13")]
#[tokio::test(start_paused = true)]
async fn a_timeout_of_the_programs_reqwest_client_is_not_about_connecting() {
    let silent = TcpListener::bind("127.0.0.1:0").unwrap();
    let own = anthropic::transport::reqwest::Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
        .unwrap();
    let url = format!("http://{}", silent.local_addr().unwrap());
    let client = builder(&url).http_client(own).max_retries(0);
    let error = get(&client.build().unwrap()).await.unwrap_err();
    assert!(error.is_timeout() && !error.is_connect(), "{error:?}");
}

#[tokio::test]
async fn the_transport_tells_a_broken_exchange_from_a_request_it_cannot_make() {
    use anthropic::transport::{AttemptOptions, Body, HttpClient, TransportErrorKind, http};

    let (hangs_up, _) = serve(vec![]);
    for (url, kind) in [
        (hangs_up.as_str(), TransportErrorKind::Io),
        ("ftp://127.0.0.1:9/x", TransportErrorKind::Other),
    ] {
        let request = http::Request::get(url).body(Body::empty()).unwrap();
        let sent = ReqwestClient::new()
            .send(request, AttemptOptions::default())
            .await;
        assert_eq!(sent.unwrap_err().kind(), kind, "{url}");
    }
}

#[tokio::test]
async fn a_connection_is_kept_for_55_idle_seconds() {
    let (url, seen) = serve(vec![
        answer(200, "", "1"),
        answer(200, "", "1"),
        answer(200, "", "1"),
    ]);
    let client = builder(&url).build().unwrap();
    get(&client).await.unwrap();
    for idle in [54_500, 55_500] {
        tokio::time::pause();
        tokio::time::sleep(Duration::from_millis(idle)).await;
        tokio::time::resume();
        get(&client).await.unwrap();
    }
    assert_eq!(connections(&seen), [0, 0, 1]);
}

#[tokio::test]
async fn a_list_header_adds_up() {
    const NAME: &str = "anthropic-beta";
    let (url, seen) = serve(vec![
        answer(200, "", "1"),
        answer(200, "", "1"),
        answer(200, "", "1"),
    ]);
    let client = builder(&url)
        .default_header(NAME, "a, b")
        .default_header(NAME, "c")
        .build()
        .unwrap();
    let _: Value = client
        .get("/x")
        .header(NAME, "b,d")
        .header(NAME.to_uppercase(), "e")
        .await
        .unwrap();
    let afresh = anthropic::RequestOptions::new()
        .remove_header(NAME)
        .header(NAME, "z");
    let _: Value = client.get("/x").options(afresh).await.unwrap();
    get(&client
        .to_builder()
        .remove_default_header(NAME)
        .build()
        .unwrap())
    .await
    .unwrap();
    let seen = seen.lock().unwrap();
    let sent: Vec<_> = seen.iter().map(|request| request.header(NAME)).collect();
    assert_eq!(sent, [Some("a,b,c,d,e"), Some("z"), None]);
}

#[tokio::test]
async fn an_appended_list_entry_stays_until_the_header_is_removed() {
    const NAME: &str = "anthropic-beta";
    let (url, seen) = serve(vec![answer(200, "", "1"), answer(200, "", "1")]);
    let client = builder(&url).build().unwrap();
    let appended = || client.get::<Value>("/x").append_header(NAME, "a");
    appended().header(NAME, "b").await.unwrap();
    appended().remove_header(NAME).await.unwrap();
    let seen = seen.lock().unwrap();
    let sent: Vec<_> = seen.iter().map(|request| request.header(NAME)).collect();
    assert_eq!(sent, [Some("b,a"), None]);
}
