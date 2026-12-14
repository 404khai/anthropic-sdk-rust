// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Borrow;

use serde_json::Value;
use wire_derive::{Object, Union};

use crate::{
    IntoParams, Timestamp,
    dispatch::RequestParts,
    types::{
        UnknownVariant,
        beta::{AnthropicBeta, messages::BetaMessage},
    },
    wire::Rest,
};

/// Who a message is attributed to.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaComplianceReviewActor {
    /// A user: the signed-in user who sent the message, the user that the sending API key is linked
    /// to, or the creator of a key in a Claude Code Workspace.
    ///
    /// `"type": "user_actor"`
    #[doc(alias = "user_actor")]
    #[wire("user_actor")]
    User(BetaComplianceReviewUserActor),
    /// An API key, when the message is attributed to no user or service account.
    ///
    /// `"type": "api_actor"`
    #[doc(alias = "api_actor")]
    #[wire("api_actor")]
    Api(BetaComplianceReviewApiActor),
    /// A service account.
    ///
    /// `"type": "service_account_actor"`
    #[doc(alias = "service_account_actor")]
    #[wire("service_account_actor")]
    ServiceAccount(BetaComplianceReviewServiceAccountActor),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaComplianceReviewActor {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::User(_) => "user_actor",
            Self::Api(_) => "api_actor",
            Self::ServiceAccount(_) => "service_account_actor",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaComplianceReviewUserActor> for BetaComplianceReviewActor {
    #[inline]
    fn from(value: BetaComplianceReviewUserActor) -> Self {
        Self::User(value)
    }
}

impl From<BetaComplianceReviewApiActor> for BetaComplianceReviewActor {
    #[inline]
    fn from(value: BetaComplianceReviewApiActor) -> Self {
        Self::Api(value)
    }
}

impl From<BetaComplianceReviewServiceAccountActor> for BetaComplianceReviewActor {
    #[inline]
    fn from(value: BetaComplianceReviewServiceAccountActor) -> Self {
        Self::ServiceAccount(value)
    }
}

/// An API key, when the message is attributed to no user or service account.
///
/// On the wire: a JSON object with `"type": "api_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "api_actor")]
#[non_exhaustive]
pub struct BetaComplianceReviewApiActor {
    /// The ID of the API key (`apikey_...`).
    pub api_key_id: String,
    pub(crate) rest: Rest,
}

/// No copy of the message was stored.
///
/// On the wire: a JSON object with `"type": "not_captured"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "not_captured")]
#[non_exhaustive]
pub struct BetaComplianceReviewContentNotCaptured {
    pub(crate) rest: Rest,
}

/// Why a message's content isn't returned.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaComplianceReviewContentUnavailableReason {
    /// No copy of the message was stored.
    ///
    /// `"type": "not_captured"`
    #[wire("not_captured")]
    NotCaptured(BetaComplianceReviewContentNotCaptured),
    /// A copy of the message was stored and can't be returned.
    ///
    /// `"type": "stored_copy_unavailable"`
    #[wire("stored_copy_unavailable")]
    StoredCopyUnavailable(BetaComplianceReviewStoredCopyUnavailable),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaComplianceReviewContentUnavailableReason {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::NotCaptured(_) => "not_captured",
            Self::StoredCopyUnavailable(_) => "stored_copy_unavailable",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaComplianceReviewContentNotCaptured> for BetaComplianceReviewContentUnavailableReason {
    #[inline]
    fn from(value: BetaComplianceReviewContentNotCaptured) -> Self {
        Self::NotCaptured(value)
    }
}

impl From<BetaComplianceReviewStoredCopyUnavailable>
    for BetaComplianceReviewContentUnavailableReason
{
    #[inline]
    fn from(value: BetaComplianceReviewStoredCopyUnavailable) -> Self {
        Self::StoredCopyUnavailable(value)
    }
}

/// A request to create a message, and its response.
///
/// On the wire: a JSON object with `"type": "create_message"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "create_message")]
#[non_exhaustive]
pub struct BetaComplianceReviewCreateMessageContent {
    /// The `POST /v1/messages` request body, without thinking blocks or unpublished fields. For a user's
    /// message from an Anthropic app, such as Claude Code, `system` is a placeholder.
    pub request: Value,
    /// The model's `Message`, without thinking blocks or unpublished fields. Null when no response was
    /// stored, for example because the client disconnected.
    #[wire(required, lazy)]
    pub response: Option<BetaMessage>,
    pub(crate) rest: Rest,
}

/// One stored item that the organization it belongs to can read for review.
///
/// On the wire: a JSON object with `"type": "compliance_review_item"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "compliance_review_item")]
#[non_exhaustive]
pub struct BetaComplianceReviewItem {
    /// The ID of the item. For a message, its own ID, such as `msg_...`.
    pub id: Option<String>,
    /// For a message, who it is attributed to. Null when no sender was recorded. New types can appear,
    /// so accept a type that you don't know.
    #[wire(required, lazy)]
    pub actor: Option<BetaComplianceReviewActor>,
    /// Read the item, and save any copy you need, by this time. The item can stop being readable sooner.
    pub content_expires_at: Timestamp,
    /// For a message, when Anthropic received the call.
    pub created_at: Timestamp,
    /// What is particular to this kind of item. New types can appear, so accept a type that you don't know.
    #[wire(lazy)]
    pub details: BetaComplianceReviewItemDetails,
    /// The UUID of the organization that the item belongs to. For a message, the organization that sent it.
    pub organization_id: String,
    /// Why the item is readable. New types can appear, so accept a type that you don't know.
    #[wire(lazy)]
    pub read_reason: BetaComplianceReviewReadReason,
    /// The ID of the user profile that the item was attributed to (`uprof_...`). Null when none was recorded.
    #[wire(required)]
    pub user_profile_id: Option<String>,
    /// The ID of the workspace (`wrkspc_...`). Null when the item isn't attributed to a workspace.
    #[wire(required)]
    pub workspace_id: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaComplianceReviewItem {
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

/// What is particular to one kind of review item.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaComplianceReviewItemDetails {
    /// A message sent to Claude.
    ///
    /// `"type": "message"`
    #[wire("message")]
    Message(BetaComplianceReviewMessageDetails),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaComplianceReviewItemDetails {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Message(_) => "message",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaComplianceReviewMessageDetails> for BetaComplianceReviewItemDetails {
    #[inline]
    fn from(value: BetaComplianceReviewMessageDetails) -> Self {
        Self::Message(value)
    }
}

/// The stored copy of one call.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaComplianceReviewMessageContent {
    /// A request to create a message, and its response.
    ///
    /// `"type": "create_message"`
    #[wire("create_message")]
    CreateMessage(BetaComplianceReviewCreateMessageContent),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaComplianceReviewMessageContent {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::CreateMessage(_) => "create_message",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaComplianceReviewCreateMessageContent> for BetaComplianceReviewMessageContent {
    #[inline]
    fn from(value: BetaComplianceReviewCreateMessageContent) -> Self {
        Self::CreateMessage(value)
    }
}

/// A message sent to Claude.
///
/// On the wire: a JSON object with `"type": "message"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "message")]
#[non_exhaustive]
pub struct BetaComplianceReviewMessageDetails {
    /// The stored request and response. Null when `content_unavailable_reason` is set. New types can
    /// appear, so accept a type that you don't know.
    #[wire(required, lazy)]
    pub content: Option<BetaComplianceReviewMessageContent>,
    /// Why `content` is null. Null when `content` is set. New types can appear, so accept a type that
    /// you don't know.
    #[wire(required, lazy)]
    pub content_unavailable_reason: Option<BetaComplianceReviewContentUnavailableReason>,
    /// The model that the call named. Null when none was recorded.
    #[wire(required)]
    pub model: Option<String>,
    pub(crate) rest: Rest,
}

/// Why a review item is readable.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaComplianceReviewReadReason {
    /// Anthropic flagged the item for your organization to review.
    ///
    /// `"type": "safeguards_review"`
    #[wire("safeguards_review")]
    SafeguardsReview(BetaComplianceReviewSafeguardsReason),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaComplianceReviewReadReason {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::SafeguardsReview(_) => "safeguards_review",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaComplianceReviewSafeguardsReason> for BetaComplianceReviewReadReason {
    #[inline]
    fn from(value: BetaComplianceReviewSafeguardsReason) -> Self {
        Self::SafeguardsReview(value)
    }
}

/// Anthropic flagged the item for your organization to review.
///
/// On the wire: a JSON object with `"type": "safeguards_review"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "safeguards_review")]
#[non_exhaustive]
pub struct BetaComplianceReviewSafeguardsReason {
    pub(crate) rest: Rest,
}

/// A service account.
///
/// On the wire: a JSON object with `"type": "service_account_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "service_account_actor")]
#[non_exhaustive]
pub struct BetaComplianceReviewServiceAccountActor {
    /// The ID of the service account (`svac_...`).
    pub service_account_id: String,
    pub(crate) rest: Rest,
}

/// A copy of the message was stored and can't be returned.
///
/// On the wire: a JSON object with `"type": "stored_copy_unavailable"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "stored_copy_unavailable")]
#[non_exhaustive]
pub struct BetaComplianceReviewStoredCopyUnavailable {
    pub(crate) rest: Rest,
}

/// A user: the signed-in user who sent the message, the user that the sending API key is linked to, or
/// the creator of a key in a Claude Code Workspace.
///
/// On the wire: a JSON object with `"type": "user_actor"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "user_actor")]
#[non_exhaustive]
pub struct BetaComplianceReviewUserActor {
    /// The user's email address. Set only for a current member of an organization that the API key can read.
    #[wire(required)]
    pub email_address: Option<String>,
    /// The ID of the user (`user_...`).
    pub user_id: String,
    pub(crate) rest: Rest,
}

/// Parameters for [`Items::retrieve`](crate::resources::beta::compliance::review::items::Items::retrieve).
///
/// `item_id` is the only required value, so the method also accepts it alone: `retrieve("…")`. Use this
/// struct to set optional parameters.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ItemRetrieveParams {
    /// The ID of the item. For a message, its ID as the client received it or as a review case lists
    /// it, such as `msg_...`.
    pub item_id: String,
    /// Optional header to specify the beta version(s) you want to use.
    ///
    /// Sent in the `anthropic-beta` header.
    pub betas: Option<Vec<AnthropicBeta>>,
    /// The ID of the user profile that the message was recorded with (`uprof_...`). Send it for a message
    /// recorded with a user profile, and leave it out for a message recorded with none.
    ///
    /// Sent in the `anthropic-user-profile-id` header.
    pub user_profile_id: Option<String>,
}

impl ItemRetrieveParams {
    /// Creates the params from the required `item_id`.
    #[must_use]
    pub fn new(item_id: impl Into<String>) -> Self {
        Self {
            item_id: item_id.into(),
            betas: None,
            user_profile_id: None,
        }
    }

    /// Optional header to specify the beta version(s) you want to use.
    #[must_use]
    pub fn betas(mut self, value: impl crate::IntoOption<Vec<AnthropicBeta>>) -> Self {
        self.betas = value.into_option();
        self
    }

    /// The ID of the user profile that the message was recorded with (`uprof_...`). Send it for a message
    /// recorded with a user profile, and leave it out for a message recorded with none.
    #[must_use]
    pub fn user_profile_id(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.user_profile_id = value.into_option();
        self
    }

    /// Appends to [`betas`](field@Self::betas).
    #[must_use]
    pub fn add_beta(mut self, value: impl Into<AnthropicBeta>) -> Self {
        self.betas.get_or_insert_default().push(value.into());
        self
    }
}

impl IntoParams<ItemRetrieveParams> for String {
    #[inline]
    fn into_params(self) -> impl Borrow<ItemRetrieveParams> {
        ItemRetrieveParams::new(self)
    }
}

impl IntoParams<ItemRetrieveParams> for &str {
    #[inline]
    fn into_params(self) -> impl Borrow<ItemRetrieveParams> {
        ItemRetrieveParams::new(self)
    }
}

impl IntoParams<ItemRetrieveParams> for &String {
    #[inline]
    fn into_params(self) -> impl Borrow<ItemRetrieveParams> {
        ItemRetrieveParams::new(self)
    }
}

impl ItemRetrieveParams {
    #[inline]
    pub(crate) fn to_request(&self) -> Result<RequestParts, crate::CallError> {
        let path = format!(
            "/v1/compliance/review/items/{}",
            crate::dispatch::path_segment("item_id", &self.item_id)?
        );
        Ok(RequestParts::for_operation(
            &const {
                crate::telemetry::Operation::new(
                    "anthropic.compliance.review.items.retrieve",
                    "/v1/compliance/review/items/{item_id}",
                )
                .path_ids(&["anthropic.compliance.review.item.id"])
            },
            http::Method::GET,
            path,
        )
        .header("anthropic-beta", &self.betas)
        .header("anthropic-user-profile-id", &self.user_profile_id)
        .qualifiers(&[("beta", "true")]))
    }
}
