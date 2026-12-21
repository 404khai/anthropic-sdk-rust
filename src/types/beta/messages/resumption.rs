// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Whether another model can take over the turn with a token. `null` when the request does not enable
/// `resumption`. When it is set, `fallback_credit_token` and `fallback_has_prefill_claim` are `null`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaResumption {
    /// This refusal has a token for another model.
    ///
    /// `"type": "available_on_other_model"`
    #[wire("available_on_other_model")]
    AvailableOnOtherModel(BetaResumptionAvailableOnOtherModel),
    /// This stop has no token.
    ///
    /// `"type": "unavailable"`
    #[wire("unavailable")]
    Unavailable(BetaResumptionUnavailable),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaResumption {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::AvailableOnOtherModel(_) => "available_on_other_model",
            Self::Unavailable(_) => "unavailable",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaResumptionAvailableOnOtherModel> for BetaResumption {
    #[inline]
    fn from(value: BetaResumptionAvailableOnOtherModel) -> Self {
        Self::AvailableOnOtherModel(value)
    }
}

impl From<BetaResumptionUnavailable> for BetaResumption {
    #[inline]
    fn from(value: BetaResumptionUnavailable) -> Self {
        Self::Unavailable(value)
    }
}

/// This stop has a token.
///
/// On the wire: a JSON object with `"type": "available"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "available")]
#[non_exhaustive]
pub struct BetaResumptionAvailable {
    /// Opaque token that continues the turn. Send the request again with the response's content at the
    /// end of `messages` in an `assistant` message, and `resumption` set to `{"type": "enabled", "token": "..."}`,
    /// using this value as the token.
    ///
    /// Store the token and send it back unchanged, within 24 hours. It can be far larger than the rest
    /// of the response, and its size and encoding can change.
    #[wire(secret)]
    pub token: String,
    pub(crate) rest: Rest,
}

/// This refusal has a token for another model.
///
/// On the wire: a JSON object with `"type": "available_on_other_model"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "available_on_other_model")]
#[non_exhaustive]
pub struct BetaResumptionAvailableOnOtherModel {
    /// Opaque token that lets another model take over the turn. Send the request again with `model`
    /// set to a permitted fallback target of the model that refused, without `fallbacks`, and with `resumption`
    /// set to `{"type": "enabled", "token": "..."}`, using this value as the token. To continue the
    /// turn, end `messages` in all of the complete blocks of the turn. To start again, send none of
    /// them. The token expires 5 minutes after the refusal.
    #[wire(secret)]
    pub token: String,
    pub(crate) rest: Rest,
}

/// End the response at a limit.
///
/// On the wire: a JSON object with `"type": "disabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "disabled")]
#[non_exhaustive]
pub struct BetaResumptionDisabled {
    pub(crate) rest: Rest,
}

impl BetaResumptionDisabled {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Pause the turn at a limit.
///
/// On the wire: a JSON object with `"type": "enabled"`.
#[derive(Clone, Default, Object)]
#[wire(request, tag = "enabled")]
#[non_exhaustive]
pub struct BetaResumptionEnabled {
    /// The token in `stop_details.resumption` of the response that this request continues.
    #[wire(secret)]
    pub token: Nullable<String>,
    pub(crate) rest: Rest,
}

impl BetaResumptionEnabled {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The token in `stop_details.resumption` of the response that this request continues.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn token(mut self, value: impl crate::IntoNullable<String>) -> Self {
        self.token = value.into();
        self
    }
}

/// The `resumption` parameter of [`MessageCreateParams`] and [`MessageCountTokensParams`].
///
/// Also the type of the [`BatchCreateRequestParams::resumption`] field.
///
/// [`MessageCreateParams`]: crate::types::beta::messages::MessageCreateParams
/// [`MessageCountTokensParams`]: crate::types::beta::messages::MessageCountTokensParams
/// [`BatchCreateRequestParams::resumption`]: field@crate::types::beta::messages::batches::BatchCreateRequestParams::resumption
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaResumptionParam {
    /// Pause the turn at a limit.
    ///
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaResumptionEnabled),
    /// End the response at a limit.
    ///
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaResumptionDisabled),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaResumptionParam {
    /// Creates a value whose `type` field is `enabled`.
    ///
    /// Pause the turn at a limit.
    #[must_use]
    #[inline]
    pub fn enabled() -> Self {
        Self::Enabled(BetaResumptionEnabled::new())
    }

    /// Creates a value whose `type` field is `disabled`.
    ///
    /// End the response at a limit.
    #[must_use]
    #[inline]
    pub fn disabled() -> Self {
        Self::Disabled(BetaResumptionDisabled::new())
    }

    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaResumptionEnabled> for BetaResumptionParam {
    #[inline]
    fn from(value: BetaResumptionEnabled) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaResumptionDisabled> for BetaResumptionParam {
    #[inline]
    fn from(value: BetaResumptionDisabled) -> Self {
        Self::Disabled(value)
    }
}

impl TryFrom<Value> for BetaResumptionParam {
    type Error = crate::error::ParseJsonError;

    /// Fails on an unknown variant, a missing or mistyped field, or an unlisted value of a closed
    /// enum, at any depth. Unknown fields are kept, an optional field may be `null`, and a field
    /// that can be `null` may be missing. To accept any JSON, use
    /// [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(json: Value) -> Result<Self, crate::error::ParseJsonError> {
        crate::wire::try_from_value(&json)
    }
}

impl<T: Into<BetaResumptionParam>> From<T> for Nullable<BetaResumptionParam> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// This stop has no token.
///
/// On the wire: a JSON object with `"type": "unavailable"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "unavailable")]
#[non_exhaustive]
pub struct BetaResumptionUnavailable {
    pub(crate) rest: Rest,
}
