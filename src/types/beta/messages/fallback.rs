// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Marks the point in `content` where one model's output gives way to the next.
///
/// One block appears per hop where a preceding model actually ran this turn and declined. A turn where
/// no preceding model ran and declined has no such boundary and carries no block — the signal for whether
/// a fallback model served the response is the presence of a `fallback_message` entry in `usage.iterations`,
/// not this block.
///
/// The block is treated like a server-tool content block for streaming: it arrives via the standard
/// `content_block_start` / `content_block_stop` pair and carries no deltas.
///
/// On the wire: a JSON object with `"type": "fallback"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "fallback")]
#[non_exhaustive]
pub struct BetaFallbackBlock {
    /// The model whose output ends at this point — the model that declined at this hop. When the declining
    /// hop is the requested model, its `model` echoes the top-level `model` string the caller sent (alias
    /// or canonical); when the declining hop is a fallback model, its `model` is that model's canonical id.
    #[wire(lazy, getter_name = "from_")]
    pub from: BetaFallbackInfo,
    /// The fallback model producing the content that follows this block. Its `model` is always the canonical id.
    #[wire(lazy)]
    pub to: BetaFallbackInfo,
    /// What caused the `from` model to hand over at this hop.
    #[wire(lazy)]
    pub trigger: BetaFallbackRefusalTrigger,
    pub(crate) rest: Rest,
}

/// A `fallback` block echoed back from a prior response.
///
/// Accepted in `messages[].content` and not rendered into the prompt; not validated against the request's
/// `fallbacks` chain or top-level `model`.
///
/// When you send the assistant turn back, keep this block in its original position. The block marks the
/// boundary between content produced before and after a fallback hop, and the server relies on that
/// boundary to validate the turn: when thinking runs flank the boundary, omitting the block merges them
/// into one span the server cannot validate (the request is rejected), and moving it into the middle
/// of a single run is likewise rejected; between non-thinking blocks the block's placement has no effect
/// on thinking validation.
///
/// Some blocks from before the turn's final `fallback` block must be left out when you send the turn
/// back, and no `tool_result` is sent for a `tool_use` block you left out.
///
/// See the [refusals and fallback guide](https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback#continuing-the-conversation)
/// to learn which blocks to keep.
///
/// On the wire: a JSON object with `"type": "fallback"`.
#[derive(Clone, Object)]
#[wire(request, tag = "fallback")]
#[non_exhaustive]
pub struct BetaFallbackBlockParam {
    /// Identifies one hop of a fallback transition.
    pub from: BetaFallbackInfoParam,
    /// Identifies one hop of a fallback transition.
    pub to: BetaFallbackInfoParam,
    /// The response block's `trigger`, echoed verbatim. Accepted and ignored by the server; any object
    /// or `null` is allowed.
    pub trigger: Option<Value>,
    pub(crate) rest: Rest,
}

impl BetaFallbackBlockParam {
    /// The response block's `trigger`, echoed verbatim. Accepted and ignored by the server; any object
    /// or `null` is allowed.
    #[must_use]
    pub fn trigger(mut self, value: impl Into<Value>) -> Self {
        self.trigger = Some(value.into());
        self
    }
}

