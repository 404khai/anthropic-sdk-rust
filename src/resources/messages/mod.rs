// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    resources::messages::batches::Batches,
    types::messages::{
        Message, MessageCountTokensParams, MessageCreateParams, MessageStreamEvent,
        MessageTokensCount,
    },
};

/// The `messages.batches` resource.
pub mod batches;

/// The `messages` resource.
///
/// This handle is returned by `client.messages()`.
#[derive(Clone, Debug)]
pub struct Messages {
    pub(crate) client: Client,
}

impl Messages {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Returns a handle to the `messages.batches` resource.
    #[must_use]
    #[inline]
    pub fn batches(&self) -> Batches {
        Batches::new(self.client.clone())
    }

    /// Sends a structured list of input messages with text and/or image content, and the model will
    /// generate the next message in the conversation.
    ///
    /// The Messages API can be used for either single queries or stateless multi-turn conversations.
    ///
    /// Learn more about the Messages API in our [user guide](https://platform.claude.com/docs/en/get-started)
    ///
    /// `POST /v1/messages`
    ///
    /// To stream the raw events of the response instead, use [`create_stream`](Self::create_stream).
    ///
    /// If `max_tokens` is above 21,333 (lower for one older model), the call fails with
    /// [`StreamingRequired`](crate::error::RequestError::StreamingRequired) without being sent.
    /// Stream the reply instead, or set a [`timeout`](crate::Call::timeout).
    ///
    /// ```no_run
    /// use anthropic::types::messages::{MessageCreateParams, MessageParam, Model};
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MessageCreateParams::new(
    ///     Model::ClaudeOpus5_5,
    ///     [MessageParam::user("Hello, world")],
    ///     1024,
    /// );
    /// let message = client.messages().create(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(&self, params: impl IntoParams<MessageCreateParams>) -> Call<Message> {
        Call::new_json(
            &self.client,
            Borrow::<MessageCreateParams>::borrow(&params.into_params()).to_request(false),
        )
    }

    /// Sends the same request as [`create`](Self::create) with streaming turned on, and streams the raw
    /// events of the response.
    ///
    /// Awaiting the call returns an [`EventStream`](crate::streaming::EventStream) as soon as the response
    /// headers arrive. The call fails with the same API errors as `create`. An error that occurs later
    /// is yielded by the stream as an `Err` item.
    ///
    /// To get the whole message too, call [`accumulate`](crate::Call::accumulate) before you await.
    ///
    /// ```no_run
    /// use anthropic::types::messages::{MessageCreateParams, MessageParam, Model};
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MessageCreateParams::new(
    ///     Model::ClaudeOpus5_5,
    ///     [MessageParam::user("Hello, world")],
    ///     1024,
    /// );
    /// let mut stream = client.messages().create_stream(params).await?;
    /// while let Some(event) = stream.try_next().await? {
    ///     println!("{event:#?}");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_stream(
        &self,
        params: impl IntoParams<MessageCreateParams>,
    ) -> Call<crate::streaming::EventStream<MessageStreamEvent>> {
        Call::new_sse(
            &self.client,
            Borrow::<MessageCreateParams>::borrow(&params.into_params()).to_request(true),
        )
    }

    /// Counts the number of tokens in a Message.
    ///
    /// The Token Count API can be used to count the number of tokens in a Message, including tools,
    /// images, and documents, without creating it.
    ///
    /// Learn more about token counting in our [user guide](https://platform.claude.com/docs/en/build-with-claude/token-counting)
    ///
    /// `POST /v1/messages/count_tokens`
    ///
    /// ```no_run
    /// use anthropic::types::messages::{MessageCountTokensParams, MessageParam, Model};
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = MessageCountTokensParams::builder()
    ///     .messages([MessageParam::user("Hello, world")])
    ///     .model(Model::ClaudeOpus5_5)
    ///     .build();
    /// let message_tokens_count = client.messages().count_tokens(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn count_tokens(
        &self,
        params: impl IntoParams<MessageCountTokensParams>,
    ) -> Call<MessageTokensCount> {
        Call::new_json(
            &self.client,
            Borrow::<MessageCountTokensParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
