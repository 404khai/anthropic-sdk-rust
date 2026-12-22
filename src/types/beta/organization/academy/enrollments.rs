// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use wire_derive::{Object, StringEnum, Union};

use crate::{
    Timestamp,
    dispatch::RequestParts,
    types::{UnknownValue, UnknownVariant, beta::AnthropicBeta},
    wire::Rest,
};

/// One member's record in one Claude Academy course.
///
/// On the wire: a JSON object with `"type": "academy_enrollment"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "academy_enrollment")]
#[non_exhaustive]
pub struct BetaAcademyEnrollment {
    /// Tagged ID of the enrollment (`acen_` prefix).
    pub id: String,
    /// The member whose enrollment this is. Check `type` before reading the other fields, because other
    /// types can be added.
    #[wire(lazy)]
    pub actor: BetaAcademyEnrollmentActor,
    /// RFC 3339 timestamp of when the member's badge for the course was issued; null while the member
    /// has no badge.
    #[wire(required)]
    pub badge_issued_at: Option<Timestamp>,
    /// ID of the course (`acco_` prefix).
    pub course_id: String,
    /// The course's current title, in English; null when the course is no longer offered to the organization.
    #[wire(required)]
    pub course_title: Option<String>,
    /// RFC 3339 timestamp of when the member first enrolled.
    pub created_at: Timestamp,
    /// How far the member got. Treat a `type` that you do not recognize as not completed.
    #[wire(lazy)]
    pub status: BetaAcademyEnrollmentStatus,
    /// RFC 3339 timestamp of the latest of: when Claude Academy recorded the enrollment, the last change
    /// to `status` or `badge_issued_at`, and when the member moved the enrollment to this organization.
    pub updated_at: Timestamp,
    pub(crate) rest: Rest,
}

