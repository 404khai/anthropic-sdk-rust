// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// A block containing a web search result.
///
/// On the wire: a JSON object with `"type": "search_result"`.
#[derive(Clone, Object)]
#[wire(both, tag = "search_result")]
#[non_exhaustive]
pub struct BetaManagedAgentsSearchResultBlock {
    /// Citation settings for this search result.
    #[wire(lazy)]
    pub citations: BetaManagedAgentsSearchResultCitations,
    /// Array of text content blocks from the search result.
    #[wire(lazy)]
    pub content: Vec<BetaManagedAgentsSearchResultContent>,
    /// The URL source of the search result.
    pub source: String,
    /// The title of the search result.
    pub title: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsSearchResultBlock {
    /// Appends to [`content`](field@Self::content).
    #[must_use]
    pub fn add_content(mut self, value: impl Into<BetaManagedAgentsSearchResultContent>) -> Self {
        self.content.push(value.into());
        self
    }
}

/// A builder for [`BetaManagedAgentsSearchResultBlock`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `source`
/// - `title`
/// - `content`
/// - `citations`
#[must_use]
pub struct BetaManagedAgentsSearchResultBlockBuilder<_S>(
    BetaManagedAgentsSearchResultBlock,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum source {}

    #[derive(Debug)]
    pub enum title {}

    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum citations {}

    impl BetaManagedAgentsSearchResultBlock {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsSearchResultBlockBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaManagedAgentsSearchResultBlockBuilder<(
            Unset<source>,
            Unset<title>,
            Unset<content>,
            Unset<citations>,
        )> {
            let blank = Self {
                citations: Wire::empty(),
                content: Wire::empty(),
                source: Wire::empty(),
                title: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsSearchResultBlockBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4> BetaManagedAgentsSearchResultBlockBuilder<(_S1, _S2, _S3, _S4)> {
    /// Citation settings for this search result.
    #[inline]
    pub fn citations(
        mut self,
        value: impl Into<BetaManagedAgentsSearchResultCitations>,
    ) -> BetaManagedAgentsSearchResultBlockBuilder<(_S1, _S2, _S3, Set)> {
        self.0.citations = value.into();
        BetaManagedAgentsSearchResultBlockBuilder(self.0, PhantomData)
    }

    /// Array of text content blocks from the search result.
    #[inline]
    pub fn content(
        mut self,
        value: impl crate::types::TextOrList<BetaManagedAgentsSearchResultContent>,
    ) -> BetaManagedAgentsSearchResultBlockBuilder<(_S1, _S2, Set, _S4)> {
        self.0.content = value.into_list();
        BetaManagedAgentsSearchResultBlockBuilder(self.0, PhantomData)
    }

    /// The URL source of the search result.
    #[inline]
    pub fn source(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsSearchResultBlockBuilder<(Set, _S2, _S3, _S4)> {
        self.0.source = value.into();
        BetaManagedAgentsSearchResultBlockBuilder(self.0, PhantomData)
    }

    /// The title of the search result.
    #[inline]
    pub fn title(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsSearchResultBlockBuilder<(_S1, Set, _S3, _S4)> {
        self.0.title = value.into();
        BetaManagedAgentsSearchResultBlockBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsSearchResultBlock
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsSearchResultBlockBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaManagedAgentsSearchResultBlock::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsSearchResultBlockBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsSearchResultBlockBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsSearchResultBlockBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Citation settings for a search result.
#[derive(Clone, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaManagedAgentsSearchResultCitations {
    /// Whether citations are enabled for this search result.
    pub enabled: bool,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaManagedAgentsSearchResultCitations`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `enabled`
#[must_use]
pub struct BetaManagedAgentsSearchResultCitationsBuilder<_S>(
    BetaManagedAgentsSearchResultCitations,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum enabled {}

    impl BetaManagedAgentsSearchResultCitations {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsSearchResultCitationsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaManagedAgentsSearchResultCitationsBuilder<(Unset<enabled>,)> {
            let blank = Self {
                enabled: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsSearchResultCitationsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1> BetaManagedAgentsSearchResultCitationsBuilder<(_S1,)> {
    /// Whether citations are enabled for this search result.
    #[inline]
    pub fn enabled(mut self, value: bool) -> BetaManagedAgentsSearchResultCitationsBuilder<(Set,)> {
        self.0.enabled = value;
        BetaManagedAgentsSearchResultCitationsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsSearchResultCitations
    where
        _S1: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsSearchResultCitationsBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaManagedAgentsSearchResultCitations::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsSearchResultCitationsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsSearchResultCitationsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsSearchResultCitationsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Text content within a search result.
///
/// On the wire: a JSON object with `"type": "text"`.
#[derive(Clone, Object)]
#[wire(both, tag = "text")]
#[non_exhaustive]
pub struct BetaManagedAgentsSearchResultContent {
    /// The text content.
    pub text: String,
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsSearchResultContent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            rest: Rest::NONE,
        }
    }
}

impl From<String> for BetaManagedAgentsSearchResultContent {
    #[inline]
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl From<&str> for BetaManagedAgentsSearchResultContent {
    #[inline]
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<&String> for BetaManagedAgentsSearchResultContent {
    #[inline]
    fn from(value: &String) -> Self {
        Self::new(value)
    }
}
