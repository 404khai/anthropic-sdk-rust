// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::Client;
use crate::call::{Call, FromResponse};

impl Client {
    /// Creates a custom `GET` request, for an endpoint that this SDK has no method for.
    ///
    /// The request uses the client's credential, default headers, retries and error handling.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// use serde_json::{Value, json};
    ///
    /// let widgets: Value = client.get("/v1/widgets").query("limit", 3).await?;
    /// let widget: Value = client.post("/v1/widgets").json_body(&json!({ "name": "a" })).await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// The type parameter `T` decides how the response is decoded: see [`FromResponse`].
    ///
    /// `path` is appended to the base URL, and the leading `/` is optional. A query string in
    /// `path` is sent as written, before any other query parameters. If [`Call::query`] sets a
    /// parameter of the same name, it replaces the one in `path`. The call fails if the path has a
    /// `.` or `..` segment, or if `path` is longer than 16 KiB. Encode untrusted values with
    /// [`encode_path_segment`](crate::call::encode_path_segment).
    ///
    /// `path` can also be an absolute `http` or `https` URL, which is used instead of the base URL.
    /// If its origin (scheme, host and port) differs from the origin of the base URL:
    ///
    /// - The client's credential is not sent.
    /// - The [default headers](crate::ClientBuilder::default_header) are sent, except credential
    ///   headers, cookies and any other header that is removed on a [redirect to another
    ///   origin](crate::transport#redirects).
    /// - The [default query parameters](crate::ClientBuilder::default_query) are sent, but any
    ///   query string that is part of the base URL is not.
    /// - Headers set on the call itself are sent.
    pub fn get<T: FromResponse>(&self, path: impl Into<String>) -> Call<T> {
        self.request(crate::Method::GET, path)
    }

    /// Creates a custom `POST` request. See [`get`](Self::get).
    pub fn post<T: FromResponse>(&self, path: impl Into<String>) -> Call<T> {
        self.request(crate::Method::POST, path)
    }

    /// Creates a custom `PUT` request. See [`get`](Self::get).
    pub fn put<T: FromResponse>(&self, path: impl Into<String>) -> Call<T> {
        self.request(crate::Method::PUT, path)
    }

    /// Creates a custom `PATCH` request. See [`get`](Self::get).
    pub fn patch<T: FromResponse>(&self, path: impl Into<String>) -> Call<T> {
        self.request(crate::Method::PATCH, path)
    }

    /// Creates a custom `DELETE` request. See [`get`](Self::get).
    pub fn delete<T: FromResponse>(&self, path: impl Into<String>) -> Call<T> {
        self.request(crate::Method::DELETE, path)
    }

    /// Creates a custom request with any HTTP method. See [`get`](Self::get).
    pub fn request<T: FromResponse>(
        &self,
        method: crate::Method,
        path: impl Into<String>,
    ) -> Call<T> {
        let mut parts = crate::dispatch::RequestParts::new(method, path.into());
        parts.custom = true;
        Call::new(self, parts)
    }
}
