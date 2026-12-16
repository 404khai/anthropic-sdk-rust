// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    IntoParams,
    call::Call,
    types::messages::{
        Message, MessageCountTokensParams, MessageCreateParams, MessageStreamEvent,
        MessageTokensCount,
    },
};

/// A client for Microsoft Foundry, with the methods that it supports.
///
/// It is cheap to clone. For code that should work with any [platform](crate::platforms), `as_ref()`
/// and `into()` give the underlying [`Client`](crate::Client), which has every method of the API. There,
/// a method that this platform is known not to support fails with [`RequestError::Unsupported`](crate::error::RequestError::Unsupported)
/// before anything is sent.
#[doc(alias = "FoundryClient")]
#[doc(alias = "AnthropicFoundry")]
#[derive(Clone, Debug)]
pub struct Client(pub(crate) crate::Client);

impl Client {
    /// Returns a handle to the `messages` resource.
    ///
    /// Only the methods that Microsoft Foundry supports are available.
    #[must_use]
    pub fn messages(&self) -> Messages {
        Messages(self.0.messages())
    }

    /// Returns a handle to the `files` resource.
    #[must_use]
    pub fn files(&self) -> crate::resources::files::Files {
        self.0.files()
    }

    /// Returns a handle to the `skills` resource.
    #[must_use]
    pub fn skills(&self) -> crate::resources::skills::Skills {
        self.0.skills()
    }

    /// Returns a handle to the `beta` resource.
    ///
    /// Only the methods that Microsoft Foundry supports are available.
    ///
    /// **Beta:** this covers Anthropic beta features, and may change in a minor release. See the [versioning policy](crate#versioning-and-stability).
    #[must_use]
    pub fn beta(&self) -> Beta {
        Beta(self.0.beta())
    }

    /// Returns the base URL. See [`Client::base_url`](crate::Client::base_url).
    #[must_use]
    pub fn base_url(&self) -> &str {
        self.0.base_url()
    }

    /// Creates a custom `GET` request. See [`Client::get`](crate::Client::get).
    pub fn get<T: crate::call::FromResponse>(&self, path: impl Into<String>) -> crate::Call<T> {
        self.0.get(path)
    }

    /// Creates a custom `POST` request. See [`Client::post`](crate::Client::post).
    pub fn post<T: crate::call::FromResponse>(&self, path: impl Into<String>) -> crate::Call<T> {
        self.0.post(path)
    }

    /// Creates a custom `PUT` request. See [`Client::put`](crate::Client::put).
    pub fn put<T: crate::call::FromResponse>(&self, path: impl Into<String>) -> crate::Call<T> {
        self.0.put(path)
    }

    /// Creates a custom `PATCH` request. See [`Client::patch`](crate::Client::patch).
    pub fn patch<T: crate::call::FromResponse>(&self, path: impl Into<String>) -> crate::Call<T> {
        self.0.patch(path)
    }

    /// Creates a custom `DELETE` request. See [`Client::delete`](crate::Client::delete).
    pub fn delete<T: crate::call::FromResponse>(&self, path: impl Into<String>) -> crate::Call<T> {
        self.0.delete(path)
    }

    /// Creates a custom request with any HTTP method. See [`Client::request`](crate::Client::request).
    pub fn request<T: crate::call::FromResponse>(
        &self,
        method: crate::Method,
        path: impl Into<String>,
    ) -> crate::Call<T> {
        self.0.request(method, path)
    }

    /// Returns a copy of this client that applies `options` to every call. See [`Client::with_options`](crate::Client::with_options).
    #[must_use]
    pub fn with_options(&self, options: impl Into<crate::RequestOptions>) -> Self {
        Self(self.0.with_options(options))
    }

    /// Returns the timeout of each attempt, or `None` if the timeout is disabled. See [`Client::timeout`](crate::Client::timeout).
    #[must_use]
    pub fn timeout(&self) -> Option<std::time::Duration> {
        self.0.timeout()
    }

    /// Returns the maximum number of retries. See [`Client::max_retries`](crate::Client::max_retries).
    #[must_use]
    pub fn max_retries(&self) -> u32 {
        self.0.max_retries()
    }

    /// Returns the OpenTelemetry settings. See [`Client::open_telemetry`](crate::Client::open_telemetry).
    #[cfg(feature = "opentelemetry-0_33")]
    #[must_use]
    pub fn open_telemetry(&self) -> &crate::telemetry::OpenTelemetry {
        self.0.open_telemetry()
    }

