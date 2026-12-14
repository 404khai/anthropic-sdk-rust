// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Test doubles for the HTTP client and the timer.
//!
//! [`MockHttpClient`] returns the responses that you queue and records the requests.
//! [`InstantSleep`] is a timer that never waits, so retries happen immediately.
//!
//! ```
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<(), anthropic::Error> {
//! use anthropic::{
//!     Client,
//!     transport::mock::{InstantSleep, MockHttpClient},
//! };
//!
//! let mock = MockHttpClient::new();
//! mock.push_json(503, r#"{"error":{"message":"busy"}}"#)
//!     .push_json(200, r#"{"ok":true}"#);
//! let sleep = InstantSleep::new();
//! let client = Client::builder()
//!     .api_key("test-key")
//!     .max_retries(1)
//!     .http_client(mock.clone())
//!     .async_sleep(sleep.clone())
//!     .build()?;
//!
//! let body: serde_json::Value = client.get("/v1/ping").await?;
//! assert_eq!(body["ok"], true);
//!
//! let requests = mock.requests();
//! assert_eq!(requests.len(), 2, "one failed attempt, one success");
//! assert_eq!(requests[1].options.retries_taken, 1);
//! assert_eq!(sleep.sleeps().len(), 1, "one backoff between the attempts");
//! # Ok(())
//! # }
//! ```

use std::{
    cell::Cell,
    collections::VecDeque,
    fmt,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
    task::Poll,
    time::Duration,
};

use super::{AsyncSleep, AttemptOptions, Body, BoxFuture, Bytes, HttpClient, TransportError};

type Outcome = Result<http::Response<Body>, TransportError>;
type Handler =
    Box<dyn FnOnce(http::Request<Body>, AttemptOptions) -> BoxFuture<'static, Outcome> + Send>;

enum Step {
    Respond(http::Response<Body>),
    Fail(TransportError),
    Stall,
    Handler(Handler),
}

impl fmt::Debug for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Respond(response) => write!(f, "Respond({})", response.status()),
            Self::Fail(error) => write!(f, "Fail({error})"),
            Self::Stall => f.write_str("Stall"),
            Self::Handler(_) => f.write_str("Handler"),
        }
    }
}

/// An [`HttpClient`] that handles each request with the next step in its queue.
///
/// Each `push_` method queues one step: a response, an error, a response that never arrives, or a
/// handler function. Sending a request panics if the queue is empty. Clones share the queue and
/// the recorded requests.
#[derive(Clone, Default)]
pub struct MockHttpClient {
    steps: Arc<Mutex<VecDeque<Step>>>,
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
}

#[expect(
    clippy::must_use_candidate,
    reason = "`&Self` is returned only for chaining"
)]
impl MockHttpClient {
    /// Creates a mock with an empty queue.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Queues a response.
    pub fn push_response<B: Into<Body>>(&self, response: http::Response<B>) -> &Self {
        self.push(Step::Respond(response.map(Into::into)))
    }

    /// Queues a JSON response.
    ///
    /// `status` is a number or a [`StatusCode`](http::StatusCode). `body` is a `serde_json::Value`,
    /// or a string that is sent unchanged.
    ///
    /// # Panics
    ///
    /// Panics if `status` is not a valid HTTP status code.
    #[track_caller]
    pub fn push_json<S>(&self, status: S, body: impl Into<Body>) -> &Self
    where
        http::StatusCode: TryFrom<S, Error: Into<http::Error>>,
    {
        self.push_response(
            http::Response::builder()
                .status(status)
                .header(http::header::CONTENT_TYPE, "application/json")
                .body(body.into())
                .expect("push_json: the status is not a valid HTTP status code"),
        )
    }

    /// Queues a 200 response with a stream of server-sent events.
    ///
    /// Each event is a `(name, data)` pair. The data is serialized as JSON, so a string is sent in
    /// quotes. To send a JSON object, pass a `serde_json::Value`. If the name is empty, the event
    /// has no `event:` line.
    ///
    /// ```
    /// # use anthropic::transport::mock::MockHttpClient;
    /// # let mock = MockHttpClient::new();
    /// mock.push_events([
    ///     ("item_added", serde_json::json!({ "type": "item_added", "index": 0 })),
    ///     ("done", serde_json::json!({ "type": "done" })),
    /// ]);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if an event's data cannot be serialized.
    #[track_caller]
    pub fn push_events<N, D>(&self, events: impl IntoIterator<Item = (N, D)>) -> &Self
    where
        N: fmt::Display,
        D: serde::Serialize,
    {
        self.push_response(event_stream(events_text(events)))
    }

