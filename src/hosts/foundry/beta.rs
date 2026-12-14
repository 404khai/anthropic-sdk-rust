// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    IntoParams,
    call::Call,
    types::beta::messages::{
        BetaMessage, BetaMessageStreamEvent, BetaMessageTokensCount, MessageCountTokensParams,
        MessageCreateParams,
    },
};

/// The methods of [`Messages`](crate::resources::beta::messages::Messages) that Microsoft Foundry supports.
#[derive(Clone, Debug)]
pub struct Messages(pub(crate) crate::resources::beta::messages::Messages);

impl Messages {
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
    /// See [`create`](crate::resources::beta::messages::Messages::create) for the full documentation.
    pub fn create(&self, params: impl IntoParams<MessageCreateParams>) -> Call<BetaMessage> {
        self.0.create(params)
    }

    /// Sends the same request as [`create`](Self::create) with streaming turned on, and streams the raw
    /// events of the response.
    ///
    /// Awaiting the call returns an [`EventStream`](crate::streaming::EventStream) as soon as the response
    /// headers arrive. The call fails with the same API errors as `create`. An error that occurs later
    /// is yielded by the stream as an `Err` item.
    ///
    /// See [`create_stream`](crate::resources::beta::messages::Messages::create_stream) for the full documentation.
    pub fn create_stream(
        &self,
        params: impl IntoParams<MessageCreateParams>,
    ) -> Call<crate::streaming::EventStream<BetaMessageStreamEvent>> {
        self.0.create_stream(params)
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
    /// See [`count_tokens`](crate::resources::beta::messages::Messages::count_tokens) for the full documentation.
    pub fn count_tokens(
        &self,
        params: impl IntoParams<MessageCountTokensParams>,
    ) -> Call<BetaMessageTokensCount> {
        self.0.count_tokens(params)
    }
}
