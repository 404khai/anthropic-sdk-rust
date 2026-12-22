// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Sends a refused message request to other models.

use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

use http::{Method, header::CONTENT_LENGTH};
use serde_json::{Map, Value, json};

use self::{chain::Chain, splice::Splice};
use crate::{
    CallError,
    dispatch::{HELPER_HEADER, Qualifiers, add_to_header, json_text},
    helpers::internal::json::retype,
    middleware::{Middleware, Next, Request, Response, is_event_stream},
    types::beta::{
        AnthropicBeta,
        messages::{
            BetaContentBlock, BetaFallbackBlock, BetaFallbackParam, BetaMessage,
            BetaRefusalCategory, BetaRefusalStopDetails, BetaResumptionParam, BetaStopDetails,
            BetaStopReason,
        },
    },
    wire::{self, Wire},
};

mod chain;
mod splice;

/// A middleware that sends a refused message request to other models, in order, until one of them
/// accepts it.
///
/// ```no_run
/// use anthropic::{
///     Client,
///     beta::{BetaFallbackState, BetaRefusalFallbackMiddleware},
///     types::{beta::messages::BetaFallbackParam, messages::Model},
/// };
///
/// # async fn run(
/// #     params: anthropic::types::beta::messages::MessageCreateParams,
/// # ) -> anthropic::Result<()> {
/// # #[cfg(feature = "reqwest")]
/// # {
/// let fallbacks = [BetaFallbackParam::new(Model::ClaudeOpus4_8)];
/// let client = Client::builder()
///     .middleware(BetaRefusalFallbackMiddleware::new(fallbacks))
///     .build()?;
///
/// let conversation = BetaFallbackState::new();
/// let call = client.beta().messages().create(params);
/// let message = call.extension(conversation.clone()).await?;
/// # }
/// # Ok(())
/// # }
/// ```
///
/// It handles the calls of `client.beta().messages()` that create a message, streamed or not. All
/// other requests pass through unchanged. Before you count the tokens of a conversation or put it in
/// a batch, remove the `fallback` blocks from its messages, because the API rejects them.
///
/// # The message
///
/// The message has the same form as with the API's own
/// [`fallbacks`](crate::types::beta::messages::MessageCreateParams::fallbacks) param. A `fallback`
/// block in `content` marks each change of model. If every model refuses, the result is the last
/// refusal. Without streaming, `usage` covers only the last model. In a stream, `usage.iterations`
/// has the usage of each model.
///
/// In a stream, the events of the next model continue the same message, which keeps the `id` and the
/// request ID of the first model's reply. What a model sent before it refused stays in the message,
/// and the next model continues it if the API allows that, and otherwise starts over. It gets this
/// output without open tool calls, and without thinking or whitespace at the end, because the API
/// rejects these. After partial output, the request is sent to the next model only if the refusal
/// has a [`fallback_credit_token`](crate::types::beta::messages::BetaRefusalStopDetails::fallback_credit_token).
/// If the request to a fallback fails, or its stream does before any output, the next one is tried,
/// and after the last one the stream ends with the refusal. Without streaming, the call fails with
/// the error instead.
///
/// You can send a message with `fallback` blocks back as part of the conversation. The middleware
/// removes what the API rejects from the request: these blocks, and the thinking, the empty texts
/// and the open tool calls of the models that refused. If other output of these models is left, the
/// thinking of the model that answered is removed too.
///
/// # The request to a fallback
///
/// The fields that are set in a [`BetaFallbackParam`] replace those of the original request, and a
/// null removes the field, except for `max_tokens`, which then stays the same. The fields of
/// `output_config` are replaced one by one. All other fields stay the same, except for these:
///
/// - `thinking` of type `between_tools` becomes `disabled`.
/// - `fast` speed is left out of a second request if the model has no fast mode, is rate limited or
///   is overloaded.
/// - `fallback_credit_token` is that of the latest refusal. Your own is sent with the first request
///   only.
///
/// If the API answers 400 to a request with partial output, the request is sent once more without
/// it. The same goes for the token if the call does not have the beta `fallback-credit-2026-07-01`,
/// with which a token that the API cannot accept is not an error.
///
/// If the request has a setting that the fallback's model does not support, such as a type of
/// `thinking` or a high `max_tokens`, set the field in the [`BetaFallbackParam`] too, because the API
/// otherwise rejects the request.
///
/// # Retries
///
/// A middleware runs once per attempt. If the client retries the call, the retry starts with the
/// model that the [`BetaFallbackState`] names, or with the model of the original request if the call
/// has no state.
///
/// In a stream, requests to the fallbacks are not retried, because the client's retries end when the
/// stream begins.
///
/// # Errors
///
/// A call fails if:
///
/// - Its params have `fallbacks`.
/// - Its params enable `resumption`. The options
///   [`beta_max_resumes`](crate::ClientBuilder::beta_max_resumes) and
///   [`beta_resume_if`](crate::ClientBuilder::beta_resume_if) enable it too.
/// - The index in its [`BetaFallbackState`] is out of range.
#[derive(Clone, Debug)]
#[must_use = "a middleware does nothing until it is added to a client or a call"]
pub struct BetaRefusalFallbackMiddleware {
    fallbacks: Arc<[Fallback]>,
    betas: Vec<AnthropicBeta>,
    has_warned: Arc<AtomicBool>,
}

