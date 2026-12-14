// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use wire_derive::Object;

use crate::{
    IntoParams, Timestamp, dispatch::RequestParts, types::beta::AnthropicBeta, wire::Rest,
};

/// Returned by [`Files::delete`].
///
/// On the wire: a JSON object with `"type": "file_deleted"`.
///
/// [`Files::delete`]: crate::resources::beta::files::Files::delete
#[derive(Clone, Object)]
#[wire(reply, optional_tag = "file_deleted")]
#[non_exhaustive]
pub struct BetaDeletedFile {
    /// ID of the deleted file.
    pub id: String,
    pub(crate) rest: Rest,
}

impl BetaDeletedFile {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// Returned by [`Files::retrieve_metadata`] and [`Files::upload`].
///
/// Also the item type of pages returned by [`Files::list`].
///
/// On the wire: a JSON object with `"type": "file"`.
///
/// [`Files::retrieve_metadata`]: crate::resources::beta::files::Files::retrieve_metadata
/// [`Files::upload`]: crate::resources::beta::files::Files::upload
/// [`Files::list`]: crate::resources::beta::files::Files::list
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "file")]
#[non_exhaustive]
pub struct BetaFileMetadata {
    /// Unique object identifier.
    ///
    /// The format and length of IDs may change over time.
    pub id: String,
    /// RFC 3339 datetime string representing when the file was created.
    pub created_at: Timestamp,
    /// Original filename of the uploaded file.
    pub filename: String,
    /// MIME type of the file.
    pub mime_type: String,
    /// Size of the file in bytes.
    pub size_bytes: i64,
    /// Whether the file can be downloaded.
    pub downloadable: Option<bool>,
    /// RFC 3339 datetime string representing when the file will expire and become unavailable for download.
    /// Null if the file does not expire. For files uploaded with `expires_in_seconds`, this is the upload
    /// time plus that value.
    pub expires_at: Option<Timestamp>,
    /// The scope of this file, indicating the context in which it was created (e.g., a session).
    #[wire(lazy)]
    pub scope: Option<BetaFileScope>,
    pub(crate) rest: Rest,
}

impl BetaFileMetadata {
    /// Returns the id of the request that produced this value. Include it when you report a
    /// problem with the request.
    ///
    /// Returns `None` if the response had no request id, or if the value is not the result of an
    /// API method. Examples are a value that you built or deserialized yourself, the result of a
    /// custom request, and a value nested inside a response.
    #[inline]
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?.request_id.as_deref()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        crate::wire::response_ids(self)?
            .request_workspace_id
            .as_deref()
    }
}

/// The type of the [`BetaFileMetadata::scope`] field.
///
/// On the wire: a JSON object with `"type": "session"`.
///
/// [`BetaFileMetadata::scope`]: field@crate::types::beta::files::BetaFileMetadata::scope
#[derive(Clone, Object)]
#[wire(reply, tag = "session")]
#[non_exhaustive]
pub struct BetaFileScope {
    /// The ID of the scoping resource (e.g., the session ID).
    pub id: String,
    pub(crate) rest: Rest,
}

/// Parameters for [`Files::list`](crate::resources::beta::files::Files::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct FileListParams {
    /// Restrict the result set to Files whose `id` is in this list. At most 100 entries (after de-duplication).
    /// Mutually exclusive with `page` and `limit`. When supplied, the response is always a single page
    /// (`next_page` is null). IDs that do not resolve to a visible File — including deleted Files —
    /// are silently omitted.
    ///
    /// Sent as the `ids[]` query parameter, once for each item.
    pub ids: Option<Vec<String>>,
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `1000`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Opaque page cursor returned in a prior list response's `next_page`. Prefixed `page_`.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Filter by scope ID. Only returns files associated with the specified scope (e.g., a session ID).
    ///
    /// Sent as the `scope_id` query parameter.
    pub scope_id: Option<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl FileListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Restrict the result set to Files whose `id` is in this list. At most 100 entries (after de-duplication).
    /// Mutually exclusive with `page` and `limit`. When supplied, the response is always a single page
    /// (`next_page` is null). IDs that do not resolve to a visible File — including deleted Files —
    /// are silently omitted.
    #[must_use]
    pub fn ids(mut self, value: impl crate::IntoOption<Vec<String>>) -> Self {
        self.ids = value.into_option();
        self
    }

    /// Number of items to return per page.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Opaque page cursor returned in a prior list response's `next_page`. Prefixed `page_`.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Filter by scope ID. Only returns files associated with the specified scope (e.g., a session ID).
    #[must_use]
    pub fn scope_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.scope_id = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`ids`](field@Self::ids).
    #[must_use]
    pub fn add_id(mut self, value: impl Into<String>) -> Self {
        self.ids.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// Parameters for [`Files::delete`](crate::resources::beta::files::Files::delete).
///
/// `file_id` is the only required value, so the method also accepts it alone: `delete("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct FileDeleteParams {
    /// ID of the File.
    pub file_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl FileDeleteParams {
    /// Creates the params from the required `file_id`.
    #[must_use]
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<FileDeleteParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<FileDeleteParams> {
        FileDeleteParams::new(self)
    }
}

impl IntoParams<FileDeleteParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<FileDeleteParams> {
        FileDeleteParams::new(self)
    }
}

impl IntoParams<FileDeleteParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<FileDeleteParams> {
        FileDeleteParams::new(self)
    }
}

/// Parameters for [`Files::download`](crate::resources::beta::files::Files::download).
///
/// `file_id` is the only required value, so the method also accepts it alone: `download("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct FileDownloadParams {
    /// ID of the File.
    pub file_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl FileDownloadParams {
    /// Creates the params from the required `file_id`.
    #[must_use]
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<FileDownloadParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<FileDownloadParams> {
        FileDownloadParams::new(self)
    }
}

