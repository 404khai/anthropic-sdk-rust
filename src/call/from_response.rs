// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use serde::de::DeserializeOwned;

use super::{Call, RawReply};
use crate::{
    dispatch::StreamKind,
    streaming::{ByteStream, EventStream, JsonlStream},
};

/// A type that can be the response of a [custom request](crate::call#custom-requests), such as
/// [`Client::get`](crate::Client::get) or [`Client::post`](crate::Client::post).
///
/// | Type | The response body is decoded as |
/// |---|---|
/// | any [`Deserialize`](serde::Deserialize) type, such as `serde_json::Value` | JSON; an empty body is treated as `null` |
/// | `Option<T>` | JSON; an empty body becomes `None` |
/// | `()`, [`IgnoredAny`](serde::de::IgnoredAny) or a unit struct | nothing: the body is ignored |
/// | [`Page<T>`](crate::Page) | one page of a list, with the same item and cursor fields as the API's other paginated lists |
/// | [`EventStream<E>`] | server-sent events, each deserialized as an `E` ([`EventStream`] lists the events that are skipped or become errors) |
/// | [`JsonlStream<T>`] | one JSON value per line |
/// | [`ByteStream`] | a stream of bytes |
///
/// A `text/*` response is decoded as a string if the type can be deserialized from a string. A
/// response with status 204 is decoded as `null` if the type can be deserialized from `null`.
///
/// ```no_run
/// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
/// use anthropic::streaming::EventStream;
/// use serde_json::{Value, json};
///
/// let widget: Value = client.post("/v1/widgets").json_body(&json!({ "name": "a" })).await?;
/// let mut events: EventStream<Value> = client.get("/v1/widgets/events").await?;
/// client.delete::<Value>("/v1/widgets/w_1").await?;
/// # Ok(())
/// # }
/// ```
///
/// This trait is sealed: it cannot be implemented outside this crate. To use your own type, derive
/// `Deserialize` for it.
#[diagnostic::on_unimplemented(
    message = "a response cannot be decoded as `{Self}`",
    note = "annotate the type: `let value: serde_json::Value = client.get(path).await?`, or use `serde::de::IgnoredAny` to ignore the body",
    note = "a custom type needs `#[derive(serde::Deserialize)]`; `EventStream<E>`, `JsonlStream<T>` and `ByteStream` stream the response"
)]
#[expect(private_bounds, reason = "sealed")]
pub trait FromResponse: sealed::Sealed {}

impl<T: DeserializeOwned> FromResponse for T {}
impl<E: DeserializeOwned> FromResponse for EventStream<E> {}
impl<T: DeserializeOwned> FromResponse for JsonlStream<T> {}
impl FromResponse for ByteStream {}

pub(crate) mod sealed {
    pub(crate) trait Sealed: Sized {
        fn read_from(call: super::Call<()>) -> super::Call<Self>;
    }
}

impl<T: DeserializeOwned> sealed::Sealed for T {
    fn read_from(call: Call<()>) -> Call<Self> {
        call.read_as(None, RawReply::json_or_text)
    }
}

impl<E: DeserializeOwned> sealed::Sealed for EventStream<E> {
    fn read_from(call: Call<()>) -> Call<Self> {
        call.read_as(Some(StreamKind::Sse), |reply| {
            Ok(Self::from_response(reply.into_chunks()))
        })
    }
}

impl<T: DeserializeOwned> sealed::Sealed for JsonlStream<T> {
    fn read_from(call: Call<()>) -> Call<Self> {
        call.read_as(Some(StreamKind::Jsonl), |reply| {
            Ok(Self::from_response(reply.into_chunks()))
        })
    }
}

impl sealed::Sealed for ByteStream {
    fn read_from(call: Call<()>) -> Call<Self> {
        call.read_as(Some(StreamKind::Raw), |reply| {
            Ok(Self::from_response(reply.into_chunks()))
        })
    }
}
