// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Joins the event streams of several models into the stream of one message.

use std::{
    collections::{BTreeSet, VecDeque},
    mem::take,
};

use futures_util::stream::try_unfold;
use http::{HeaderMap, response::Parts};
use serde_json::{Value, json};

use super::{
    chain::{Chain, partial_output},
    fallback_block, refusal_details,
};
use crate::{
    CallError, ErrorEvent, StreamError,
    error::Sent,
    middleware::is_event_stream,
    streaming::{BetaMessageAccumulator, MaxEventSize, ServerSentEvent, ServerSentEvents},
    telemetry::log::Reason,
    transport::Body,
    types::beta::messages::{
        BetaFallbackBlock, BetaInputTransformation, BetaIterationsUsageItem as IterationUsage,
        BetaMessageDeltaEvent, BetaMessageStartEvent, BetaMessageStreamEvent as Event,
        BetaRefusalStopDetails, BetaStopDetails, BetaStopReason, BetaUsage,
    },
    wire::{self, Wire},
};

pub(super) struct Splice {
    chain: Chain,
    /// The output of earlier models that the current one was asked to continue.
    partial: Vec<Value>,
    /// The usage of the models that refused.
    refused: Vec<IterationUsage>,

    /// The current model's events, of which the first may have been read already, and the message
    /// that they add up to.
    opening: VecDeque<ServerSentEvent>,
    events: ServerSentEvents,
    reply: BetaMessageAccumulator,
    /// The `input_transformations` of a `message_start` that was left out.
    transformations: Option<Vec<BetaInputTransformation>>,

    /// The events to yield next, and how the stream ends after them.
    ready: VecDeque<ServerSentEvent>,
    end: Option<Result<(), StreamError>>,
    /// `None` once the first output of any model has arrived.
    held: Option<Held>,
    message_id: Option<String>,
    /// What the joined stream adds to the current model's block indices.
    first_index: i64,
    next_index: i64,
    open_blocks: BTreeSet<i64>,
}

/// Events that wait for the first output, because until then another model may take over, whose
/// `message_start` is then used.
#[derive(Default)]
struct Held {
    message_start: Option<ServerSentEvent>,
    fallback_blocks: Vec<ServerSentEvent>,
}

impl Splice {
    pub(super) fn new(chain: Chain, head: &Parts, body: Body) -> Self {
        Self {
            chain,
            partial: Vec::new(),
            refused: Vec::new(),
            opening: VecDeque::new(),
            events: events(head, body),
            reply: BetaMessageAccumulator::new(),
            transformations: None,
            ready: VecDeque::new(),
            end: None,
            held: Some(Held::default()),
            message_id: None,
            first_index: 0,
            next_index: 0,
            open_blocks: BTreeSet::new(),
        }
    }

    pub(super) fn into_body(self) -> Body {
        Body::from_stream(try_unfold(self, |mut splice| async move {
            loop {
                if let Some(event) = splice.ready.pop_front() {
                    return Ok(Some((event, splice)));
                }
                if let Some(end) = splice.end.take() {
                    return end.map(|()| None);
                }
                let event = match splice.opening.pop_front() {
                    Some(event) => Ok(Some(event)),
                    None => splice.events.try_next().await,
                };
                match event {
                    Ok(Some(event)) => splice.receive(event).await,
                    end => {
                        splice.release();
                        splice.end = Some(end.map(|_| ()));
                    }
                }
            }
        }))
    }

    async fn receive(&mut self, sent: ServerSentEvent) {
        if is_keep_alive(&sent) && self.held.is_some() {
            return;
        }
        let event = wire::from_str::<Event>(sent.data()).ok();
        if let Some(event) = &event {
            self.reply.push(event);
        }
        match event {
            Some(Event::MessageStart(event)) => self.message_start(sent, event),
            Some(Event::MessageDelta(event)) => self.message_delta(sent, event).await,
            event => {
                self.release();
                let moved = event.and_then(|event| self.move_block(event));
                self.ready.push_back(moved.unwrap_or(sent));
            }
        }
    }

