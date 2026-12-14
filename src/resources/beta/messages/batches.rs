// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::messages::batches::{
        BatchCancelParams, BatchCreateParams, BatchDeleteParams, BatchListParams,
        BatchResultsParams, BatchRetrieveParams, BetaDeletedMessageBatch, BetaMessageBatch,
        BetaMessageBatchIndividualResponse,
    },
};

/// The `beta.messages.batches` resource.
///
/// This handle is returned by `client.beta().messages().batches()`.
#[derive(Clone, Debug)]
pub struct Batches {
    pub(crate) client: Client,
}

impl Batches {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Sends a batch of Message creation requests.
    ///
    /// The Message Batches API can be used to process multiple Messages API requests at once. Once a
    /// Message Batch is created, it begins processing immediately. Batches can take up to 24 hours to complete.
    ///
    /// Learn more about the Message Batches API in our [user guide](https://platform.claude.com/docs/en/build-with-claude/batch-processing)
    ///
    /// `POST /v1/messages/batches`
    ///
    /// Accepts [`BatchCreateParams`], or `requests` alone instead of the struct, as in `create(requests)`.
    /// Use the struct to set optional parameters.
    ///
    /// This method is not idempotent, so the request is retried only after a 429 response or a failure
    /// to connect.
    ///
    /// ```no_run
    /// use anthropic::types::{
    ///     beta::messages::{
    ///         BetaMessageParam,
    ///         batches::{BatchCreateParams, BatchCreateRequest, BatchCreateRequestParams},
    ///     },
    ///     messages::Model,
    /// };
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let params = BatchCreateParams::new([BatchCreateRequest::builder()
    ///     .custom_id("my-custom-id-1")
    ///     .params(BatchCreateRequestParams::new(
    ///         Model::ClaudeOpus5_5,
    ///         [BetaMessageParam::user("Hello, world")],
    ///         1024,
    ///     ))
    ///     .build()]);
    /// let message_batch = client.beta().messages().batches().create(params).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create(&self, params: impl IntoParams<BatchCreateParams>) -> Call<BetaMessageBatch> {
        Call::new_json(
            &self.client,
            Borrow::<BatchCreateParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Retrieves a message batch.
    ///
    /// This endpoint is idempotent and can be used to poll for Message Batch completion. To access the
    /// results of a Message Batch, make a request to the `results_url` field in the response.
    ///
    /// Learn more about the Message Batches API in our [user guide](https://platform.claude.com/docs/en/build-with-claude/batch-processing)
    ///
    /// `GET /v1/messages/batches/{message_batch_id}`
    ///
    /// Accepts [`BatchRetrieveParams`], or `message_batch_id` alone instead of the struct, as in `retrieve("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let message_batch = client
    ///     .beta()
    ///     .messages()
    ///     .batches()
    ///     .retrieve("message_batch_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve(&self, params: impl IntoParams<BatchRetrieveParams>) -> Call<BetaMessageBatch> {
        Call::new_json(
            &self.client,
            Borrow::<BatchRetrieveParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Lists all Message Batches within a Workspace. Most recently created batches are returned first.
    ///
    /// Learn more about the Message Batches API in our [user guide](https://platform.claude.com/docs/en/build-with-claude/batch-processing)
    ///
    /// `GET /v1/messages/batches`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::messages::batches::BatchListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client
    ///     .beta()
    ///     .messages()
    ///     .batches()
    ///     .list(BatchListParams::new())
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<BatchListParams>) -> Call<Page<BetaMessageBatch>> {
        Call::new_page(
            &self.client,
            Borrow::<BatchListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE,
        )
    }

    /// Deletes a Message Batch.
    ///
    /// Message Batches can only be deleted once they've finished processing. If you'd like to delete
    /// an in-progress batch, you must first cancel it.
    ///
    /// Learn more about the Message Batches API in our [user guide](https://platform.claude.com/docs/en/build-with-claude/batch-processing)
    ///
    /// `DELETE /v1/messages/batches/{message_batch_id}`
    ///
    /// Accepts [`BatchDeleteParams`], or `message_batch_id` alone instead of the struct, as in `delete("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_message_batch = client
    ///     .beta()
    ///     .messages()
    ///     .batches()
    ///     .delete("message_batch_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(
        &self,
        params: impl IntoParams<BatchDeleteParams>,
    ) -> Call<BetaDeletedMessageBatch> {
        Call::new_json(
            &self.client,
            Borrow::<BatchDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Cancels a message batch.
    ///
    /// Batches may be canceled any time before processing ends. Once cancellation is initiated, the
    /// batch enters a `canceling` state, at which time the system may complete any in-progress, non-interruptible
    /// requests before finalizing cancellation.
    ///
    /// The number of canceled requests is specified in `request_counts`. To determine which requests
    /// were canceled, check the individual results within the batch. Note that cancellation may not result
    /// in any canceled requests if they were non-interruptible.
    ///
    /// Learn more about the Message Batches API in our [user guide](https://platform.claude.com/docs/en/build-with-claude/batch-processing)
    ///
    /// `POST /v1/messages/batches/{message_batch_id}/cancel`
    ///
    /// Accepts [`BatchCancelParams`], or `message_batch_id` alone instead of the struct, as in `cancel("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let message_batch = client
    ///     .beta()
    ///     .messages()
    ///     .batches()
    ///     .cancel("message_batch_id")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn cancel(&self, params: impl IntoParams<BatchCancelParams>) -> Call<BetaMessageBatch> {
        Call::new_json(
            &self.client,
            Borrow::<BatchCancelParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Streams the results of a Message Batch as a `.jsonl` file.
    ///
    /// Each line in the file is a JSON object containing the result of a single request in the Message
    /// Batch. Results are not guaranteed to be in the same order as requests. Use the `custom_id` field
    /// to match results to requests.
    ///
    /// Learn more about the Message Batches API in our [user guide](https://platform.claude.com/docs/en/build-with-claude/batch-processing)
    ///
    /// `GET /v1/messages/batches/{message_batch_id}/results`
    ///
    /// Accepts [`BatchResultsParams`], or `message_batch_id` alone instead of the struct, as in `results("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns a [`JsonlStream`](crate::streaming::JsonlStream), which yields one item
    /// per line of the response.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let mut stream = client
    ///     .beta()
    ///     .messages()
    ///     .batches()
    ///     .results("message_batch_id")
    ///     .await?;
    /// while let Some(line) = stream.try_next().await? {
    ///     println!("{line:#?}");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn results(
        &self,
        params: impl IntoParams<BatchResultsParams>,
    ) -> Call<crate::streaming::JsonlStream<BetaMessageBatchIndividualResponse>> {
        Call::new_jsonl(
            &self.client,
            Borrow::<BatchResultsParams>::borrow(&params.into_params()).to_request(),
        )
    }
}
