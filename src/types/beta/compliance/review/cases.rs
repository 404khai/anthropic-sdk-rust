// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{borrow::Borrow, marker::PhantomData};

use serde_json::Value;
use wire_derive::{Object, StringEnum, Union};

use crate::{
    IntoParams, Nullable, Timestamp,
    builder::{IsSet, Set, Unset},
    dispatch::RequestParts,
    types::{
        UnknownValue, UnknownVariant,
        beta::{AnthropicBeta, compliance::review::BetaComplianceReviewOrder},
    },
    wire::{Rest, Wire},
};

/// A record of an organization's messages that Anthropic flagged and sent to the organization to review.
/// It lists the messages by ID and doesn't include their content.
///
/// On the wire: a JSON object with `"type": "compliance_review_case"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "compliance_review_case")]
#[non_exhaustive]
pub struct BetaComplianceReviewCase {
    /// The unique ID of the case (`rvc_...`).
    pub id: String,
    /// When Anthropic sent the case. The time you have to respond starts here.
    pub created_at: Timestamp,
    /// The action that Anthropic took before it sent the case. Null when none of this field's types applied
    /// to the case at that time.
    #[wire(required, lazy)]
    pub enforcement_action: Option<BetaComplianceReviewEnforcementAction>,
    /// The UUID of the organization that sent the flagged messages, which the case belongs to.
    pub organization_id: String,
    /// Anthropic's labels for why the messages were flagged, such as `cyber` or `fraud`. There is at
    /// least one. New values can appear, so accept a value that you don't know.
    pub policy_categories: Vec<BetaComplianceReviewPolicyCategory>,
    /// Whether Anthropic is still waiting for a response.
    #[wire(lazy)]
    pub status: BetaComplianceReviewCaseStatus,
    /// The flagged messages. There is at least one, and the list isn't paginated.
    #[wire(lazy)]
    pub transcripts: Vec<BetaComplianceReviewTranscript>,
    /// When the case last changed. It changes when Anthropic sends the case, when the case closes, and
    /// when Anthropic sends a notice about the case.
    pub updated_at: Timestamp,
    /// The ID of the workspace that sent the flagged messages (`wrkspc_...`). Null when the messages
    /// have no workspace, and it can be null for the default workspace.
    #[wire(required)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaComplianceReviewCase {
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

/// Why a review case closed.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComplianceReviewCaseCloseReason {
    /// `responded` means that Anthropic recorded a response. `window_ended` means that the time to respond
    /// ended with no response. `ended_by_anthropic` means that Anthropic ended the case before that time
    /// was over. New values can appear, so accept a value that you don't know.
    #[wire(rename = "type")]
    pub reason_type: BetaComplianceReviewCaseCloseReasonType,
    pub(crate) rest: Rest,
}

/// `responded` means that Anthropic recorded a response. `window_ended` means that the time to respond
/// ended with no response. `ended_by_anthropic` means that Anthropic ended the case before that time
/// was over. New values can appear, so accept a value that you don't know.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaComplianceReviewCaseCloseReasonType {
    /// Wire value: `responded`.
    Responded,
    /// Wire value: `window_ended`.
    WindowEnded,
    /// Wire value: `ended_by_anthropic`.
    EndedByAnthropic,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaComplianceReviewCaseCloseReasonType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Responded => "responded",
            Self::WindowEnded => "window_ended",
            Self::EndedByAnthropic => "ended_by_anthropic",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["responded", "window_ended", "ended_by_anthropic"]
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
            "responded" => Some(Self::Responded),
            "window_ended" => Some(Self::WindowEnded),
            "ended_by_anthropic" => Some(Self::EndedByAnthropic),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaComplianceReviewCaseCloseReasonType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaComplianceReviewCaseCloseReasonType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaComplianceReviewCaseCloseReasonType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaComplianceReviewCaseCloseReasonType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaComplianceReviewCaseCloseReasonType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaComplianceReviewCaseCloseReasonType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Anthropic has stopped waiting for a response. A closed case stays closed.
///
/// On the wire: a JSON object with `"type": "closed"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "closed")]
#[non_exhaustive]
pub struct BetaComplianceReviewCaseClosed {
    /// Why the case closed. It doesn't change afterwards.
    #[wire(lazy)]
    pub reason: BetaComplianceReviewCaseCloseReason,
    pub(crate) rest: Rest,
}

/// Anthropic is waiting for a response to the case.
///
/// On the wire: a JSON object with `"type": "open"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "open")]
#[non_exhaustive]
pub struct BetaComplianceReviewCaseOpen {
    pub(crate) rest: Rest,
}