    /// Queues an event stream like [`push_events`](Self::push_events), but the stream fails with
    /// `error` after the last event.
    ///
    /// # Panics
    ///
    /// Panics if an event's data cannot be serialized.
    #[track_caller]
    pub fn push_events_then_error<N, D>(
        &self,
        events: impl IntoIterator<Item = (N, D)>,
        error: TransportError,
    ) -> &Self
    where
        N: fmt::Display,
        D: serde::Serialize,
    {
        let chunks = [Ok(events_text(events)), Err(error)];
        let body = Body::from_stream(futures_util::stream::iter(chunks));
        self.push_response(event_stream(body))
    }

    /// Queues a transport error.
    pub fn push_error(&self, error: TransportError) -> &Self {
        self.push(Step::Fail(error))
    }

    /// Queues a response that never arrives, to test a timeout.
    pub fn push_stall(&self) -> &Self {
        self.push(Step::Stall)
    }

    /// Queues a handler that computes the response from the request.
    ///
    /// [`InstantSleep`] makes timeouts fire immediately. With it, a handler that has to wait for
    /// anything, such as a sleep, a channel or I/O, makes the request time out.
    pub fn push_handler<F, Fut>(&self, handler: F) -> &Self
    where
        F: FnOnce(http::Request<Body>, AttemptOptions) -> Fut + Send + 'static,
        Fut: Future<Output = Result<http::Response<Body>, TransportError>> + Send + 'static,
    {
        self.push(Step::Handler(Box::new(move |request, options| {
            Box::pin(handler(request, options))
        })))
    }

    /// Returns the requests received so far, in order, including retries.
    #[must_use]
    pub fn requests(&self) -> Vec<RecordedRequest> {
        lock(&self.requests).clone()
    }

    /// Returns the most recent request.
    ///
    /// # Panics
    ///
    /// Panics if no request has been sent.
    #[must_use]
    #[track_caller]
    pub fn last_request(&self) -> RecordedRequest {
        lock(&self.requests)
            .last()
            .cloned()
            .expect("no request has been sent")
    }

    /// Returns the number of queued steps that have not been used.
    #[must_use]
    pub fn remaining(&self) -> usize {
        lock(&self.steps).len()
    }

    fn push(&self, step: Step) -> &Self {
        lock(&self.steps).push_back(step);
        self
    }
}

#[track_caller]
fn events_text<N, D>(events: impl IntoIterator<Item = (N, D)>) -> String
where
    N: fmt::Display,
    D: serde::Serialize,
{
    use std::fmt::Write as _;

    let mut text = String::new();
    for (name, data) in events {
        let name = name.to_string();
        if !name.is_empty() {
            let _ = writeln!(text, "event: {name}");
        }
        let data = serde_json::to_string(&data).expect("the event data cannot be serialized");
        let _ = write!(text, "data: {data}\n\n");
    }
    text
}

fn event_stream<B>(body: B) -> http::Response<B> {
    http::Response::builder()
        .header(http::header::CONTENT_TYPE, "text/event-stream")
        .body(body)
        .expect("the response head is valid")
}

impl fmt::Debug for MockHttpClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MockHttpClient")
            .field("steps", &*lock(&self.steps))
            .field("requests", &lock(&self.requests).len())
            .finish()
    }
}

impl HttpClient for MockHttpClient {
    async fn send(
        &self,
        request: http::Request<Body>,
        options: AttemptOptions,
    ) -> Result<http::Response<Body>, TransportError> {
        let (parts, body) = request.into_parts();
        let bytes = body.collect_bytes().await.map_err(TransportError::io)?;
        lock(&self.requests).push(RecordedRequest {
            method: parts.method.clone(),
            uri: parts.uri.clone(),
            headers: parts.headers.clone(),
            extensions: parts.extensions.clone(),
            body: bytes.clone(),
            options: options.clone(),
        });
        let step = lock(&self.steps).pop_front();
        match step {
            Some(Step::Respond(response)) => Ok(response),
            Some(Step::Fail(error)) => Err(error),
            Some(Step::Stall) => std::future::pending().await,
            Some(Step::Handler(handler)) => {
                handler(http::Request::from_parts(parts, Body::from(bytes)), options).await
            }
            None => panic!(
                "MockHttpClient has no step queued for {} {} (after {} retries)",
                parts.method, parts.uri, options.retries_taken
            ),
        }
    }
}

