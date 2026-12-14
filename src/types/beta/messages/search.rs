// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaContentBlockParam::SearchResult`] and [`BetaToolResultBlockParamContentItem::SearchResult`] variants.
///
/// On the wire: a JSON object with `"type": "search_result"`.
///
/// [`BetaContentBlockParam::SearchResult`]: variant@crate::types::beta::messages::BetaContentBlockParam::SearchResult
/// [`BetaToolResultBlockParamContentItem::SearchResult`]: variant@crate::types::beta::messages::BetaToolResultBlockParamContentItem::SearchResult
#[derive(Clone, Object)]
#[wire(request, tag = "search_result")]
#[non_exhaustive]
pub struct BetaSearchResultBlockParam {
    /// The `content` field.
    pub content: Vec<BetaTextBlockParam>,
    /// The `source` field.
    pub source: String,
    /// The `title` field.
    pub title: String,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<BetaCacheControl>,
    /// The `citations` field.
    pub citations: Option<BetaCitationsConfigParam>,
    pub(crate) rest: Rest,
}

impl BetaSearchResultBlockParam {
    /// Appends to [`content`](field@Self::content).
    #[must_use]
    pub fn add_content(mut self, value: impl Into<BetaTextBlockParam>) -> Self {
        self.content.push(value.into());
        self
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// Sets [`citations`](field@Self::citations).
    #[must_use]
    pub fn citations(mut self, value: impl crate::IntoOption<BetaCitationsConfigParam>) -> Self {
        self.citations = value.into_option();
        self
    }
}

/// A builder for [`BetaSearchResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `source`
/// - `title`
#[must_use]
pub struct BetaSearchResultBlockParamBuilder<_S>(
    BetaSearchResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum source {}

    #[derive(Debug)]
    pub enum title {}

    impl BetaSearchResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaSearchResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaSearchResultBlockParamBuilder<(Unset<content>, Unset<source>, Unset<title>)>
        {
            let blank = Self {
                content: Wire::empty(),
                source: Wire::empty(),
                title: Wire::empty(),
                cache_control: Wire::empty(),
                citations: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaSearchResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3> BetaSearchResultBlockParamBuilder<(_S1, _S2, _S3)> {
    /// Sets [`content`](field@BetaSearchResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl crate::types::TextOrList<BetaTextBlockParam>,
    ) -> BetaSearchResultBlockParamBuilder<(Set, _S2, _S3)> {
        self.0.content = value.into_list();
        BetaSearchResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`source`](field@BetaSearchResultBlockParam::source).
    #[inline]
    pub fn source(
        mut self,
        value: impl Into<String>,
    ) -> BetaSearchResultBlockParamBuilder<(_S1, Set, _S3)> {
        self.0.source = value.into();
        BetaSearchResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`title`](field@BetaSearchResultBlockParam::title).
    #[inline]
    pub fn title(
        mut self,
        value: impl Into<String>,
    ) -> BetaSearchResultBlockParamBuilder<(_S1, _S2, Set)> {
        self.0.title = value.into();
        BetaSearchResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaSearchResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
    {
        self.0
    }
}

impl<_S> BetaSearchResultBlockParamBuilder<_S> {
    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<BetaCacheControl>) -> Self {
        self.0 = self.0.cache_control(value);
        self
    }

    /// Sets [`citations`](field@BetaSearchResultBlockParam::citations).
    #[inline]
    pub fn citations(mut self, value: impl crate::IntoOption<BetaCitationsConfigParam>) -> Self {
        self.0 = self.0.citations(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaSearchResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaSearchResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaSearchResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaSearchResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}