impl IntoParams<FileDownloadParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<FileDownloadParams> {
        FileDownloadParams::new(self)
    }
}

impl IntoParams<FileDownloadParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<FileDownloadParams> {
        FileDownloadParams::new(self)
    }
}

/// Parameters for [`Files::retrieve_metadata`](crate::resources::beta::files::Files::retrieve_metadata).
///
/// `file_id` is the only required value, so the method also accepts it alone: `retrieve_metadata("…")`.
/// Use this struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct FileRetrieveMetadataParams {
    /// ID of the File.
    pub file_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    pub workspace_id: Option<String>,
}

impl FileRetrieveMetadataParams {
    /// Creates the params from the required `file_id`.
    #[must_use]
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            betas: None,
            workspace_id: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<FileRetrieveMetadataParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<FileRetrieveMetadataParams> {
        FileRetrieveMetadataParams::new(self)
    }
}

impl IntoParams<FileRetrieveMetadataParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<FileRetrieveMetadataParams> {
        FileRetrieveMetadataParams::new(self)
    }
}

impl IntoParams<FileRetrieveMetadataParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<FileRetrieveMetadataParams> {
        FileRetrieveMetadataParams::new(self)
    }
}

/// Parameters for [`Files::upload`](crate::resources::beta::files::Files::upload).
///
/// Contains an [`Upload`](crate::Upload), which may own a stream, so this struct implements neither `Clone`
/// nor `PartialEq`. Build a new value for each call.
///
/// `file` is the only required value, so the method also accepts it alone: `upload(file)`. Use this
/// struct to set optional parameters.
#[derive(Object)]
#[wire(upload)]
#[non_exhaustive]
pub struct FileUploadParams {
    /// The file to upload. Only the final path component of the part's `filename` is kept; an absent
    /// or empty `filename` is replaced with `unnamed` plus the extension for the file's stored `mime_type`,
    /// when known.
    #[wire(beside)]
    pub file: crate::Upload,
    /// Seconds from upload until the file expires and its bytes become permanently unavailable. Must
    /// be between 3600 (one hour) and 7776000 (ninety days).
    pub expires_in_seconds: Option<i64>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// Only needed for credentials that can act on more than one Workspace. A credential that belongs
    /// to a specific Workspace may omit it; if sent, it must match that Workspace.
    ///
    /// Sent in the `anthropic-workspace-id` header.
    #[wire(beside)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl FileUploadParams {
    /// Creates the params from the required `file`.
    #[must_use]
    pub fn new(file: impl Into<crate::Upload>) -> Self {
        Self {
            file: file.into(),
            expires_in_seconds: None,
            betas: None,
            workspace_id: None,
            rest: Rest::NONE,
        }
    }

    /// Seconds from upload until the file expires and its bytes become permanently unavailable. Must
    /// be between 3600 (one hour) and 7776000 (ninety days).
    #[must_use]
    pub fn expires_in_seconds(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.expires_in_seconds = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Optional header to select the Workspace for this request. The value is a Workspace ID (for example, `wrkspc_011CZkZaBF1tNoB5wlCeusgy`).
    ///
    /// See the [`workspace_id`](field@Self::workspace_id) field for details.
    #[must_use]
    pub fn workspace_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.workspace_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }

    /// Builds the `multipart/form-data` body: the fields as text
    /// parts, then each upload as a file part.
    #[inline]
    pub(crate) fn into_form(self) -> crate::multipart::Form {
        let mut form = crate::multipart::Form::new();
        form.fields(crate::wire::view_of(&self));
        form.file("file", self.file);
        form
    }
}

impl From<crate::Upload> for FileUploadParams {
    #[inline]
    fn from(file: crate::Upload) -> Self {
        Self::new(file)
    }
}

impl From<Vec<u8>> for FileUploadParams {
    #[inline]
    fn from(file: Vec<u8>) -> Self {
        Self::new(file)
    }
}

impl From<bytes::Bytes> for FileUploadParams {
    #[inline]
    fn from(file: bytes::Bytes) -> Self {
        Self::new(file)
    }
}

impl From<crate::streaming::ByteStream> for FileUploadParams {
    #[inline]
    fn from(file: crate::streaming::ByteStream) -> Self {
        Self::new(file)
    }
}

impl FileListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.files.list", "/v1/files")
                    .query(&["ids", "limit", "page", "scope_id"])
            },
            http::Method::GET,
            "/v1/files",
        )
        .query("ids", &self.ids)
        .query("limit", &self.limit)
        .query("page", &self.page)
        .query("scope_id", &self.scope_id)
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
    }
}

impl FileDeleteParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/files/{}",
            crate::dispatch::path_segment("file_id", &self.file_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.files.delete", "/v1/files/{file_id}")
                    .path_ids(&["anthropic.file.id"])
            },
            http::Method::DELETE,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl FileDownloadParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/files/{}/content",
            crate::dispatch::path_segment("file_id", &self.file_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.files.download",
                    "/v1/files/{file_id}/content",
                )
                .path_ids(&["anthropic.file.id"])
            },
            http::Method::GET,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl FileRetrieveMetadataParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/files/{}",
            crate::dispatch::path_segment("file_id", &self.file_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.files.retrieve_metadata",
                    "/v1/files/{file_id}",
                )
                .path_ids(&["anthropic.file.id"])
            },
            http::Method::GET,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")]))
    }
}

impl FileUploadParams {
    #[inline]
    pub(crate) fn into_request(self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new("anthropic.files.upload", "/v1/files")
                    .created_id("anthropic.file.id", "id")
            },
            http::Method::POST,
            "/v1/files",
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-workspace-id", &self.workspace_id)
        .qualifiers(&[("beta", "true")])
        .form(self.into_form())
    }
}
