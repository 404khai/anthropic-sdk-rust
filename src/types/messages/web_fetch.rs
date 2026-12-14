// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`WebFetchToolResultBlockContent::Result`] variant.
///
/// On the wire: a JSON object with `"type": "web_fetch_result"`.
///
/// [`WebFetchToolResultBlockContent::Result`]: variant@crate::types::messages::WebFetchToolResultBlockContent::Result
#[derive(Clone, Object)]
#[wire(reply, tag = "web_fetch_result")]
#[non_exhaustive]
pub struct WebFetchBlock {
    /// The `content` field.
    #[wire(lazy)]
    pub content: DocumentBlock,
    /// ISO 8601 timestamp when the content was retrieved
    #[wire(required)]
    pub retrieved_at: Option<String>,
    /// Fetched content URL
    pub url: String,
    pub(crate) rest: Rest,
}

/// Carried by the [`WebFetchToolResultBlockParamContent::Result`] variant.
///
/// On the wire: a JSON object with `"type": "web_fetch_result"`.
///
/// [`WebFetchToolResultBlockParamContent::Result`]: variant@crate::types::messages::WebFetchToolResultBlockParamContent::Result
#[derive(Clone, Object)]
#[wire(request, tag = "web_fetch_result")]
#[non_exhaustive]
pub struct WebFetchBlockParam {
    /// The `content` field.
    pub content: DocumentBlockParam,
    /// Fetched content URL
    pub url: String,
    /// ISO 8601 timestamp when the content was retrieved
    pub retrieved_at: Nullable<String>,
    pub(crate) rest: Rest,
}

impl WebFetchBlockParam {
    /// ISO 8601 timestamp when the content was retrieved
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn retrieved_at(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.retrieved_at = value.into();
        self
    }
}

/// A builder for [`WebFetchBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `url`
#[must_use]
pub struct WebFetchBlockParamBuilder<_S>(WebFetchBlockParam, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum url {}

    impl WebFetchBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](WebFetchBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> WebFetchBlockParamBuilder<(Unset<content>, Unset<url>)> {
            let blank = Self {
                content: Wire::empty(),
                url: Wire::empty(),
                retrieved_at: Wire::empty(),
                rest: Rest::NONE,
            };
            WebFetchBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> WebFetchBlockParamBuilder<(_S1, _S2)> {
    /// Sets [`content`](field@WebFetchBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl Into<DocumentBlockParam>,
    ) -> WebFetchBlockParamBuilder<(Set, _S2)> {
        self.0.content = value.into();
        WebFetchBlockParamBuilder(self.0, PhantomData)
    }

    /// Fetched content URL
    #[inline]
    pub fn url(mut self, value: impl Into<String>) -> WebFetchBlockParamBuilder<(_S1, Set)> {
        self.0.url = value.into();
        WebFetchBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> WebFetchBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> WebFetchBlockParamBuilder<_S> {
    /// ISO 8601 timestamp when the content was retrieved
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn retrieved_at(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.0 = self.0.retrieved_at(value);
        self
    }

    /// Sets a field by its JSON name, as [`WebFetchBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for WebFetchBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for WebFetchBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("WebFetchBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<WebFetchBlock> for WebFetchBlockParam {
    #[inline]
    fn from(value: WebFetchBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content.into(),
            url: value.url,
            retrieved_at: Nullable::some_or_unset(value.retrieved_at),
            rest: value.rest.convert(WebFetchBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`ToolUnion::WebFetch20250910`] and [`MessageCountTokensTool::WebFetch20250910`] variants.
///
/// On the wire: a JSON object with `"type": "web_fetch_20250910"` and `"name": "web_fetch"`.
///
/// [`ToolUnion::WebFetch20250910`]: variant@crate::types::messages::ToolUnion::WebFetch20250910
/// [`MessageCountTokensTool::WebFetch20250910`]: variant@crate::types::messages::MessageCountTokensTool::WebFetch20250910
#[derive(Clone, Default, Object)]
#[wire(request, tag = "web_fetch_20250910", constant("name" = "web_fetch"))]
#[non_exhaustive]
pub struct WebFetchTool20250910 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<AllowedCaller>>,
    /// List of domains to allow fetching from
    pub allowed_domains: Nullable<Vec<String>>,
    /// List of domains to block fetching from
    pub blocked_domains: Nullable<Vec<String>>,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// Citations configuration for fetched documents. Citations are disabled by default.
    pub citations: Nullable<CitationsConfigParam>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// Maximum number of tokens used by including web page text content in the context. The limit is
    /// approximate and does not apply to binary content such as PDFs.
    pub max_content_tokens: Nullable<i64>,
    /// Maximum number of times the tool can be used in the API request.
    pub max_uses: Nullable<i64>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    /// Which sources contribute to the set of URLs the tool may fetch. Omitted means every source.
    pub url_sources: Nullable<WebFetchUrlSources>,
    pub(crate) rest: Rest,
}

impl WebFetchTool20250910 {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(mut self, value: impl crate::IntoOption<Vec<AllowedCaller>>) -> Self {
        self.allowed_callers = value.into_option();
        self
    }

    /// List of domains to allow fetching from
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn allowed_domains(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.allowed_domains = value.into();
        self
    }

    /// List of domains to block fetching from
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn blocked_domains(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.blocked_domains = value.into();
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// Citations configuration for fetched documents. Citations are disabled by default.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn citations(mut self, value: impl crate::IntoNullable<CitationsConfigParam>) -> Self {
        self.citations = value.into();
        self
    }

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// Maximum number of tokens used by including web page text content in the context. The limit is
    /// approximate and does not apply to binary content such as PDFs.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_content_tokens(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_content_tokens = value.into();
        self
    }

    /// Maximum number of times the tool can be used in the API request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_uses(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_uses = value.into();
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Which sources contribute to the set of URLs the tool may fetch. Omitted means every source.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn url_sources(mut self, value: impl crate::IntoNullable<WebFetchUrlSources>) -> Self {
        self.url_sources = value.into();
        self
    }
}

/// Carried by the [`ToolUnion::WebFetch20260209`] and [`MessageCountTokensTool::WebFetch20260209`] variants.
///
/// On the wire: a JSON object with `"type": "web_fetch_20260209"` and `"name": "web_fetch"`.
///
/// [`ToolUnion::WebFetch20260209`]: variant@crate::types::messages::ToolUnion::WebFetch20260209
/// [`MessageCountTokensTool::WebFetch20260209`]: variant@crate::types::messages::MessageCountTokensTool::WebFetch20260209
#[derive(Clone, Default, Object)]
#[wire(request, tag = "web_fetch_20260209", constant("name" = "web_fetch"))]
#[non_exhaustive]
pub struct WebFetchTool20260209 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<AllowedCaller>>,
    /// List of domains to allow fetching from
    pub allowed_domains: Nullable<Vec<String>>,
    /// List of domains to block fetching from
    pub blocked_domains: Nullable<Vec<String>>,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// Citations configuration for fetched documents. Citations are disabled by default.
    pub citations: Nullable<CitationsConfigParam>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// Maximum number of tokens used by including web page text content in the context. The limit is
    /// approximate and does not apply to binary content such as PDFs.
    pub max_content_tokens: Nullable<i64>,
    /// Maximum number of times the tool can be used in the API request.
    pub max_uses: Nullable<i64>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    /// Which sources contribute to the set of URLs the tool may fetch. Omitted means every source.
    pub url_sources: Nullable<WebFetchUrlSources>,
    pub(crate) rest: Rest,
}

impl WebFetchTool20260209 {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(mut self, value: impl crate::IntoOption<Vec<AllowedCaller>>) -> Self {
        self.allowed_callers = value.into_option();
        self
    }

    /// List of domains to allow fetching from
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn allowed_domains(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.allowed_domains = value.into();
        self
    }

    /// List of domains to block fetching from
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn blocked_domains(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.blocked_domains = value.into();
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// Citations configuration for fetched documents. Citations are disabled by default.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn citations(mut self, value: impl crate::IntoNullable<CitationsConfigParam>) -> Self {
        self.citations = value.into();
        self
    }

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// Maximum number of tokens used by including web page text content in the context. The limit is
    /// approximate and does not apply to binary content such as PDFs.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_content_tokens(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_content_tokens = value.into();
        self
    }

    /// Maximum number of times the tool can be used in the API request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_uses(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_uses = value.into();
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Which sources contribute to the set of URLs the tool may fetch. Omitted means every source.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn url_sources(mut self, value: impl crate::IntoNullable<WebFetchUrlSources>) -> Self {
        self.url_sources = value.into();
        self
    }
}

/// Web fetch tool with use_cache parameter for bypassing cached content.
///
/// On the wire: a JSON object with `"type": "web_fetch_20260309"` and `"name": "web_fetch"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "web_fetch_20260309", constant("name" = "web_fetch"))]
#[non_exhaustive]
pub struct WebFetchTool20260309 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<AllowedCaller>>,
    /// List of domains to allow fetching from
    pub allowed_domains: Nullable<Vec<String>>,
    /// List of domains to block fetching from
    pub blocked_domains: Nullable<Vec<String>>,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// Citations configuration for fetched documents. Citations are disabled by default.
    pub citations: Nullable<CitationsConfigParam>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// Maximum number of tokens used by including web page text content in the context. The limit is
    /// approximate and does not apply to binary content such as PDFs.
    pub max_content_tokens: Nullable<i64>,
    /// Maximum number of times the tool can be used in the API request.
    pub max_uses: Nullable<i64>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    /// Which sources contribute to the set of URLs the tool may fetch. Omitted means every source.
    pub url_sources: Nullable<WebFetchUrlSources>,
    /// Whether to use cached content. Set to false to bypass the cache and fetch fresh content. Only
    /// set to false when the user explicitly requests fresh content or when fetching rapidly-changing sources.
    pub use_cache: Option<bool>,
    pub(crate) rest: Rest,
}