    /// Returns the HTTP client, which another client's builder can share. See [`Client::http_client`](crate::Client::http_client).
    #[must_use]
    pub fn http_client(&self) -> crate::transport::SharedHttpClient {
        self.0.http_client()
    }

    /// Returns the timer for timeouts and retry delays. See [`Client::async_sleep`](crate::Client::async_sleep).
    #[must_use]
    pub fn async_sleep(&self) -> crate::transport::SharedAsyncSleep {
        self.0.async_sleep()
    }

    /// Returns the client's credential, so that you can authenticate a request that you send with
    /// another HTTP client.
    ///
    /// # Errors
    ///
    /// Fails in the same cases as [`Client::authorization`](crate::Client::authorization).
    pub async fn authorization(
        &self,
    ) -> Result<crate::credentials::Authorization, crate::error::RequestError> {
        self.0.authorization().await
    }
}

impl AsRef<crate::Client> for Client {
    fn as_ref(&self) -> &crate::Client {
        &self.0
    }
}

impl From<Client> for crate::Client {
    fn from(client: Client) -> Self {
        client.0
    }
}

/// The `beta` resources that Microsoft Foundry supports in part.
pub mod beta;

/// The methods of [`Messages`](crate::resources::messages::Messages) that Microsoft Foundry supports.
#[derive(Clone, Debug)]
pub struct Messages(pub(crate) crate::resources::messages::Messages);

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
    /// See [`create`](crate::resources::messages::Messages::create) for the full documentation.
    pub fn create(&self, params: impl IntoParams<MessageCreateParams>) -> Call<Message> {
        self.0.create(params)
    }

    /// Sends the same request as [`create`](Self::create) with streaming turned on, and streams the raw
    /// events of the response.
    ///
    /// Awaiting the call returns an [`EventStream`](crate::streaming::EventStream) as soon as the response
    /// headers arrive. The call fails with the same API errors as `create`. An error that occurs later
    /// is yielded by the stream as an `Err` item.
    ///
    /// See [`create_stream`](crate::resources::messages::Messages::create_stream) for the full documentation.
    pub fn create_stream(
        &self,
        params: impl IntoParams<MessageCreateParams>,
    ) -> Call<crate::streaming::EventStream<MessageStreamEvent>> {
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
    /// See [`count_tokens`](crate::resources::messages::Messages::count_tokens) for the full documentation.
    pub fn count_tokens(
        &self,
        params: impl IntoParams<MessageCountTokensParams>,
    ) -> Call<MessageTokensCount> {
        self.0.count_tokens(params)
    }
}

/// The methods of [`Beta`](crate::resources::beta::Beta) that Microsoft Foundry supports.
#[derive(Clone, Debug)]
pub struct Beta(pub(crate) crate::resources::beta::Beta);

impl Beta {
    /// Returns a handle to the `beta.messages` resource.
    ///
    /// Only the methods that Microsoft Foundry supports are available.
    #[must_use]
    pub fn messages(&self) -> crate::hosts::foundry::beta::Messages {
        crate::hosts::foundry::beta::Messages(self.0.messages())
    }

    /// Returns a handle to the `beta.files` resource.
    #[must_use]
    pub fn files(&self) -> crate::resources::beta::files::Files {
        self.0.files()
    }

    /// Returns a handle to the `beta.skills` resource.
    #[must_use]
    pub fn skills(&self) -> crate::resources::beta::skills::Skills {
        self.0.skills()
    }

    /// Returns a handle to the `beta.webhooks` resource.
    #[must_use]
    pub fn webhooks(&self) -> crate::resources::beta::webhooks::Webhooks {
        self.0.webhooks()
    }
}

/// The routes that the platform does not support. They are checked when a method is
/// called through the underlying [`Client`](crate::Client).
pub(crate) const ROUTES: crate::host::Routes = crate::host::Routes::Except(&[
    "DELETE /v1/messages/batches/{message_batch_id}",
    "GET /v1/messages/batches",
    "GET /v1/messages/batches/{message_batch_id}",
    "GET /v1/messages/batches/{message_batch_id}/results",
    "GET /v1/models",
    "GET /v1/models/{model_id}",
    "POST /v1/messages/batches",
    "POST /v1/messages/batches/{message_batch_id}/cancel",
]);
