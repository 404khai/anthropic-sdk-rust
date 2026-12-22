// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{collections::HashMap, mem, time::Duration};

use serde_json::{Value, json};

use super::{BetaAutoResumeContext, MaxResumes, ResumeIf, stream, usage::TurnUsage};
use crate::{
    CallError, Client,
    call::{RawReply, ReplyBody, ResponseIds},
    dispatch::{HELPER_HEADER, RequestParts},
    helpers::internal::json::retype,
    streaming::BodyChunks,
    telemetry::Reply,
    time::Instant,
    transport::BoxFuture,
    types::beta::{
        AnthropicBeta,
        messages::{
            BetaMessage, BetaResumptionParam, BetaStopDetails, BetaStopDetailsResumption,
            BetaTextBlockParam,
        },
    },
    wire::{self, Wire},
};

pub(super) type Exchange = BoxFuture<'static, Result<RawReply, CallError>>;

pub(super) fn exchange(client: Client, mut request: RequestParts) -> Exchange {
    let Some(body) = enable_resumption(&mut request) else {
        return Box::pin(client.exchange(request));
    };
    request.body = None;
    let turn = Turn {
        client,
        request,
        body,
        context: BetaAutoResumeContext {
            message: BetaMessage::empty(),
            resumes_taken: HashMap::new(),
        },
        usage: TurnUsage::default(),
    };
    Box::pin(turn.finish())
}

pub(super) struct Turn {
    client: Client,
    request: RequestParts,
    body: Value,
    context: BetaAutoResumeContext,
    usage: TurnUsage,
}

impl Turn {
    async fn finish(mut self) -> Result<RawReply, CallError> {
        if self.body["stream"] == true {
            let first = self.send().await?;
            return Ok(stream::join(self, first));
        }
        let is_raw = self.request.streaming.take().is_some();
        let mut reply = self.join_replies().await?;
        if is_raw {
            reply.body = ReplyBody::Streaming(BodyChunks::unlimited(reply.bytes().clone().into()));
        }
        Ok(reply)
    }

    async fn join_replies(mut self) -> Result<RawReply, CallError> {
        let started = Instant::now();
        let total_timeout = self.request.options.total_timeout;
        let total_timeout = total_timeout.filter(|limit| *limit != Duration::MAX);
        loop {
            let mut reply = self.send().await?;
            let Ok(message) = wire::from_str(&reply.json_text()) else {
                return Ok(reply);
            };
            self.push(message, &reply.head.headers);
            let resumes = self.prepare_resume();
            if self.resumes_taken() == 0 {
                return Ok(reply);
            }
            mem::take(&mut reply.span).replied(reply.bytes(), None);
            if !resumes {
                reply.head.headers.remove(http::header::CONTENT_LENGTH);
                reply.body = ReplyBody::Buffered(json!(self.message()).to_string().into());
                return Ok(reply);
            }
            self.request.options.total_timeout =
                total_timeout.map(|limit| limit.saturating_sub(started.elapsed()));
        }
    }

    pub(super) fn send(&self) -> Exchange {
        let request = self.request.for_next_page().json(&self.body);
        Box::pin(self.client.clone().exchange(request))
    }

    pub(super) fn push(&mut self, mut message: BetaMessage, headers: &http::HeaderMap) {
        add_to_request(&mut self.body, &message);
        let earlier = &mut self.context.message;
        message.content.splice(..0, earlier.content.drain(..));
        message.container = message.container.or(earlier.container.take());
        message.usage = self.usage.add(&message.model, message.usage);
        wire::set_response_ids(&mut message, || ResponseIds::of(headers));
        *earlier = message;
    }

    pub(super) fn prepare_resume(&mut self) -> bool {
        let message = &self.context.message;
        let details = message.stop_details.as_ref();
        let resumption = details.and_then(BetaStopDetails::resumption);
        let (Some(reason), Some(BetaStopDetailsResumption::Available(resumption))) =
            (&message.stop_reason, resumption.as_deref())
        else {
            return false;
        };
        let taken = self.context.resumes_taken.entry(reason.clone());
        let taken = *taken.or_default();
        let limits = &self.request.options.extensions;
        if matches!(limits.get(), Some(MaxResumes(max)) if self.resumes_taken() >= *max)
            || matches!(limits.get(), Some(ResumeIf(allows)) if !allows(&self.context))
        {
            return false;
        }
        self.context.resumes_taken.insert(reason.clone(), taken + 1);
        self.body["resumption"]["token"] = json!(resumption.token);
        true
    }

    pub(super) fn message(&self) -> &BetaMessage {
        &self.context.message
    }

    pub(super) fn resumes_taken(&self) -> u32 {
        self.context.resumes_taken.values().sum()
    }
}

fn enable_resumption(request: &mut RequestParts) -> Option<Value> {
    let is_beta = request.qualifiers.0.contains(&("beta", "true"));
    if !is_beta || request.operation?.reply != Reply::Message {
        return None;
    }
    let mut body = Value::from(request.json_object()?);
    if !body["thread"].is_null() {
        return None;
    }
    let beta = AnthropicBeta::Resumption2026_10_08;
    request.options = mem::take(&mut request.options)
        .add_to_header("anthropic-beta", beta.as_str())
        .add_to_header(HELPER_HEADER, "auto-resume-middleware");
    let ends_in_server_tool = last_block_type(&body)
        .is_some_and(|kind| kind.ends_with("_tool_use") || kind.ends_with("_tool_result"));
    if body.get("resumption").is_none() && !ends_in_server_tool {
        body["resumption"] = json!(BetaResumptionParam::enabled());
    }
    matches!(retype(&body["resumption"]), BetaResumptionParam::Enabled(_)).then_some(body)
}

fn last_block_type(body: &Value) -> Option<&str> {
    let message = body["messages"].as_array()?.last()?;
    message["content"].as_array()?.last()?["type"].as_str()
}

fn add_to_request(body: &mut Value, reply: &BetaMessage) {
    if let Some(container) = &reply.container {
        match &mut body["container"] {
            params @ Value::Object(_) => params["id"] = json!(container.id),
            id => *id = json!(container.id),
        }
    }
    if let Some(messages) = body["messages"].as_array_mut()
        && !reply.content.is_empty()
    {
        let last = messages.pop_if(|last| last["role"] == "assistant");
        let mut last = last.unwrap_or_else(|| json!({ "role": "assistant" }));
        let mut content = match last["content"].take() {
            Value::Array(blocks) => blocks,
            Value::String(text) if !text.is_empty() => vec![json!(BetaTextBlockParam::new(text))],
            _ => Vec::new(),
        };
        content.extend(reply.content.iter().map(|block| json!(block)));
        last["content"] = content.into();
        messages.push(last);
    }
}
