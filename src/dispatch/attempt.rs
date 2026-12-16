// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! One attempt: sends the request, with or without middleware, and follows redirects.

use std::{
    pin::pin,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    time::Duration,
};

use bytes::Bytes;
use futures_util::{
    StreamExt, TryStreamExt,
    future::{Either, select},
};

use super::{
    exchange::{CallContext, PartialResponse},
    headers::{header_str, request_id},
    outgoing::{Outgoing, Target},
    redaction::{mark_sensitive, mark_unknown_sensitive},
    redirects::{BODY_HEADERS, Redirect, plan_redirect, strip_for_other_origin},
    request::RequestParts,
    retries::retry_directive,
    tokens,
    urls::host_of,
};
use crate::{
    client::Client,
    error::{CallError, DecodeError, RequestError, Sent},
    middleware::{Next, SharedMiddleware},
    streaming::{BodyChunks, MaxEventSize},
    telemetry::Observer,
    transport::{
        AttemptOptions, Body, Deadline, DeadlinePassed, HttpClient, SharedAsyncSleep,
        SharedHttpClient,
    },
    unvalidated::Head,
};

/// Sends the request at the end of the middleware chain.
pub(crate) struct Sender {
    http: SharedHttpClient,
    sleep: SharedAsyncSleep,
    timeout: Duration,
    max_redirects: u32,
    options: AttemptOptions,
    observer: Observer,
    /// What is needed to translate the request for a cloud platform (see `crate::host`). It is
    /// `None` if the request does not go to a cloud platform.
    source: Option<tokens::RequestSource>,
    /// Above zero if the API may have processed a request sent through this `Sender`, which a
    /// middleware can call several times. `send` counts a request when it starts, and takes it back
    /// after a 4xx status or a failure to connect, unless `Outgoing::may_be_applied` is set.
    maybe_applied: AtomicU32,
    /// Whether the last response was a 401 and no redirect led to another origin. It is read when a
    /// middleware returns a response that it built itself.
    was_refused: AtomicBool,
    /// Whether the transport failed the last request with an API error. Such an error is retried,
    /// as it is without middleware.
    has_api_error: AtomicBool,
}

impl Sender {
    /// Sends the request and follows redirects under the attempt's deadline, which also covers the
    /// response body. The body of a successful streaming call has a read timeout instead.
    pub(crate) async fn send(
        &self,
        request: http::Request<Body>,
    ) -> Result<http::Response<Body>, CallError> {
        let mut out = Outgoing::from_request(request, self.max_redirects)?;
        // If a middleware sends again, the API may have already processed the call.
        out.may_be_applied = self.may_be_applied();
        let timeout = self.timeout;
        let mut deadline = Deadline::new(&self.sleep, timeout);
        let source = self.source.as_ref();
        let mut out = tokens::prepare(source, out, &mut deadline).await?;
        self.maybe_applied.fetch_add(1, Ordering::Relaxed);
        let followed = deadline
            .race(self.observer.span.in_scope(send_with_redirects(
                &self.http,
                &mut out,
                &self.options,
                &self.observer,
            )))
            .await;
        let was_turned_down = match &followed {
            Ok(Ok((head, _))) => head.status.is_client_error(),
            Ok(Err(AttemptError::Failed(error) | AttemptError::Final(error))) => error.is_unsent(),
            Ok(Err(AttemptError::Request(_))) | Err(DeadlinePassed) => false,
        };
        if was_turned_down && !out.may_be_applied {
            self.maybe_applied.fetch_sub(1, Ordering::Relaxed);
        }
        let is_api_error = matches!(&followed, Ok(Err(AttemptError::Failed(e))) if e.is_from_api());
        self.has_api_error.store(is_api_error, Ordering::Relaxed);
        match followed {
            Ok(Ok((head, body))) => {
                let response = http::Response::from_parts(head, body);
                let (mut head, mut body) = tokens::receive(source, &out, response).into_parts();
                let sent = out.sent(&out.target());
                let is_refused = head.status == http::StatusCode::UNAUTHORIZED;
                self.was_refused
                    .store(is_refused && sent.stayed_on_origin, Ordering::Relaxed);
                let streams = self.options.expect_stream && head.status.is_success();
                if !streams && body.is_streaming() {
                    let host = sent.host().to_owned();
                    let add_context = body_error_context(&head.headers);
                    body = crate::transport::body_within(body, deadline, move |error| {
                        add_context(match error {
                            Some(error) => CallError::from_body(&host, error),
                            None => CallError::attempt_timeout(&host, timeout),
                        })
                    });
                }
                head.extensions.insert(sent);
                if let Some(limit) = out.extensions.get::<MaxEventSize>() {
                    head.extensions.insert(*limit);
                }
                Ok(http::Response::from_parts(head, body))
            }
            Ok(Err(AttemptError::Failed(error) | AttemptError::Final(error))) => Err(error),
            Ok(Err(AttemptError::Request(error))) => Err(error.into()),
            Err(DeadlinePassed) => {
                Err(CallError::attempt_timeout(&host_of(&out.url), self.timeout))
            }
        }
    }