/// The field that a list of review cases is sorted by: `created_at` or `updated_at`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaComplianceReviewCaseOrderBy {
    /// Sort by when Anthropic sent the case.
    ///
    /// Wire value: `created_at`.
    CreatedAt,
    /// Sort by when the case last changed.
    ///
    /// Wire value: `updated_at`.
    UpdatedAt,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaComplianceReviewCaseOrderBy {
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

impl TryFrom<&str> for BetaComplianceReviewCaseOrderBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaComplianceReviewCaseOrderBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaComplianceReviewCaseOrderBy {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaComplianceReviewCaseOrderBy {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaComplianceReviewCaseOrderBy {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaComplianceReviewCaseOrderBy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaComplianceReviewCaseOrderBy);

/// The status of a review case.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaComplianceReviewCaseStatus {
    /// Anthropic is waiting for a response to the case.
    ///
    /// `"type": "open"`
    #[wire("open")]
    Open(BetaComplianceReviewCaseOpen),
    /// Anthropic has stopped waiting for a response. A closed case stays closed.
    ///
    /// `"type": "closed"`
    #[wire("closed")]
    Closed(BetaComplianceReviewCaseClosed),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaComplianceReviewCaseStatus {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Open(_) => "open",
            Self::Closed(_) => "closed",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaComplianceReviewCaseOpen> for BetaComplianceReviewCaseStatus {
    #[inline]
    fn from(value: BetaComplianceReviewCaseOpen) -> Self {
        Self::Open(value)
    }
}

impl From<BetaComplianceReviewCaseClosed> for BetaComplianceReviewCaseStatus {
    #[inline]
    fn from(value: BetaComplianceReviewCaseClosed) -> Self {
        Self::Closed(value)
    }
}

/// A review case status to filter by: `open` or `closed`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaComplianceReviewCaseStatusFilter {
    /// Cases that Anthropic is waiting for a response to.
    ///
    /// Wire value: `open`.
    Open,
    /// Cases that Anthropic has stopped waiting on.
    ///
    /// Wire value: `closed`.
    Closed,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaComplianceReviewCaseStatusFilter {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Open => "open",
            Self::Closed => "closed",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["open", "closed"]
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
            "open" => Some(Self::Open),
            "closed" => Some(Self::Closed),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaComplianceReviewCaseStatusFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaComplianceReviewCaseStatusFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaComplianceReviewCaseStatusFilter {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaComplianceReviewCaseStatusFilter {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaComplianceReviewCaseStatusFilter {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaComplianceReviewCaseStatusFilter {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaComplianceReviewCaseStatusFilter);

/// A conclusion on flagged messages: `violation` or `no_violation`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaComplianceReviewDetermination {
    /// The messages violated a policy.
    ///
    /// Wire value: `violation`.
    Violation,
    /// The messages violated no policy.
    ///
    /// Wire value: `no_violation`.
    NoViolation,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaComplianceReviewDetermination {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Violation => "violation",
            Self::NoViolation => "no_violation",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["violation", "no_violation"]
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
            "violation" => Some(Self::Violation),
            "no_violation" => Some(Self::NoViolation),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaComplianceReviewDetermination {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaComplianceReviewDetermination {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaComplianceReviewDetermination {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaComplianceReviewDetermination {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaComplianceReviewDetermination {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaComplianceReviewDetermination {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// An action that Anthropic took on the flagged traffic. New types can appear, so accept a type that
/// you don't know.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaComplianceReviewEnforcementAction {
    /// At least one listed message ended in a refusal.
    ///
    /// `"type": "refusal"`
    #[wire("refusal")]
    Refusal(BetaComplianceReviewRefusalAction),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaComplianceReviewEnforcementAction {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Refusal(_) => "refusal",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaComplianceReviewRefusalAction> for BetaComplianceReviewEnforcementAction {
    #[inline]
    fn from(value: BetaComplianceReviewRefusalAction) -> Self {
        Self::Refusal(value)
    }
}

/// Anthropic's label for why messages were flagged. `radnuc` is radiological or nuclear weapons, `cgw`
/// is conventional weapons, `mgw` is military-grade weapons systems, `io` is influence operations, and
/// `frontier_llm` is use of the model to accelerate frontier AI research and development in restricted
/// ways. `benign` means reviewed and found within acceptable use, and `undetermined` means that the
/// reviewed records do not support a category judgment. New values can appear, so accept a value that
/// you don't know.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaComplianceReviewPolicyCategory {
    /// Wire value: `cyber`.
    Cyber,
    /// Wire value: `bio`.
    Bio,
    /// Wire value: `chem`.
    Chem,
    /// Wire value: `radnuc`.
    Radnuc,
    /// Wire value: `cgw`.
    Cgw,
    /// Wire value: `mgw`.
    Mgw,
    /// Wire value: `io`.
    Io,
    /// Wire value: `fraud`.
    Fraud,
    /// Wire value: `violent_extremism`.
    ViolentExtremism,
    /// Wire value: `surveillance`.
    Surveillance,
    /// Wire value: `human_exploitation`.
    HumanExploitation,
    /// Wire value: `self_harm`.
    SelfHarm,
    /// Wire value: `adult_content`.
    AdultContent,
    /// Wire value: `reasoning_extraction`.
    ReasoningExtraction,
    /// Wire value: `frontier_llm`.
    FrontierLlm,
    /// Wire value: `compromised_key`.
    CompromisedKey,
    /// Wire value: `benign`.
    Benign,
    /// Wire value: `other`.
    Other,
    /// Wire value: `undetermined`.
    Undetermined,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaComplianceReviewPolicyCategory {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Cyber => "cyber",
            Self::Bio => "bio",
            Self::Chem => "chem",
            Self::Radnuc => "radnuc",
            Self::Cgw => "cgw",
            Self::Mgw => "mgw",
            Self::Io => "io",
            Self::Fraud => "fraud",
            Self::ViolentExtremism => "violent_extremism",
            Self::Surveillance => "surveillance",
            Self::HumanExploitation => "human_exploitation",
            Self::SelfHarm => "self_harm",
            Self::AdultContent => "adult_content",
            Self::ReasoningExtraction => "reasoning_extraction",
            Self::FrontierLlm => "frontier_llm",
            Self::CompromisedKey => "compromised_key",
            Self::Benign => "benign",
            Self::Other => "other",
            Self::Undetermined => "undetermined",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "cyber",
            "bio",
            "chem",
            "radnuc",
            "cgw",
            "mgw",
            "io",
            "fraud",
            "violent_extremism",
            "surveillance",
            "human_exploitation",
            "self_harm",
            "adult_content",
            "reasoning_extraction",
            "frontier_llm",
            "compromised_key",
            "benign",
            "other",
            "undetermined",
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
            "cyber" => Some(Self::Cyber),
            "bio" => Some(Self::Bio),
            "chem" => Some(Self::Chem),
            "radnuc" => Some(Self::Radnuc),
            "cgw" => Some(Self::Cgw),
            "mgw" => Some(Self::Mgw),
            "io" => Some(Self::Io),
            "fraud" => Some(Self::Fraud),
            "violent_extremism" => Some(Self::ViolentExtremism),
            "surveillance" => Some(Self::Surveillance),
            "human_exploitation" => Some(Self::HumanExploitation),
            "self_harm" => Some(Self::SelfHarm),
            "adult_content" => Some(Self::AdultContent),
            "reasoning_extraction" => Some(Self::ReasoningExtraction),
            "frontier_llm" => Some(Self::FrontierLlm),
            "compromised_key" => Some(Self::CompromisedKey),
            "benign" => Some(Self::Benign),
            "other" => Some(Self::Other),
            "undetermined" => Some(Self::Undetermined),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaComplianceReviewPolicyCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaComplianceReviewPolicyCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaComplianceReviewPolicyCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaComplianceReviewPolicyCategory {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaComplianceReviewPolicyCategory {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaComplianceReviewPolicyCategory {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// At least one listed message ended in a refusal.
///
/// On the wire: a JSON object with `"type": "refusal"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "refusal")]
#[non_exhaustive]
pub struct BetaComplianceReviewRefusalAction {
    pub(crate) rest: Rest,
}

/// One flagged message of a review case.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaComplianceReviewTranscript {
    /// The ID of the flagged message.
    pub item_id: String,
    /// The ID of the user profile that the message belongs to. Null when the message belongs to none,
    /// or when the profile can no longer be looked up.
    #[wire(required)]
    pub user_profile_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Your conclusion on one message of a review case.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaComplianceReviewVerdictParam {
    /// Your conclusion on this message.
    pub determination: BetaComplianceReviewDetermination,
    /// The `item_id` of one of the case's `transcripts`.
    pub item_id: String,
    /// The policy category that this message violated, from the values that the request's `policy_categories`
    /// accepts. Optional with `violation`. Leave it out with `no_violation`.
    pub policy_category: Nullable<BetaComplianceReviewViolatedPolicyCategory>,
    pub(crate) rest: Rest,
}

impl BetaComplianceReviewVerdictParam {
    /// The policy category that this message violated, from the values that the request's `policy_categories`
    /// accepts. Optional with `violation`. Leave it out with `no_violation`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn policy_category(
        mut self,
        value: impl crate::IntoNullable<BetaComplianceReviewViolatedPolicyCategory>,
    ) -> Self {
        self.policy_category = value.into();
        self
    }
}

/// A builder for [`BetaComplianceReviewVerdictParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `item_id`
/// - `determination`
#[must_use]
pub struct BetaComplianceReviewVerdictParamBuilder<_S>(
    BetaComplianceReviewVerdictParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum item_id {}

    #[derive(Debug)]
    pub enum determination {}

    impl BetaComplianceReviewVerdictParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaComplianceReviewVerdictParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaComplianceReviewVerdictParamBuilder<(Unset<item_id>, Unset<determination>)> {
            let blank = Self {
                determination: Wire::empty(),
                item_id: Wire::empty(),
                policy_category: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaComplianceReviewVerdictParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaComplianceReviewVerdictParamBuilder<(_S1, _S2)> {
    /// Your conclusion on this message.
    #[inline]
    pub fn determination(
        mut self,
        value: impl Into<BetaComplianceReviewDetermination>,
    ) -> BetaComplianceReviewVerdictParamBuilder<(_S1, Set)> {
        self.0.determination = value.into();
        BetaComplianceReviewVerdictParamBuilder(self.0, PhantomData)
    }

    /// The `item_id` of one of the case's `transcripts`.
    #[inline]
    pub fn item_id(
        mut self,
        value: impl Into<String>,
    ) -> BetaComplianceReviewVerdictParamBuilder<(Set, _S2)> {
        self.0.item_id = value.into();
        BetaComplianceReviewVerdictParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaComplianceReviewVerdictParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaComplianceReviewVerdictParamBuilder<_S> {
    /// The policy category that this message violated, from the values that the request's `policy_categories`
    /// accepts. Optional with `violation`. Leave it out with `no_violation`.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[inline]
    pub fn policy_category(
        mut self,
        value: impl crate::IntoNullable<BetaComplianceReviewViolatedPolicyCategory>,
    ) -> Self {
        self.0 = self.0.policy_category(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaComplianceReviewVerdictParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaComplianceReviewVerdictParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaComplianceReviewVerdictParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaComplianceReviewVerdictParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// A policy category that you can report as violated. `radnuc` is radiological or nuclear weapons, `cgw`
/// is conventional weapons, `mgw` is military-grade weapons systems, `io` is influence operations, and
/// `frontier_llm` is use of the model to accelerate frontier AI research and development in restricted ways.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaComplianceReviewViolatedPolicyCategory {
    /// Wire value: `cyber`.
    Cyber,
    /// Wire value: `bio`.
    Bio,
    /// Wire value: `chem`.
    Chem,
    /// Wire value: `radnuc`.
    Radnuc,
    /// Wire value: `cgw`.
    Cgw,
    /// Wire value: `mgw`.
    Mgw,
    /// Wire value: `io`.
    Io,
    /// Wire value: `fraud`.
    Fraud,
    /// Wire value: `violent_extremism`.
    ViolentExtremism,
    /// Wire value: `surveillance`.
    Surveillance,
    /// Wire value: `human_exploitation`.
    HumanExploitation,
    /// Wire value: `self_harm`.
    SelfHarm,
    /// Wire value: `adult_content`.
    AdultContent,
    /// Wire value: `reasoning_extraction`.
    ReasoningExtraction,
    /// Wire value: `frontier_llm`.
    FrontierLlm,
    /// Wire value: `compromised_key`.
    CompromisedKey,
    /// Wire value: `other`.
    Other,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaComplianceReviewViolatedPolicyCategory {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Cyber => "cyber",
            Self::Bio => "bio",
            Self::Chem => "chem",
            Self::Radnuc => "radnuc",
            Self::Cgw => "cgw",
            Self::Mgw => "mgw",
            Self::Io => "io",
            Self::Fraud => "fraud",
            Self::ViolentExtremism => "violent_extremism",
            Self::Surveillance => "surveillance",
            Self::HumanExploitation => "human_exploitation",
            Self::SelfHarm => "self_harm",
            Self::AdultContent => "adult_content",
            Self::ReasoningExtraction => "reasoning_extraction",
            Self::FrontierLlm => "frontier_llm",
            Self::CompromisedKey => "compromised_key",
            Self::Other => "other",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "cyber",
            "bio",
            "chem",
            "radnuc",
            "cgw",
            "mgw",
            "io",
            "fraud",
            "violent_extremism",
            "surveillance",
            "human_exploitation",
            "self_harm",
            "adult_content",
            "reasoning_extraction",
            "frontier_llm",
            "compromised_key",
            "other",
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
            "cyber" => Some(Self::Cyber),
            "bio" => Some(Self::Bio),
            "chem" => Some(Self::Chem),
            "radnuc" => Some(Self::Radnuc),
            "cgw" => Some(Self::Cgw),
            "mgw" => Some(Self::Mgw),
            "io" => Some(Self::Io),
            "fraud" => Some(Self::Fraud),
            "violent_extremism" => Some(Self::ViolentExtremism),
            "surveillance" => Some(Self::Surveillance),
            "human_exploitation" => Some(Self::HumanExploitation),
            "self_harm" => Some(Self::SelfHarm),
            "adult_content" => Some(Self::AdultContent),
            "reasoning_extraction" => Some(Self::ReasoningExtraction),
            "frontier_llm" => Some(Self::FrontierLlm),
            "compromised_key" => Some(Self::CompromisedKey),
            "other" => Some(Self::Other),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaComplianceReviewViolatedPolicyCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaComplianceReviewViolatedPolicyCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaComplianceReviewViolatedPolicyCategory {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaComplianceReviewViolatedPolicyCategory {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaComplianceReviewViolatedPolicyCategory {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaComplianceReviewViolatedPolicyCategory {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

impl<T: Into<BetaComplianceReviewViolatedPolicyCategory>> From<T>
    for Nullable<BetaComplianceReviewViolatedPolicyCategory>
{
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Parameters for [`Cases::retrieve`](crate::resources::beta::compliance::review::cases::Cases::retrieve).
///
/// `case_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CaseRetrieveParams {
    /// The ID of the case (`rvc_...`).
    pub case_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl CaseRetrieveParams {
    /// Creates the params from the required `case_id`.
    #[must_use]
    pub fn new(case_id: impl Into<String>) -> Self {
        Self {
            case_id: case_id.into(),
            betas: None,
        }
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

impl IntoParams<CaseRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<CaseRetrieveParams> {
        CaseRetrieveParams::new(self)
    }
}

impl IntoParams<CaseRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<CaseRetrieveParams> {
        CaseRetrieveParams::new(self)
    }
}

impl IntoParams<CaseRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<CaseRetrieveParams> {
        CaseRetrieveParams::new(self)
    }
}

/// Parameters for [`Cases::list`](crate::resources::beta::compliance::review::cases::Cases::list).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct CaseListParams {
    /// Return only cases whose `created_at` is after this time.
    ///
    /// Sent as the `created_at[gt]` query parameter.
    pub created_at_gt: Option<Timestamp>,
    /// Return only cases whose `created_at` is at or after this time.
    ///
    /// Sent as the `created_at[gte]` query parameter.
    pub created_at_gte: Option<Timestamp>,
    /// Return only cases whose `created_at` is before this time.
    ///
    /// Sent as the `created_at[lt]` query parameter.
    pub created_at_lt: Option<Timestamp>,
    /// Return only cases whose `created_at` is at or before this time.
    ///
    /// Sent as the `created_at[lte]` query parameter.
    pub created_at_lte: Option<Timestamp>,
    /// Number of cases to return per page, between 1 and 100\. Defaults to 20\.
    ///
    /// Sent as the `limit` query parameter.
    pub limit: Option<i32>,
    /// Sort direction, by `order_by` and then by `id`. Defaults to `desc`.
    ///
    /// Sent as the `order` query parameter.
    pub order: Option<BetaComplianceReviewOrder>,
    /// The field to sort by. Defaults to `created_at`.
    ///
    /// Sent as the `order_by` query parameter.
    pub order_by: Option<BetaComplianceReviewCaseOrderBy>,
    /// Opaque cursor from a previous response's `next_page`. Leave it out to get the first page. A cursor
    /// works only with the filters and sort order of the request that returned it.
    ///
    /// Sent as the `page` query parameter.
    pub page: Option<String>,
    /// Return only cases with this status. Leave it out to get both open and closed cases.
    ///
    /// Sent as the `status` query parameter.
    pub status: Option<BetaComplianceReviewCaseStatusFilter>,
    /// Return only cases whose `updated_at` is after this time.
    ///
    /// Sent as the `updated_at[gt]` query parameter.
    pub updated_at_gt: Option<Timestamp>,
    /// Return cases whose `updated_at` is at or after this time. Cases slightly older than this time
    /// are also returned, so that a sync misses no change.
    ///
    /// Sent as the `updated_at[gte]` query parameter.
    pub updated_at_gte: Option<Timestamp>,
    /// Return only cases whose `updated_at` is before this time.
    ///
    /// Sent as the `updated_at[lt]` query parameter.
    pub updated_at_lt: Option<Timestamp>,
    /// Return only cases whose `updated_at` is at or before this time.
    ///
    /// Sent as the `updated_at[lte]` query parameter.
    pub updated_at_lte: Option<Timestamp>,
    /// Return only cases where a message's `user_profile_id` is this ID, including cases that also have
    /// messages of other user profiles. A case stops matching once its messages' `user_profile_id` is
    /// null. An ID that matches no reachable case returns no cases. A request that sends the `anthropic-user-profile-id`
    /// header without this parameter returns a 400 error.
    ///
    /// Sent as the `user_profile_id` query parameter.
    pub user_profile_id: Option<String>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
}

impl CaseListParams {
    /// Creates the params with no fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return only cases whose `created_at` is after this time.
    #[must_use]
    pub fn created_at_gt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gt = value.into_option();
        self
    }

    /// Return only cases whose `created_at` is at or after this time.
    #[must_use]
    pub fn created_at_gte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_gte = value.into_option();
        self
    }

    /// Return only cases whose `created_at` is before this time.
    #[must_use]
    pub fn created_at_lt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lt = value.into_option();
        self
    }

    /// Return only cases whose `created_at` is at or before this time.
    #[must_use]
    pub fn created_at_lte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.created_at_lte = value.into_option();
        self
    }

    /// Number of cases to return per page, between 1 and 100\. Defaults to 20\.
    #[must_use]
    pub fn limit(mut self, value: impl crate::IntoOption<i32>) -> Self {
        self.limit = value.into_option();
        self
    }

    /// Sort direction, by `order_by` and then by `id`. Defaults to `desc`.
    #[must_use]
    pub fn order(mut self, value: impl crate::IntoOption<BetaComplianceReviewOrder>) -> Self {
        self.order = value.into_option();
        self
    }

    /// The field to sort by. Defaults to `created_at`.
    #[must_use]
    pub fn order_by(
        mut self,
        value: impl crate::IntoOption<BetaComplianceReviewCaseOrderBy>,
    ) -> Self {
        self.order_by = value.into_option();
        self
    }

    /// Opaque cursor from a previous response's `next_page`. Leave it out to get the first page. A cursor
    /// works only with the filters and sort order of the request that returned it.
    #[must_use]
    pub fn page(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.page = value.into_option();
        self
    }

    /// Return only cases with this status. Leave it out to get both open and closed cases.
    #[must_use]
    pub fn status(
        mut self,
        value: impl crate::IntoOption<BetaComplianceReviewCaseStatusFilter>,
    ) -> Self {
        self.status = value.into_option();
        self
    }

    /// Return only cases whose `updated_at` is after this time.
    #[must_use]
    pub fn updated_at_gt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.updated_at_gt = value.into_option();
        self
    }

    /// Return cases whose `updated_at` is at or after this time. Cases slightly older than this time
    /// are also returned, so that a sync misses no change.
    #[must_use]
    pub fn updated_at_gte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.updated_at_gte = value.into_option();
        self
    }

    /// Return only cases whose `updated_at` is before this time.
    #[must_use]
    pub fn updated_at_lt(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.updated_at_lt = value.into_option();
        self
    }

    /// Return only cases whose `updated_at` is at or before this time.
    #[must_use]
    pub fn updated_at_lte(mut self, value: impl crate::IntoOption<Timestamp>) -> Self {
        self.updated_at_lte = value.into_option();
        self
    }

    /// Return only cases where a message's `user_profile_id` is this ID, including cases that also have
    /// messages of other user profiles. A case stops matching once its messages' `user_profile_id` is
    /// null. An ID that matches no reachable case returns no cases. A request that sends the `anthropic-user-profile-id`
    /// header without this parameter returns a 400 error.
    #[must_use]
    pub fn user_profile_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.user_profile_id = value.into_option();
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

/// Parameters for [`Cases::respond`](crate::resources::beta::compliance::review::cases::Cases::respond).
#[derive(Clone, Object)]
#[wire(sent)]
#[non_exhaustive]
pub struct CaseRespondParams {
    /// The ID of the case (`rvc_...`).
    #[wire(beside)]
    pub case_id: String,
    /// Your conclusion on the case as a whole. Anthropic doesn't check it against `verdicts`.
    pub determination: BetaComplianceReviewDetermination,
    /// The policy categories that you found were violated. Send one to four with `violation`, and none
    /// with `no_violation`. They need not match the case's own. Each value is one of `cyber`, `bio`,
    /// `chem`, `radnuc` (radiological or nuclear weapons), `cgw` (conventional weapons), `mgw` (military-grade
    /// weapons systems), `io` (influence operations), `fraud`, `violent_extremism`, `surveillance`, `human_exploitation`,
    /// `self_harm`, `adult_content`, `reasoning_extraction`, `frontier_llm` (use of the model to accelerate
    /// frontier AI research and development in restricted ways), `compromised_key` or `other`, and can
    /// appear once.
    pub policy_categories: Option<Vec<BetaComplianceReviewViolatedPolicyCategory>>,
    /// Your conclusions on individual messages of the case. They need not cover every message, and each
    /// `item_id` can appear once.
    pub verdicts: Option<Vec<BetaComplianceReviewVerdictParam>>,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    #[wire(beside)]
    pub betas: Option<Vec<AnthropicBeta>>,
    pub(crate) rest: Rest,
}

impl CaseRespondParams {
    /// Your conclusion on the case as a whole. Anthropic doesn't check it against `verdicts`.
    #[must_use]
    pub fn determination(mut self, value: impl Into<BetaComplianceReviewDetermination>) -> Self {
        self.determination = value.into();
        self.rest.reset(Self::SHAPE, "determination");
        self
    }

    /// The policy categories that you found were violated. Send one to four with `violation`, and none
    /// with `no_violation`. They need not match the case's own. Each value is one of `cyber`, `bio`,
    /// `chem`, `radnuc` (radiological or nuclear weapons), `cgw` (conventional weapons), `mgw` (military-grade
    /// weapons systems), `io` (influence operations), `fraud`, `violent_extremism`, `surveillance`, `human_exploitation`,
    /// `self_harm`, `adult_content`, `reasoning_extraction`, `frontier_llm` (use of the model to accelerate
    /// frontier AI research and development in restricted ways), `compromised_key` or `other`, and can
    /// appear once.
    #[must_use]
    pub fn policy_categories(
        mut self,
        value: impl crate::IntoOption<Vec<BetaComplianceReviewViolatedPolicyCategory>>,
    ) -> Self {
        self.policy_categories = value.into_option();
        self
    }

    /// Your conclusions on individual messages of the case. They need not cover every message, and each
    /// `item_id` can appear once.
    #[must_use]
    pub fn verdicts(
        mut self,
        value: impl crate::IntoOption<Vec<BetaComplianceReviewVerdictParam>>,
    ) -> Self {
        self.verdicts = value.into_option();
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// Appends to [`policy_categories`](field@Self::policy_categories).
    #[must_use]
    pub fn add_policy_category(
        mut self,
        value: impl Into<BetaComplianceReviewViolatedPolicyCategory>,
    ) -> Self {
        self.policy_categories
            .get_or_insert_default()
            .push(value.into());
        self
    }

    /// Appends to [`verdicts`](field@Self::verdicts).
    #[must_use]
    pub fn add_verdict(mut self, value: impl Into<BetaComplianceReviewVerdictParam>) -> Self {
        self.verdicts.get_or_insert_default().push(value.into());
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

/// A builder for [`CaseRespondParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `case_id`
/// - `determination`
#[must_use]
pub struct CaseRespondParamsBuilder<_S>(CaseRespondParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum case_id {}

    #[derive(Debug)]
    pub enum determination {}

    impl CaseRespondParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](CaseRespondParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> CaseRespondParamsBuilder<(Unset<case_id>, Unset<determination>)> {
            let blank = Self {
                case_id: Wire::empty(),
                determination: Wire::empty(),
                policy_categories: Wire::empty(),
                verdicts: Wire::empty(),
                betas: Wire::empty(),
                rest: Rest::NONE,
            };
            CaseRespondParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> CaseRespondParamsBuilder<(_S1, _S2)> {
    /// Sets [`case_id`](field@CaseRespondParams::case_id).
    #[inline]
    pub fn case_id(mut self, value: impl Into<String>) -> CaseRespondParamsBuilder<(Set, _S2)> {
        self.0.case_id = value.into();
        CaseRespondParamsBuilder(self.0, PhantomData)
    }

    /// Your conclusion on the case as a whole. Anthropic doesn't check it against `verdicts`.
    #[inline]
    pub fn determination(
        mut self,
        value: impl Into<BetaComplianceReviewDetermination>,
    ) -> CaseRespondParamsBuilder<(_S1, Set)> {
        self.0 = self.0.determination(value);
        CaseRespondParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> CaseRespondParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> CaseRespondParamsBuilder<_S> {
    /// The policy categories that you found were violated. Send one to four with `violation`, and none
    /// with `no_violation`. They need not match the case's own. Each value is one of `cyber`, `bio`,
    /// `chem`, `radnuc` (radiological or nuclear weapons), `cgw` (conventional weapons), `mgw` (military-grade
    /// weapons systems), `io` (influence operations), `fraud`, `violent_extremism`, `surveillance`, `human_exploitation`,
    /// `self_harm`, `adult_content`, `reasoning_extraction`, `frontier_llm` (use of the model to accelerate
    /// frontier AI research and development in restricted ways), `compromised_key` or `other`, and can
    /// appear once.
    #[inline]
    pub fn policy_categories(
        mut self,
        value: impl crate::IntoOption<Vec<BetaComplianceReviewViolatedPolicyCategory>>,
    ) -> Self {
        self.0 = self.0.policy_categories(value);
        self
    }

    /// Your conclusions on individual messages of the case. They need not cover every message, and each
    /// `item_id` can appear once.
    #[inline]
    pub fn verdicts(
        mut self,
        value: impl crate::IntoOption<Vec<BetaComplianceReviewVerdictParam>>,
    ) -> Self {
        self.0 = self.0.verdicts(value);
        self
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[inline]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.0 = self.0.betas(value);
        self
    }

    /// Appends to [`policy_categories`](field@CaseRespondParams::policy_categories).
    #[inline]
    pub fn add_policy_category(
        mut self,
        value: impl Into<BetaComplianceReviewViolatedPolicyCategory>,
    ) -> Self {
        self.0 = self.0.add_policy_category(value);
        self
    }

    /// Appends to [`verdicts`](field@CaseRespondParams::verdicts).
    #[inline]
    pub fn add_verdict(mut self, value: impl Into<BetaComplianceReviewVerdictParam>) -> Self {
        self.0 = self.0.add_verdict(value);
        self
    }

    /// Appends to [`betas`](field@CaseRespondParams::betas).
    #[inline]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.0 = self.0.add_beta(value);
        self
    }

    /// Sets a field by its JSON name, as [`CaseRespondParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for CaseRespondParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for CaseRespondParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CaseRespondParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

impl CaseRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/compliance/review/cases/{}",
            crate::dispatch::path_segment("case_id", &self.case_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.compliance.review.cases.retrieve",
                    "/v1/compliance/review/cases/{case_id}",
                )
                .path_ids(&["anthropic.compliance.review.case.id"])
            },
            http::Method::GET,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")]))
    }
}

impl CaseListParams {
    #[inline]
    pub(crate) fn to_request(&self) -> RequestParts {
        RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.compliance.review.cases.list",
                    "/v1/compliance/review/cases",
                )
                .query(&[
                    "created_at[gt]",
                    "created_at[gte]",
                    "created_at[lt]",
                    "created_at[lte]",
                    "limit",
                    "order",
                    "order_by",
                    "page",
                    "status",
                    "updated_at[gt]",
                    "updated_at[gte]",
                    "updated_at[lt]",
                    "updated_at[lte]",
                    "user_profile_id",
                ])
            },
            http::Method::GET,
            "/v1/compliance/review/cases",
        )
        .query("created_at[gt]", &self.created_at_gt)
        .query("created_at[gte]", &self.created_at_gte)
        .query("created_at[lt]", &self.created_at_lt)
        .query("created_at[lte]", &self.created_at_lte)
        .query("limit", &self.limit)
        .query("order", &self.order)
        .query("order_by", &self.order_by)
        .query("page", &self.page)
        .query("status", &self.status)
        .query("updated_at[gt]", &self.updated_at_gt)
        .query("updated_at[gte]", &self.updated_at_gte)
        .query("updated_at[lt]", &self.updated_at_lt)
        .query("updated_at[lte]", &self.updated_at_lte)
        .query("user_profile_id", &self.user_profile_id)
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
    }
}

impl CaseRespondParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/compliance/review/cases/{}/respond",
            crate::dispatch::path_segment("case_id", &self.case_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.compliance.review.cases.respond",
                    "/v1/compliance/review/cases/{case_id}/respond",
                )
                .path_ids(&["anthropic.compliance.review.case.id"])
            },
            http::Method::POST,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .qualifiers(&[("beta", "true")])
        .json(self))
    }
}
