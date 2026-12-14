// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`TextCitation::CharLocation`] and [`CitationsDeltaCitation::CharLocation`] variants.
///
/// On the wire: a JSON object with `"type": "char_location"`.
///
/// [`TextCitation::CharLocation`]: variant@crate::types::messages::TextCitation::CharLocation
/// [`CitationsDeltaCitation::CharLocation`]: variant@crate::types::messages::CitationsDeltaCitation::CharLocation
#[derive(Clone, Object)]
#[wire(reply, tag = "char_location")]
#[non_exhaustive]
pub struct CitationCharLocation {
    /// The `cited_text` field.
    pub cited_text: String,
    /// The `document_index` field.
    pub document_index: i64,
    /// The `document_title` field.
    #[wire(required)]
    pub document_title: Option<String>,
    /// The `end_char_index` field.
    pub end_char_index: i64,
    /// The `file_id` field.
    #[wire(required)]
    pub file_id: Option<String>,
    /// The `start_char_index` field.
    pub start_char_index: i64,
    pub(crate) rest: Rest,
}

/// Carried by the [`TextCitationParam::CharLocation`] variant.
///
/// On the wire: a JSON object with `"type": "char_location"`.
///
/// [`TextCitationParam::CharLocation`]: variant@crate::types::messages::TextCitationParam::CharLocation
#[derive(Clone, Object)]
#[wire(request, tag = "char_location")]
#[non_exhaustive]
pub struct CitationCharLocationParam {
    /// The `cited_text` field.
    pub cited_text: String,
    /// The `document_index` field.
    pub document_index: i64,
    /// The `document_title` field.
    #[wire(required)]
    pub document_title: Option<String>,
    /// The `end_char_index` field.
    pub end_char_index: i64,
    /// The `start_char_index` field.
    pub start_char_index: i64,
    pub(crate) rest: Rest,
}