#[derive(Debug)]
struct Fallback {
    model: String,
    params: Map<String, Value>,
}

impl BetaRefusalFallbackMiddleware {
    /// Creates a middleware that tries `fallbacks` in order. If there are none, it does nothing.
    pub fn new(fallbacks: impl IntoIterator<Item = BetaFallbackParam>) -> Self {
        let fallbacks = fallbacks.into_iter().map(|fallback| Fallback {
            model: fallback.model.as_str().to_owned(),
            params: match fallback.view().to_value() {
                Value::Object(mut params) => {
                    // The API requires `max_tokens`, so null stands for that of the request.
                    params.retain(|name, value| name != "max_tokens" || !value.is_null());
                    params
                }
                _ => Map::new(),
            },
        });
        Self {
            fallbacks: fallbacks.collect(),
            betas: vec![AnthropicBeta::FallbackCredit2026_07_01],
            has_warned: Arc::default(),
        }
    }

    /// Sets the values that are added to the `anthropic-beta` header of each request that the
    /// middleware handles.
    ///
    /// The default is `fallback-credit-2026-07-01`. With it, a refusal has the token that lets the
    /// next model continue partial output, and that lowers the price of the next request.
    pub fn betas(mut self, betas: impl Into<Vec<AnthropicBeta>>) -> Self {
        self.betas = betas.into();
        self
    }
}

/// Remembers which fallback a conversation has reached, so that the next request does not ask a
/// model that has already refused.
///
/// Create one for each conversation, and pass a clone with every call through
/// [`Call::extension`](crate::Call::extension). Clones share the same index. The index changes when
/// a fallback of the [`BetaRefusalFallbackMiddleware`] replies, even if it refuses too. It does not
/// change if the request to the fallback fails.
#[derive(Clone, Debug, Default)]
pub struct BetaFallbackState {
    /// The index plus one, or zero for the model of the request.
    tried: Arc<AtomicUsize>,
}

impl BetaFallbackState {
    /// Creates a state that starts with the model of the request.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the index of the fallback that the next request goes to, or `None` if it goes to the
    /// model of the request.
    #[must_use]
    pub fn index(&self) -> Option<usize> {
        self.tried.load(Ordering::Relaxed).checked_sub(1)
    }

    /// Sets the index of the fallback that the next request goes to, for example to continue a stored
    /// conversation. `None` selects the model of the request.
    ///
    /// The index counts from zero in the list that was passed to
    /// [`BetaRefusalFallbackMiddleware::new`]. If that list can change, store the model instead.
    pub fn set_index(&self, index: impl Into<Option<usize>>) {
        let tried = index.into().map_or(0, |index| index.saturating_add(1));
        self.tried.store(tried, Ordering::Relaxed);
    }
}

