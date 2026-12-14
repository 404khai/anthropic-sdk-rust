// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A scripted HTTP/1.1 server on the standard library alone.

use std::{
    fmt::Display,
    io::{Read, Write},
    time::Duration,
};

/// A canned response.
#[derive(Clone)]
pub struct Exchange {
    pub status: u16,
    /// Besides content-length and connection, which the server writes.
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Exchange {
    pub fn new(status: u16, body: impl Into<String>) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: body.into(),
        }
    }

    pub fn header(self, name: &str, value: &str) -> Self {
        self.headers(&[(name, value)])
    }

    pub fn headers(mut self, pairs: &[(&str, &str)]) -> Self {
        let owned = pairs
            .iter()
            .map(|(n, v)| ((*n).to_owned(), (*v).to_owned()));
        self.headers.extend(owned);
        self
    }
}

/// What the server does with a connection, once it has read the request.
pub enum Step {
    /// Write the response, then close.
    Respond(Exchange),
    /// Respond after a wait.
    RespondAfter(Duration, Exchange),
    /// Answer nothing until the client hangs up, or for this long.
    Stall(Duration),
    /// Close without writing a byte.
    HangUp,
    /// Write the head and the first bytes of a body without a length, then stall.
    Partial {
        status: u16,
        headers: &'static [(&'static str, &'static str)],
        first: &'static str,
        stall: Duration,
    },
    /// Write the body in chunks, `gap` apart. Unless `complete`, it breaks off.
    Chunked {
        status: u16,
        headers: &'static [(&'static str, &'static str)],
        chunks: &'static [&'static str],
        gap: Duration,
        complete: bool,
    },
}

/// One request as it arrived on the wire.
pub struct Recorded {
    pub method: String,
    /// The request-target exactly as sent: path plus query string.
    pub target: String,
    /// Header names lowercased, in arrival order (repeats preserved).
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Recorded {
    /// The first value of the named (lowercase) header.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    /// Every value of the named (lowercase) header, in order.
    pub fn header_values(&self, name: &str) -> Vec<&str> {
        self.headers
            .iter()
            .filter(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
            .collect()
    }

    /// The request-target's path, without the query string.
    pub fn path(&self) -> &str {
        self.target.split('?').next().unwrap_or("")
    }

    /// The raw (still percent-encoded) query string, if any.
    pub fn query(&self) -> Option<&str> {
        self.target.split_once('?').map(|(_, q)| q)
    }

    /// The pairs of the query, decoded.
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        self.query()
            .map(|query| url::form_urlencoded::parse(query.as_bytes()).into_owned())
            .into_iter()
            .flatten()
            .collect()
    }
}

pub fn serve(exchanges: Vec<Exchange>) -> (String, std::thread::JoinHandle<Vec<Recorded>>) {
    serve_steps(exchanges.into_iter().map(Step::Respond).collect())
}

/// Runs the steps, one connection each, so that every attempt is recorded. An attempt beyond the
/// script finds nothing listening. After a stall, use [`finish`].
pub fn serve_steps(steps: Vec<Step>) -> (String, std::thread::JoinHandle<Vec<Recorded>>) {
    let (listener, base_url) = bind();
    (base_url, serve_on(listener, steps))
}

/// A listener and its base URL, for a script that names another server's URL; see [`serve_on`].
pub fn bind() -> (std::net::TcpListener, String) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind test listener");
    let base_url = format!("http://{}", listener.local_addr().expect("local addr"));
    (listener, base_url)
}

/// Runs the scripted steps on a listener from [bind]; see [serve_steps].
pub fn serve_on(
    listener: std::net::TcpListener,
    steps: Vec<Step>,
) -> std::thread::JoinHandle<Vec<Recorded>> {
    // With a deadline, so that a request too few fails the test's count and does not hang it.
    listener
        .set_nonblocking(true)
        .expect("nonblocking test listener");
    std::thread::spawn(move || {
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        let mut recorded = Vec::new();
        'steps: for step in steps {
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => {
                        stream.set_nonblocking(false).expect("blocking stream");
                        stream
                            .set_read_timeout(Some(Duration::from_secs(10)))
                            .expect("read timeout");
                        break stream;
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        if std::time::Instant::now() > deadline {
                            break 'steps;
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(e) => panic!("accept failed: {e}"),
                }
            };
            recorded.push(read_request(&mut stream));
            match step {
                Step::Respond(exchange) => write_exchange(&mut stream, &exchange),
                Step::RespondAfter(delay, exchange) => {
                    std::thread::sleep(delay);
                    write_exchange(&mut stream, &exchange);
                }
                Step::Stall(limit) => hold_until_hangup(&mut stream, limit),
                Step::HangUp => drop(stream),
                Step::Partial {
                    status,
                    headers,
                    first,
                    stall,
                } => {
                    let mut response = head(status, "", headers);
                    response.push_str(first);
                    stream
                        .write_all(response.as_bytes())
                        .expect("write partial response");
                    stream.flush().expect("flush partial response");
                    hold_until_hangup(&mut stream, stall);
                }
                Step::Chunked {
                    status,
                    headers,
                    chunks,
                    gap,
                    complete,
                } => {
                    let head = head(status, "transfer-encoding: chunked\r\n", headers);
                    stream.write_all(head.as_bytes()).expect("write head");
                    stream.flush().expect("flush head");
                    for (i, chunk) in chunks.iter().enumerate() {
                        if i > 0 {
                            std::thread::sleep(gap);
                        }
                        let framed = format!("{:x}\r\n{chunk}\r\n", chunk.len());
                        // The client may have hung up.
                        if stream
                            .write_all(framed.as_bytes())
                            .and_then(|()| stream.flush())
                            .is_err()
                        {
                            break;
                        }
                    }
                    if complete {
                        let _ = stream.write_all(b"0\r\n\r\n").and_then(|()| stream.flush());
                    }
                }
            }
        }
        recorded
    })
}

