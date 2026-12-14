// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `parse` for the platforms that have their own `Messages` type.

use schemars::JsonSchema;
use serde::de::DeserializeOwned;

use super::{ParsedMessage, beta::ParsedBetaMessage};
use crate::{
    Call, IntoParams,
    hosts::{bedrock, bedrock_mantle, foundry, vertex},
    types::{beta::messages as beta, messages as stable},
};

impl bedrock::Messages {
    /// Creates a message with [structured output](https://platform.claude.com/docs/en/build-with-claude/structured-outputs), and
    /// deserializes the output into `T`.
    ///
    /// See [`parse`](crate::resources::messages::Messages::parse) for the full documentation.
    ///
    /// # Errors
    ///
    /// The call fails with a [`CallError`](crate::CallError), in the same cases as
    /// [`create`](crate::resources::messages::Messages::create).
    pub fn parse<T: DeserializeOwned + JsonSchema>(
        &self,
        params: impl IntoParams<stable::MessageCreateParams>,
    ) -> Call<ParsedMessage<T>> {
        self.0.parse(params)
    }
}

impl bedrock::beta::Messages {
    /// Creates a message with [structured output](https://platform.claude.com/docs/en/build-with-claude/structured-outputs), and
    /// deserializes the output into `T`.
    ///
    /// See [`parse`](crate::resources::beta::messages::Messages::parse) for the full documentation.
    ///
    /// # Errors
    ///
    /// The call fails with a [`CallError`](crate::CallError), in the same cases as
    /// [`create`](crate::resources::beta::messages::Messages::create).
    pub fn parse<T: DeserializeOwned + JsonSchema>(
        &self,
        params: impl IntoParams<beta::MessageCreateParams>,
    ) -> Call<ParsedBetaMessage<T>> {
        self.0.parse(params)
    }
}

impl bedrock_mantle::Messages {
    /// Creates a message with [structured output](https://platform.claude.com/docs/en/build-with-claude/structured-outputs), and
    /// deserializes the output into `T`.
    ///
    /// See [`parse`](crate::resources::messages::Messages::parse) for the full documentation.
    ///
    /// # Errors
    ///
    /// The call fails with a [`CallError`](crate::CallError), in the same cases as
    /// [`create`](crate::resources::messages::Messages::create).
    pub fn parse<T: DeserializeOwned + JsonSchema>(
        &self,
        params: impl IntoParams<stable::MessageCreateParams>,
    ) -> Call<ParsedMessage<T>> {
        self.0.parse(params)
    }
}

impl bedrock_mantle::beta::Messages {
    /// Creates a message with [structured output](https://platform.claude.com/docs/en/build-with-claude/structured-outputs), and
    /// deserializes the output into `T`.
    ///
    /// See [`parse`](crate::resources::beta::messages::Messages::parse) for the full documentation.
    ///
    /// # Errors
    ///
    /// The call fails with a [`CallError`](crate::CallError), in the same cases as
    /// [`create`](crate::resources::beta::messages::Messages::create).
    pub fn parse<T: DeserializeOwned + JsonSchema>(
        &self,
        params: impl IntoParams<beta::MessageCreateParams>,
    ) -> Call<ParsedBetaMessage<T>> {
        self.0.parse(params)
    }
}

impl vertex::Messages {
    /// Creates a message with [structured output](https://platform.claude.com/docs/en/build-with-claude/structured-outputs), and
    /// deserializes the output into `T`.
    ///
    /// See [`parse`](crate::resources::messages::Messages::parse) for the full documentation.
    ///
    /// # Errors
    ///
    /// The call fails with a [`CallError`](crate::CallError), in the same cases as
    /// [`create`](crate::resources::messages::Messages::create).
    pub fn parse<T: DeserializeOwned + JsonSchema>(
        &self,
        params: impl IntoParams<stable::MessageCreateParams>,
    ) -> Call<ParsedMessage<T>> {
        self.0.parse(params)
    }
}

impl vertex::beta::Messages {
    /// Creates a message with [structured output](https://platform.claude.com/docs/en/build-with-claude/structured-outputs), and
    /// deserializes the output into `T`.
    ///
    /// See [`parse`](crate::resources::beta::messages::Messages::parse) for the full documentation.
    ///
    /// # Errors
    ///
    /// The call fails with a [`CallError`](crate::CallError), in the same cases as
    /// [`create`](crate::resources::beta::messages::Messages::create).
    pub fn parse<T: DeserializeOwned + JsonSchema>(
        &self,
        params: impl IntoParams<beta::MessageCreateParams>,
    ) -> Call<ParsedBetaMessage<T>> {
        self.0.parse(params)
    }
}

impl foundry::Messages {
    /// Creates a message with [structured output](https://platform.claude.com/docs/en/build-with-claude/structured-outputs), and
    /// deserializes the output into `T`.
    ///
    /// See [`parse`](crate::resources::messages::Messages::parse) for the full documentation.
    ///
    /// # Errors
    ///
    /// The call fails with a [`CallError`](crate::CallError), in the same cases as
    /// [`create`](crate::resources::messages::Messages::create).
    pub fn parse<T: DeserializeOwned + JsonSchema>(
        &self,
        params: impl IntoParams<stable::MessageCreateParams>,
    ) -> Call<ParsedMessage<T>> {
        self.0.parse(params)
    }
}

impl foundry::beta::Messages {
    /// Creates a message with [structured output](https://platform.claude.com/docs/en/build-with-claude/structured-outputs), and
    /// deserializes the output into `T`.
    ///
    /// See [`parse`](crate::resources::beta::messages::Messages::parse) for the full documentation.
    ///
    /// # Errors
    ///
    /// The call fails with a [`CallError`](crate::CallError), in the same cases as
    /// [`create`](crate::resources::beta::messages::Messages::create).
    pub fn parse<T: DeserializeOwned + JsonSchema>(
        &self,
        params: impl IntoParams<beta::MessageCreateParams>,
    ) -> Call<ParsedBetaMessage<T>> {
        self.0.parse(params)
    }
}
