// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The default transport and timer on `wasm32-unknown-unknown`.

use std::time::Duration;

use http::header::{CONTENT_ENCODING, CONTENT_LENGTH};
use js_sys::{Array, Function, Promise, Reflect, Uint8Array};
use send_wrapper::SendWrapper;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    AbortController, Headers, ReadableStreamDefaultReader, Request, RequestInit, RequestRedirect,
    Response, ResponseType,
    wasm_bindgen::{JsCast as _, JsValue},
};

use super::{AsyncSleep, AttemptOptions, Body, HttpClient, TransportError, TransportErrorKind};

/// An [`HttpClient`] built on the `fetch` function of a browser, an edge worker or Node.js.
///
/// A streaming request body is read into memory before it is sent. In a browser, a redirect fails
/// the call, because the browser hides the URL that the response redirects to.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct FetchClient;

impl FetchClient {
    /// Creates the transport. Connections, TLS and proxies are managed by the JavaScript runtime.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

// JavaScript values are not Send, and this target has one thread.
impl HttpClient for FetchClient {
    fn send(
        &self,
        request: http::Request<Body>,
        _options: AttemptOptions,
    ) -> impl Future<Output = Result<http::Response<Body>, TransportError>> + Send {
        SendWrapper::new(async move {
            let (head, body) = request.into_parts();
            let body = body.collect_bytes().await.map_err(TransportError::other)?;
            let abort = AbortOnDrop(AbortController::new().map_err(failed)?);
            // The JavaScript error is discarded, because it can quote a header or the URL.
            let request =
                to_js(&head, &body, &abort.0).map_err(|_| refused("fetch rejected the request"))?;
            let response = fetch(&request)
                .await
                .map_err(|error| failed_at(&head.uri.to_string(), error))?;
            if response.type_() == ResponseType::Opaqueredirect {
                return Err(refused(
                    "the response is a redirect, and the browser hides its target",
                ));
            }
            from_js(&response, abort)
        })
    }
}

fn to_js(
    head: &http::request::Parts,
    body: &[u8],
    abort: &AbortController,
) -> Result<Request, JsValue> {
    let headers = Headers::new()?;
    for (name, value) in &head.headers {
        let value: String = value.as_bytes().iter().copied().map(char::from).collect();
        headers.append(name.as_str(), &value)?;
    }
    let init = RequestInit::new();
    init.set_method(head.method.as_str());
    init.set_headers(&headers);
    init.set_redirect(RequestRedirect::Manual);
    init.set_signal(Some(&abort.signal()));
    if !body.is_empty() {
        init.set_body(&Uint8Array::from(body));
    }
    Request::new_with_str_and_init(&head.uri.to_string(), &init)
}

/// Calls the global `fetch`, which web pages, workers and Node.js all provide.
async fn fetch(request: &Request) -> Result<Response, JsValue> {
    let global = js_sys::global();
    let fetch: Function = Reflect::get(&global, &"fetch".into())?.dyn_into()?;
    let response: Promise = fetch.call1(&global, request)?.dyn_into()?;
    JsFuture::from(response).await?.dyn_into()
}

fn from_js(
    response: &Response,
    abort: AbortOnDrop,
) -> Result<http::Response<Body>, TransportError> {
    let mut head = http::Response::builder().status(response.status());
    for entry in response.headers().entries() {
        let entry = Array::from(&entry.map_err(failed)?);
        let text = |index| entry.get(index).as_string().unwrap_or_default();
        head = head.header(text(0), decoded(text(1)));
    }
    // fetch has already decompressed the body.
    if let Some(headers) = head.headers_mut()
        && headers.remove(CONTENT_ENCODING).is_some()
    {
        headers.remove(CONTENT_LENGTH);
    }
    let reader = response
        .body()
        .map(|body| body.get_reader().unchecked_into());
    let chunks = futures_util::stream::try_unfold((reader, abort), |(reader, abort)| async {
        let chunk = match &reader {
            Some(reader) => read(reader).await.map_err(failed)?,
            None => None,
        };
        Ok::<_, TransportError>(chunk.map(|chunk| (chunk, (reader, abort))))
    });
    head.body(Body::from_stream(SendWrapper::new(chunks)))
        .map_err(TransportError::io)
}

/// `fetch` returns each byte of a header value as one character. This decodes the bytes as UTF-8,
/// and returns the value unchanged if they are not valid UTF-8.
fn decoded(value: String) -> String {
    let bytes: Option<Vec<u8>> = value.chars().map(|byte| byte.try_into().ok()).collect();
    bytes
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or(value)
}

async fn read(reader: &ReadableStreamDefaultReader) -> Result<Option<Vec<u8>>, JsValue> {
    let read = JsFuture::from(reader.read()).await?;
    let chunk = Reflect::get(&read, &"value".into())?;
    Ok((!chunk.is_undefined()).then(|| Uint8Array::new(&chunk).to_vec()))
}

struct AbortOnDrop(AbortController);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Creates an error that is not retried, because a retry would fail in the same way.
fn refused(reason: &str) -> TransportError {
    TransportError::other(crate::CallError::other(reason))
}

fn failed(error: JsValue) -> TransportError {
    TransportError::new(kind(&error), message(&error))
}

/// Like `failed`, but redacts the URL. Some runtimes, such as Deno, include the URL in the error
/// message, and its query can contain a secret.
fn failed_at(url: &str, error: JsValue) -> TransportError {
    let message = message(&error).replace(url, &crate::dispatch::redacted_url(url));
    TransportError::new(kind(&error), message)
}

/// Classifies a fetch error. Only Node.js reports what failed, in `error.cause.code`.
fn kind(error: &JsValue) -> TransportErrorKind {
    match cause(error, "code").as_deref() {
        Some("ECONNREFUSED" | "ENOTFOUND" | "EAI_AGAIN") => TransportErrorKind::Connect,
        Some("UND_ERR_CONNECT_TIMEOUT") => TransportErrorKind::ConnectTimeout,
        Some("UND_ERR_HEADERS_TIMEOUT" | "UND_ERR_BODY_TIMEOUT" | "ETIMEDOUT") => {
            TransportErrorKind::Timeout
        }
        _ => TransportErrorKind::Io,
    }
}

fn message(error: &JsValue) -> String {
    let message = error.dyn_ref::<js_sys::Error>().map(js_sys::Error::message);
    let message = message.map_or_else(|| "fetch failed".to_owned(), String::from);
    match cause(error, "message").or_else(|| cause(error, "code")) {
        Some(cause) => format!("{message}: {cause}"),
        None => message,
    }
}

fn cause(error: &JsValue, field: &str) -> Option<String> {
    let cause = error.dyn_ref::<js_sys::Error>()?.cause();
    let text = Reflect::get(&cause, &field.into()).ok()?.as_string()?;
    Some(text.trim().to_owned()).filter(|text| !text.is_empty())
}

/// An [`AsyncSleep`] built on `setTimeout`.
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
pub struct JsSleep;

impl JsSleep {
    /// Creates the timer.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl AsyncSleep for JsSleep {
    fn sleep(&self, duration: Duration) -> impl Future<Output = ()> + Send {
        // A longer delay makes setTimeout fire immediately.
        const MAX_DELAY: Duration = Duration::from_millis(i32::MAX as u64);
        SendWrapper::new(async move {
            let mut left = duration;
            while !left.is_zero() {
                let step = left.min(MAX_DELAY);
                gloo_timers::future::sleep(step).await;
                left -= step;
            }
        })
    }
}