    fn message_start(&mut self, sent: ServerSentEvent, mut event: BetaMessageStartEvent) {
        let Some(held) = &mut self.held else {
            self.transformations = event.message.input_transformations;
            return;
        };
        held.message_start = Some(match &self.message_id {
            None => {
                self.message_id = Some(event.message.id);
                sent
            }
            Some(id) => {
                event.message.id.clone_from(id);
                to_sent(&Event::MessageStart(event).view().to_value())
            }
        });
    }

    /// Changes the index of a block's event to that in the joined stream. Returns `None` if the
    /// event stays the same.
    fn move_block(&mut self, mut event: Event) -> Option<ServerSentEvent> {
        match &mut event {
            Event::ContentBlockStart(event) => {
                event.index = event.index.saturating_add(self.first_index);
                self.next_index = event.index.saturating_add(1);
                self.open_blocks.insert(event.index);
            }
            Event::ContentBlockDelta(event) => {
                event.index = event.index.saturating_add(self.first_index);
            }
            Event::ContentBlockStop(event) => {
                event.index = event.index.saturating_add(self.first_index);
                self.open_blocks.remove(&event.index);
            }
            _ => return None,
        }
        (self.first_index > 0).then(|| to_sent(&event.view().to_value()))
    }

    async fn message_delta(&mut self, sent: ServerSentEvent, event: BetaMessageDeltaEvent) {
        let mut usage = self.usage(&event);
        if event.delta.stop_reason == Some(BetaStopReason::Refusal) && self.chain.has_next() {
            let refusal = refusal_details(event.delta.stop_details.as_ref());
            let reply = self.reply.message_so_far();
            // The API accepts partial output only together with a token.
            if refusal.fallback_credit_token.is_some()
                || reply.is_none_or(|reply| reply.content.is_empty())
            {
                self.refused.extend(usage);
                return self.fall_back(event, refusal).await;
            }
        }
        self.release();
        if self.refused.is_empty() {
            self.ready.push_back(sent);
            return;
        }
        let is_message = |usage: &&mut IterationUsage| matches!(usage, IterationUsage::Message(_));
        if let Some(last) = usage.iter_mut().rfind(is_message) {
            let mut json = last.view().to_value();
            json["type"] = "fallback_message".into();
            *last = wire::from_value(json);
        }
        self.refused.extend(usage);
        self.finish(event);
    }

    /// Returns the usage of each iteration of the current model, at least one of which is a message.
    fn usage(&self, event: &BetaMessageDeltaEvent) -> Vec<IterationUsage> {
        let model = self.chain.model();
        let reported = event
            .usage
            .as_ref()
            .and_then(|usage| usage.iterations.clone());
        let mut usage = reported.unwrap_or_default();
        let mut has_message = false;
        for usage in &mut usage {
            if let IterationUsage::Message(usage) = usage {
                usage.model.get_or_insert_with(|| model.into());
                has_message = true;
            }
        }
        if !has_message {
            let empty = BetaUsage::empty();
            let reply = self.reply.message_so_far();
            // Next to a compaction, the counts in the reply are those of the compaction.
            let reply = reply.filter(|_| usage.is_empty());
            let total = reply.map_or(&empty, |reply| &reply.usage);
            usage.push(wire::from_value(json!({
                "type": "message",
                "model": model,
                "input_tokens": total.input_tokens,
                "output_tokens": total.output_tokens,
                "cache_creation": total.cache_creation,
                "cache_creation_input_tokens": total.cache_creation_input_tokens.unwrap_or(0),
                "cache_read_input_tokens": total.cache_read_input_tokens.unwrap_or(0),
            })));
        }
        usage
    }