/// A builder for [`BetaFallbackBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `from`
/// - `to`
#[must_use]
pub struct BetaFallbackBlockParamBuilder<_S>(BetaFallbackBlockParam, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum from {}

    #[derive(Debug)]
    pub enum to {}

    impl BetaFallbackBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaFallbackBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaFallbackBlockParamBuilder<(Unset<from>, Unset<to>)> {
            let blank = Self {
                from: Wire::empty(),
                to: Wire::empty(),
                trigger: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaFallbackBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaFallbackBlockParamBuilder<(_S1, _S2)> {
    /// Identifies one hop of a fallback transition.
    #[inline]
    pub fn from(
        mut self,
        value: impl Into<BetaFallbackInfoParam>,
    ) -> BetaFallbackBlockParamBuilder<(Set, _S2)> {
        self.0.from = value.into();
        BetaFallbackBlockParamBuilder(self.0, PhantomData)
    }

    /// Identifies one hop of a fallback transition.
    #[inline]
    pub fn to(
        mut self,
        value: impl Into<BetaFallbackInfoParam>,
    ) -> BetaFallbackBlockParamBuilder<(_S1, Set)> {
        self.0.to = value.into();
        BetaFallbackBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaFallbackBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaFallbackBlockParamBuilder<_S> {
    /// The response block's `trigger`, echoed verbatim. Accepted and ignored by the server; any object
    /// or `null` is allowed.
    #[inline]
    pub fn trigger(mut self, value: impl Into<Value>) -> Self {
        self.0 = self.0.trigger(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaFallbackBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaFallbackBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaFallbackBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaFallbackBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaFallbackBlock> for BetaFallbackBlockParam {
    #[inline]
    fn from(value: BetaFallbackBlock) -> Self {
        let has_trigger = crate::wire::is_present(&value, "trigger");
        crate::wire::promote_unknown_fields(Self {
            from: value.from.into(),
            to: value.to.into(),
            trigger: has_trigger.then(|| crate::wire::Wire::view(&value.trigger).to_value()),
            rest: value.rest.convert(BetaFallbackBlock::SHAPE, Self::SHAPE),
        })
    }
}

/// No reprice was applied; `reason` says why.
///
/// On the wire: a JSON object with `"type": "not_applied"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "not_applied")]
#[non_exhaustive]
pub struct BetaFallbackCreditNotApplied {
    /// Why the reprice was not applied.
    ///
    /// A closed enum; additions to the redemption-check vocabulary arrive as deliberate schema updates.
    pub reason: BetaFallbackCreditNotAppliedReason,
    /// Request fields to remove before retrying, so the retry can redeem this token.
    ///
    /// Present exactly when `reason` is `variant_fields_present` — never null, never an empty array;
    /// absent otherwise. Fields are named only from your own request, and only after the sealed variant
    /// hash matched. A served best-effort retry has already been billed at normal price; nothing redeems
    /// retroactively, but a corrected re-send inside the token's five-minute window can still redeem.
    pub remove_to_redeem: Option<Vec<String>>,
    pub(crate) rest: Rest,
}

/// Why the reprice was not applied.
///
/// A closed enum; additions to the redemption-check vocabulary arrive as deliberate schema updates.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaFallbackCreditNotAppliedReason {
    /// Wire value: `body_mismatch`.
    BodyMismatch,
    /// Wire value: `continuation_excluded`.
    ContinuationExcluded,
    /// Wire value: `continuation_only`.
    ContinuationOnly,
    /// Wire value: `expired`.
    Expired,
    /// Wire value: `invalid_target_model`.
    InvalidTargetModel,
    /// Wire value: `not_enabled`.
    NotEnabled,
    /// Wire value: `reprice_unavailable`.
    RepriceUnavailable,
    /// Wire value: `temporarily_unavailable`.
    TemporarilyUnavailable,
    /// Wire value: `variant_fields_present`.
    VariantFieldsPresent,
    /// Wire value: `wrong_organization`.
    WrongOrganization,
    /// Wire value: `wrong_platform`.
    WrongPlatform,
    /// Wire value: `wrong_workspace`.
    WrongWorkspace,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaFallbackCreditNotAppliedReason {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::BodyMismatch => "body_mismatch",
            Self::ContinuationExcluded => "continuation_excluded",
            Self::ContinuationOnly => "continuation_only",
            Self::Expired => "expired",
            Self::InvalidTargetModel => "invalid_target_model",
            Self::NotEnabled => "not_enabled",
            Self::RepriceUnavailable => "reprice_unavailable",
            Self::TemporarilyUnavailable => "temporarily_unavailable",
            Self::VariantFieldsPresent => "variant_fields_present",
            Self::WrongOrganization => "wrong_organization",
            Self::WrongPlatform => "wrong_platform",
            Self::WrongWorkspace => "wrong_workspace",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &[
            "body_mismatch",
            "continuation_excluded",
            "continuation_only",
            "expired",
            "invalid_target_model",
            "not_enabled",
            "reprice_unavailable",
            "temporarily_unavailable",
            "variant_fields_present",
            "wrong_organization",
            "wrong_platform",
            "wrong_workspace",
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
            "body_mismatch" => Some(Self::BodyMismatch),
            "continuation_excluded" => Some(Self::ContinuationExcluded),
            "continuation_only" => Some(Self::ContinuationOnly),
            "expired" => Some(Self::Expired),
            "invalid_target_model" => Some(Self::InvalidTargetModel),
            "not_enabled" => Some(Self::NotEnabled),
            "reprice_unavailable" => Some(Self::RepriceUnavailable),
            "temporarily_unavailable" => Some(Self::TemporarilyUnavailable),
            "variant_fields_present" => Some(Self::VariantFieldsPresent),
            "wrong_organization" => Some(Self::WrongOrganization),
            "wrong_platform" => Some(Self::WrongPlatform),
            "wrong_workspace" => Some(Self::WrongWorkspace),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaFallbackCreditNotAppliedReason {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaFallbackCreditNotAppliedReason {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaFallbackCreditNotAppliedReason {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaFallbackCreditNotAppliedReason {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaFallbackCreditNotAppliedReason {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaFallbackCreditNotAppliedReason {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// The reprice was applied: the retry is billed as if the conversation had been on the retry model all along.
///
/// On the wire: a JSON object with `"type": "redeemed"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "redeemed")]
#[non_exhaustive]
pub struct BetaFallbackCreditRedeemed {
    pub(crate) rest: Rest,
}

/// Object form of `fallback_credit_token`: the token plus a redemption mode.
///
/// Requires `anthropic-beta: fallback-credit-2026-07-01`; without that header the field accepts the bare
/// string only. The bare string and the mode-less object are equivalent (both select `strict`), so wrapping
/// an existing token changes nothing by itself.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaFallbackCreditTokenParam {
    /// The opaque `fallback_credit_token` from a prior refusal's `stop_details` — the same string the
    /// bare-string form carries.
    #[wire(secret)]
    pub token: String,
    /// How a failing token affects the retry. `strict` (the default, and the bare-string behavior):
    /// a failing redemption is a 400 and the retry is not served. `best_effort`: the retry is served
    /// either way — a token-layer failure no longer rejects the request; the retry proceeds at normal
    /// price and the outcome is reported on the response's `usage.fallback_credit`. Two failures stay
    /// hard in both modes: a malformed token, and combining `fallback_credit_token` with `fallbacks`.
    pub mode: Option<BetaFallbackCreditTokenParamMode>,
    pub(crate) rest: Rest,
}

impl BetaFallbackCreditTokenParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            token: token.into(),
            mode: None,
            rest: Rest::NONE,
        }
    }

    /// How a failing token affects the retry. `strict` (the default, and the bare-string behavior):
    /// a failing redemption is a 400 and the retry is not served. `best_effort`: the retry is served
    /// either way — a token-layer failure no longer rejects the request; the retry proceeds at normal
    /// price and the outcome is reported on the response's `usage.fallback_credit`. Two failures stay
    /// hard in both modes: a malformed token, and combining `fallback_credit_token` with `fallbacks`.
    #[must_use]
    pub fn mode(mut self, value: impl crate::IntoOption<BetaFallbackCreditTokenParamMode>) -> Self {
        self.mode = value.into_option();
        self
    }
}

/// How a failing token affects the retry. `strict` (the default, and the bare-string behavior): a failing
/// redemption is a 400 and the retry is not served. `best_effort`: the retry is served either way —
/// a token-layer failure no longer rejects the request; the retry proceeds at normal price and the outcome
/// is reported on the response's `usage.fallback_credit`. Two failures stay hard in both modes: a malformed
/// token, and combining `fallback_credit_token` with `fallbacks`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaFallbackCreditTokenParamMode {
    /// Wire value: `strict`.
    Strict,
    /// Wire value: `best_effort`.
    BestEffort,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaFallbackCreditTokenParamMode {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Strict => "strict",
            Self::BestEffort => "best_effort",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["strict", "best_effort"]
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
            "strict" => Some(Self::Strict),
            "best_effort" => Some(Self::BestEffort),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaFallbackCreditTokenParamMode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaFallbackCreditTokenParamMode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaFallbackCreditTokenParamMode {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaFallbackCreditTokenParamMode {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaFallbackCreditTokenParamMode {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaFallbackCreditTokenParamMode {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaFallbackCreditTokenParamMode);

/// Outcome of the `fallback_credit_token` presented on this request.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaFallbackCreditUsage {
    /// Whether the fallback-credit reprice was applied to this response's billing.
    ///
    /// A union discriminated on `type`. `redeemed`: the retry is billed as if the conversation had been
    /// on the retry model all along — including when the resulting shift is zero because there was nothing
    /// to move. `not_applied`: no reprice was applied; the arm's `reason` says why.
    #[wire(lazy)]
    pub status: BetaFallbackCreditUsageStatus,
    pub(crate) rest: Rest,
}

/// Whether the fallback-credit reprice was applied to this response's billing.
///
/// A union discriminated on `type`. `redeemed`: the retry is billed as if the conversation had been
/// on the retry model all along — including when the resulting shift is zero because there was nothing
/// to move. `not_applied`: no reprice was applied; the arm's `reason` says why.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaFallbackCreditUsageStatus {
    /// The reprice was applied: the retry is billed as if the conversation had been on the retry model
    /// all along.
    ///
    /// `"type": "redeemed"`
    #[wire("redeemed")]
    Redeemed(BetaFallbackCreditRedeemed),
    /// No reprice was applied; `reason` says why.
    ///
    /// `"type": "not_applied"`
    #[wire("not_applied")]
    NotApplied(BetaFallbackCreditNotApplied),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaFallbackCreditUsageStatus {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Redeemed(_) => "redeemed",
            Self::NotApplied(_) => "not_applied",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaFallbackCreditRedeemed> for BetaFallbackCreditUsageStatus {
    #[inline]
    fn from(value: BetaFallbackCreditRedeemed) -> Self {
        Self::Redeemed(value)
    }
}

impl From<BetaFallbackCreditNotApplied> for BetaFallbackCreditUsageStatus {
    #[inline]
    fn from(value: BetaFallbackCreditNotApplied) -> Self {
        Self::NotApplied(value)
    }
}

/// Identifies one hop of a fallback transition.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaFallbackInfo {
    /// The model that will complete your prompt.
    ///
    /// See [models](https://docs.anthropic.com/en/docs/models-overview) for additional details and options.
    pub model: Model,
    pub(crate) rest: Rest,
}

/// Identifies one hop of a fallback transition.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaFallbackInfoParam {
    /// The model that will complete your prompt.
    ///
    /// See [models](https://docs.anthropic.com/en/docs/models-overview) for additional details and options.
    pub model: Model,
    pub(crate) rest: Rest,
}

impl BetaFallbackInfoParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(model: impl Into<Model>) -> Self {
        Self {
            model: model.into(),
            rest: Rest::NONE,
        }
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaFallbackInfo> for BetaFallbackInfoParam {
    #[inline]
    fn from(value: BetaFallbackInfo) -> Self {
        crate::wire::promote_unknown_fields(Self {
            model: value.model,
            rest: value.rest.convert(BetaFallbackInfo::SHAPE, Self::SHAPE),
        })
    }
}

/// Token usage for the fallback-model attempt of a server-side fallback request.
///
/// The terminal entry of a fallback-served turn: when a fallback hop's output is the returned message,
/// the entry for the iteration that completed it carries this type in place of `message`. A declined
/// hop and the serving hop's earlier tool-loop iterations produce `message` entries. Whether a fallback
/// model served the response is signalled by the presence of this entry in `usage.iterations`.
///
/// On the wire: a JSON object with `"type": "fallback_message"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "fallback_message")]
#[non_exhaustive]
pub struct BetaFallbackMessageIterationUsage {
    /// Breakdown of cached tokens by TTL
    #[wire(required, lazy)]
    pub cache_creation: Option<BetaCacheCreation>,
    /// The number of input tokens used to create the cache entry.
    #[wire(default = "0")]
    pub cache_creation_input_tokens: i64,
    /// The number of input tokens read from the cache.
    #[wire(default = "0")]
    pub cache_read_input_tokens: i64,
    /// The number of input tokens which were used.
    pub input_tokens: i64,
    /// The model that will complete your prompt.
    ///
    /// See [models](https://docs.anthropic.com/en/docs/models-overview) for additional details and options.
    pub model: Model,
    /// The number of output tokens which were used.
    pub output_tokens: i64,
    pub(crate) rest: Rest,
}

/// One entry in the `fallbacks` chain on a `/v1/messages` request.
///
/// `model` is required. The override fields (`max_tokens`, `thinking`, `output_config`, and `speed`)
/// set the corresponding parameter for this attempt only and are validated as if the request were made
/// to `model`. Any other key is rejected at parse time.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaFallbackParam {
    /// The model that will complete your prompt.
    ///
    /// See [models](https://docs.anthropic.com/en/docs/models-overview) for additional details and options.
    pub model: Model,
    /// The `max_tokens` for the fallback attempt that uses this `fallbacks` entry's `model`, in place
    /// of the request's `max_tokens`. If you leave it out or set it to `null`, the attempt uses the
    /// request's `max_tokens`.
    ///
    /// See the [refusals and fallback guide](https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback#naming-your-own-fallback-models)
    /// to learn more about fallback entries.
    pub max_tokens: Nullable<i64>,
    /// Output parameters for the fallback attempt that uses this `fallbacks` entry's `model`, combined
    /// with the request's `output_config` one field at a time.
    ///
    /// - `format`: If you leave it out, the attempt uses the request's `format`. If you set it to `null`, the attempt runs without a format.
    /// - `effort`: If you leave it out, the attempt uses the request's `effort` when `model` supports that level with the attempt's `thinking`. If the request doesn't set `effort`, if `model` doesn't support the level, or if you set `effort` to `null`, the attempt runs at the default effort of `model`.
    /// - `task_budget`: If you leave it out, the attempt uses the request's `task_budget` when `model` accepts a task budget of that size. If the request doesn't set `task_budget`, if `model` doesn't accept it, or if you set `task_budget` to `null`, the attempt runs without a task budget.
    ///
    /// Set `output_config` to `null` to run the attempt without a format or a task budget, at the default
    /// effort of `model`.
    ///
    /// These rules apply with the `server-side-fallback-2026-07-01` beta header.
    pub output_config: Nullable<BetaOutputConfig>,
    /// The inference speed mode for the fallback attempt that uses this `fallbacks` entry's `model`.
    /// If you leave it out, the attempt runs at `fast` speed only when the request sets `speed` to `fast`
    /// and your organization can use fast mode on `model`.
    ///
    /// Otherwise, or when you set this field to `null`, the attempt runs at `standard` speed.
    ///
    /// These rules apply with the `server-side-fallback-2026-07-01` beta header.
    pub speed: Nullable<BetaSpeed>,
    /// The thinking configuration for the fallback attempt that uses this `fallbacks` entry's `model`.
    /// If you leave it out, the attempt uses the request's `thinking` when `model` supports that thinking `type`.
    ///
    /// If you leave it out and the request's thinking `type` is `between_tools` but `model` doesn't support
    /// `between_tools`, the attempt uses `disabled` if `model` supports it. Otherwise, if `model` doesn't
    /// support the request's thinking `type`, if the request doesn't set `thinking`, or if you set this
    /// field to `null`, the attempt uses the thinking `type` that `model` uses when a request leaves
    /// out `thinking`. The request's `thinking.display` still applies where `model` allows it.
    ///
    /// These rules apply with the `server-side-fallback-2026-07-01` beta header.
    pub thinking: Nullable<BetaFallbackParamThinking>,
    pub(crate) rest: Rest,
}

impl BetaFallbackParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(model: impl Into<Model>) -> Self {
        Self {
            model: model.into(),
            max_tokens: Nullable::Unset,
            output_config: Nullable::Unset,
            speed: Nullable::Unset,
            thinking: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// The `max_tokens` for the fallback attempt that uses this `fallbacks` entry's `model`, in place
    /// of the request's `max_tokens`. If you leave it out or set it to `null`, the attempt uses the
    /// request's `max_tokens`.
    ///
    /// See the [`max_tokens`](field@Self::max_tokens) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn max_tokens(mut self, value: impl crate::IntoNullable<i64>) -> Self {
        self.max_tokens = value.into();
        self
    }

    /// Output parameters for the fallback attempt that uses this `fallbacks` entry's `model`, combined
    /// with the request's `output_config` one field at a time.
    ///
    /// See the [`output_config`](field@Self::output_config) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn output_config(mut self, value: impl crate::IntoNullable<BetaOutputConfig>) -> Self {
        self.output_config = value.into();
        self
    }

    /// The inference speed mode for the fallback attempt that uses this `fallbacks` entry's `model`.
    /// If you leave it out, the attempt runs at `fast` speed only when the request sets `speed` to `fast`
    /// and your organization can use fast mode on `model`.
    ///
    /// See the [`speed`](field@Self::speed) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn speed(mut self, value: impl crate::IntoNullable<BetaSpeed>) -> Self {
        self.speed = value.into();
        self
    }

    /// The thinking configuration for the fallback attempt that uses this `fallbacks` entry's `model`.
    /// If you leave it out, the attempt uses the request's `thinking` when `model` supports that thinking `type`.
    ///
    /// See the [`thinking`](field@Self::thinking) field for details.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn thinking(mut self, value: impl crate::IntoNullable<BetaFallbackParamThinking>) -> Self {
        self.thinking = value.into();
        self
    }
}

/// The thinking configuration for the fallback attempt that uses this `fallbacks` entry's `model`. If
/// you leave it out, the attempt uses the request's `thinking` when `model` supports that thinking `type`.
///
/// If you leave it out and the request's thinking `type` is `between_tools` but `model` doesn't support
/// `between_tools`, the attempt uses `disabled` if `model` supports it. Otherwise, if `model` doesn't
/// support the request's thinking `type`, if the request doesn't set `thinking`, or if you set this field
/// to `null`, the attempt uses the thinking `type` that `model` uses when a request leaves out `thinking`.
/// The request's `thinking.display` still applies where `model` allows it.
///
/// These rules apply with the `server-side-fallback-2026-07-01` beta header.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum BetaFallbackParamThinking {
    /// `"type": "enabled"`
    #[wire("enabled")]
    Enabled(BetaThinkingConfigEnabled),
    /// `"type": "disabled"`
    #[wire("disabled")]
    Disabled(BetaThinkingConfigDisabled),
    /// `"type": "between_tools"`
    #[wire("between_tools")]
    BetweenTools(BetaThinkingConfigBetweenTools),
    /// `"type": "adaptive"`
    #[wire("adaptive")]
    Adaptive(BetaThinkingConfigAdaptive),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaFallbackParamThinking {
    /// Creates a value whose `type` field is `enabled`.
    #[must_use]
    #[inline]
    pub fn enabled(budget_tokens: i64) -> Self {
        Self::Enabled(BetaThinkingConfigEnabled::new(budget_tokens))
    }

    /// Creates a value whose `type` field is `disabled`.
    #[must_use]
    #[inline]
    pub fn disabled() -> Self {
        Self::Disabled(BetaThinkingConfigDisabled::new())
    }

    /// Creates a value whose `type` field is `between_tools`.
    #[must_use]
    #[inline]
    pub fn between_tools() -> Self {
        Self::BetweenTools(BetaThinkingConfigBetweenTools::new())
    }

    /// Creates a value whose `type` field is `adaptive`.
    #[must_use]
    #[inline]
    pub fn adaptive() -> Self {
        Self::Adaptive(BetaThinkingConfigAdaptive::new())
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
            Self::Enabled(_) => "enabled",
            Self::Disabled(_) => "disabled",
            Self::BetweenTools(_) => "between_tools",
            Self::Adaptive(_) => "adaptive",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `block_binding` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn block_binding(&self) -> Option<Cow<'_, BetaThinkingBlockBinding>> {
        match self {
            Self::Enabled(value) => value.block_binding.as_option().map(Cow::Borrowed),
            Self::Adaptive(value) => value.block_binding.as_option().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["block_binding"]).map(Cow::Owned)
            }
            _ => None,
        }
    }

    /// Returns the variant's `display` field, or `None` if there is none.
    ///
    /// For `Unknown`, each call deserializes the field, and returns `None` if it is null or fails [validation](crate::types#validation).
    /// [`field`](method@Self::field) still has the JSON.
    ///
    /// To set the field, call the setter on the variant's struct, which converts into this enum.
    #[must_use]
    #[inline]
    pub fn display(&self) -> Option<Cow<'_, BetaThinkingDisplayMode>> {
        match self {
            Self::Enabled(value) => value.display.as_option().map(Cow::Borrowed),
            Self::Adaptive(value) => value.display.as_option().map(Cow::Borrowed),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["display"]).map(Cow::Owned)
            }
            _ => None,
        }
    }
}

impl From<BetaThinkingConfigEnabled> for BetaFallbackParamThinking {
    #[inline]
    fn from(value: BetaThinkingConfigEnabled) -> Self {
        Self::Enabled(value)
    }
}

impl From<BetaThinkingConfigDisabled> for BetaFallbackParamThinking {
    #[inline]
    fn from(value: BetaThinkingConfigDisabled) -> Self {
        Self::Disabled(value)
    }
}

impl From<BetaThinkingConfigBetweenTools> for BetaFallbackParamThinking {
    #[inline]
    fn from(value: BetaThinkingConfigBetweenTools) -> Self {
        Self::BetweenTools(value)
    }
}

impl From<BetaThinkingConfigAdaptive> for BetaFallbackParamThinking {
    #[inline]
    fn from(value: BetaThinkingConfigAdaptive) -> Self {
        Self::Adaptive(value)
    }
}

impl TryFrom<serde_json::Value> for BetaFallbackParamThinking {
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

impl<T: Into<BetaFallbackParamThinking>> From<T> for Nullable<BetaFallbackParamThinking> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// The `from` model declined for policy reasons.
///
/// On the wire: a JSON object with `"type": "refusal"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "refusal")]
#[non_exhaustive]
pub struct BetaFallbackRefusalTrigger {
    /// The policy category that triggered the `from` model's refusal at this hop. `null` when the refusal
    /// doesn't map to a named category. Same vocabulary as `stop_details.category`.
    #[wire(required)]
    pub category: Option<BetaRefusalCategory>,
    pub(crate) rest: Rest,
}

/// Opt-in server-side retry on one or more substitute models when the requested model declines for policy
/// reasons. Tried in order: if the first entry also declines, the second is tried, and so on. Some models
/// don't support fallbacks; on those models, a list of fallback models returns a 400 error. See [Server-side
/// fallback](https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback#server-side-fallback).
/// The string "default" requests the requested model's server-defined default fallback configuration.
/// On a model that doesn't support fallbacks, the request runs on the requested model alone, so a declined
/// request stays declined.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaFallbacksParam {
    /// A JSON array.
    Fallbacks(Vec<BetaFallbackParam>),
    /// Wire value: `default`.
    #[wire("default")]
    Default,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaFallbacksParam {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }
}

impl TryFrom<serde_json::Value> for BetaFallbacksParam {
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

impl<T: Into<BetaFallbackParam>, const N: usize> From<[T; N]> for BetaFallbacksParam {
    fn from(values: [T; N]) -> Self {
        Self::Fallbacks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaFallbackParam>> From<Vec<T>> for BetaFallbacksParam {
    #[inline]
    fn from(values: Vec<T>) -> Self {
        Self::Fallbacks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaFallbackParam>> FromIterator<T> for BetaFallbacksParam {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        Self::Fallbacks(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BetaFallbacksParam>> From<T> for Nullable<BetaFallbacksParam> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}
