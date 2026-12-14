// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaTextCitation::CharLocation`] and [`BetaCitationsDeltaCitation::CharLocation`] variants.
///
/// On the wire: a JSON object with `"type": "char_location"`.
///
/// [`BetaTextCitation::CharLocation`]: variant@crate::types::beta::messages::BetaTextCitation::CharLocation
/// [`BetaCitationsDeltaCitation::CharLocation`]: variant@crate::types::beta::messages::BetaCitationsDeltaCitation::CharLocation
#[derive(Clone, Object)]
#[wire(reply, tag = "char_location")]
#[non_exhaustive]
pub struct BetaCitationCharLocation {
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

/// Carried by the [`BetaTextCitationParam::CharLocation`] variant.
///
/// On the wire: a JSON object with `"type": "char_location"`.
///
/// [`BetaTextCitationParam::CharLocation`]: variant@crate::types::beta::messages::BetaTextCitationParam::CharLocation
#[derive(Clone, Object)]
#[wire(request, tag = "char_location")]
#[non_exhaustive]
pub struct BetaCitationCharLocationParam {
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

/// A builder for [`BetaCitationCharLocationParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `cited_text`
/// - `document_index`
/// - `document_title`
/// - `end_char_index`
/// - `start_char_index`
#[must_use]
pub struct BetaCitationCharLocationParamBuilder<_S>(
    BetaCitationCharLocationParam,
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
    pub enum end_char_index {}

    #[derive(Debug)]
    pub enum start_char_index {}

    impl BetaCitationCharLocationParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaCitationCharLocationParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaCitationCharLocationParamBuilder<(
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
            BetaCitationCharLocationParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4, _S5> BetaCitationCharLocationParamBuilder<(_S1, _S2, _S3, _S4, _S5)> {
    /// Sets [`cited_text`](field@BetaCitationCharLocationParam::cited_text).
    #[inline]
    pub fn cited_text(
        mut self,
        value: impl Into<String>,
    ) -> BetaCitationCharLocationParamBuilder<(Set, _S2, _S3, _S4, _S5)> {
        self.0.cited_text = value.into();
        BetaCitationCharLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`document_index`](field@BetaCitationCharLocationParam::document_index).
    #[inline]
    pub fn document_index(
        mut self,
        value: i64,
    ) -> BetaCitationCharLocationParamBuilder<(_S1, Set, _S3, _S4, _S5)> {
        self.0.document_index = value;
        BetaCitationCharLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`document_title`](field@BetaCitationCharLocationParam::document_title).
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn document_title(
        mut self,
        value: impl crate::types::TextOrNull,
    ) -> BetaCitationCharLocationParamBuilder<(_S1, _S2, Set, _S4, _S5)> {
        self.0.document_title = value.into_option();
        BetaCitationCharLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`end_char_index`](field@BetaCitationCharLocationParam::end_char_index).
    #[inline]
    pub fn end_char_index(
        mut self,
        value: i64,
    ) -> BetaCitationCharLocationParamBuilder<(_S1, _S2, _S3, Set, _S5)> {
        self.0.end_char_index = value;
        BetaCitationCharLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`start_char_index`](field@BetaCitationCharLocationParam::start_char_index).
    #[inline]
    pub fn start_char_index(
        mut self,
        value: i64,
    ) -> BetaCitationCharLocationParamBuilder<(_S1, _S2, _S3, _S4, Set)> {
        self.0.start_char_index = value;
        BetaCitationCharLocationParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaCitationCharLocationParam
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

impl<_S> BetaCitationCharLocationParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaCitationCharLocationParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaCitationCharLocationParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaCitationCharLocationParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaCitationCharLocationParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
///
/// These fields are dropped: `file_id`.
impl From<BetaCitationCharLocation> for BetaCitationCharLocationParam {
    #[inline]
    fn from(value: BetaCitationCharLocation) -> Self {
        crate::wire::promote_unknown_fields(Self {
            cited_text: value.cited_text,
            document_index: value.document_index,
            document_title: value.document_title,
            end_char_index: value.end_char_index,
            start_char_index: value.start_char_index,
            rest: value
                .rest
                .convert(BetaCitationCharLocation::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`BetaDocumentBlock::citations`] field.
///
/// [`BetaDocumentBlock::citations`]: field@crate::types::beta::messages::BetaDocumentBlock::citations
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaCitationConfig {
    /// The `enabled` field.
    #[wire(default = "false")]
    pub enabled: bool,
    pub(crate) rest: Rest,
}

/// Carried by the [`BetaTextCitation::ContentBlockLocation`] and [`BetaCitationsDeltaCitation::ContentBlockLocation`] variants.
///
/// On the wire: a JSON object with `"type": "content_block_location"`.
///
/// [`BetaTextCitation::ContentBlockLocation`]: variant@crate::types::beta::messages::BetaTextCitation::ContentBlockLocation
/// [`BetaCitationsDeltaCitation::ContentBlockLocation`]: variant@crate::types::beta::messages::BetaCitationsDeltaCitation::ContentBlockLocation
#[derive(Clone, Object)]
#[wire(reply, tag = "content_block_location")]
#[non_exhaustive]
pub struct BetaCitationContentBlockLocation {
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

/// Carried by the [`BetaTextCitationParam::ContentBlockLocation`] variant.
///
/// On the wire: a JSON object with `"type": "content_block_location"`.
///
/// [`BetaTextCitationParam::ContentBlockLocation`]: variant@crate::types::beta::messages::BetaTextCitationParam::ContentBlockLocation
#[derive(Clone, Object)]
#[wire(request, tag = "content_block_location")]
#[non_exhaustive]
pub struct BetaCitationContentBlockLocationParam {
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

/// A builder for [`BetaCitationContentBlockLocationParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `cited_text`
/// - `document_index`
/// - `document_title`
/// - `end_block_index`
/// - `start_block_index`
#[must_use]
pub struct BetaCitationContentBlockLocationParamBuilder<_S>(
    BetaCitationContentBlockLocationParam,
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

    impl BetaCitationContentBlockLocationParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaCitationContentBlockLocationParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaCitationContentBlockLocationParamBuilder<(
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
            BetaCitationContentBlockLocationParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4, _S5>
    BetaCitationContentBlockLocationParamBuilder<(_S1, _S2, _S3, _S4, _S5)>
{
    /// The full text of the cited block range, concatenated.
    #[inline]
    pub fn cited_text(
        mut self,
        value: impl Into<String>,
    ) -> BetaCitationContentBlockLocationParamBuilder<(Set, _S2, _S3, _S4, _S5)> {
        self.0.cited_text = value.into();
        BetaCitationContentBlockLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`document_index`](field@BetaCitationContentBlockLocationParam::document_index).
    #[inline]
    pub fn document_index(
        mut self,
        value: i64,
    ) -> BetaCitationContentBlockLocationParamBuilder<(_S1, Set, _S3, _S4, _S5)> {
        self.0.document_index = value;
        BetaCitationContentBlockLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`document_title`](field@BetaCitationContentBlockLocationParam::document_title).
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn document_title(
        mut self,
        value: impl crate::types::TextOrNull,
    ) -> BetaCitationContentBlockLocationParamBuilder<(_S1, _S2, Set, _S4, _S5)> {
        self.0.document_title = value.into_option();
        BetaCitationContentBlockLocationParamBuilder(self.0, PhantomData)
    }

    /// Exclusive 0-based end index of the cited block range in the source's `content` array.
    #[inline]
    pub fn end_block_index(
        mut self,
        value: i64,
    ) -> BetaCitationContentBlockLocationParamBuilder<(_S1, _S2, _S3, Set, _S5)> {
        self.0.end_block_index = value;
        BetaCitationContentBlockLocationParamBuilder(self.0, PhantomData)
    }

    /// 0-based index of the first cited block in the source's `content` array.
    #[inline]
    pub fn start_block_index(
        mut self,
        value: i64,
    ) -> BetaCitationContentBlockLocationParamBuilder<(_S1, _S2, _S3, _S4, Set)> {
        self.0.start_block_index = value;
        BetaCitationContentBlockLocationParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaCitationContentBlockLocationParam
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

impl<_S> BetaCitationContentBlockLocationParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaCitationContentBlockLocationParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaCitationContentBlockLocationParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaCitationContentBlockLocationParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaCitationContentBlockLocationParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
///
/// These fields are dropped: `file_id`.
impl From<BetaCitationContentBlockLocation> for BetaCitationContentBlockLocationParam {
    #[inline]
    fn from(value: BetaCitationContentBlockLocation) -> Self {
        crate::wire::promote_unknown_fields(Self {
            cited_text: value.cited_text,
            document_index: value.document_index,
            document_title: value.document_title,
            end_block_index: value.end_block_index,
            start_block_index: value.start_block_index,
            rest: value
                .rest
                .convert(BetaCitationContentBlockLocation::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`BetaTextCitation::PageLocation`] and [`BetaCitationsDeltaCitation::PageLocation`] variants.
///
/// On the wire: a JSON object with `"type": "page_location"`.
///
/// [`BetaTextCitation::PageLocation`]: variant@crate::types::beta::messages::BetaTextCitation::PageLocation
/// [`BetaCitationsDeltaCitation::PageLocation`]: variant@crate::types::beta::messages::BetaCitationsDeltaCitation::PageLocation
#[derive(Clone, Object)]
#[wire(reply, tag = "page_location")]
#[non_exhaustive]
pub struct BetaCitationPageLocation {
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

/// Carried by the [`BetaTextCitationParam::PageLocation`] variant.
///
/// On the wire: a JSON object with `"type": "page_location"`.
///
/// [`BetaTextCitationParam::PageLocation`]: variant@crate::types::beta::messages::BetaTextCitationParam::PageLocation
#[derive(Clone, Object)]
#[wire(request, tag = "page_location")]
#[non_exhaustive]
pub struct BetaCitationPageLocationParam {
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

/// A builder for [`BetaCitationPageLocationParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `cited_text`
/// - `document_index`
/// - `document_title`
/// - `end_page_number`
/// - `start_page_number`
#[must_use]
pub struct BetaCitationPageLocationParamBuilder<_S>(
    BetaCitationPageLocationParam,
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
    pub enum end_page_number {}

    #[derive(Debug)]
    pub enum start_page_number {}

    impl BetaCitationPageLocationParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaCitationPageLocationParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaCitationPageLocationParamBuilder<(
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
            BetaCitationPageLocationParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4, _S5> BetaCitationPageLocationParamBuilder<(_S1, _S2, _S3, _S4, _S5)> {
    /// Sets [`cited_text`](field@BetaCitationPageLocationParam::cited_text).
    #[inline]
    pub fn cited_text(
        mut self,
        value: impl Into<String>,
    ) -> BetaCitationPageLocationParamBuilder<(Set, _S2, _S3, _S4, _S5)> {
        self.0.cited_text = value.into();
        BetaCitationPageLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`document_index`](field@BetaCitationPageLocationParam::document_index).
    #[inline]
    pub fn document_index(
        mut self,
        value: i64,
    ) -> BetaCitationPageLocationParamBuilder<(_S1, Set, _S3, _S4, _S5)> {
        self.0.document_index = value;
        BetaCitationPageLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`document_title`](field@BetaCitationPageLocationParam::document_title).
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn document_title(
        mut self,
        value: impl crate::types::TextOrNull,
    ) -> BetaCitationPageLocationParamBuilder<(_S1, _S2, Set, _S4, _S5)> {
        self.0.document_title = value.into_option();
        BetaCitationPageLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`end_page_number`](field@BetaCitationPageLocationParam::end_page_number).
    #[inline]
    pub fn end_page_number(
        mut self,
        value: i64,
    ) -> BetaCitationPageLocationParamBuilder<(_S1, _S2, _S3, Set, _S5)> {
        self.0.end_page_number = value;
        BetaCitationPageLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`start_page_number`](field@BetaCitationPageLocationParam::start_page_number).
    #[inline]
    pub fn start_page_number(
        mut self,
        value: i64,
    ) -> BetaCitationPageLocationParamBuilder<(_S1, _S2, _S3, _S4, Set)> {
        self.0.start_page_number = value;
        BetaCitationPageLocationParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaCitationPageLocationParam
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

impl<_S> BetaCitationPageLocationParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaCitationPageLocationParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaCitationPageLocationParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaCitationPageLocationParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaCitationPageLocationParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
///
/// These fields are dropped: `file_id`.
impl From<BetaCitationPageLocation> for BetaCitationPageLocationParam {
    #[inline]
    fn from(value: BetaCitationPageLocation) -> Self {
        crate::wire::promote_unknown_fields(Self {
            cited_text: value.cited_text,
            document_index: value.document_index,
            document_title: value.document_title,
            end_page_number: value.end_page_number,
            start_page_number: value.start_page_number,
            rest: value
                .rest
                .convert(BetaCitationPageLocation::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`BetaTextCitation::SearchResultLocation`] and [`BetaCitationsDeltaCitation::SearchResultLocation`] variants.
///
/// On the wire: a JSON object with `"type": "search_result_location"`.
///
/// [`BetaTextCitation::SearchResultLocation`]: variant@crate::types::beta::messages::BetaTextCitation::SearchResultLocation
/// [`BetaCitationsDeltaCitation::SearchResultLocation`]: variant@crate::types::beta::messages::BetaCitationsDeltaCitation::SearchResultLocation
#[derive(Clone, Object)]
#[wire(reply, tag = "search_result_location")]
#[non_exhaustive]
pub struct BetaCitationSearchResultLocation {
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

/// Carried by the [`BetaTextCitationParam::SearchResultLocation`] variant.
///
/// On the wire: a JSON object with `"type": "search_result_location"`.
///
/// [`BetaTextCitationParam::SearchResultLocation`]: variant@crate::types::beta::messages::BetaTextCitationParam::SearchResultLocation
#[derive(Clone, Object)]
#[wire(request, tag = "search_result_location")]
#[non_exhaustive]
pub struct BetaCitationSearchResultLocationParam {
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

/// A builder for [`BetaCitationSearchResultLocationParam`].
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
pub struct BetaCitationSearchResultLocationParamBuilder<_S>(
    BetaCitationSearchResultLocationParam,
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

    impl BetaCitationSearchResultLocationParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaCitationSearchResultLocationParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaCitationSearchResultLocationParamBuilder<(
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
            BetaCitationSearchResultLocationParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4, _S5, _S6>
    BetaCitationSearchResultLocationParamBuilder<(_S1, _S2, _S3, _S4, _S5, _S6)>
{
    /// The full text of the cited block range, concatenated.
    #[inline]
    pub fn cited_text(
        mut self,
        value: impl Into<String>,
    ) -> BetaCitationSearchResultLocationParamBuilder<(Set, _S2, _S3, _S4, _S5, _S6)> {
        self.0.cited_text = value.into();
        BetaCitationSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Exclusive 0-based end index of the cited block range in the source's `content` array.
    #[inline]
    pub fn end_block_index(
        mut self,
        value: i64,
    ) -> BetaCitationSearchResultLocationParamBuilder<(_S1, Set, _S3, _S4, _S5, _S6)> {
        self.0.end_block_index = value;
        BetaCitationSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// 0-based index of the cited search result among all `search_result` content blocks in the request,
    /// in the order they appear across messages and tool results.
    #[inline]
    pub fn search_result_index(
        mut self,
        value: i64,
    ) -> BetaCitationSearchResultLocationParamBuilder<(_S1, _S2, Set, _S4, _S5, _S6)> {
        self.0.search_result_index = value;
        BetaCitationSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`source`](field@BetaCitationSearchResultLocationParam::source).
    #[inline]
    pub fn source(
        mut self,
        value: impl Into<String>,
    ) -> BetaCitationSearchResultLocationParamBuilder<(_S1, _S2, _S3, Set, _S5, _S6)> {
        self.0.source = value.into();
        BetaCitationSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// 0-based index of the first cited block in the source's `content` array.
    #[inline]
    pub fn start_block_index(
        mut self,
        value: i64,
    ) -> BetaCitationSearchResultLocationParamBuilder<(_S1, _S2, _S3, _S4, Set, _S6)> {
        self.0.start_block_index = value;
        BetaCitationSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`title`](field@BetaCitationSearchResultLocationParam::title).
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn title(
        mut self,
        value: impl crate::types::TextOrNull,
    ) -> BetaCitationSearchResultLocationParamBuilder<(_S1, _S2, _S3, _S4, _S5, Set)> {
        self.0.title = value.into_option();
        BetaCitationSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaCitationSearchResultLocationParam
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

impl<_S> BetaCitationSearchResultLocationParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaCitationSearchResultLocationParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaCitationSearchResultLocationParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaCitationSearchResultLocationParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaCitationSearchResultLocationParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaCitationSearchResultLocation> for BetaCitationSearchResultLocationParam {
    #[inline]
    fn from(value: BetaCitationSearchResultLocation) -> Self {
        crate::wire::promote_unknown_fields(Self {
            cited_text: value.cited_text,
            end_block_index: value.end_block_index,
            search_result_index: value.search_result_index,
            source: value.source,
            start_block_index: value.start_block_index,
            title: value.title,
            rest: value
                .rest
                .convert(BetaCitationSearchResultLocation::SHAPE, Self::SHAPE),
        })
    }
}

/// Carried by the [`BetaTextCitationParam::WebSearchResultLocation`] variant.
///
/// On the wire: a JSON object with `"type": "web_search_result_location"`.
///
/// [`BetaTextCitationParam::WebSearchResultLocation`]: variant@crate::types::beta::messages::BetaTextCitationParam::WebSearchResultLocation
#[derive(Clone, Object)]
#[wire(request, tag = "web_search_result_location")]
#[non_exhaustive]
pub struct BetaCitationWebSearchResultLocationParam {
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

/// A builder for [`BetaCitationWebSearchResultLocationParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `cited_text`
/// - `encrypted_index`
/// - `title`
/// - `url`
#[must_use]
pub struct BetaCitationWebSearchResultLocationParamBuilder<_S>(
    BetaCitationWebSearchResultLocationParam,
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

    impl BetaCitationWebSearchResultLocationParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaCitationWebSearchResultLocationParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaCitationWebSearchResultLocationParamBuilder<(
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
            BetaCitationWebSearchResultLocationParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4> BetaCitationWebSearchResultLocationParamBuilder<(_S1, _S2, _S3, _S4)> {
    /// Sets [`cited_text`](field@BetaCitationWebSearchResultLocationParam::cited_text).
    #[inline]
    pub fn cited_text(
        mut self,
        value: impl Into<String>,
    ) -> BetaCitationWebSearchResultLocationParamBuilder<(Set, _S2, _S3, _S4)> {
        self.0.cited_text = value.into();
        BetaCitationWebSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`encrypted_index`](field@BetaCitationWebSearchResultLocationParam::encrypted_index).
    #[inline]
    pub fn encrypted_index(
        mut self,
        value: impl Into<String>,
    ) -> BetaCitationWebSearchResultLocationParamBuilder<(_S1, Set, _S3, _S4)> {
        self.0.encrypted_index = value.into();
        BetaCitationWebSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`title`](field@BetaCitationWebSearchResultLocationParam::title).
    ///
    /// Pass `None` to send `null`.
    #[inline]
    pub fn title(
        mut self,
        value: impl crate::types::TextOrNull,
    ) -> BetaCitationWebSearchResultLocationParamBuilder<(_S1, _S2, Set, _S4)> {
        self.0.title = value.into_option();
        BetaCitationWebSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Sets [`url`](field@BetaCitationWebSearchResultLocationParam::url).
    #[inline]
    pub fn url(
        mut self,
        value: impl Into<String>,
    ) -> BetaCitationWebSearchResultLocationParamBuilder<(_S1, _S2, _S3, Set)> {
        self.0.url = value.into();
        BetaCitationWebSearchResultLocationParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaCitationWebSearchResultLocationParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
    {
        self.0
    }
}

impl<_S> BetaCitationWebSearchResultLocationParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaCitationWebSearchResultLocationParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaCitationWebSearchResultLocationParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaCitationWebSearchResultLocationParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaCitationWebSearchResultLocationParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaCitationsWebSearchResultLocation> for BetaCitationWebSearchResultLocationParam {
    #[inline]
    fn from(value: BetaCitationsWebSearchResultLocation) -> Self {
        crate::wire::promote_unknown_fields(Self {
            cited_text: value.cited_text,
            encrypted_index: value.encrypted_index,
            title: value.title,
            url: value.url,
            rest: value
                .rest
                .convert(BetaCitationsWebSearchResultLocation::SHAPE, Self::SHAPE),
        })
    }
}

/// The type of the [`BetaWebFetchTool20250910::citations`], [`BetaWebFetchTool20260209::citations`],
/// and 4 other `citations` fields.
///
/// [`BetaWebFetchTool20250910::citations`]: field@crate::types::beta::messages::BetaWebFetchTool20250910::citations
/// [`BetaWebFetchTool20260209::citations`]: field@crate::types::beta::messages::BetaWebFetchTool20260209::citations
#[derive(Clone, Default, Object)]
#[wire(both)]
#[non_exhaustive]
pub struct BetaCitationsConfigParam {
    /// The `enabled` field.
    pub enabled: Option<bool>,
    pub(crate) rest: Rest,
}

impl BetaCitationsConfigParam {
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
impl From<BetaCitationConfig> for BetaCitationsConfigParam {
    #[inline]
    fn from(value: BetaCitationConfig) -> Self {
        let has_enabled = crate::wire::is_present(&value, "enabled");
        crate::wire::promote_unknown_fields(Self {
            enabled: has_enabled.then_some(value.enabled),
            rest: value.rest.convert(BetaCitationConfig::SHAPE, Self::SHAPE),
        })
    }
}

impl<T: Into<BetaCitationsConfigParam>> From<T> for Nullable<BetaCitationsConfigParam> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

crate::optional::values!(BetaCitationsConfigParam);

/// Carried by the [`BetaContentBlockDelta::Citations`] variant.
///
/// On the wire: a JSON object with `"type": "citations_delta"`.
///
/// [`BetaContentBlockDelta::Citations`]: variant@crate::types::beta::messages::BetaContentBlockDelta::Citations
#[derive(Clone, Object)]
#[wire(reply, tag = "citations_delta")]
#[non_exhaustive]
pub struct BetaCitationsDelta {
    /// The `citation` field.
    #[wire(lazy)]
    pub citation: BetaCitationsDeltaCitation,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaCitationsDelta::citation`] field.
///
/// [`BetaCitationsDelta::citation`]: field@crate::types::beta::messages::BetaCitationsDelta::citation
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaCitationsDeltaCitation {
    /// `"type": "char_location"`
    #[wire("char_location")]
    CharLocation(BetaCitationCharLocation),
    /// `"type": "page_location"`
    #[wire("page_location")]
    PageLocation(BetaCitationPageLocation),
    /// `"type": "content_block_location"`
    #[wire("content_block_location")]
    ContentBlockLocation(BetaCitationContentBlockLocation),
    /// `"type": "web_search_result_location"`
    #[wire("web_search_result_location")]
    WebSearchResultLocation(BetaCitationsWebSearchResultLocation),
    /// `"type": "search_result_location"`
    #[wire("search_result_location")]
    SearchResultLocation(BetaCitationSearchResultLocation),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaCitationsDeltaCitation {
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

impl From<BetaCitationCharLocation> for BetaCitationsDeltaCitation {
    #[inline]
    fn from(value: BetaCitationCharLocation) -> Self {
        Self::CharLocation(value)
    }
}

impl From<BetaCitationPageLocation> for BetaCitationsDeltaCitation {
    #[inline]
    fn from(value: BetaCitationPageLocation) -> Self {
        Self::PageLocation(value)
    }
}

impl From<BetaCitationContentBlockLocation> for BetaCitationsDeltaCitation {
    #[inline]
    fn from(value: BetaCitationContentBlockLocation) -> Self {
        Self::ContentBlockLocation(value)
    }
}

impl From<BetaCitationsWebSearchResultLocation> for BetaCitationsDeltaCitation {
    #[inline]
    fn from(value: BetaCitationsWebSearchResultLocation) -> Self {
        Self::WebSearchResultLocation(value)
    }
}

impl From<BetaCitationSearchResultLocation> for BetaCitationsDeltaCitation {
    #[inline]
    fn from(value: BetaCitationSearchResultLocation) -> Self {
        Self::SearchResultLocation(value)
    }
}

/// Carried by the [`BetaTextCitation::WebSearchResultLocation`] and [`BetaCitationsDeltaCitation::WebSearchResultLocation`] variants.
///
/// On the wire: a JSON object with `"type": "web_search_result_location"`.
///
/// [`BetaTextCitation::WebSearchResultLocation`]: variant@crate::types::beta::messages::BetaTextCitation::WebSearchResultLocation
/// [`BetaCitationsDeltaCitation::WebSearchResultLocation`]: variant@crate::types::beta::messages::BetaCitationsDeltaCitation::WebSearchResultLocation
#[derive(Clone, Object)]
#[wire(reply, tag = "web_search_result_location")]
#[non_exhaustive]
pub struct BetaCitationsWebSearchResultLocation {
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