    fn may_be_applied(&self) -> bool {
        self.maybe_applied.load(Ordering::Relaxed) > 0
    }

    pub(crate) fn cancel_span(&self) {
        self.observer.span.cancel();
    }

    /// Applies the read timeout to the body of a streaming call, unless it already has one.
    pub(crate) fn limit_reads(&self, mut response: http::Response<Body>) -> http::Response<Body> {
        let Some(limit) = self.options.read_timeout else {
            return response;
        };
        if response.extensions_mut().insert(HasReadTimeout).is_some() {
            return response;
        }
        let host = response
            .extensions()
            .get()
            .map(|sent: &Sent| sent.host().to_owned())
            .unwrap_or_default();
        let add_context = body_error_context(response.headers());
        response.map(|body| {
            if !body.is_streaming() {
                return body;
            }
            let chunks = BodyChunks::new(body, self.sleep.clone(), limit);
            Body::from_stream(chunks.map_err(move |error| add_context(error.into_error(&host))))
        })
    }
}

/// Returns a function that adds the response's request id to a body error, and makes the error
/// non-retryable if the response has `x-should-retry: false`.
pub(super) fn body_error_context(
    headers: &http::HeaderMap,
) -> impl Fn(CallError) -> CallError + use<> {
    let id = request_id(headers).map(str::to_owned);
    let may_retry = retry_directive(headers) != Some(false);
    move |error| error.with_request_id(id.clone()).retryable_if(may_retry)
}

/// Marks a response whose body already has a read timeout.
#[derive(Clone)]
pub(super) struct HasReadTimeout;

/// The final response of an attempt.
pub(super) enum Attempt {
    /// A 2xx response with its whole body.
    Complete(http::response::Parts, Bytes),
    /// A 2xx response with a streaming body.
    Stream(http::response::Parts, Body),
    /// A response with an error status, whose body has not been read.
    ErrorStatus(http::response::Parts, Body),
}

impl Attempt {
    pub(super) fn head(&self) -> &http::response::Parts {
        match self {
            Self::Complete(head, _) | Self::Stream(head, _) | Self::ErrorStatus(head, _) => head,
        }
    }
}

pub(super) enum AttemptError {
    /// The SDK rejected the request or a redirect. It is never retried.
    Request(RequestError),
    /// No response, or an incomplete body.
    Failed(CallError),
    /// A response above the size limit, or an API error returned by a middleware. Neither is
    /// retried. The response would be too large again, and the API error usually comes from a call
    /// that the middleware made itself, which was already retried.
    Final(CallError),
}