impl WebFetchTool20260309 {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(mut self, value: impl crate::IntoOption<Vec<AllowedCaller>>) -> Self {
        self.allowed_callers = value.into_option();
        self
    }

    /// List of domains to allow fetching from
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn allowed_domains(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.allowed_domains = value.into();
        self
    }

    /// List of domains to block fetching from
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn blocked_domains(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.blocked_domains = value.into();
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// Citations configuration for fetched documents. Citations are disabled by default.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn citations(mut self, value: impl crate::IntoNullable<CitationsConfigParam>) -> Self {
        self.citations = value.into();
        self
    }

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// Maximum number of tokens used by including web page text content in the context. The limit is
    /// approximate and does not apply to binary content such as PDFs.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_content_tokens(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_content_tokens = value.into();
        self
    }

    /// Maximum number of times the tool can be used in the API request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_uses(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_uses = value.into();
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Which sources contribute to the set of URLs the tool may fetch. Omitted means every source.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn url_sources(mut self, value: impl crate::IntoNullable<WebFetchUrlSources>) -> Self {
        self.url_sources = value.into();
        self
    }

    /// Whether to use cached content. Set to false to bypass the cache and fetch fresh content. Only
    /// set to false when the user explicitly requests fresh content or when fetching rapidly-changing sources.
    #[must_use]
    pub fn use_cache(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.use_cache = value.into_option();
        self
    }
}

/// Carried by the [`ToolUnion::WebFetch20260318`] and [`MessageCountTokensTool::WebFetch20260318`] variants.
///
/// On the wire: a JSON object with `"type": "web_fetch_20260318"` and `"name": "web_fetch"`.
///
/// [`ToolUnion::WebFetch20260318`]: variant@crate::types::messages::ToolUnion::WebFetch20260318
/// [`MessageCountTokensTool::WebFetch20260318`]: variant@crate::types::messages::MessageCountTokensTool::WebFetch20260318
#[derive(Clone, Default, Object)]
#[wire(request, tag = "web_fetch_20260318", constant("name" = "web_fetch"))]
#[non_exhaustive]
pub struct WebFetchTool20260318 {
    /// The `allowed_callers` field.
    pub allowed_callers: Option<Vec<AllowedCaller>>,
    /// List of domains to allow fetching from
    pub allowed_domains: Nullable<Vec<String>>,
    /// List of domains to block fetching from
    pub blocked_domains: Nullable<Vec<String>>,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// Citations configuration for fetched documents. Citations are disabled by default.
    pub citations: Nullable<CitationsConfigParam>,
    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    pub defer_loading: Option<bool>,
    /// Maximum number of tokens used by including web page text content in the context. The limit is
    /// approximate and does not apply to binary content such as PDFs.
    pub max_content_tokens: Nullable<i64>,
    /// Maximum number of times the tool can be used in the API request.
    pub max_uses: Nullable<i64>,
    /// How this tool's result blocks appear in the API response when the result was consumed by a completed
    /// code_execution call in the same turn. 'full' returns the complete content (default). 'excluded'
    /// drops the nested server_tool_use and result block pair entirely. Results from direct calls, or
    /// from code_execution calls that paused before completing, are always returned in full so they can
    /// be sent back on the next turn.
    pub response_inclusion: Option<WebFetchTool20260318ResponseInclusion>,
    /// When true, guarantees schema validation on tool names and inputs
    pub strict: Option<bool>,
    /// Which sources contribute to the set of URLs the tool may fetch. Omitted means every source.
    pub url_sources: Nullable<WebFetchUrlSources>,
    /// Whether to use cached content. Set to false to bypass the cache and fetch fresh content. Only
    /// set to false when the user explicitly requests fresh content or when fetching rapidly-changing sources.
    pub use_cache: Option<bool>,
    pub(crate) rest: Rest,
}

