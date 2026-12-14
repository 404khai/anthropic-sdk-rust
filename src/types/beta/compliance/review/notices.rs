// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use wire_derive::{Object, StringEnum};

use crate::{
    Timestamp,
    dispatch::RequestParts,
    types::{
        UnknownValue,
        beta::{AnthropicBeta, compliance::review::BetaComplianceReviewOrder},
    },
    wire::Rest,
};

/// A message from Anthropic to an organization about its review cases or about the organization as a
/// whole, such as a request to respond by a date, a warning, or a question. A notice doesn't change
/// after Anthropic sends it.
///
/// On the wire: a JSON object with `"type": "compliance_review_notice"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "compliance_review_notice")]
#[non_exhaustive]
pub struct BetaComplianceReviewNotice {
    /// The unique ID of the notice (`rvn_...`).
    pub id: String,
    /// The IDs of the cases that the notice is about (`rvc_...`). Empty when the notice is about the
    /// whole organization.
    pub case_ids: Vec<String>,
    /// When Anthropic sent the notice.
    pub created_at: Timestamp,
    /// What kind of notice this is.
    #[wire(lazy)]
    pub kind: BetaComplianceReviewNoticeKind,
    /// The text of the notice.
    pub message: String,
    /// The UUID of the organization that the notice is for.
    pub organization_id: String,
    /// The time by which Anthropic asks for an answer. Null when there is no deadline. Missing it changes
    /// nothing on a case, and the time to respond to a case can end before it.
    #[wire(required)]
    pub respond_by: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// The kind of a review notice.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComplianceReviewNoticeKind {
    /// `response_requested` asks you to respond to the cases in `case_ids`. For `warning` and `question`,
    /// `message` explains how to answer if an answer is needed. New values can appear, so accept a value
    /// that you don't know.
    #[wire(rename = "type")]
    pub notice_type: BetaComplianceReviewNoticeKindType,
    pub(crate) rest: Rest,
}

/// `response_requested` asks you to respond to the cases in `case_ids`. For `warning` and `question`,
/// `message` explains how to answer if an answer is needed. New values can appear, so accept a value
/// that you don't know.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaComplianceReviewNoticeKindType {
    /// Wire value: `response_requested`.
    ResponseRequested,
    /// Wire value: `warning`.
    Warning,
    /// Wire value: `question`.
    Question,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaComplianceReviewNoticeKindType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseRequested => "response_requested",
            Self::Warning => "warning",
            Self::Question => "question",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["response_requested", "warning", "question"]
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
            "response_requested" => Some(Self::ResponseRequested),
            "warning" => Some(Self::Warning),
            "question" => Some(Self::Question),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaComplianceReviewNoticeKindType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaComplianceReviewNoticeKindType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaComplianceReviewNoticeKindType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaComplianceReviewNoticeKindType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaComplianceReviewNoticeKindType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaComplianceReviewNoticeKindType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Parameters for [`Notices::list`](crate::resources::beta::compliance::review::notices::Notices::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct NoticeListParams {
    /// Return only notices whose `case_ids` include this case (`rvc_...`). A case that the API key can't
    /// read returns an empty list.
    ///
    /// Sent as the `case_id` query parameter.
    pub case_id: Option<String>,
    /// Return only notices whose `created_at` is after this time.
    ///
    /// Sent as the `created_at[gt]` query parameter.
    pub created_at_gt: Option<Timestamp>,
    /// Return notices whose `created_at` is at or after this time. Notices slightly older than this time
    /// are also returned, so that a poll misses no notice.
    ///
    /// Sent as the `created_at[gte]` query parameter.
    pub created_at_gte: Option<Timestamp>,
    /// Return only notices whose `created_at` is before this time.
    ///
    /// Sent as the `created_at[lt]` query parameter.
    pub created_at_lt: Option<Timestamp>,
    /// Return only notices whose `created_at` is at or before this time.
    ///
    /// Sent as the `created_at[lte]` query parameter.
    pub created_at_lte: Option<Timestamp>,
    /// Number of notices to return per page, between 1 and 100\. Defaults to 20\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Sort direction, by `created_at` and then by `id`. Defaults to `desc`.
    ///
    /// Sent as the `order` query parameter.
    pub order: Option<BetaComplianceReviewOrder>,
    /// Opaque cursor from a previous response's `next_page`. Leave it out to get the first page. A cursor
    /// works only with the filters and sort order of the request that returned it.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl NoticeListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return only notices whose `case_ids` include this case (`rvc_...`). A case that the API key can't
    /// read returns an empty list.
    #[must_use]
    pub fn case_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.case_id = value.into_option();
        self
    }

    /// Return only notices whose `created_at` is after this time.
    #[must_use]
    pub fn created_at_gt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gt = value.into_option();
        self
    }

    /// Return notices whose `created_at` is at or after this time. Notices slightly older than this time
    /// are also returned, so that a poll misses no notice.
    #[must_use]
    pub fn created_at_gte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gte = value.into_option();
        self
    }

    /// Return only notices whose `created_at` is before this time.
    #[must_use]
    pub fn created_at_lt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lt = value.into_option();
        self
    }

    /// Return only notices whose `created_at` is at or before this time.
    #[must_use]
    pub fn created_at_lte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lte = value.into_option();
        self
    }

    /// Number of notices to return per page, between 1 and 100\. Defaults to 20\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Sort direction, by `created_at` and then by `id`. Defaults to `desc`.
    #[must_use]
    pub fn order(mut self, value: impl crate::IntoOption<BetaComplianceReviewOrder>) -> Self {
        self.order = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page`. Leave it out to get the first page. A cursor
    /// works only with the filters and sort order of the request that returned it.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl NoticeListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.compliance.review.notices.list",
                    "/v1/compliance/review/notices",
                )
                .query(&[
                    "case_id",
                    "created_at[gt]",
                    "created_at[gte]",
                    "created_at[lt]",
                    "created_at[lte]",
                    "limit",
                    "order",
                    "page",
                ])
            },
            http::Method::GET,
            "/v1/compliance/review/notices",
        )
        .query("case_id", &self.case_id)
        .query("created_at[gt]", &self.created_at_gt)
        .query("created_at[gte]", &self.created_at_gte)
        .query("created_at[lt]", &self.created_at_lt)
        .query("created_at[lte]", &self.created_at_lte)
        .query("limit", &self.limit)
        .query("order", &self.order)
        .query("page", &self.page)
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
    }
}
