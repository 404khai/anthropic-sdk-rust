// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::sync::Arc;

use serde::de::{Error as _, IgnoredAny};
use serde_json::{Map, Value};

use super::{Page, Scheme, split};
use crate::{
    call::{Call, Decode, RawReply, decode_reply, decode_unvalidated, is_lenient},
    client::Client,
    dispatch::{RequestParts, request_id},
    error::{CallError, DecodeError},
    unvalidated::{Head, Unvalidated},
    wire::{MAX_INVALID_FIELDS, Wire},
};

/// The raw items of a page (`None` if the items field is missing) and the page's other fields.
pub(super) type Split<'a> = (Option<Vec<&'a str>>, Map<String, Value>);

pub(super) struct Next<T> {
    pub(super) listing: Arc<Listing>,
    pub(super) read: fn(RawReply) -> Result<Page<T>, CallError>,
}

impl<T> Clone for Next<T> {
    fn clone(&self) -> Self {
        Self {
            listing: Arc::clone(&self.listing),
            read: self.read,
        }
    }
}

/// The request for a page, from which the request for the next page is derived.
pub(crate) struct Listing {
    pub(super) client: Client,
    pub(super) request: RequestParts,
    scheme: &'static Scheme,
    pub(super) cursor: String,
    pub(super) param: Option<&'static str>,
}

impl Listing {
    pub(crate) fn new(client: Client, request: RequestParts, scheme: &'static Scheme) -> Self {
        Self {
            client,
            request,
            scheme,
            cursor: String::new(),
            param: None,
        }
    }

    pub(super) fn with_cursor(
        mut self,
        scheme: &Scheme,
        param: &'static str,
        value: &Value,
    ) -> Option<Self> {
        self.cursor = match value {
            Value::Null | Value::Bool(false) => return None,
            Value::String(text) if text.is_empty() => return None,
            Value::String(text) => text.clone(),
            other => other.to_string(),
        };
        // Sending the same cursor again would loop forever.
        if self
            .sent_cursor(scheme, param)
            .is_some_and(|sent| sent == self.cursor)
        {
            return None;
        }
        self.param = Some(param);
        if scheme.in_body {
            let mut body = self.request.json_object()?;
            body.insert(param.to_owned(), value.clone());
            self.request = self.request.json(&body);
        } else {
            let request = &mut self.request;
            request.options.query.retain(|(name, _)| name != param);
            request.query.retain(|(name, _)| name != param);
            request.query.push((param.into(), self.cursor.clone()));
        }
        Some(self)
    }

    pub(super) fn sends(&self, scheme: &Scheme, param: &str) -> bool {
        self.sent_cursor(scheme, param).is_some()
    }

    fn sent_cursor(&self, scheme: &Scheme, param: &str) -> Option<String> {
        let sent = if scheme.in_body {
            match self.request.json_object()?.remove(param)? {
                Value::Null => return None,
                Value::String(text) => text,
                other => other.to_string(),
            }
        } else {
            let Self {
                client, request, ..
            } = self;
            match client.query_value(request, param) {
                Some(value) => value,
                None if request.options.query.iter().any(|(name, _)| name == param) => return None,
                None => {
                    let (_, in_path) = request.path.split_once('?')?;
                    let mut pairs = url::form_urlencoded::parse(in_path.as_bytes());
                    pairs.find(|(name, _)| name == param)?.1.into_owned()
                }
            }
        };
        (!sent.is_empty()).then_some(sent)
    }
}

impl<T> Call<Page<T>> {
    pub(crate) fn new_page(
        client: &Client,
        request: impl Into<RequestParts>,
        scheme: &'static Scheme,
    ) -> Self
    where
        T: Wire,
    {
        let request = RequestParts {
            scheme: Some(scheme),
            ..request.into()
        };
        Call::new_unit(client, request).read_as(None, Page::read)
    }

    pub(super) fn for_stream(self) -> Self {
        self.with_request(|request| request.for_stream = true)
    }
}

impl<T: crate::types::Reply> Call<Page<T>> {
    /// Makes the call return a page of [`Unvalidated`] items, whose fields are validated when they
    /// are accessed. This also applies to the following pages.
    pub fn unvalidated(self) -> Call<Page<Unvalidated<T>>> {
        fn read<T>(reply: RawReply) -> Result<Page<Unvalidated<T>>, CallError> {
            Page::read_with(reply, read, decode_unvalidated)
        }
        // With `lenient_responses`, a page without the items field is accepted too.
        self.lenient_responses(true).with_reader(read)
    }
}

