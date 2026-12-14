// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use crate::{
    IntoParams,
    call::Call,
    client::Client,
    pagination::Page,
    types::beta::files::{
        BetaDeletedFile, BetaFileMetadata, FileDeleteParams, FileDownloadParams, FileListParams,
        FileRetrieveMetadataParams, FileUploadParams,
    },
};

/// The `beta.files` resource.
///
/// This handle is returned by `client.beta().files()`.
#[derive(Clone, Debug)]
pub struct Files {
    pub(crate) client: Client,
}

impl Files {
    #[inline]
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Lists files.
    ///
    /// `GET /v1/files`
    ///
    /// Awaiting the call returns one page. To paginate, call [`auto_pager`](crate::Call::auto_pager)
    /// or [`pages`](crate::Call::pages) on the returned `Call` instead of awaiting it.
    ///
    /// ```no_run
    /// use anthropic::types::beta::files::FileListParams;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let page = client.beta().files().list(FileListParams::new()).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list(&self, params: impl IntoParams<FileListParams>) -> Call<Page<BetaFileMetadata>> {
        Call::new_page(
            &self.client,
            Borrow::<FileListParams>::borrow(&params.into_params()).to_request(),
            &crate::pagination::PAGE_CURSOR,
        )
    }

    /// Deletes a file.
    ///
    /// `DELETE /v1/files/{file_id}`
    ///
    /// Accepts [`FileDeleteParams`], or `file_id` alone instead of the struct, as in `delete("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let deleted_file = client.beta().files().delete("file_id").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(&self, params: impl IntoParams<FileDeleteParams>) -> Call<BetaDeletedFile> {
        Call::new_json(
            &self.client,
            Borrow::<FileDeleteParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Downloads a file.
    ///
    /// `GET /v1/files/{file_id}/content`
    ///
    /// Accepts [`FileDownloadParams`], or `file_id` alone instead of the struct, as in `download("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// Awaiting the call returns the response body as a [`ByteStream`](crate::streaming::ByteStream).
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let bytes = client
    ///     .beta()
    ///     .files()
    ///     .download("file_id")
    ///     .await?
    ///     .bytes()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn download(
        &self,
        params: impl IntoParams<FileDownloadParams>,
    ) -> Call<crate::streaming::ByteStream> {
        Call::new_download(
            &self.client,
            Borrow::<FileDownloadParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Gets file metadata.
    ///
    /// `GET /v1/files/{file_id}`
    ///
    /// Accepts [`FileRetrieveMetadataParams`], or `file_id` alone instead of the struct, as in `retrieve_metadata("…")`.
    /// Use the struct to set optional parameters.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let file_metadata = client.beta().files().retrieve_metadata("file_id").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn retrieve_metadata(
        &self,
        params: impl IntoParams<FileRetrieveMetadataParams>,
    ) -> Call<BetaFileMetadata> {
        Call::new_json(
            &self.client,
            Borrow::<FileRetrieveMetadataParams>::borrow(&params.into_params()).to_request(),
        )
    }

    /// Uploads a file.
    ///
    /// `POST /v1/files`
    ///
    /// Accepts [`FileUploadParams`], or `file` alone instead of the struct, as in `upload(file)`. Use
    /// the struct to set optional parameters.
    ///
    /// ```no_run
    /// use anthropic::Upload;
    ///
    /// # async fn run(client: anthropic::Client) -> anthropic::Result<()> {
    /// let file_metadata = client
    ///     .beta()
    ///     .files()
    ///     .upload(Upload::from_bytes("Example data", "file.txt"))
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn upload(&self, params: impl Into<FileUploadParams>) -> Call<BetaFileMetadata> {
        Call::new_json(&self.client, params.into().into_request())
    }
}
