// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `Call` constructors and adapters, used by the generated API methods and by helpers.

use super::{Call, FromResponse, RawReply, Reader};
use crate::{
    client::Client,
    dispatch::{RequestParts, StreamKind},
    error::CallError,
    streaming::{ByteStream, EventStream, JsonlStream},
    wire::Wire,
};

impl Call<()> {
    /// Creates a call that ignores the response body.
    pub(crate) fn new_unit(client: &Client, request: impl Into<RequestParts>) -> Self {
        let mut request = request.into();
        let options = std::mem::take(&mut request.options);
        request.options = client.inner.config.call_options().then(options);
        Self::from_parts(client, request)
    }

    /// Like [`new_unit`](Self::new_unit), for a request whose options include the client's.
    pub(crate) fn from_parts(client: &Client, request: RequestParts) -> Self {
        Self {
            client: client.clone(),
            request,
            reader: Reader(|_| Ok(())),
        }
    }

    pub(crate) fn scheme(mut self, scheme: &'static crate::pagination::Scheme) -> Self {
        self.request.scheme = Some(scheme);
        self
    }

    pub(crate) fn read_as<T>(
        mut self,
        streaming: Option<StreamKind>,
        read: fn(RawReply) -> Result<T, CallError>,
    ) -> Call<T> {
        self.request.streaming = streaming;
        self.with_reader(read)
    }
}

impl<T> Call<T> {
    /// Creates a call whose response is decoded according to `T`.
    pub(crate) fn new(client: &Client, request: impl Into<RequestParts>) -> Self
    where
        T: FromResponse,
    {
        T::read_from(Call::new_unit(client, request))
    }

    pub(crate) fn new_json(client: &Client, request: impl Into<RequestParts>) -> Self
    where
        T: Wire,
    {
        Call::new_unit(client, request).read_as(None, RawReply::json)
    }
}

impl<T> Call<T> {
    pub(crate) fn with_request(mut self, change: impl FnOnce(&mut RequestParts)) -> Self {
        change(&mut self.request);
        self
    }

    /// Replaces the function that decodes the response.
    pub(crate) fn with_reader<U>(self, read: fn(RawReply) -> Result<U, CallError>) -> Call<U> {
        Call {
            client: self.client,
            request: self.request,
            reader: Reader(read),
        }
    }

    /// See `RequestOptions::add_to_header`.
    pub(crate) fn add_to_header(self, name: &'static str, entries: impl Into<String>) -> Self {
        self.map_options(|options| options.add_to_header(name, entries))
    }
}

impl<T> Call<T> {
    /// Sends the request and returns the response with the function that decodes it.
    pub(super) async fn exchange(self) -> Result<(RawReply, Reader<T>), CallError> {
        let exchange = Box::pin(self.client.exchange(self.request));
        let reply = exchange.await?;
        Ok((reply, self.reader))
    }
}

impl Call<ByteStream> {
    pub(crate) fn new_download(client: &Client, request: impl Into<RequestParts>) -> Self {
        Self::new(client, request).with_request(|request| {
            request.streaming = Some(StreamKind::Bytes);
        })
    }
}

impl<E> Call<EventStream<E>> {
    pub(crate) fn new_sse(client: &Client, request: impl Into<RequestParts>) -> Self
    where
        E: Wire,
    {
        Call::new_unit(client, request).read_as(Some(StreamKind::Sse), |reply| {
            Ok(EventStream::of_wire(reply.into_chunks()))
        })
    }
}

impl<T> Call<JsonlStream<T>> {
    pub(crate) fn new_jsonl(client: &Client, request: impl Into<RequestParts>) -> Self
    where
        T: Wire,
    {
        Call::new_unit(client, request).read_as(Some(StreamKind::Jsonl), |reply| {
            Ok(JsonlStream::of_wire(reply.into_chunks()))
        })
    }
}