#[derive(Clone)]
pub(super) struct InvalidItems {
    pub(super) page: DecodeError,
    pub(super) items: Vec<(usize, DecodeError)>,
}

impl<T> Page<T> {
    fn read(reply: RawReply) -> Result<Self, CallError>
    where
        T: Wire,
    {
        Self::read_with(reply, Self::read, decode_reply)
    }

    /// Deserializes each item separately, so that a stream can yield the valid items of a page
    /// that also contains invalid ones. Outside a stream, an invalid item makes the call fail.
    pub(super) fn read_with(
        mut reply: RawReply,
        read: fn(RawReply) -> Result<Self, CallError>,
        decode: Decode<T>,
    ) -> Result<Self, CallError> {
        let listing = reply
            .listing
            .take()
            .expect("the request for a page is kept");
        let scheme = listing.scheme;
        let RequestParts {
            custom, for_stream, ..
        } = listing.request;
        let head = Head::of(&reply.head);
        reply.head.extensions.insert(Arc::clone(&head));
        let text = reply.json_text();
        let needs_items = scheme.requires_items && !is_lenient(&reply.head);
        let page = split(&text, scheme.items).and_then(|(items, fields)| match items {
            None if needs_items || is_error_body(&fields) => {
                Err(serde_json::Error::custom("the page has no list of items"))
            }
            items => Ok((items.unwrap_or_default(), fields)),
        });
        let (items, fields) = match page {
            Ok(page) => page,
            Err(error) => {
                if let Some(api) = reply.api_error_in(&text) {
                    return Err(api.into());
                }
                // Parse the whole page again to report a syntax error's position in the page.
                let broken = serde_json::from_str::<IgnoredAny>(&text).err();
                return Err(
                    DecodeError::parse(broken.unwrap_or(error), text.to_string(), head).into(),
                );
            }
        };
        let scheme = scheme.of_page(custom, &fields);
        let is_last =
            (items.is_empty() && scheme.empty_page_ends_list) || listing.request.body_is_spent;
        let listing = (!is_last).then_some(listing);
        let next = listing.and_then(|listing| listing.next(scheme, &fields));
        if next.is_none() && scheme.has_more(&fields) == Some(true) {
            tracing::warn!(
                target: "anthropic",
                request_id = request_id(&reply.head.headers),
                "the list ends early: its last page reports more items"
            );
        }
        let next = next.map(|listing| Next {
            listing: Arc::new(listing),
            read,
        });
        // An item can use far more memory than its JSON, so cap the capacity reserved up front.
        let mut data = Vec::with_capacity(items.len().min(1024));
        let mut invalid = Vec::new();
        for (index, item) in items.into_iter().enumerate() {
            match decode(item, &reply.head) {
                Ok(item) => data.push(item),
                Err(error) => {
                    invalid.push((index, error.with_subject("an item")));
                    if !for_stream && invalid.len() == MAX_INVALID_FIELDS {
                        break;
                    }
                }
            }
        }
        let invalid =
            (!invalid.is_empty()).then(|| InvalidItems::new(text.to_string(), head, invalid));
        if let Some(invalid) = &invalid
            && !for_stream
        {
            return Err(invalid.page.clone().into());
        }
        let http::response::Parts {
            status, headers, ..
        } = reply.head;
        Ok(Self {
            data,
            fields,
            status,
            headers,
            items_key: scheme.items,
            next,
            invalid: invalid.map(Box::new),
        })
    }
}

impl InvalidItems {
    fn new(json: String, head: Arc<Head>, items: Vec<(usize, DecodeError)>) -> Self {
        let invalid = items.iter().flat_map(|(index, error)| {
            let fields = error.invalid_fields().iter().cloned();
            fields.map(move |field| field.under(format_args!("data[{index}]")))
        });
        let page = match items.first() {
            Some((_, first)) if first.invalid_fields().is_empty() => first.clone().with_body(json),
            _ => DecodeError::invalid(
                "page",
                invalid.take(MAX_INVALID_FIELDS).collect(),
                json,
                head,
            ),
        };
        Self { page, items }
    }
}

fn is_error_body(fields: &Map<String, Value>) -> bool {
    fields.get("error").is_some_and(|error| !error.is_null())
        || fields.get("type").is_some_and(|kind| kind == "error")
}