/// Sends the request, follows redirects and buffers the body of a non-streaming success.
pub(super) async fn attempt(
    http: &SharedHttpClient,
    mut out: Outgoing,
    options: &AttemptOptions,
    call: &mut CallContext<'_>,
    deadline: &mut Deadline,
) -> Result<(Arc<Target>, Attempt), AttemptError> {
    let observer = call.observer;
    let followed = deadline
        .race(pin!(send_with_redirects(http, &mut out, options, observer)))
        .await;
    let (mut head, body) = followed.map_err(|DeadlinePassed| {
        AttemptError::Failed(CallError::attempt_timeout(
            &host_of(&out.url),
            deadline.limit(),
        ))
    })??;
    // Errors built from this response, its stream or an error in its body include the request's
    // details.
    let target = out.target();
    head.extensions.insert(out.sent(&target));
    let attempt = read(|| target.host.clone(), head, body, call, deadline).await?;
    Ok((target, attempt))
}

/// Sends the request and follows redirects, until the headers of the final response arrive.
async fn send_with_redirects(
    http: &SharedHttpClient,
    out: &mut Outgoing,
    options: &AttemptOptions,
    observer: &Observer,
) -> Result<(http::response::Parts, Body), AttemptError> {
    observer.span.sending(&out.url);
    let mut followed = 0;
    loop {
        let request = out.request().map_err(AttemptError::Request)?;
        observer
            .log
            .sending(&out.method, &out.url, request.headers());
        let since = crate::time::Instant::now();
        let (mut head, body) = http
            .send(request, options.clone())
            .await
            .map_err(|error| {
                let mut error = CallError::from_transport(&host_of(&out.url), error);
                if observer.log.is_token_request() {
                    error.hide_text();
                }
                AttemptError::Failed(if out.may_be_applied {
                    error.after_earlier_send()
                } else {
                    error
                })
            })?
            .into_parts();
        mark_sensitive(&mut head.headers);
        if observer.log.is_token_request() {
            mark_unknown_sensitive(&mut head.headers);
        }
        observer.log.answered(&head, since);
        let location = header_str(&head.headers, http::header::LOCATION);
        let redirect = plan_redirect(
            head.status,
            &out.url,
            location,
            &out.method,
            followed,
            out.max_redirects,
        )
        .map_err(AttemptError::Request)?;
        let Some(redirect) = redirect else {
            // The status is recorded now, in case reading the body fails.
            if head.status.is_success() {
                observer.span.answered(head.status, &head.headers);
            }
            return Ok((head, body));
        };
        // The redirect is not followed: it needs the body again, but the body is a stream that has
        // been consumed and cannot be restarted.
        if !redirect.becomes_get && out.body.is_none() {
            return Ok((head, body));
        }
        followed += 1;
        out.apply_redirect(redirect);
    }
}

/// Classifies the response, and buffers the body of a non-streaming success.
pub(super) async fn read(
    host: impl FnOnce() -> String,
    mut head: http::response::Parts,
    body: Body,
    call: &mut CallContext<'_>,
    deadline: &mut Deadline,
) -> Result<Attempt, AttemptError> {
    deadline.response_arrived();
    if call.observer.log.is_token_request() {
        // A middleware may have built the response.
        mark_unknown_sensitive(&mut head.headers);
        if let Some(sent) = head.extensions.get_mut::<Sent>() {
            sent.hides_text = true;
        }
    }
    if !head.status.is_success() {
        return Ok(Attempt::ErrorStatus(head, body));
    }
    if call.is_streamed {
        return Ok(Attempt::Stream(head, body));
    }
    call.set_partial_response(|| Some(PartialResponse::Success(head.headers.clone())));
    let limit = call.max_response_bytes;
    let error = match deadline.race(pin!(body.collect_up_to(limit))).await {
        Ok(Ok(Some(bytes))) => return Ok(Attempt::Complete(head, bytes)),
        Ok(Ok(None)) => {
            call.set_partial_response(|| None);
            let error = DecodeError::response_too_large(limit, Head::of(&head));
            return Err(AttemptError::Final(error.into()));
        }
        Ok(Err(error)) => CallError::from_body(&host(), error),
        Err(DeadlinePassed) => CallError::attempt_timeout(&host(), deadline.limit()),
    };
    call.set_partial_response(|| None);
    let add_context = body_error_context(&head.headers);
    let error = add_context(error).retryable_if(!call.non_idempotent);
    Err(AttemptError::Failed(error))
}