/// The type of the [`BetaAcademyEnrollment::actor`] field.
///
/// [`BetaAcademyEnrollment::actor`]: field@crate::types::beta::organization::academy::enrollments::BetaAcademyEnrollment::actor
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaAcademyEnrollmentActor {
    /// The member whose enrollment this is.
    ///
    /// `"type": "user_actor"`
    #[doc(alias = "user_actor")]
    #[wire("user_actor")]
    User(BetaAcademyEnrollmentUserActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaAcademyEnrollmentActor {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::User(_) => "user_actor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaAcademyEnrollmentUserActor> for BetaAcademyEnrollmentActor {
    #[inline]
    fn from(value: BetaAcademyEnrollmentUserActor) -> Self {
        Self::User(value)
    }
}

/// The member has completed the course.
///
/// On the wire: a JSON object with `"type": "completed"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "completed")]
#[non_exhaustive]
pub struct BetaAcademyEnrollmentCompletedStatus {
    /// RFC 3339 timestamp of when the member completed the course; null when the date is not known.
    #[wire(required)]
    pub completed_at: Option<Timestamp>,
    pub(crate) rest: Rest,
}

/// The member has enrolled.
///
/// On the wire: a JSON object with `"type": "enrolled"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "enrolled")]
#[non_exhaustive]
pub struct BetaAcademyEnrollmentEnrolledStatus {
    pub(crate) rest: Rest,
}

/// The member has started a lesson.
///
/// On the wire: a JSON object with `"type": "in_progress"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "in_progress")]
#[non_exhaustive]
pub struct BetaAcademyEnrollmentInProgressStatus {
    pub(crate) rest: Rest,
}

/// The type of the [`BetaAcademyEnrollment::status`] field.
///
/// [`BetaAcademyEnrollment::status`]: field@crate::types::beta::organization::academy::enrollments::BetaAcademyEnrollment::status
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaAcademyEnrollmentStatus {
    /// The member has enrolled.
    ///
    /// `"type": "enrolled"`
    #[wire("enrolled")]
    Enrolled(BetaAcademyEnrollmentEnrolledStatus),
    /// The member has started a lesson.
    ///
    /// `"type": "in_progress"`
    #[wire("in_progress")]
    InProgress(BetaAcademyEnrollmentInProgressStatus),
    /// The member has completed the course.
    ///
    /// `"type": "completed"`
    #[wire("completed")]
    Completed(BetaAcademyEnrollmentCompletedStatus),
    /// The member has withdrawn from the course.
    ///
    /// `"type": "withdrawn"`
    #[wire("withdrawn")]
    Withdrawn(BetaAcademyEnrollmentWithdrawnStatus),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaAcademyEnrollmentStatus {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Enrolled(_) => "enrolled",
            Self::InProgress(_) => "in_progress",
            Self::Completed(_) => "completed",
            Self::Withdrawn(_) => "withdrawn",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaAcademyEnrollmentEnrolledStatus> for BetaAcademyEnrollmentStatus {
    #[inline]
    fn from(value: BetaAcademyEnrollmentEnrolledStatus) -> Self {
        Self::Enrolled(value)
    }
}

impl From<BetaAcademyEnrollmentInProgressStatus> for BetaAcademyEnrollmentStatus {
    #[inline]
    fn from(value: BetaAcademyEnrollmentInProgressStatus) -> Self {
        Self::InProgress(value)
    }
}

impl From<BetaAcademyEnrollmentCompletedStatus> for BetaAcademyEnrollmentStatus {
    #[inline]
    fn from(value: BetaAcademyEnrollmentCompletedStatus) -> Self {
        Self::Completed(value)
    }
}

impl From<BetaAcademyEnrollmentWithdrawnStatus> for BetaAcademyEnrollmentStatus {
    #[inline]
    fn from(value: BetaAcademyEnrollmentWithdrawnStatus) -> Self {
        Self::Withdrawn(value)
    }
}

/// The member whose enrollment this is.
///
/// On the wire: a JSON object with `"type": "user_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user_actor")]
#[non_exhaustive]
pub struct BetaAcademyEnrollmentUserActor {
    /// The member's email address; null if they have no verified one.
    #[wire(required)]
    pub email_address: Option<String>,
    /// Tagged ID of the user (`user_` prefix).
    pub user_id: String,
    pub(crate) rest: Rest,
}

/// The member has withdrawn from the course.
///
/// On the wire: a JSON object with `"type": "withdrawn"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "withdrawn")]
#[non_exhaustive]
pub struct BetaAcademyEnrollmentWithdrawnStatus {
    pub(crate) rest: Rest,
}

/// Sort direction. Defaults to `desc`, newest first.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum EnrollmentListOrder {
    /// Wire value: `asc`.
    Asc,
    /// Wire value: `desc`.
    Desc,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl EnrollmentListOrder {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["asc", "desc"]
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
            "asc" => Some(Self::Asc),
            "desc" => Some(Self::Desc),
            _ => None,
        }
    }
}

impl TryFrom<&str> for EnrollmentListOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for EnrollmentListOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for EnrollmentListOrder {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for EnrollmentListOrder {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for EnrollmentListOrder {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for EnrollmentListOrder {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(EnrollmentListOrder);

/// Timestamp field to sort by. Defaults to `created_at`. Enrollments with the same timestamp are sorted
/// by `id`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum EnrollmentListOrderBy {
    /// Wire value: `created_at`.
    CreatedAt,
    /// Wire value: `updated_at`.
    UpdatedAt,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl EnrollmentListOrderBy {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::CreatedAt => "created_at",
            Self::UpdatedAt => "updated_at",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["created_at", "updated_at"]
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
            "created_at" => Some(Self::CreatedAt),
            "updated_at" => Some(Self::UpdatedAt),
            _ => None,
        }
    }
}

impl TryFrom<&str> for EnrollmentListOrderBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for EnrollmentListOrderBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for EnrollmentListOrderBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for EnrollmentListOrderBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for EnrollmentListOrderBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for EnrollmentListOrderBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(EnrollmentListOrderBy);

/// Parameters for [`Enrollments::list`](crate::resources::beta::organization::academy::enrollments::Enrollments::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct EnrollmentListParams {
    /// Number of items to return per page.
    ///
    /// Defaults to `20`. Ranges from `1` to `1000`.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i64>,
    /// Sort direction. Defaults to `desc`, newest first.
    ///
    /// Sent as the `order` query parameter.
    pub order: Option<EnrollmentListOrder>,
    /// Timestamp field to sort by. Defaults to `created_at`. Enrollments with the same timestamp are
    /// sorted by `id`.
    ///
    /// Sent as the `order_by` query parameter.
    pub order_by: Option<EnrollmentListOrderBy>,
    /// Optionally set to the `next_page` token from the previous response.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Filter by `updated_at`, as an RFC 3339 timestamp. Set `order_by=updated_at` too. You can combine
    /// \[gte\], \[gt\], \[lte\] and \[lt\]. \[gte\] and \[gt\] also return enrollments updated slightly
    /// before the timestamp.
    ///
    /// Sent as the `updated_at[gt]` query parameter.
    pub updated_at_gt: Option<Timestamp>,
    /// Filter by `updated_at`, as an RFC 3339 timestamp. Set `order_by=updated_at` too. You can combine
    /// \[gte\], \[gt\], \[lte\] and \[lt\]. \[gte\] and \[gt\] also return enrollments updated slightly
    /// before the timestamp.
    ///
    /// Sent as the `updated_at[gte]` query parameter.
    pub updated_at_gte: Option<Timestamp>,
    /// Filter by `updated_at`, as an RFC 3339 timestamp. Set `order_by=updated_at` too. You can combine
    /// \[gte\], \[gt\], \[lte\] and \[lt\]. \[gte\] and \[gt\] also return enrollments updated slightly
    /// before the timestamp.
    ///
    /// Sent as the `updated_at[lt]` query parameter.
    pub updated_at_lt: Option<Timestamp>,
    /// Filter by `updated_at`, as an RFC 3339 timestamp. Set `order_by=updated_at` too. You can combine
    /// \[gte\], \[gt\], \[lte\] and \[lt\]. \[gte\] and \[gt\] also return enrollments updated slightly
    /// before the timestamp.
    ///
    /// Sent as the `updated_at[lte]` query parameter.
    pub updated_at_lte: Option<Timestamp>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl EnrollmentListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of items to return per page.
    ///
    /// See the [`limit`](field@Self::limit) field for details.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i64>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Sort direction. Defaults to `desc`, newest first.
    #[must_use]
    pub fn order(mut self, value: impl crate::IntoOption<EnrollmentListOrder>) -> Self {
        self.order = value.into_option();
        self
    }

    /// Timestamp field to sort by. Defaults to `created_at`. Enrollments with the same timestamp are
    /// sorted by `id`.
    #[must_use]
    pub fn order_by(mut self, value: impl crate::IntoOption<EnrollmentListOrderBy>) -> Self {
        self.order_by = value.into_option();
        self
    }

    /// Optionally set to the `next_page` token from the previous response.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Filter by `updated_at`, as an RFC 3339 timestamp. Set `order_by=updated_at` too. You can combine
    /// \[gte\], \[gt\], \[lte\] and \[lt\]. \[gte\] and \[gt\] also return enrollments updated slightly
    /// before the timestamp.
    #[must_use]
    pub fn updated_at_gt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.updated_at_gt = value.into_option();
        self
    }

    /// Filter by `updated_at`, as an RFC 3339 timestamp. Set `order_by=updated_at` too. You can combine
    /// \[gte\], \[gt\], \[lte\] and \[lt\]. \[gte\] and \[gt\] also return enrollments updated slightly
    /// before the timestamp.
    #[must_use]
    pub fn updated_at_gte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.updated_at_gte = value.into_option();
        self
    }

    /// Filter by `updated_at`, as an RFC 3339 timestamp. Set `order_by=updated_at` too. You can combine
    /// \[gte\], \[gt\], \[lte\] and \[lt\]. \[gte\] and \[gt\] also return enrollments updated slightly
    /// before the timestamp.
    #[must_use]
    pub fn updated_at_lt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.updated_at_lt = value.into_option();
        self
    }

    /// Filter by `updated_at`, as an RFC 3339 timestamp. Set `order_by=updated_at` too. You can combine
    /// \[gte\], \[gt\], \[lte\] and \[lt\]. \[gte\] and \[gt\] also return enrollments updated slightly
    /// before the timestamp.
    #[must_use]
    pub fn updated_at_lte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.updated_at_lte = value.into_option();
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

impl EnrollmentListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.organization.academy.enrollments.list",
                    "/v1/organizations/academy/enrollments",
                )
                .query(&[
                    "limit",
                    "order",
                    "order_by",
                    "page",
                    "updated_at[gt]",
                    "updated_at[gte]",
                    "updated_at[lt]",
                    "updated_at[lte]",
                ])
            },
            http::Method::GET,
            "/v1/organizations/academy/enrollments",
        )
        .query("limit", &self.limit)
        .query("order", &self.order)
        .query("order_by", &self.order_by)
        .query("page", &self.page)
        .query("updated_at[gt]", &self.updated_at_gt)
        .query("updated_at[gte]", &self.updated_at_gte)
        .query("updated_at[lt]", &self.updated_at_lt)
        .query("updated_at[lte]", &self.updated_at_lte)
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
    }
}