/// A request received by a [`MockHttpClient`].
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct RecordedRequest {
    /// The HTTP method.
    pub method: http::Method,
    /// The full URI, including the query string.
    pub uri: http::Uri,
    /// The headers, as sent.
    pub headers: http::HeaderMap,
    /// The extensions, such as those set with [`Call::extension`](crate::Call::extension).
    pub extensions: http::Extensions,
    /// The whole body. It is empty if the request has no body.
    pub body: Bytes,
    /// The settings that the SDK passed to the transport with the request, such as the timeouts.
    pub options: AttemptOptions,
}

impl RecordedRequest {
    /// Returns the first value of the header `name`, if it is present and valid UTF-8.
    #[must_use]
    pub fn header(&self, name: impl http::header::AsHeaderName) -> Option<&str> {
        crate::dispatch::header_str(&self.headers, name)
    }

    /// Parses the body as JSON. An empty body is returned as `Value::Null`.
    ///
    /// # Panics
    ///
    /// Panics if the body is neither empty nor JSON.
    #[must_use]
    #[track_caller]
    pub fn json(&self) -> serde_json::Value {
        if self.body.is_empty() {
            return serde_json::Value::Null;
        }
        serde_json::from_slice(&self.body).expect("RecordedRequest::json: the body is not JSON")
    }

    /// Returns the decoded `(name, value)` pairs of the query string, in order.
    #[must_use]
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        url::form_urlencoded::parse(self.uri.query().unwrap_or("").as_bytes())
            .into_owned()
            .collect()
    }
}

/// An [`AsyncSleep`] that completes immediately and records the requested durations.
///
/// Timeouts fire immediately too. A call times out if the response, its body, an access token, or
/// an upload from a reader or stream is not ready immediately. Use this timer with
/// [`MockHttpClient`], not with a real network.
#[derive(Clone, Default)]
pub struct InstantSleep {
    sleeps: Arc<Mutex<Vec<Duration>>>,
}

impl InstantSleep {
    /// Creates a timer with no recorded sleeps.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the durations requested so far.
    ///
    /// The list includes the retry delays. It includes the duration of a timeout only if the SDK
    /// started a timer for it, which happens when something that the call waits for, such as a
    /// response, a body or an access token, is not ready immediately.
    #[must_use]
    pub fn sleeps(&self) -> Vec<Duration> {
        lock(&self.sleeps).clone()
    }
}

impl fmt::Debug for InstantSleep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("InstantSleep")
            .field(&*lock(&self.sleeps))
            .finish()
    }
}

thread_local! {
    /// A new ID is set here when a `Body` returns `Pending` just to yield to the runtime or to wait
    /// for a disk read, and cleared before the body is polled again. `InstantSleep` returns
    /// `Pending` if an ID is set that it has not seen yet, so such a body does not time out.
    static CURRENT_YIELD: Cell<Option<u64>> = const { Cell::new(None) };
}

pub(crate) fn record_yield() {
    // Unique across threads, since a task can move to another thread between polls.
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);
    CURRENT_YIELD.set(Some(NEXT_ID.fetch_add(1, Ordering::Relaxed)));
}

pub(super) fn clear_yield() {
    CURRENT_YIELD.set(None);
}

impl AsyncSleep for InstantSleep {
    fn sleep(&self, duration: Duration) -> impl Future<Output = ()> + Send {
        lock(&self.sleeps).push(duration);
        let mut seen = None;
        std::future::poll_fn(move |cx| {
            let current = CURRENT_YIELD.get();
            if current.is_some() && std::mem::replace(&mut seen, current) != current {
                cx.waker().wake_by_ref();
                return Poll::Pending;
            }
            Poll::Ready(())
        })
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