impl Outgoing {
    fn apply_redirect(&mut self, redirect: Redirect) {
        let Redirect {
            url,
            becomes_get,
            strip_credentials,
        } = redirect;
        self.url = url;
        self.may_be_applied = true;
        if strip_credentials {
            strip_for_other_origin(&mut self.headers);
            self.left_origin = true;
        }
        if becomes_get {
            self.method = http::Method::GET;
            self.body = Some(Body::empty());
            for name in BODY_HEADERS {
                self.headers.remove(*name);
            }
        }
    }
}

impl Client {
    /// Sends one attempt through the middleware chain.
    pub(super) async fn through_middleware(
        &self,
        middleware: Arc<[SharedMiddleware]>,
        mut out: Outgoing,
        parts: &RequestParts,
        options: AttemptOptions,
        observer: Observer,
        timeout: Duration,
    ) -> Result<(Arc<Target>, http::response::Parts, Body), AttemptError> {
        let target = out.target();
        let sent = out.sent(&target);
        out.extensions.insert(parts.qualifiers);
        out.extensions.insert(options.clone());
        if let Some(limit) = self.inner.config.max_event_bytes {
            out.extensions.insert(MaxEventSize(limit));
        }
        let sender = Arc::new(Sender {
            http: self.inner.http.clone(),
            sleep: self.inner.sleep.clone(),
            timeout,
            max_redirects: out.max_redirects,
            options,
            observer,
            source: self.request_source(&out, !parts.custom),
            maybe_applied: AtomicU32::new(0),
            was_refused: AtomicBool::new(false),
            has_api_error: AtomicBool::new(false),
        });
        let response = Next::new(middleware, Arc::clone(&sender))
            .run(out.request().map_err(AttemptError::Request)?)
            .await
            .map_err(|error| {
                let error = error.or_host(&target.host);
                match error.retryable_if(!(parts.non_idempotent && sender.may_be_applied())) {
                    error
                        if error.is_from_api() && !sender.has_api_error.load(Ordering::Relaxed) =>
                    {
                        AttemptError::Final(error)
                    }
                    error => AttemptError::Failed(error),
                }
            })?;
        let (mut head, body) = response.into_parts();
        // A response that a middleware built gets the details of the original request.
        let mut sent = head.extensions.remove().unwrap_or(Sent {
            stayed_on_origin: sender.was_refused.load(Ordering::Relaxed),
            ..sent
        });
        // A middleware may have changed the status, or sent the request again after this response.
        sent.may_be_applied |= sender.may_be_applied();
        let target = Arc::clone(sent.target.get_or_insert(target));
        head.extensions.insert(sent);
        Ok((target, head, body))
    }

    /// Sleeps for `wait`. Meanwhile it reads and discards the body, up to a limit of 64 KiB, so
    /// that the connection can be reused if the body ends within that limit.
    pub(super) async fn wait_and_drain(&self, wait: Duration, body: Body) {
        const DRAIN_LIMIT: usize = 64 * 1024;

        let drained = async move {
            let mut chunks = body.into_stream();
            let mut left = DRAIN_LIMIT;
            while left > 0
                && let Some(Ok(chunk)) = chunks.next().await
            {
                left = left.saturating_sub(chunk.len());
            }
        };
        let waiting = self.inner.sleep.start(wait);
        if let Either::Left(((), waiting)) = select(pin!(drained), waiting).await {
            waiting.await;
        }
    }

    /// Reads the body of an error response, up to 1 MiB. Returns `None` if reading fails.
    pub(super) async fn read_error_body(
        &self,
        body: Body,
        read_timeout: Option<Duration>,
    ) -> Option<Bytes> {
        let chunks = match read_timeout {
            Some(timeout) => BodyChunks::new(body, self.inner.sleep.clone(), timeout),
            None => BodyChunks::unlimited(body),
        };
        chunks.error_body().await
    }
}