/// A builder for [`CitationCharLocationParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `cited_text`
/// - `document_index`
/// - `document_title`
/// - `end_char_index`
/// - `start_char_index`
#[must_use]
pub struct CitationCharLocationParamBuilder<_S>(CitationCharLocationParam, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum cited_text {}

    #[derive(Debug)]
    pub enum document_index {}

    #[derive(Debug)]
    pub enum document_title {}

    #[derive(Debug)]
    pub enum end_char_index {}

    #[derive(Debug)]
    pub enum start_char_index {}

    impl CitationCharLocationParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](CitationCharLocationParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CitationCharLocationParamBuilder<(
            Unset<cited_text>,
            Unset<document_index>,
            Unset<document_title>,
            Unset<end_char_index>,
            Unset<start_char_index>,
        )> {
            let blank = Self {
                cited_text: Wire::empty(),
                document_index: Wire::empty(),
                document_title: Wire::empty(),
                end_char_index: Wire::empty(),
                start_char_index: Wire::empty(),
                rest: Rest::NONE,
            };
            CitationCharLocationParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4, _S5> CitationCharLocationParamBuilder<(_S1, _S2, _S3, _S4, _S5)> {
    /// Sets [`cited_text`](field@CitationCharLocationParam::cited_text).
    #[inline]
    pub fn cited_text(
        mut self,
        value: impl Into<String>,
    ) -> CitationCharLocationParamBuilder<(Set, _S2, _S3, _S4, _S5)> {
        self.0.cited_text = value.into();
        CitationCharLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`document_index`](field@CitationCharLocationParam::document_index).
    #[inline]
    pub fn document_index(
        mut self,
        value: i64,
    ) -> CitationCharLocationParamBuilder<(_S1, Set, _S3, _S4, _S5)> {
        self.0.document_index = value;
        CitationCharLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`document_title`](field@CitationCharLocationParam::document_title).
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn document_title(
        mut self,
        value: impl crate::types::TextOrNull,
    ) -> CitationCharLocationParamBuilder<(_S1, _S2, Set, _S4, _S5)> {
        self.0.document_title = value.into_option();
        CitationCharLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`end_char_index`](field@CitationCharLocationParam::end_char_index).
    #[inline]
    pub fn end_char_index(
        mut self,
        value: i64,
    ) -> CitationCharLocationParamBuilder<(_S1, _S2, _S3, Set, _S5)> {
        self.0.end_char_index = value;
        CitationCharLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`start_char_index`](field@CitationCharLocationParam::start_char_index).
    #[inline]
    pub fn start_char_index(
        mut self,
        value: i64,
    ) -> CitationCharLocationParamBuilder<(_S1, _S2, _S3, _S4, Set)> {
        self.0.start_char_index = value;
        CitationCharLocationParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CitationCharLocationParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
        _S5: IsSet,
    {
        self.0
    }
}

impl<_S> CitationCharLocationParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`CitationCharLocationParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for CitationCharLocationParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CitationCharLocationParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CitationCharLocationParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
///
/// These fields are dropped: `file_id`.
impl From<CitationCharLocation> for CitationCharLocationParam {
    #[inline]
    fn from(value: CitationCharLocation) -> Self {
        crate::wire::promote_unknown_fields(Self {
            cited_text: value.cited_text,
            document_index: value.document_index,
            document_title: value.document_title,
            end_char_index: value.end_char_index,
            start_char_index: value.start_char_index,
            rest: value.rest.convert(CitationCharLocation::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`TextCitation::ContentBlockLocation`] and [`CitationsDeltaCitation::ContentBlockLocation`] variants.
///
/// On the wire: a JSON object with `"type": "content_block_location"`.
///
/// [`TextCitation::ContentBlockLocation`]: variant@crate::types::messages::TextCitation::ContentBlockLocation
/// [`CitationsDeltaCitation::ContentBlockLocation`]: variant@crate::types::messages::CitationsDeltaCitation::ContentBlockLocation
#[derive(Clone, Object)]
#[wire(reply, tag = "content_block_location")]
#[non_exhaustive]
pub struct CitationContentBlockLocation {
    /// The full text of the cited block range, concatenated.
    ///
    /// Always equals the contents of `content[start_block_index:end_block_index]` joined together. The
    /// text block is the minimal citable unit; this field is never a substring of a single block. Not
    /// counted toward output tokens, and not counted toward input tokens when sent back in subsequent turns.
    pub cited_text: String,
    /// The `document_index` field.
    pub document_index: i64,
    /// The `document_title` field.
    #[wire(required)]
    pub document_title: Option<String>,
    /// Exclusive 0-based end index of the cited block range in the source's `content` array.
    ///
    /// Always greater than `start_block_index`; a single-block citation has `end_block_index = start_block_index + 1`.
    pub end_block_index: i64,
    /// The `file_id` field.
    #[wire(required)]
    pub file_id: Option<String>,
    /// 0-based index of the first cited block in the source's `content` array.
    pub start_block_index: i64,
    pub(crate) rest: Rest,
}

/// Carried by the [`TextCitationParam::ContentBlockLocation`] variant.
///
/// On the wire: a JSON object with `"type": "content_block_location"`.
///
/// [`TextCitationParam::ContentBlockLocation`]: variant@crate::types::messages::TextCitationParam::ContentBlockLocation
#[derive(Clone, Object)]
#[wire(request, tag = "content_block_location")]
#[non_exhaustive]
pub struct CitationContentBlockLocationParam {
    /// The full text of the cited block range, concatenated.
    ///
    /// Always equals the contents of `content[start_block_index:end_block_index]` joined together. The
    /// text block is the minimal citable unit; this field is never a substring of a single block. Not
    /// counted toward output tokens, and not counted toward input tokens when sent back in subsequent turns.
    pub cited_text: String,
    /// The `document_index` field.
    pub document_index: i64,
    /// The `document_title` field.
    #[wire(required)]
    pub document_title: Option<String>,
    /// Exclusive 0-based end index of the cited block range in the source's `content` array.
    ///
    /// Always greater than `start_block_index`; a single-block citation has `end_block_index = start_block_index + 1`.
    pub end_block_index: i64,
    /// 0-based index of the first cited block in the source's `content` array.
    pub start_block_index: i64,
    pub(crate) rest: Rest,
}

/// A builder for [`CitationContentBlockLocationParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `cited_text`
/// - `document_index`
/// - `document_title`
/// - `end_block_index`
/// - `start_block_index`
#[must_use]
pub struct CitationContentBlockLocationParamBuilder<_S>(
    CitationContentBlockLocationParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum cited_text {}

    #[derive(Debug)]
    pub enum document_index {}

    #[derive(Debug)]
    pub enum document_title {}

    #[derive(Debug)]
    pub enum end_block_index {}

    #[derive(Debug)]
    pub enum start_block_index {}

    impl CitationContentBlockLocationParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](CitationContentBlockLocationParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CitationContentBlockLocationParamBuilder<(
            Unset<cited_text>,
            Unset<document_index>,
            Unset<document_title>,
            Unset<end_block_index>,
            Unset<start_block_index>,
        )> {
            let blank = Self {
                cited_text: Wire::empty(),
                document_index: Wire::empty(),
                document_title: Wire::empty(),
                end_block_index: Wire::empty(),
                start_block_index: Wire::empty(),
                rest: Rest::NONE,
            };
            CitationContentBlockLocationParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4, _S5> CitationContentBlockLocationParamBuilder<(_S1, _S2, _S3, _S4, _S5)> {
    /// The full text of the cited block range, concatenated.
    #[inline]
    pub fn cited_text(
        mut self,
        value: impl Into<String>,
    ) -> CitationContentBlockLocationParamBuilder<(Set, _S2, _S3, _S4, _S5)> {
        self.0.cited_text = value.into();
        CitationContentBlockLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`document_index`](field@CitationContentBlockLocationParam::document_index).
    #[inline]
    pub fn document_index(
        mut self,
        value: i64,
    ) -> CitationContentBlockLocationParamBuilder<(_S1, Set, _S3, _S4, _S5)> {
        self.0.document_index = value;
        CitationContentBlockLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`document_title`](field@CitationContentBlockLocationParam::document_title).
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn document_title(
        mut self,
        value: impl crate::types::TextOrNull,
    ) -> CitationContentBlockLocationParamBuilder<(_S1, _S2, Set, _S4, _S5)> {
        self.0.document_title = value.into_option();
        CitationContentBlockLocationParamBuilder(self.0, PhantomData)
    }

    /// Exclusive 0-based end index of the cited block range in the source's `content` array.
    #[inline]
    pub fn end_block_index(
        mut self,
        value: i64,
    ) -> CitationContentBlockLocationParamBuilder<(_S1, _S2, _S3, Set, _S5)> {
        self.0.end_block_index = value;
        CitationContentBlockLocationParamBuilder(self.0, PhantomData)
    }

    /// 0-based index of the first cited block in the source's `content` array.
    #[inline]
    pub fn start_block_index(
        mut self,
        value: i64,
    ) -> CitationContentBlockLocationParamBuilder<(_S1, _S2, _S3, _S4, Set)> {
        self.0.start_block_index = value;
        CitationContentBlockLocationParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CitationContentBlockLocationParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
        _S5: IsSet,
    {
        self.0
    }
}

impl<_S> CitationContentBlockLocationParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`CitationContentBlockLocationParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for CitationContentBlockLocationParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CitationContentBlockLocationParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CitationContentBlockLocationParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
///
/// These fields are dropped: `file_id`.
impl From<CitationContentBlockLocation> for CitationContentBlockLocationParam {
    #[inline]
    fn from(value: CitationContentBlockLocation) -> Self {
        crate::wire::promote_unknown_fields(Self {
            cited_text: value.cited_text,
            document_index: value.document_index,
            document_title: value.document_title,
            end_block_index: value.end_block_index,
            start_block_index: value.start_block_index,
            rest: value
                .rest
                .convert(CitationContentBlockLocation::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`TextCitation::PageLocation`] and [`CitationsDeltaCitation::PageLocation`] variants.
///
/// On the wire: a JSON object with `"type": "page_location"`.
///
/// [`TextCitation::PageLocation`]: variant@crate::types::messages::TextCitation::PageLocation
/// [`CitationsDeltaCitation::PageLocation`]: variant@crate::types::messages::CitationsDeltaCitation::PageLocation
#[derive(Clone, Object)]
#[wire(reply, tag = "page_location")]
#[non_exhaustive]
pub struct CitationPageLocation {
    /// The `cited_text` field.
    pub cited_text: String,
    /// The `document_index` field.
    pub document_index: i64,
    /// The `document_title` field.
    #[wire(required)]
    pub document_title: Option<String>,
    /// The `end_page_number` field.
    pub end_page_number: i64,
    /// The `file_id` field.
    #[wire(required)]
    pub file_id: Option<String>,
    /// The `start_page_number` field.
    pub start_page_number: i64,
    pub(crate) rest: Rest,
}

/// Carried by the [`TextCitationParam::PageLocation`] variant.
///
/// On the wire: a JSON object with `"type": "page_location"`.
///
/// [`TextCitationParam::PageLocation`]: variant@crate::types::messages::TextCitationParam::PageLocation
#[derive(Clone, Object)]
#[wire(request, tag = "page_location")]
#[non_exhaustive]
pub struct CitationPageLocationParam {
    /// The `cited_text` field.
    pub cited_text: String,
    /// The `document_index` field.
    pub document_index: i64,
    /// The `document_title` field.
    #[wire(required)]
    pub document_title: Option<String>,
    /// The `end_page_number` field.
    pub end_page_number: i64,
    /// The `start_page_number` field.
    pub start_page_number: i64,
    pub(crate) rest: Rest,
}

/// A builder for [`CitationPageLocationParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `cited_text`
/// - `document_index`
/// - `document_title`
/// - `end_page_number`
/// - `start_page_number`
#[must_use]
pub struct CitationPageLocationParamBuilder<_S>(CitationPageLocationParam, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum cited_text {}

    #[derive(Debug)]
    pub enum document_index {}

    #[derive(Debug)]
    pub enum document_title {}

    #[derive(Debug)]
    pub enum end_page_number {}

    #[derive(Debug)]
    pub enum start_page_number {}

    impl CitationPageLocationParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](CitationPageLocationParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CitationPageLocationParamBuilder<(
            Unset<cited_text>,
            Unset<document_index>,
            Unset<document_title>,
            Unset<end_page_number>,
            Unset<start_page_number>,
        )> {
            let blank = Self {
                cited_text: Wire::empty(),
                document_index: Wire::empty(),
                document_title: Wire::empty(),
                end_page_number: Wire::empty(),
                start_page_number: Wire::empty(),
                rest: Rest::NONE,
            };
            CitationPageLocationParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4, _S5> CitationPageLocationParamBuilder<(_S1, _S2, _S3, _S4, _S5)> {
    /// Sets [`cited_text`](field@CitationPageLocationParam::cited_text).
    #[inline]
    pub fn cited_text(
        mut self,
        value: impl Into<String>,
    ) -> CitationPageLocationParamBuilder<(Set, _S2, _S3, _S4, _S5)> {
        self.0.cited_text = value.into();
        CitationPageLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`document_index`](field@CitationPageLocationParam::document_index).
    #[inline]
    pub fn document_index(
        mut self,
        value: i64,
    ) -> CitationPageLocationParamBuilder<(_S1, Set, _S3, _S4, _S5)> {
        self.0.document_index = value;
        CitationPageLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`document_title`](field@CitationPageLocationParam::document_title).
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn document_title(
        mut self,
        value: impl crate::types::TextOrNull,
    ) -> CitationPageLocationParamBuilder<(_S1, _S2, Set, _S4, _S5)> {
        self.0.document_title = value.into_option();
        CitationPageLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`end_page_number`](field@CitationPageLocationParam::end_page_number).
    #[inline]
    pub fn end_page_number(
        mut self,
        value: i64,
    ) -> CitationPageLocationParamBuilder<(_S1, _S2, _S3, Set, _S5)> {
        self.0.end_page_number = value;
        CitationPageLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`start_page_number`](field@CitationPageLocationParam::start_page_number).
    #[inline]
    pub fn start_page_number(
        mut self,
        value: i64,
    ) -> CitationPageLocationParamBuilder<(_S1, _S2, _S3, _S4, Set)> {
        self.0.start_page_number = value;
        CitationPageLocationParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CitationPageLocationParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
        _S5: IsSet,
    {
        self.0
    }
}

impl<_S> CitationPageLocationParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`CitationPageLocationParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for CitationPageLocationParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CitationPageLocationParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CitationPageLocationParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
///
/// These fields are dropped: `file_id`.
impl From<CitationPageLocation> for CitationPageLocationParam {
    #[inline]
    fn from(value: CitationPageLocation) -> Self {
        crate::wire::promote_unknown_fields(Self {
            cited_text: value.cited_text,
            document_index: value.document_index,
            document_title: value.document_title,
            end_page_number: value.end_page_number,
            start_page_number: value.start_page_number,
            rest: value.rest.convert(CitationPageLocation::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`TextCitationParam::SearchResultLocation`] variant.
///
/// On the wire: a JSON object with `"type": "search_result_location"`.
///
/// [`TextCitationParam::SearchResultLocation`]: variant@crate::types::messages::TextCitationParam::SearchResultLocation
#[derive(Clone, Object)]
#[wire(request, tag = "search_result_location")]
#[non_exhaustive]
pub struct CitationSearchResultLocationParam {
    /// The full text of the cited block range, concatenated.
    ///
    /// Always equals the contents of `content[start_block_index:end_block_index]` joined together. The
    /// text block is the minimal citable unit; this field is never a substring of a single block. Not
    /// counted toward output tokens, and not counted toward input tokens when sent back in subsequent turns.
    pub cited_text: String,
    /// Exclusive 0-based end index of the cited block range in the source's `content` array.
    ///
    /// Always greater than `start_block_index`; a single-block citation has `end_block_index = start_block_index + 1`.
    pub end_block_index: i64,
    /// 0-based index of the cited search result among all `search_result` content blocks in the request,
    /// in the order they appear across messages and tool results.
    ///
    /// Counted separately from `document_index`; server-side web search results are not included in
    /// this count.
    pub search_result_index: i64,
    /// The `source` field.
    pub source: String,
    /// 0-based index of the first cited block in the source's `content` array.
    pub start_block_index: i64,
    /// The `title` field.
    #[wire(required)]
    pub title: Option<String>,
    pub(crate) rest: Rest,
}

/// A builder for [`CitationSearchResultLocationParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `cited_text`
/// - `end_block_index`
/// - `search_result_index`
/// - `source`
/// - `start_block_index`
/// - `title`
#[must_use]
pub struct CitationSearchResultLocationParamBuilder<_S>(
    CitationSearchResultLocationParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum cited_text {}

    #[derive(Debug)]
    pub enum end_block_index {}

    #[derive(Debug)]
    pub enum search_result_index {}

    #[derive(Debug)]
    pub enum source {}

    #[derive(Debug)]
    pub enum start_block_index {}

    #[derive(Debug)]
    pub enum title {}

    impl CitationSearchResultLocationParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](CitationSearchResultLocationParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CitationSearchResultLocationParamBuilder<(
            Unset<cited_text>,
            Unset<end_block_index>,
            Unset<search_result_index>,
            Unset<source>,
            Unset<start_block_index>,
            Unset<title>,
        )> {
            let blank = Self {
                cited_text: Wire::empty(),
                end_block_index: Wire::empty(),
                search_result_index: Wire::empty(),
                source: Wire::empty(),
                start_block_index: Wire::empty(),
                title: Wire::empty(),
                rest: Rest::NONE,
            };
            CitationSearchResultLocationParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4, _S5, _S6>
    CitationSearchResultLocationParamBuilder<(_S1, _S2, _S3, _S4, _S5, _S6)>
{
    /// The full text of the cited block range, concatenated.
    #[inline]
    pub fn cited_text(
        mut self,
        value: impl Into<String>,
    ) -> CitationSearchResultLocationParamBuilder<(Set, _S2, _S3, _S4, _S5, _S6)> {
        self.0.cited_text = value.into();
        CitationSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Exclusive 0-based end index of the cited block range in the source's `content` array.
    #[inline]
    pub fn end_block_index(
        mut self,
        value: i64,
    ) -> CitationSearchResultLocationParamBuilder<(_S1, Set, _S3, _S4, _S5, _S6)> {
        self.0.end_block_index = value;
        CitationSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// 0-based index of the cited search result among all `search_result` content blocks in the request,
    /// in the order they appear across messages and tool results.
    #[inline]
    pub fn search_result_index(
        mut self,
        value: i64,
    ) -> CitationSearchResultLocationParamBuilder<(_S1, _S2, Set, _S4, _S5, _S6)> {
        self.0.search_result_index = value;
        CitationSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`source`](field@CitationSearchResultLocationParam::source).
    #[inline]
    pub fn source(
        mut self,
        value: impl Into<String>,
    ) -> CitationSearchResultLocationParamBuilder<(_S1, _S2, _S3, Set, _S5, _S6)> {
        self.0.source = value.into();
        CitationSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// 0-based index of the first cited block in the source's `content` array.
    #[inline]
    pub fn start_block_index(
        mut self,
        value: i64,
    ) -> CitationSearchResultLocationParamBuilder<(_S1, _S2, _S3, _S4, Set, _S6)> {
        self.0.start_block_index = value;
        CitationSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`title`](field@CitationSearchResultLocationParam::title).
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn title(
        mut self,
        value: impl crate::types::TextOrNull,
    ) -> CitationSearchResultLocationParamBuilder<(_S1, _S2, _S3, _S4, _S5, Set)> {
        self.0.title = value.into_option();
        CitationSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CitationSearchResultLocationParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
        _S5: IsSet,
        _S6: IsSet,
    {
        self.0
    }
}

impl<_S> CitationSearchResultLocationParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`CitationSearchResultLocationParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for CitationSearchResultLocationParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CitationSearchResultLocationParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CitationSearchResultLocationParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<CitationsSearchResultLocation> for CitationSearchResultLocationParam {
    #[inline]
    fn from(value: CitationsSearchResultLocation) -> Self {
        crate::wire::promote_unknown_fields(Self {
            cited_text: value.cited_text,
            end_block_index: value.end_block_index,
            search_result_index: value.search_result_index,
            source: value.source,
            start_block_index: value.start_block_index,
            title: value.title,
            rest: value
                .rest
                .convert(CitationsSearchResultLocation::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`TextCitationParam::WebSearchResultLocation`] variant.
///
/// On the wire: a JSON object with `"type": "web_search_result_location"`.
///
/// [`TextCitationParam::WebSearchResultLocation`]: variant@crate::types::messages::TextCitationParam::WebSearchResultLocation
#[derive(Clone, Object)]
#[wire(request, tag = "web_search_result_location")]
#[non_exhaustive]
pub struct CitationWebSearchResultLocationParam {
    /// The `cited_text` field.
    pub cited_text: String,
    /// The `encrypted_index` field.
    pub encrypted_index: String,
    /// The `title` field.
    #[wire(required)]
    pub title: Option<String>,
    /// The `url` field.
    pub url: String,
    pub(crate) rest: Rest,
}

/// A builder for [`CitationWebSearchResultLocationParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `cited_text`
/// - `encrypted_index`
/// - `title`
/// - `url`
#[must_use]
pub struct CitationWebSearchResultLocationParamBuilder<_S>(
    CitationWebSearchResultLocationParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum cited_text {}

    #[derive(Debug)]
    pub enum encrypted_index {}

    #[derive(Debug)]
    pub enum title {}

    #[derive(Debug)]
    pub enum url {}

    impl CitationWebSearchResultLocationParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](CitationWebSearchResultLocationParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CitationWebSearchResultLocationParamBuilder<(
            Unset<cited_text>,
            Unset<encrypted_index>,
            Unset<title>,
            Unset<url>,
        )> {
            let blank = Self {
                cited_text: Wire::empty(),
                encrypted_index: Wire::empty(),
                title: Wire::empty(),
                url: Wire::empty(),
                rest: Rest::NONE,
            };
            CitationWebSearchResultLocationParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4> CitationWebSearchResultLocationParamBuilder<(_S1, _S2, _S3, _S4)> {
    /// Sets [`cited_text`](field@CitationWebSearchResultLocationParam::cited_text).
    #[inline]
    pub fn cited_text(
        mut self,
        value: impl Into<String>,
    ) -> CitationWebSearchResultLocationParamBuilder<(Set, _S2, _S3, _S4)> {
        self.0.cited_text = value.into();
        CitationWebSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`encrypted_index`](field@CitationWebSearchResultLocationParam::encrypted_index).
    #[inline]
    pub fn encrypted_index(
        mut self,
        value: impl Into<String>,
    ) -> CitationWebSearchResultLocationParamBuilder<(_S1, Set, _S3, _S4)> {
        self.0.encrypted_index = value.into();
        CitationWebSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`title`](field@CitationWebSearchResultLocationParam::title).
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn title(
        mut self,
        value: impl crate::types::TextOrNull,
    ) -> CitationWebSearchResultLocationParamBuilder<(_S1, _S2, Set, _S4)> {
        self.0.title = value.into_option();
        CitationWebSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`url`](field@CitationWebSearchResultLocationParam::url).
    #[inline]
    pub fn url(
        mut self,
        value: impl Into<String>,
    ) -> CitationWebSearchResultLocationParamBuilder<(_S1, _S2, _S3, Set)> {
        self.0.url = value.into();
        CitationWebSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CitationWebSearchResultLocationParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
    {
        self.0
    }
}

impl<_S> CitationWebSearchResultLocationParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`CitationWebSearchResultLocationParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for CitationWebSearchResultLocationParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CitationWebSearchResultLocationParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CitationWebSearchResultLocationParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<CitationsWebSearchResultLocation> for CitationWebSearchResultLocationParam {
    #[inline]
    fn from(value: CitationsWebSearchResultLocation) -> Self {
        crate::wire::promote_unknown_fields(Self {
            cited_text: value.cited_text,
            encrypted_index: value.encrypted_index,
            title: value.title,
            url: value.url,
            rest: value
                .rest
                .convert(CitationsWebSearchResultLocation::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`DocumentBlock::citations`] field.
///
/// [`DocumentBlock::citations`]: field@crate::types::messages::DocumentBlock::citations
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct CitationsConfig {
    /// The `enabled` field.
    #[wire(default = "false")]
    pub enabled: bool,
    pub(crate) rest: Rest,
}

/// The type of the [`WebFetchTool20250910::citations`], [`WebFetchTool20260209::citations`], and 4 other
/// `citations` fields.
///
/// [`WebFetchTool20250910::citations`]: field@crate::types::messages::WebFetchTool20250910::citations
/// [`WebFetchTool20260209::citations`]: field@crate::types::messages::WebFetchTool20260209::citations
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct CitationsConfigParam {
    /// The `enabled` field.
    pub enabled: Option<bool>,
    pub(crate) rest: Rest,
}

impl CitationsConfigParam {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`enabled`](field@Self::enabled).
    #[must_use]
    pub fn enabled(mut self, value: impl crate::IntoOption<bool>) -> Self {
        self.enabled = value.into_option();
        self
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<CitationsConfig> for CitationsConfigParam {
    #[inline]
    fn from(value: CitationsConfig) -> Self {
        let has_enabled = crate::wire::is_present(&value, "enabled");
        crate::wire::promote_unknown_fields(Self {
            enabled: has_enabled.then_some(value.enabled),
            rest: value.rest.convert(CitationsConfig::SHAPE, Self::SHAPE),
        })
    }
}

impl<T: Into<CitationsConfigParam>> From<T> for Nullable<CitationsConfigParam> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

crate::optional::values!(CitationsConfigParam);

/// Carried by the [`ContentBlockDelta::Citations`] variant.
///
/// On the wire: a JSON object with `"type": "citations_delta"`.
///
/// [`ContentBlockDelta::Citations`]: variant@crate::types::messages::ContentBlockDelta::Citations
#[derive(Clone, Object)]
#[wire(reply, tag = "citations_delta")]
#[non_exhaustive]
pub struct CitationsDelta {
    /// The `citation` field.
    #[wire(lazy)]
    pub citation: CitationsDeltaCitation,
    pub(crate) rest: Rest,
}

/// The type of the [`CitationsDelta::citation`] field.
///
/// [`CitationsDelta::citation`]: field@crate::types::messages::CitationsDelta::citation
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum CitationsDeltaCitation {
    /// `"type": "char_location"`
    #[wire("char_location")]
    CharLocation(CitationCharLocation),
    /// `"type": "page_location"`
    #[wire("page_location")]
    PageLocation(CitationPageLocation),
    /// `"type": "content_block_location"`
    #[wire("content_block_location")]
    ContentBlockLocation(CitationContentBlockLocation),
    /// `"type": "web_search_result_location"`
    #[wire("web_search_result_location")]
    WebSearchResultLocation(CitationsWebSearchResultLocation),
    /// `"type": "search_result_location"`
    #[wire("search_result_location")]
    SearchResultLocation(CitationsSearchResultLocation),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl CitationsDeltaCitation {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::CharLocation(_) => "char_location",
            Self::PageLocation(_) => "page_location",
            Self::ContentBlockLocation(_) => "content_block_location",
            Self::WebSearchResultLocation(_) => "web_search_result_location",
            Self::SearchResultLocation(_) => "search_result_location",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `cited_text` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn cited_text(&self) -> Option<&str> {
        match self {
            Self::CharLocation(value) => Some(value.cited_text.as_str()),
            Self::PageLocation(value) => Some(value.cited_text.as_str()),
            Self::ContentBlockLocation(value) => Some(value.cited_text.as_str()),
            Self::WebSearchResultLocation(value) => Some(value.cited_text.as_str()),
            Self::SearchResultLocation(value) => Some(value.cited_text.as_str()),
            Self::Unknown(value) => value.as_json()["cited_text"].as_str(),
        }
    }

    /// Returns the variant's `document_index` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn document_index(&self) -> Option<i64> {
        match self {
            Self::CharLocation(value) => Some(value.document_index),
            Self::PageLocation(value) => Some(value.document_index),
            Self::ContentBlockLocation(value) => Some(value.document_index),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["document_index"]),
            _ => None,
        }
    }

    /// Returns the variant's `document_title` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn document_title(&self) -> Option<&str> {
        match self {
            Self::CharLocation(value) => value.document_title.as_deref(),
            Self::PageLocation(value) => value.document_title.as_deref(),
            Self::ContentBlockLocation(value) => value.document_title.as_deref(),
            Self::Unknown(value) => value.as_json()["document_title"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `file_id` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn file_id(&self) -> Option<&str> {
        match self {
            Self::CharLocation(value) => value.file_id.as_deref(),
            Self::PageLocation(value) => value.file_id.as_deref(),
            Self::ContentBlockLocation(value) => value.file_id.as_deref(),
            Self::Unknown(value) => value.as_json()["file_id"].as_str(),
            _ => None,
        }
    }

    /// Returns the variant's `end_block_index` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn end_block_index(&self) -> Option<i64> {
        match self {
            Self::ContentBlockLocation(value) => Some(value.end_block_index),
            Self::SearchResultLocation(value) => Some(value.end_block_index),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["end_block_index"]),
            _ => None,
        }
    }

    /// Returns the variant's `start_block_index` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn start_block_index(&self) -> Option<i64> {
        match self {
            Self::ContentBlockLocation(value) => Some(value.start_block_index),
            Self::SearchResultLocation(value) => Some(value.start_block_index),
            Self::Unknown(value) => crate::wire::valid_value(&value.as_json()["start_block_index"]),
            _ => None,
        }
    }

    /// Returns the variant's `title` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn title(&self) -> Option<&str> {
        match self {
            Self::WebSearchResultLocation(value) => value.title.as_deref(),
            Self::SearchResultLocation(value) => value.title.as_deref(),
            Self::Unknown(value) => value.as_json()["title"].as_str(),
            _ => None,
        }
    }
}

impl From<CitationCharLocation> for CitationsDeltaCitation {
    #[inline]
    fn from(value: CitationCharLocation) -> Self {
        Self::CharLocation(value)
    }
}

impl From<CitationPageLocation> for CitationsDeltaCitation {
    #[inline]
    fn from(value: CitationPageLocation) -> Self {
        Self::PageLocation(value)
    }
}

impl From<CitationContentBlockLocation> for CitationsDeltaCitation {
    #[inline]
    fn from(value: CitationContentBlockLocation) -> Self {
        Self::ContentBlockLocation(value)
    }
}

impl From<CitationsWebSearchResultLocation> for CitationsDeltaCitation {
    #[inline]
    fn from(value: CitationsWebSearchResultLocation) -> Self {
        Self::WebSearchResultLocation(value)
    }
}

impl From<CitationsSearchResultLocation> for CitationsDeltaCitation {
    #[inline]
    fn from(value: CitationsSearchResultLocation) -> Self {
        Self::SearchResultLocation(value)
    }
}

/// Carried by the [`TextCitation::SearchResultLocation`] and [`CitationsDeltaCitation::SearchResultLocation`] variants.
///
/// On the wire: a JSON object with `"type": "search_result_location"`.
///
/// [`TextCitation::SearchResultLocation`]: variant@crate::types::messages::TextCitation::SearchResultLocation
/// [`CitationsDeltaCitation::SearchResultLocation`]: variant@crate::types::messages::CitationsDeltaCitation::SearchResultLocation
#[derive(Clone, Object)]
#[wire(reply, tag = "search_result_location")]
#[non_exhaustive]
pub struct CitationsSearchResultLocation {
    /// The full text of the cited block range, concatenated.
    ///
    /// Always equals the contents of `content[start_block_index:end_block_index]` joined together. The
    /// text block is the minimal citable unit; this field is never a substring of a single block. Not
    /// counted toward output tokens, and not counted toward input tokens when sent back in subsequent turns.
    pub cited_text: String,
    /// Exclusive 0-based end index of the cited block range in the source's `content` array.
    ///
    /// Always greater than `start_block_index`; a single-block citation has `end_block_index = start_block_index + 1`.
    pub end_block_index: i64,
    /// 0-based index of the cited search result among all `search_result` content blocks in the request,
    /// in the order they appear across messages and tool results.
    ///
    /// Counted separately from `document_index`; server-side web search results are not included in
    /// this count.
    pub search_result_index: i64,
    /// The `source` field.
    pub source: String,
    /// 0-based index of the first cited block in the source's `content` array.
    pub start_block_index: i64,
    /// The `title` field.
    #[wire(required)]
    pub title: Option<String>,
    pub(crate) rest: Rest,
}

/// Carried by the [`TextCitation::WebSearchResultLocation`] and [`CitationsDeltaCitation::WebSearchResultLocation`] variants.
///
/// On the wire: a JSON object with `"type": "web_search_result_location"`.
///
/// [`TextCitation::WebSearchResultLocation`]: variant@crate::types::messages::TextCitation::WebSearchResultLocation
/// [`CitationsDeltaCitation::WebSearchResultLocation`]: variant@crate::types::messages::CitationsDeltaCitation::WebSearchResultLocation
#[derive(Clone, Object)]
#[wire(reply, tag = "web_search_result_location")]
#[non_exhaustive]
pub struct CitationsWebSearchResultLocation {
    /// The `cited_text` field.
    pub cited_text: String,
    /// The `encrypted_index` field.
    pub encrypted_index: String,
    /// The `title` field.
    #[wire(required)]
    pub title: Option<String>,
    /// The `url` field.
    pub url: String,
    pub(crate) rest: Rest,
}