impl WebFetchTool20260318 {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`allowed_callers`](field@Self::allowed_callers).
    #[must_use]
    pub fn allowed_callers(mut self, value: impl crate::IntoOption<Vec<AllowedCaller>>) -> Self {
        self.allowed_callers = value.into_option();
        self
    }

    /// List of domains to allow fetching from
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn allowed_domains(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.allowed_domains = value.into();
        self
    }

    /// List of domains to block fetching from
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn blocked_domains(mut self, value: impl crate::IntoNullable<Vec<String>>) -> Self {
        self.blocked_domains = value.into();
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// Citations configuration for fetched documents. Citations are disabled by default.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn citations(mut self, value: impl crate::IntoNullable<CitationsConfigParam>) -> Self {
        self.citations = value.into();
        self
    }

    /// If true, tool will not be included in initial system prompt. Only loaded when returned via tool_reference
    /// from tool search.
    #[must_use]
    pub fn defer_loading(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.defer_loading = value.into_option();
        self
    }

    /// Maximum number of tokens used by including web page text content in the context. The limit is
    /// approximate and does not apply to binary content such as PDFs.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_content_tokens(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_content_tokens = value.into();
        self
    }

    /// Maximum number of times the tool can be used in the API request.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_uses(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_uses = value.into();
        self
    }

    /// How this tool's result blocks appear in the API response when the result was consumed by a completed
    /// code_execution call in the same turn. 'full' returns the complete content (default). 'excluded'
    /// drops the nested server_tool_use and result block pair entirely. Results from direct calls, or
    /// from code_execution calls that paused before completing, are always returned in full so they can
    /// be sent back on the next turn.
    #[must_use]
    pub fn response_inclusion(
        mut self,
        value: impl crate::IntoOption<WebFetchTool20260318ResponseInclusion>,
    ) -> Self {
        self.response_inclusion = value.into_option();
        self
    }

    /// When true, guarantees schema validation on tool names and inputs
    #[must_use]
    pub fn strict(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.strict = value.into_option();
        self
    }

    /// Which sources contribute to the set of URLs the tool may fetch. Omitted means every source.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn url_sources(mut self, value: impl crate::IntoNullable<WebFetchUrlSources>) -> Self {
        self.url_sources = value.into();
        self
    }

    /// Whether to use cached content. Set to false to bypass the cache and fetch fresh content. Only
    /// set to false when the user explicitly requests fresh content or when fetching rapidly-changing sources.
    #[must_use]
    pub fn use_cache(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.use_cache = value.into_option();
        self
    }
}

/// How this tool's result blocks appear in the API response when the result was consumed by a completed
/// code_execution call in the same turn. 'full' returns the complete content (default). 'excluded' drops
/// the nested server_tool_use and result block pair entirely. Results from direct calls, or from code_execution
/// calls that paused before completing, are always returned in full so they can be sent back on the next turn.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum WebFetchTool20260318ResponseInclusion {
    /// Wire value: `full`.
    Full,
    /// Wire value: `excluded`.
    Excluded,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl WebFetchTool20260318ResponseInclusion {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Full => "full",
            Self::Excluded => "excluded",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["full", "excluded"]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "full" => Some(Self::Full),
            "excluded" => Some(Self::Excluded),
            _ => None,
        }
    }
}