impl Middleware for BetaRefusalFallbackMiddleware {
    async fn handle(&self, mut request: Request, next: Next) -> Result<Response, CallError> {
        let creates_beta_message = request.method() == Method::POST
            && request.uri().path().ends_with("/v1/messages")
            && Qualifiers::get(request.extensions(), "beta") == Some("true");
        if self.fallbacks.is_empty() || !creates_beta_message {
            return next.run(request).await;
        }
        let Ok(Value::Object(body)) = request.body_mut().json().await else {
            return next.run(request).await;
        };
        if body.get("fallbacks").is_some_and(|list| !list.is_null()) {
            return Err(CallError::other(
                "the `fallbacks` param cannot be combined with `BetaRefusalFallbackMiddleware`: \
                 remove the middleware to let the API handle refusals, which needs the beta \
                 `server-side-fallback-2026-07-01`, or leave out `fallbacks` to let the middleware \
                 handle them",
            ));
        }
        if let Some(resumption) = body.get("resumption")
            && let BetaResumptionParam::Enabled(_) = retype(resumption)
        {
            return Err(CallError::other(
                "`resumption`, which `beta_max_resumes` and `beta_resume_if` enable, cannot be \
                 combined with `BetaRefusalFallbackMiddleware`: set the `resumption` param to \
                 `BetaResumptionParam::disabled()`, or remove the middleware and set the \
                 `fallbacks` param, where it is available, to let the API handle refusals",
            ));
        }
        let headers = request.headers_mut();
        add_to_header(headers, HELPER_HEADER, "fallback-refusal-middleware", false)?;
        for beta in &self.betas {
            add_to_header(headers, "anthropic-beta", beta.as_str(), false)?;
        }
        let is_streamed = body.get("stream") == Some(&Value::Bool(true));
        let (head, original) = request.into_parts();
        let mut chain = Chain::new(self.clone(), head, body, next)?;
        let response = chain.start(original).await?;
        if !is_streamed {
            return without_refusal(chain, response).await;
        }
        if !is_event_stream(&response) {
            return Ok(response);
        }
        let (mut head, body) = response.into_parts();
        head.headers.remove(CONTENT_LENGTH);
        let body = Splice::new(chain, &head, body).into_body();
        Ok(Response::from_parts(head, body))
    }
}

/// Sends a refused request to the fallbacks, and returns the last response.
async fn without_refusal(mut chain: Chain, mut response: Response) -> Result<Response, CallError> {
    let mut changes = Vec::new();
    loop {
        if !response.status().is_success() {
            return Ok(response);
        }
        let json = json_text(response.body_mut().buffer().await?);
        let Ok(mut message) = wire::from_str::<BetaMessage>(&json) else {
            return Ok(response);
        };
        let is_refusal = message.stop_reason == Some(BetaStopReason::Refusal);
        let from = chain.model().to_owned();
        if is_refusal && chain.advance() {
            let refusal = refusal_details(message.stop_details.as_ref());
            let token = refusal.fallback_credit_token.as_deref();
            response = chain.send(token, &mut Vec::new()).await?;
            if response.status().is_success() {
                chain.remember();
            }
            changes.push(fallback_block(&from, chain.model(), &refusal));
            continue;
        }
        if !is_refusal && !changes.is_empty() {
            let changes = changes.into_iter().map(BetaContentBlock::Fallback);
            message.content.splice(0..0, changes);
            response.headers_mut().remove(CONTENT_LENGTH);
            *response.body_mut() = message.view().to_value().into();
        }
        return Ok(response);
    }
}

fn refusal_details(stop_details: Option<&BetaStopDetails>) -> BetaRefusalStopDetails {
    match stop_details {
        Some(BetaStopDetails::Refusal(details)) => details.clone(),
        _ => Wire::empty(),
    }
}

/// Creates the block that marks a change of model.
fn fallback_block(from: &str, to: &str, refusal: &BetaRefusalStopDetails) -> BetaFallbackBlock {
    let category = refusal.category.as_ref().map(BetaRefusalCategory::as_str);
    wire::from_value(json!({
        "type": "fallback",
        "from": { "model": from },
        "to": { "model": to },
        "trigger": { "type": "refusal", "category": category },
    }))
}