/// Reads more of a request, which the client has 10 seconds for.
fn fill(stream: &mut std::net::TcpStream, buf: &mut Vec<u8>) {
    let mut chunk = [0_u8; 4096];
    let n = stream
        .read(&mut chunk)
        .expect("the client did not finish its request");
    assert!(n > 0, "the client closed in the middle of its request");
    buf.extend_from_slice(&chunk[..n]);
}

fn read_request(stream: &mut std::net::TcpStream) -> Recorded {
    let mut buf = Vec::new();
    let end = loop {
        if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break end;
        }
        fill(stream, &mut buf);
    };
    let head = String::from_utf8_lossy(&buf[..end]).into_owned();
    let body_start = end + 4;
    let mut request_line = head.lines().next().unwrap_or("").split(' ');
    let method = request_line.next().unwrap_or("").to_string();
    let target = request_line.next().unwrap_or("").to_string();
    let headers: Vec<(String, String)> = head
        .lines()
        .skip(1)
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            Some((name.trim().to_ascii_lowercase(), value.trim().to_string()))
        })
        .collect();
    let chunked = headers
        .iter()
        .any(|(name, value)| name == "transfer-encoding" && value.eq_ignore_ascii_case("chunked"));
    let body = if chunked {
        read_chunked_body(stream, &mut buf, body_start)
    } else {
        let content_length: usize = headers
            .iter()
            .find(|(name, _)| name == "content-length")
            .and_then(|(_, v)| v.parse().ok())
            .unwrap_or(0);
        while buf.len() < body_start + content_length {
            fill(stream, &mut buf);
        }
        buf.split_off(body_start)
    };
    Recorded {
        method,
        target,
        headers,
        body: String::from_utf8_lossy(&body).into_owned(),
    }
}

fn read_chunked_body(
    stream: &mut std::net::TcpStream,
    buf: &mut Vec<u8>,
    mut pos: usize,
) -> Vec<u8> {
    let mut body = Vec::new();
    loop {
        let line_end = loop {
            if let Some(offset) = buf[pos..].windows(2).position(|w| w == b"\r\n") {
                break pos + offset;
            }
            fill(stream, buf);
        };
        let size_line = String::from_utf8_lossy(&buf[pos..line_end]).into_owned();
        let size = usize::from_str_radix(size_line.split(';').next().unwrap_or("").trim(), 16)
            .expect("hex chunk size");
        pos = line_end + 2;
        if size == 0 {
            // The (possibly empty) trailer section ends at a CRLF.
            while !buf[pos..].windows(2).any(|w| w == b"\r\n") {
                fill(stream, buf);
            }
            return body;
        }
        while buf.len() < pos + size + 2 {
            fill(stream, buf);
        }
        body.extend_from_slice(&buf[pos..pos + size]);
        pos += size + 2;
    }
}

fn head<N: Display, V: Display>(status: u16, framing: &str, headers: &[(N, V)]) -> String {
    let mut head = format!("HTTP/1.1 {status} X\r\nconnection: close\r\n{framing}");
    for (name, value) in headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head + "\r\n"
}

/// Writes one canned response (always Connection: close).
fn write_exchange(stream: &mut std::net::TcpStream, exchange: &Exchange) {
    let length = format!("content-length: {}\r\n", exchange.body.len());
    let mut response = head(exchange.status, &length, &exchange.headers);
    response.push_str(&exchange.body);
    stream
        .write_all(response.as_bytes())
        .expect("write response");
}

/// Blocks until the peer closes the connection or the limit passes.
fn hold_until_hangup(stream: &mut std::net::TcpStream, limit: Duration) {
    let deadline = std::time::Instant::now() + limit;
    stream
        .set_read_timeout(Some(Duration::from_millis(20)))
        .expect("read timeout");
    let mut sink = [0_u8; 256];
    loop {
        match stream.read(&mut sink) {
            Ok(0) => return,
            Ok(_) => {}
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut => {}
            Err(_) => return,
        }
        if std::time::Instant::now() >= deadline {
            return;
        }
    }
}

/// Joins the server without parking the runtime, which a dropped client needs to hang up.
#[cfg(feature = "reqwest")]
pub async fn finish(handle: std::thread::JoinHandle<Vec<Recorded>>) -> Vec<Recorded> {
    tokio::task::spawn_blocking(move || handle.join().expect("server thread"))
        .await
        .expect("join task")
}