impl TryFrom<&str> for WebFetchTool20260318ResponseInclusion {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for WebFetchTool20260318ResponseInclusion {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for WebFetchTool20260318ResponseInclusion {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for WebFetchTool20260318ResponseInclusion {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for WebFetchTool20260318ResponseInclusion {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for WebFetchTool20260318ResponseInclusion {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(WebFetchTool20260318ResponseInclusion);

/// Carried by the [`ContentBlock::WebFetchToolResult`] and [`ContentBlockStartEventContentBlock::WebFetchToolResult`] variants.
///
/// On the wire: a JSON object with `"type": "web_fetch_tool_result"`.
///
/// [`ContentBlock::WebFetchToolResult`]: variant@crate::types::messages::ContentBlock::WebFetchToolResult
/// [`ContentBlockStartEventContentBlock::WebFetchToolResult`]: variant@crate::types::messages::ContentBlockStartEventContentBlock::WebFetchToolResult
#[derive(Clone, Object)]
#[wire(reply, tag = "web_fetch_tool_result")]
#[non_exhaustive]
pub struct WebFetchToolResultBlock {
    /// The `caller` field.
    #[wire(default = "{\"type\":\"direct\"}", lazy)]
    pub caller: WebFetchToolResultBlockCaller,
    /// The `content` field.
    #[wire(lazy)]
    pub content: WebFetchToolResultBlockContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    pub(crate) rest: Rest,
}

/// The type of the [`WebFetchToolResultBlock::caller`] field.
///
/// [`WebFetchToolResultBlock::caller`]: field@crate::types::messages::WebFetchToolResultBlock::caller
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum WebFetchToolResultBlockCaller {
    /// Tool invocation directly from the model.
    ///
    /// `"type": "direct"`
    #[wire("direct")]
    Direct(DirectCaller),
    /// Tool invocation generated by a server-side tool.
    ///
    /// `"type": "code_execution_20250825"`
    #[wire("code_execution_20250825", getter_name = "as_code_execution_20250825")]
    CodeExecution20250825(ServerToolCaller),
    /// `"type": "code_execution_20260120"`
    #[wire("code_execution_20260120", getter_name = "as_code_execution_20260120")]
    CodeExecution20260120(ServerToolCaller20260120),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl WebFetchToolResultBlockCaller {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Direct(_) => "direct",
            Self::CodeExecution20250825(_) => "code_execution_20250825",
            Self::CodeExecution20260120(_) => "code_execution_20260120",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `tool_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn tool_id(&self) -> Option<&str> {
        match self {
            Self::CodeExecution20250825(value) => Some(value.tool_id.as_str()),
            Self::CodeExecution20260120(value) => Some(value.tool_id.as_str()),
            Self::Unknown(value) => value.as_json()["tool_id"].as_str(),
            _ => None,
        }
    }
}

impl From<DirectCaller> for WebFetchToolResultBlockCaller {
    #[inline]
    fn from(value: DirectCaller) -> Self {
        Self::Direct(value)
    }
}

impl From<ServerToolCaller> for WebFetchToolResultBlockCaller {
    #[inline]
    fn from(value: ServerToolCaller) -> Self {
        Self::CodeExecution20250825(value)
    }
}

impl From<ServerToolCaller20260120> for WebFetchToolResultBlockCaller {
    #[inline]
    fn from(value: ServerToolCaller20260120) -> Self {
        Self::CodeExecution20260120(value)
    }
}

/// The type of the [`WebFetchToolResultBlock::content`] field.
///
/// [`WebFetchToolResultBlock::content`]: field@crate::types::messages::WebFetchToolResultBlock::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply)]
#[non_exhaustive]
pub enum WebFetchToolResultBlockContent {
    /// A JSON object with `"type": "web_fetch_tool_result_error"`.
    Error(WebFetchToolResultErrorBlock),
    /// A JSON object with `"type": "web_fetch_result"`.
    Result(WebFetchBlock),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl WebFetchToolResultBlockContent {
    /// Returns the `type` of the variant, or `""` if it has none (for example, if the value is not
    /// a JSON object). For `Unknown`, returns the `type` field of the JSON.
    #[must_use]
    #[inline]
    pub fn kind(&self) -> &str {
        match self {
            Self::Error(_) => "web_fetch_tool_result_error",
            Self::Result(_) => "web_fetch_result",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<WebFetchToolResultErrorBlock> for WebFetchToolResultBlockContent {
    #[inline]
    fn from(value: WebFetchToolResultErrorBlock) -> Self {
        Self::Error(value)
    }
}

impl From<WebFetchBlock> for WebFetchToolResultBlockContent {
    #[inline]
    fn from(value: WebFetchBlock) -> Self {
        Self::Result(value)
    }
}

/// Carried by the [`ContentBlockParam::WebFetchToolResult`] variant.
///
/// On the wire: a JSON object with `"type": "web_fetch_tool_result"`.
///
/// [`ContentBlockParam::WebFetchToolResult`]: variant@crate::types::messages::ContentBlockParam::WebFetchToolResult
#[derive(Clone, Object)]
#[wire(request, tag = "web_fetch_tool_result")]
#[non_exhaustive]
pub struct WebFetchToolResultBlockParam {
    /// The `content` field.
    pub content: WebFetchToolResultBlockParamContent,
    /// The `tool_use_id` field.
    pub tool_use_id: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// The `caller` field.
    pub caller: Option<WebFetchToolResultBlockParamCaller>,
    pub(crate) rest: Rest,
}

impl WebFetchToolResultBlockParam {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// Sets [`caller`](field@Self::caller).
    #[must_use]
    pub fn caller(
        mut self,
        value: impl crate::IntoOption<WebFetchToolResultBlockParamCaller>,
    ) -> Self {
        self.caller = value.into_option();
        self
    }
}

/// A builder for [`WebFetchToolResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `tool_use_id`
#[must_use]
pub struct WebFetchToolResultBlockParamBuilder<_S>(
    WebFetchToolResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum tool_use_id {}

    impl WebFetchToolResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](WebFetchToolResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> WebFetchToolResultBlockParamBuilder<(Unset<content>, Unset<tool_use_id>)>
        {
            let blank = Self {
                content: Wire::empty(),
                tool_use_id: Wire::empty(),
                cache_control: Wire::empty(),
                caller: Wire::empty(),
                rest: Rest::NONE,
            };
            WebFetchToolResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> WebFetchToolResultBlockParamBuilder<(_S1, _S2)> {
    /// Sets [`content`](field@WebFetchToolResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl Into<WebFetchToolResultBlockParamContent>,
    ) -> WebFetchToolResultBlockParamBuilder<(Set, _S2)> {
        self.0.content = value.into();
        WebFetchToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`tool_use_id`](field@WebFetchToolResultBlockParam::tool_use_id).
    #[inline]
    pub fn tool_use_id(
        mut self,
        value: impl Into<String>,
    ) -> WebFetchToolResultBlockParamBuilder<(_S1, Set)> {
        self.0.tool_use_id = value.into();
        WebFetchToolResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> WebFetchToolResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> WebFetchToolResultBlockParamBuilder<_S> {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// Sets [`caller`](field@WebFetchToolResultBlockParam::caller).
    #[inline]
    pub fn caller(
        mut self,
        value: impl crate::IntoOption<WebFetchToolResultBlockParamCaller>,
    ) -> Self {
        self.0 = self.0.caller(value);
        self
    }

    /// Sets a field by its JSON name, as [`WebFetchToolResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for WebFetchToolResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for WebFetchToolResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("WebFetchToolResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<WebFetchToolResultBlock> for WebFetchToolResultBlockParam {
    #[inline]
    fn from(value: WebFetchToolResultBlock) -> Self {
        let has_caller = crate::wire::is_present(&value, "caller");
        crate::wire::promote_unknown_fields(Self {
            content: value.content.into(),
            tool_use_id: value.tool_use_id,
            cache_control: Nullable::Unset,
            caller: has_caller.then(|| value.caller.into()),
            rest: value
                .rest
                .convert(WebFetchToolResultBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`WebFetchToolResultBlockParam::content`] field.
///
/// [`WebFetchToolResultBlockParam::content`]: field@crate::types::messages::WebFetchToolResultBlockParam::content
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum WebFetchToolResultBlockParamContent {
    /// A JSON object with `"type": "web_fetch_tool_result_error"`.
    Error(WebFetchToolResultErrorBlockParam),
    /// A JSON object with `"type": "web_fetch_result"`.
    Result(WebFetchBlockParam),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl WebFetchToolResultBlockParamContent {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant, or `""` if it has none (for example, if the value is not
    /// a JSON object). For `Unknown`, returns the `type` field of the JSON.
    #[must_use]
    #[inline]
    pub fn kind(&self) -> &str {
        match self {
            Self::Error(_) => "web_fetch_tool_result_error",
            Self::Result(_) => "web_fetch_result",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<WebFetchToolResultErrorBlockParam> for WebFetchToolResultBlockParamContent {
    #[inline]
    fn from(value: WebFetchToolResultErrorBlockParam) -> Self {
        Self::Error(value)
    }
}

impl From<WebFetchBlockParam> for WebFetchToolResultBlockParamContent {
    #[inline]
    fn from(value: WebFetchBlockParam) -> Self {
        Self::Result(value)
    }
}

impl TryFrom<serde_json::Value> for WebFetchToolResultBlockParamContent {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<WebFetchToolResultBlockContent> for WebFetchToolResultBlockParamContent {
    #[inline]
    fn from(value: WebFetchToolResultBlockContent) -> Self {
        match value {
            WebFetchToolResultBlockContent::Error(value) => Self::Error(value.into()),
            WebFetchToolResultBlockContent::Result(value) => Self::Result(value.into()),
            WebFetchToolResultBlockContent::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

/// The type of the [`WebFetchToolResultBlockParam::caller`] field.
///
/// [`WebFetchToolResultBlockParam::caller`]: field@crate::types::messages::WebFetchToolResultBlockParam::caller
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum WebFetchToolResultBlockParamCaller {
    /// Tool invocation directly from the model.
    ///
    /// `"type": "direct"`
    #[wire("direct")]
    Direct(DirectCaller),
    /// Tool invocation generated by a server-side tool.
    ///
    /// `"type": "code_execution_20250825"`
    #[wire("code_execution_20250825")]
    CodeExecution20250825(ServerToolCaller),
    /// `"type": "code_execution_20260120"`
    #[wire("code_execution_20260120")]
    CodeExecution20260120(ServerToolCaller20260120),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl WebFetchToolResultBlockParamCaller {
    /// Creates a value whose `type` field is `direct`.
    ///
    /// Tool invocation directly from the model.
    #[must_use]
    #[inline]
    pub fn direct() -> Self {
        Self::Direct(DirectCaller::new())
    }

    /// Creates a value whose `type` field is `code_execution_20250825`.
    ///
    /// Tool invocation generated by a server-side tool.
    #[must_use]
    pub fn code_execution_20250825(tool_id: impl Into<String>) -> Self {
        Self::CodeExecution20250825(ServerToolCaller::new(tool_id))
    }

    /// Creates a value whose `type` field is `code_execution_20260120`.
    #[must_use]
    pub fn code_execution_20260120(tool_id: impl Into<String>) -> Self {
        Self::CodeExecution20260120(ServerToolCaller20260120::new(tool_id))
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Direct(_) => "direct",
            Self::CodeExecution20250825(_) => "code_execution_20250825",
            Self::CodeExecution20260120(_) => "code_execution_20260120",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `tool_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn tool_id(&self) -> Option<&str> {
        match self {
            Self::CodeExecution20250825(value) => Some(value.tool_id.as_str()),
            Self::CodeExecution20260120(value) => Some(value.tool_id.as_str()),
            Self::Unknown(value) => value.as_json()["tool_id"].as_str(),
            _ => None,
        }
    }
}

impl From<DirectCaller> for WebFetchToolResultBlockParamCaller {
    #[inline]
    fn from(value: DirectCaller) -> Self {
        Self::Direct(value)
    }
}

impl From<ServerToolCaller> for WebFetchToolResultBlockParamCaller {
    #[inline]
    fn from(value: ServerToolCaller) -> Self {
        Self::CodeExecution20250825(value)
    }
}

impl From<ServerToolCaller20260120> for WebFetchToolResultBlockParamCaller {
    #[inline]
    fn from(value: ServerToolCaller20260120) -> Self {
        Self::CodeExecution20260120(value)
    }
}

impl TryFrom<serde_json::Value> for WebFetchToolResultBlockParamCaller {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

/// Converts into the matching variant. If there is none, the value becomes `Unknown`, which serializes
/// to the same JSON as the original.
impl From<WebFetchToolResultBlockCaller> for WebFetchToolResultBlockParamCaller {
    #[inline]
    fn from(value: WebFetchToolResultBlockCaller) -> Self {
        match value {
            WebFetchToolResultBlockCaller::Direct(value) => Self::Direct(value),
            WebFetchToolResultBlockCaller::CodeExecution20250825(value) => {
                Self::CodeExecution20250825(value)
            }
            WebFetchToolResultBlockCaller::CodeExecution20260120(value) => {
                Self::CodeExecution20260120(value)
            }
            WebFetchToolResultBlockCaller::Unknown(value) => {
                crate::wire::from_value(value.as_json().clone())
            }
        }
    }
}

crate::optional::values!(WebFetchToolResultBlockParamCaller);

/// Carried by the [`WebFetchToolResultBlockContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "web_fetch_tool_result_error"`.
///
/// [`WebFetchToolResultBlockContent::Error`]: variant@crate::types::messages::WebFetchToolResultBlockContent::Error
#[derive(Clone, Object)]
#[wire(reply, tag = "web_fetch_tool_result_error")]
#[non_exhaustive]
pub struct WebFetchToolResultErrorBlock {
    /// The `error_code` field.
    pub error_code: WebFetchToolResultErrorCode,
    pub(crate) rest: Rest,
}

/// Carried by the [`WebFetchToolResultBlockParamContent::Error`] variant.
///
/// On the wire: a JSON object with `"type": "web_fetch_tool_result_error"`.
///
/// [`WebFetchToolResultBlockParamContent::Error`]: variant@crate::types::messages::WebFetchToolResultBlockParamContent::Error
#[derive(Clone, Object)]
#[wire(request, tag = "web_fetch_tool_result_error")]
#[non_exhaustive]
pub struct WebFetchToolResultErrorBlockParam {
    /// The `error_code` field.
    pub error_code: WebFetchToolResultErrorCode,
    pub(crate) rest: Rest,
}

impl WebFetchToolResultErrorBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(error_code: impl Into<WebFetchToolResultErrorCode>) -> Self {
        Self {
            error_code: error_code.into(),
            rest: Rest::NONE,
        }
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<WebFetchToolResultErrorBlock> for WebFetchToolResultErrorBlockParam {
    #[inline]
    fn from(value: WebFetchToolResultErrorBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            error_code: value.error_code,
            rest: value
                .rest
                .convert(WebFetchToolResultErrorBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`WebFetchToolResultErrorBlock::error_code`] and [`WebFetchToolResultErrorBlockParam::error_code`] fields.
///
/// [`WebFetchToolResultErrorBlockParam::error_code`]: field@crate::types::messages::WebFetchToolResultErrorBlockParam::error_code
/// [`WebFetchToolResultErrorBlock::error_code`]: field@crate::types::messages::WebFetchToolResultErrorBlock::error_code
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum WebFetchToolResultErrorCode {
    /// Wire value: `invalid_tool_input`.
    InvalidToolInput,
    /// Wire value: `url_too_long`.
    UrlTooLong,
    /// Wire value: `url_not_allowed`.
    UrlNotAllowed,
    /// Wire value: `url_not_in_prior_context`.
    UrlNotInPriorContext,
    /// Wire value: `url_not_accessible`.
    UrlNotAccessible,
    /// Wire value: `unsupported_content_type`.
    UnsupportedContentType,
    /// Wire value: `too_many_requests`.
    TooManyRequests,
    /// Wire value: `max_uses_exceeded`.
    MaxUsesExceeded,
    /// Wire value: `unavailable`.
    Unavailable,
    /// Wire value: `content_too_large`.
    ContentTooLarge,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl WebFetchToolResultErrorCode {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::InvalidToolInput => "invalid_tool_input",
            Self::UrlTooLong => "url_too_long",
            Self::UrlNotAllowed => "url_not_allowed",
            Self::UrlNotInPriorContext => "url_not_in_prior_context",
            Self::UrlNotAccessible => "url_not_accessible",
            Self::UnsupportedContentType => "unsupported_content_type",
            Self::TooManyRequests => "too_many_requests",
            Self::MaxUsesExceeded => "max_uses_exceeded",
            Self::Unavailable => "unavailable",
            Self::ContentTooLarge => "content_too_large",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "invalid_tool_input",
            "url_too_long",
            "url_not_allowed",
            "url_not_in_prior_context",
            "url_not_accessible",
            "unsupported_content_type",
            "too_many_requests",
            "max_uses_exceeded",
            "unavailable",
            "content_too_large",
        ]
    }

    /// Converts any string. One that is not among the [`values`](Self::values), such as a value
    /// that is newer than this version of the SDK, becomes `Unknown` and serializes unchanged.
    #[inline]
    #[must_use]
    pub fn from_raw(text: impl AsRef<str>) -> Self {
        let text = text.as_ref();
        Self::known(text).unwrap_or_else(|| Self::Unknown(UnknownValue::new(text.to_owned())))
    }

    #[inline]
    fn known(text: &str) -> Option<Self> {
        match text {
            "invalid_tool_input" => Some(Self::InvalidToolInput),
            "url_too_long" => Some(Self::UrlTooLong),
            "url_not_allowed" => Some(Self::UrlNotAllowed),
            "url_not_in_prior_context" => Some(Self::UrlNotInPriorContext),
            "url_not_accessible" => Some(Self::UrlNotAccessible),
            "unsupported_content_type" => Some(Self::UnsupportedContentType),
            "too_many_requests" => Some(Self::TooManyRequests),
            "max_uses_exceeded" => Some(Self::MaxUsesExceeded),
            "unavailable" => Some(Self::Unavailable),
            "content_too_large" => Some(Self::ContentTooLarge),
            _ => None,
        }
    }
}

impl TryFrom<&str> for WebFetchToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for WebFetchToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for WebFetchToolResultErrorCode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for WebFetchToolResultErrorCode {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for WebFetchToolResultErrorCode {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for WebFetchToolResultErrorCode {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The `url_sources` variant under which a source contributes in full: every result of the tool filter's
/// source, or all user input.
///
/// On the wire: a JSON object with `"type": "all"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "all")]
#[non_exhaustive]
pub struct WebFetchUrlSourceAll {
    pub(crate) rest: Rest,
}

impl WebFetchUrlSourceAll {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The tool filter variant under which every result but the named tools' contributes.
///
/// On the wire: a JSON object with `"type": "except"`.
#[derive(Clone, Object)]
#[wire(request, tag = "except")]
#[non_exhaustive]
pub struct WebFetchUrlSourceExcept {
    /// The `tools` field.
    pub tools: Vec<WebFetchUrlSourceToolReference>,
    pub(crate) rest: Rest,
}

impl WebFetchUrlSourceExcept {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tools: impl IntoIterator<Item = WebFetchUrlSourceToolReference>) -> Self {
        Self {
            tools: tools.into_iter().collect(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`tools`](field@Self::tools).
    #[must_use]
    pub fn add_tool(mut self, value: impl Into<WebFetchUrlSourceToolReference>) -> Self {
        self.tools.push(value.into());
        self
    }
}

/// The `url_sources` variant under which a source contributes nothing: no result of the tool filter's
/// source, or no user input.
///
/// On the wire: a JSON object with `"type": "none"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "none")]
#[non_exhaustive]
pub struct WebFetchUrlSourceNone {
    pub(crate) rest: Rest,
}

impl WebFetchUrlSourceNone {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The tool filter variant under which only the named tools' results contribute.
///
/// On the wire: a JSON object with `"type": "only"`.
#[derive(Clone, Object)]
#[wire(request, tag = "only")]
#[non_exhaustive]
pub struct WebFetchUrlSourceOnly {
    /// The `tools` field.
    pub tools: Vec<WebFetchUrlSourceToolReference>,
    pub(crate) rest: Rest,
}

impl WebFetchUrlSourceOnly {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tools: impl IntoIterator<Item = WebFetchUrlSourceToolReference>) -> Self {
        Self {
            tools: tools.into_iter().collect(),
            rest: Rest::NONE,
        }
    }

    /// Appends to [`tools`](field@Self::tools).
    #[must_use]
    pub fn add_tool(mut self, value: impl Into<WebFetchUrlSourceToolReference>) -> Self {
        self.tools.push(value.into());
        self
    }
}

/// One entry of a tool filter's `tools`: it must name a tool declared in this request's `tools[]`.
///
/// On the wire: a JSON object with `"type": "tool_reference"`.
#[derive(Clone, Object)]
#[wire(request, tag = "tool_reference")]
#[non_exhaustive]
pub struct WebFetchUrlSourceToolReference {
    /// The `name` field.
    pub name: String,
    pub(crate) rest: Rest,
}

impl WebFetchUrlSourceToolReference {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            rest: Rest::NONE,
        }
    }
}

/// Which sources contribute to the set of URLs web fetch may fetch.
///
/// Each key is a tagged variant: `user_input` is `all` or `none`; the two tool filters are `all`, `none`,
/// `only` (only the named tools' results) or `except` (every result but the named tools'). A named tool
/// must be declared in this request's `tools[]`.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct WebFetchUrlSources {
    /// Which client tools' results contribute fetchable URLs: "all", "none", or an only or except list
    /// of client tool names from tools\[\].
    pub client_tool_results: Option<WebFetchUrlSourcesClientToolResults>,
    /// Which server tools' results contribute fetchable URLs: "all", "none", or an only or except list
    /// of server tool names from tools\[\]; only web_search and web_fetch results ever contribute.
    pub server_tool_results: Option<WebFetchUrlSourcesServerToolResults>,
    /// Whether URLs in user messages are fetchable: "all" or "none".
    pub user_input: Option<WebFetchUrlSourcesUserInput>,
    pub(crate) rest: Rest,
}

impl WebFetchUrlSources {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Which client tools' results contribute fetchable URLs: "all", "none", or an only or except list
    /// of client tool names from tools\[\].
    #[must_use]
    pub fn client_tool_results(
        mut self,
        value: impl crate::IntoOption<WebFetchUrlSourcesClientToolResults>,
    ) -> Self {
        self.client_tool_results = value.into_option();
        self
    }

    /// Which server tools' results contribute fetchable URLs: "all", "none", or an only or except list
    /// of server tool names from tools\[\]; only web_search and web_fetch results ever contribute.
    #[must_use]
    pub fn server_tool_results(
        mut self,
        value: impl crate::IntoOption<WebFetchUrlSourcesServerToolResults>,
    ) -> Self {
        self.server_tool_results = value.into_option();
        self
    }

    /// Whether URLs in user messages are fetchable: "all" or "none".
    #[must_use]
    pub fn user_input(
        mut self,
        value: impl crate::IntoOption<WebFetchUrlSourcesUserInput>,
    ) -> Self {
        self.user_input = value.into_option();
        self
    }
}

impl<T: Into<WebFetchUrlSources>> From<T> for Nullable<WebFetchUrlSources> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Which client tools' results contribute fetchable URLs: "all", "none", or an only or except list of
/// client tool names from tools\[\].
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum WebFetchUrlSourcesClientToolResults {
    /// The `url_sources` variant under which a source contributes in full: every result of the tool filter's
    /// source, or all user input.
    ///
    /// `"type": "all"`
    #[wire("all")]
    All(WebFetchUrlSourceAll),
    /// The `url_sources` variant under which a source contributes nothing: no result of the tool filter's
    /// source, or no user input.
    ///
    /// `"type": "none"`
    #[wire("none")]
    None(WebFetchUrlSourceNone),
    /// The tool filter variant under which only the named tools' results contribute.
    ///
    /// `"type": "only"`
    #[wire("only")]
    Only(WebFetchUrlSourceOnly),
    /// The tool filter variant under which every result but the named tools' contributes.
    ///
    /// `"type": "except"`
    #[wire("except")]
    Except(WebFetchUrlSourceExcept),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl WebFetchUrlSourcesClientToolResults {
    /// Creates a value whose `type` field is `all`.
    ///
    /// The `url_sources` variant under which a source contributes in full: every result of the tool filter's
    /// source, or all user input.
    #[must_use]
    #[inline]
    pub fn all() -> Self {
        Self::All(WebFetchUrlSourceAll::new())
    }

    /// Creates a value whose `type` field is `none`.
    ///
    /// The `url_sources` variant under which a source contributes nothing: no result of the tool filter's
    /// source, or no user input.
    #[must_use]
    #[inline]
    pub fn none() -> Self {
        Self::None(WebFetchUrlSourceNone::new())
    }

    /// Creates a value whose `type` field is `only`.
    ///
    /// The tool filter variant under which only the named tools' results contribute.
    #[must_use]
    pub fn only(tools: impl IntoIterator<Item = WebFetchUrlSourceToolReference>) -> Self {
        Self::Only(WebFetchUrlSourceOnly::new(tools))
    }

    /// Creates a value whose `type` field is `except`.
    ///
    /// The tool filter variant under which every result but the named tools' contributes.
    #[must_use]
    pub fn except(tools: impl IntoIterator<Item = WebFetchUrlSourceToolReference>) -> Self {
        Self::Except(WebFetchUrlSourceExcept::new(tools))
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::All(_) => "all",
            Self::None(_) => "none",
            Self::Only(_) => "only",
            Self::Except(_) => "except",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `tools` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    #[must_use]
    #[inline]
    pub fn tools(&self) -> Option<Cow<'_, [WebFetchUrlSourceToolReference]>> {
        match self {
            Self::Only(value) => Some(Cow::Borrowed(&value.tools)),
            Self::Except(value) => Some(Cow::Borrowed(&value.tools)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["tools"]).map(Cow::Owned)
            }
            _ => None,
        }
    }
}

impl From<WebFetchUrlSourceAll> for WebFetchUrlSourcesClientToolResults {
    #[inline]
    fn from(value: WebFetchUrlSourceAll) -> Self {
        Self::All(value)
    }
}

impl From<WebFetchUrlSourceNone> for WebFetchUrlSourcesClientToolResults {
    #[inline]
    fn from(value: WebFetchUrlSourceNone) -> Self {
        Self::None(value)
    }
}

impl From<WebFetchUrlSourceOnly> for WebFetchUrlSourcesClientToolResults {
    #[inline]
    fn from(value: WebFetchUrlSourceOnly) -> Self {
        Self::Only(value)
    }
}

impl From<WebFetchUrlSourceExcept> for WebFetchUrlSourcesClientToolResults {
    #[inline]
    fn from(value: WebFetchUrlSourceExcept) -> Self {
        Self::Except(value)
    }
}

impl TryFrom<serde_json::Value> for WebFetchUrlSourcesClientToolResults {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

crate::optional::values!(WebFetchUrlSourcesClientToolResults);

/// Which server tools' results contribute fetchable URLs: "all", "none", or an only or except list of
/// server tool names from tools\[\]; only web_search and web_fetch results ever contribute.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum WebFetchUrlSourcesServerToolResults {
    /// The `url_sources` variant under which a source contributes in full: every result of the tool filter's
    /// source, or all user input.
    ///
    /// `"type": "all"`
    #[wire("all")]
    All(WebFetchUrlSourceAll),
    /// The `url_sources` variant under which a source contributes nothing: no result of the tool filter's
    /// source, or no user input.
    ///
    /// `"type": "none"`
    #[wire("none")]
    None(WebFetchUrlSourceNone),
    /// The tool filter variant under which only the named tools' results contribute.
    ///
    /// `"type": "only"`
    #[wire("only")]
    Only(WebFetchUrlSourceOnly),
    /// The tool filter variant under which every result but the named tools' contributes.
    ///
    /// `"type": "except"`
    #[wire("except")]
    Except(WebFetchUrlSourceExcept),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl WebFetchUrlSourcesServerToolResults {
    /// Creates a value whose `type` field is `all`.
    ///
    /// The `url_sources` variant under which a source contributes in full: every result of the tool filter's
    /// source, or all user input.
    #[must_use]
    #[inline]
    pub fn all() -> Self {
        Self::All(WebFetchUrlSourceAll::new())
    }

    /// Creates a value whose `type` field is `none`.
    ///
    /// The `url_sources` variant under which a source contributes nothing: no result of the tool filter's
    /// source, or no user input.
    #[must_use]
    #[inline]
    pub fn none() -> Self {
        Self::None(WebFetchUrlSourceNone::new())
    }

    /// Creates a value whose `type` field is `only`.
    ///
    /// The tool filter variant under which only the named tools' results contribute.
    #[must_use]
    pub fn only(tools: impl IntoIterator<Item = WebFetchUrlSourceToolReference>) -> Self {
        Self::Only(WebFetchUrlSourceOnly::new(tools))
    }

    /// Creates a value whose `type` field is `except`.
    ///
    /// The tool filter variant under which every result but the named tools' contributes.
    #[must_use]
    pub fn except(tools: impl IntoIterator<Item = WebFetchUrlSourceToolReference>) -> Self {
        Self::Except(WebFetchUrlSourceExcept::new(tools))
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::All(_) => "all",
            Self::None(_) => "none",
            Self::Only(_) => "only",
            Self::Except(_) => "except",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `tools` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    #[must_use]
    #[inline]
    pub fn tools(&self) -> Option<Cow<'_, [WebFetchUrlSourceToolReference]>> {
        match self {
            Self::Only(value) => Some(Cow::Borrowed(&value.tools)),
            Self::Except(value) => Some(Cow::Borrowed(&value.tools)),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["tools"]).map(Cow::Owned)
            }
            _ => None,
        }
    }
}

impl From<WebFetchUrlSourceAll> for WebFetchUrlSourcesServerToolResults {
    #[inline]
    fn from(value: WebFetchUrlSourceAll) -> Self {
        Self::All(value)
    }
}

impl From<WebFetchUrlSourceNone> for WebFetchUrlSourcesServerToolResults {
    #[inline]
    fn from(value: WebFetchUrlSourceNone) -> Self {
        Self::None(value)
    }
}

impl From<WebFetchUrlSourceOnly> for WebFetchUrlSourcesServerToolResults {
    #[inline]
    fn from(value: WebFetchUrlSourceOnly) -> Self {
        Self::Only(value)
    }
}

impl From<WebFetchUrlSourceExcept> for WebFetchUrlSourcesServerToolResults {
    #[inline]
    fn from(value: WebFetchUrlSourceExcept) -> Self {
        Self::Except(value)
    }
}

impl TryFrom<serde_json::Value> for WebFetchUrlSourcesServerToolResults {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

crate::optional::values!(WebFetchUrlSourcesServerToolResults);

/// Whether URLs in user messages are fetchable: "all" or "none".
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum WebFetchUrlSourcesUserInput {
    /// The `url_sources` variant under which a source contributes in full: every result of the tool filter's
    /// source, or all user input.
    ///
    /// `"type": "all"`
    #[wire("all")]
    All(WebFetchUrlSourceAll),
    /// The `url_sources` variant under which a source contributes nothing: no result of the tool filter's
    /// source, or no user input.
    ///
    /// `"type": "none"`
    #[wire("none")]
    None(WebFetchUrlSourceNone),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl WebFetchUrlSourcesUserInput {
    /// Creates a value whose `type` field is `all`.
    ///
    /// The `url_sources` variant under which a source contributes in full: every result of the tool filter's
    /// source, or all user input.
    #[must_use]
    #[inline]
    pub fn all() -> Self {
        Self::All(WebFetchUrlSourceAll::new())
    }

    /// Creates a value whose `type` field is `none`.
    ///
    /// The `url_sources` variant under which a source contributes nothing: no result of the tool filter's
    /// source, or no user input.
    #[must_use]
    #[inline]
    pub fn none() -> Self {
        Self::None(WebFetchUrlSourceNone::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::All(_) => "all",
            Self::None(_) => "none",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<WebFetchUrlSourceAll> for WebFetchUrlSourcesUserInput {
    #[inline]
    fn from(value: WebFetchUrlSourceAll) -> Self {
        Self::All(value)
    }
}

impl From<WebFetchUrlSourceNone> for WebFetchUrlSourcesUserInput {
    #[inline]
    fn from(value: WebFetchUrlSourceNone) -> Self {
        Self::None(value)
    }
}

impl TryFrom<serde_json::Value> for WebFetchUrlSourcesUserInput {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: serde_json::Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

crate::optional::values!(WebFetchUrlSourcesUserInput);