    /// Goes on with the next fallback that can be reached. If there is none, the stream ends with
    /// the refusal.
    async fn fall_back(
        &mut self,
        mut event: BetaMessageDeltaEvent,
        refusal: BetaRefusalStopDetails,
    ) {
        let token = refusal.fallback_credit_token.as_deref();
        let from = self.chain.model().to_owned();
        // Without a token, the API would reject the output of earlier models too.
        let mut partial = token.map_or_else(Vec::new, |_| self.partial.clone());
        if refusal.fallback_has_prefill_claim == Some(true)
            && let Some(reply) = self.reply.message_so_far()
        {
            partial.extend(partial_output(reply));
        }
        let mut recommended = None;
        while self.chain.advance() {
            let mut continued = partial.clone();
            let result = self.chain.send(token, &mut continued).await;
            let model = self.chain.model();
            let status = result
                .as_ref()
                .ok()
                .map(|response| response.status().as_u16());
            recommended = matches!(status, Some(429 | 529)).then(|| model.to_owned());
            let error = match result {
                Ok(response) if is_event_stream(&response) => {
                    let (head, body) = response.into_parts();
                    let mut events = events(&head, body);
                    match read_opening(&mut events).await {
                        Ok(Some(opening)) => {
                            self.chain.remember();
                            self.partial = continued;
                            self.go_on(&fallback_block(&from, model, &refusal));
                            self.opening = opening;
                            self.events = events;
                            return;
                        }
                        ended => ended.err(),
                    }
                }
                result => result.err(),
            };
            let error = error.map(|error| Reason(error.part()).to_string());
            tracing::warn!(target: "anthropic", model, status, error, "a fallback failed");
        }
        if let Some(BetaStopDetails::Refusal(details)) = &mut event.delta.stop_details {
            details.recommended_model = details.recommended_model.take().or(recommended);
        }
        self.release();
        self.finish(event);
        self.ready
            .push_back(to_sent(&json!({ "type": "message_stop" })));
        self.end = Some(Ok(()));
    }

    /// Ends the blocks of the current model, and marks the change to the next one.
    fn go_on(&mut self, change: &BetaFallbackBlock) {
        let stop = |index: i64| to_sent(&json!({ "type": "content_block_stop", "index": index }));
        self.ready
            .extend(take(&mut self.open_blocks).into_iter().map(stop));
        let index = self.next_index;
        let start = to_sent(&json!({
            "type": "content_block_start",
            "index": index,
            "content_block": change.view().to_value(),
        }));
        match &mut self.held {
            Some(held) => held.fallback_blocks.extend([start, stop(index)]),
            None => self.ready.extend([start, stop(index)]),
        }
        self.next_index = index.saturating_add(1);
        self.first_index = self.next_index;
    }

    /// Yields the events that were held back.
    fn release(&mut self) {
        if let Some(held) = self.held.take() {
            self.ready.extend(held.message_start);
            self.ready.extend(held.fallback_blocks);
        }
    }

    /// Yields the last `message_delta`, with the usage of all models.
    fn finish(&mut self, mut event: BetaMessageDeltaEvent) {
        if let Some(usage) = &mut event.usage {
            usage.iterations = Some(take(&mut self.refused));
            // The caller may have the counts from another model's `message_start`.
            if let Some(reply) = self.reply.message_so_far() {
                usage.input_tokens = Some(reply.usage.input_tokens);
                usage.cache_creation_input_tokens = reply.usage.cache_creation_input_tokens;
                usage.cache_read_input_tokens = reply.usage.cache_read_input_tokens;
            }
        }
        if event.input_transformations.is_none() {
            event.input_transformations = self.transformations.take();
        }
        let event = Event::MessageDelta(event);
        self.ready.push_back(to_sent(&event.view().to_value()));
    }
}

/// Reads the events of a fallback up to its first output, because until then the next fallback can
/// take over. Returns `None` if the stream ends before that.
async fn read_opening(
    events: &mut ServerSentEvents,
) -> Result<Option<VecDeque<ServerSentEvent>>, CallError> {
    let mut opening = VecDeque::new();
    while let Some(event) = events.try_next().await.map_err(StreamError::into_call)? {
        if event.event() == "error" {
            let data = event.data().to_owned();
            let error = ErrorEvent::new(&Sent::default(), HeaderMap::new(), data);
            return Err(CallError::event(error));
        }
        let is_output = event.event() != "message_start" && !is_keep_alive(&event);
        opening.push_back(event);
        if is_output {
            return Ok(Some(opening));
        }
    }
    Ok(None)
}

fn is_keep_alive(event: &ServerSentEvent) -> bool {
    event.event() == "ping" || event.data().is_empty()
}

fn events(head: &Parts, body: Body) -> ServerSentEvents {
    ServerSentEvents::from_body(body).max_event_bytes(MaxEventSize::of(&head.extensions))
}

fn to_sent(event: &Value) -> ServerSentEvent {
    let name = event["type"].as_str().unwrap_or_default();
    ServerSentEvent::new(name, &event.to_string())
}
