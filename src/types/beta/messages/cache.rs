// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The `cache_control` parameter of [`MessageCreateParams`] and [`MessageCountTokensParams`].
///
/// Also the type of the [`BetaTool::cache_control`], [`BetaMcpToolset::cache_control`], and 50 other
/// `cache_control` fields.
///
/// [`MessageCreateParams`]: crate::types::beta::messages::MessageCreateParams
/// [`MessageCountTokensParams`]: crate::types::beta::messages::MessageCountTokensParams
/// [`BetaTool::cache_control`]: field@crate::types::beta::messages::BetaTool::cache_control
/// [`BetaMcpToolset::cache_control`]: field@crate::types::beta::messages::BetaMcpToolset::cache_control
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(both, by = "type")]
#[non_exhaustive]
pub enum BetaCacheControl {
    /// `"type": "ephemeral"`
    #[wire("ephemeral")]
    Ephemeral(BetaCacheControlEphemeral),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaCacheControl {
    /// Creates a value whose `type` field is `ephemeral`.
    #[must_use]
    #[inline]
    pub fn ephemeral() -> Self {
        Self::Ephemeral(BetaCacheControlEphemeral::new())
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
            Self::Ephemeral(_) => "ephemeral",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaCacheControlEphemeral> for BetaCacheControl {
    #[inline]
    fn from(value: BetaCacheControlEphemeral) -> Self {
        Self::Ephemeral(value)
    }
}

impl TryFrom<serde_json::Value> for BetaCacheControl {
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

impl<T: Into<BetaCacheControl>> From<T> for Nullable<BetaCacheControl> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Carried by the [`BetaCacheControl::Ephemeral`] and [`BetaAdvisorTool20260301Caching::Ephemeral`] variants.
///
/// On the wire: a JSON object with `"type": "ephemeral"`.
///
/// [`BetaCacheControl::Ephemeral`]: variant@crate::types::beta::messages::BetaCacheControl::Ephemeral
/// [`BetaAdvisorTool20260301Caching::Ephemeral`]: variant@crate::types::beta::messages::BetaAdvisorTool20260301Caching::Ephemeral
#[derive(Clone, Default, Object)]
#[wire(both, tag = "ephemeral")]
#[non_exhaustive]
pub struct BetaCacheControlEphemeral {
    /// The time-to-live for the cache control breakpoint.
    ///
    /// This may be one the following values:
    /// - `5m`: 5 minutes
    /// - `1h`: 1 hour
    ///
    /// Defaults to `5m`. See [prompt caching pricing](https://platform.claude.com/docs/en/build-with-claude/prompt-caching)
    /// for details.
    pub ttl: Option<BetaCacheControlEphemeralTtl>,
    pub(crate) rest: Rest,
}

impl BetaCacheControlEphemeral {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// The time-to-live for the cache control breakpoint.
    ///
    /// See the [`ttl`](field@Self::ttl) field for details.
    #[must_use]
    pub fn ttl(mut self, value: impl crate::IntoOption<BetaCacheControlEphemeralTtl>) -> Self {
        self.ttl = value.into_option();
        self
    }
}

/// The time-to-live for the cache control breakpoint.
///
/// This may be one the following values:
/// - `5m`: 5 minutes
/// - `1h`: 1 hour
///
/// Defaults to `5m`. See [prompt caching pricing](https://platform.claude.com/docs/en/build-with-claude/prompt-caching)
/// for details.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaCacheControlEphemeralTtl {
    /// 5 minutes.
    ///
    /// Wire value: `5m`.
    FiveMinutes,
    /// 1 hour.
    ///
    /// Wire value: `1h`.
    OneHour,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaCacheControlEphemeralTtl {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::FiveMinutes => "5m",
            Self::OneHour => "1h",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["5m", "1h"]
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
            "5m" => Some(Self::FiveMinutes),
            "1h" => Some(Self::OneHour),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaCacheControlEphemeralTtl {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaCacheControlEphemeralTtl {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaCacheControlEphemeralTtl {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaCacheControlEphemeralTtl {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaCacheControlEphemeralTtl {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaCacheControlEphemeralTtl {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(BetaCacheControlEphemeralTtl);

/// The type of the [`BetaAnalyticsUsageUsersItem::cache_creation`], [`BetaUsage::cache_creation`], and
/// 6 other `cache_creation` fields.
///
/// [`BetaUsage::cache_creation`]: field@crate::types::beta::messages::BetaUsage::cache_creation
/// [`BetaAnalyticsUsageUsersItem::cache_creation`]: field@crate::types::beta::organization::analytics::BetaAnalyticsUsageUsersItem::cache_creation
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaCacheCreation {
    /// The number of input tokens used to create the 1 hour cache entry.
    #[wire(default = "0")]
    pub ephemeral_1h_input_tokens: i64,
    /// The number of input tokens used to create the 5 minute cache entry.
    #[wire(default = "0")]
    pub ephemeral_5m_input_tokens: i64,
    pub(crate) rest: Rest,
}

/// A `cache_miss_reason` for a request whose `messages` differ from the previous request's in an earlier
/// entry, instead of only having entries appended. The `model`, `system`, and `tools` match.
///
/// See the [cache diagnostics guide](https://platform.claude.com/docs/en/build-with-claude/cache-diagnostics#cache-miss-reason-types)
/// to learn what to change for each reason.
///
/// On the wire: a JSON object with `"type": "messages_changed"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "messages_changed")]
#[non_exhaustive]
pub struct BetaCacheMissMessagesChanged {
    /// Approximate number of input tokens that would have been read from cache had the prefix matched
    /// the previous request.
    pub cache_missed_input_tokens: i64,
    pub(crate) rest: Rest,
}

/// A `cache_miss_reason` for a request whose `model` or `speed` differs from the previous request's.
///
/// See the [cache diagnostics guide](https://platform.claude.com/docs/en/build-with-claude/cache-diagnostics#cache-miss-reason-types)
/// to learn what to change for each reason.
///
/// On the wire: a JSON object with `"type": "model_changed"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "model_changed")]
#[non_exhaustive]
pub struct BetaCacheMissModelChanged {
    /// Approximate number of input tokens that would have been read from cache had the prefix matched
    /// the previous request.
    pub cache_missed_input_tokens: i64,
    pub(crate) rest: Rest,
}

/// A `cache_miss_reason` for when the API doesn't have a stored record of the request that `diagnostics.previous_message_id` references.
///
/// This doesn't mean that this request changed.
///
/// See the [cache diagnostics guide](https://platform.claude.com/docs/en/build-with-claude/cache-diagnostics#cache-miss-reason-types)
/// to learn what to change for each reason.
///
/// On the wire: a JSON object with `"type": "previous_message_not_found"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "previous_message_not_found")]
#[non_exhaustive]
pub struct BetaCacheMissPreviousMessageNotFound {
    pub(crate) rest: Rest,
}

/// The type of the [`BetaDiagnostics::cache_miss_reason`] field.
///
/// [`BetaDiagnostics::cache_miss_reason`]: field@crate::types::beta::messages::BetaDiagnostics::cache_miss_reason
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaCacheMissReason {
    /// A `cache_miss_reason` for a request whose `model` or `speed` differs from the previous request's.
    ///
    /// `"type": "model_changed"`
    #[wire("model_changed")]
    ModelChanged(BetaCacheMissModelChanged),
    /// A `cache_miss_reason` for a request whose `system` differs from the previous request's.
    ///
    /// `"type": "system_changed"`
    #[wire("system_changed")]
    SystemChanged(BetaCacheMissSystemChanged),
    /// A `cache_miss_reason` for a request whose `tools` differ from the previous request's, for example
    /// because tools were added, removed, or reordered.
    ///
    /// `"type": "tools_changed"`
    #[wire("tools_changed")]
    ToolsChanged(BetaCacheMissToolsChanged),
    /// A `cache_miss_reason` for a request whose `messages` differ from the previous request's in an
    /// earlier entry, instead of only having entries appended. The `model`, `system`, and `tools` match.
    ///
    /// `"type": "messages_changed"`
    #[wire("messages_changed")]
    MessagesChanged(BetaCacheMissMessagesChanged),
    /// A `cache_miss_reason` for when the API doesn't have a stored record of the request that `diagnostics.previous_message_id` references.
    ///
    /// `"type": "previous_message_not_found"`
    #[wire("previous_message_not_found")]
    PreviousMessageNotFound(BetaCacheMissPreviousMessageNotFound),
    /// A `cache_miss_reason` for when the API can't give a diagnosis. The request itself was processed normally.
    ///
    /// `"type": "unavailable"`
    #[wire("unavailable")]
    Unavailable(BetaCacheMissUnavailable),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaCacheMissReason {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::ModelChanged(_) => "model_changed",
            Self::SystemChanged(_) => "system_changed",
            Self::ToolsChanged(_) => "tools_changed",
            Self::MessagesChanged(_) => "messages_changed",
            Self::PreviousMessageNotFound(_) => "previous_message_not_found",
            Self::Unavailable(_) => "unavailable",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `cache_missed_input_tokens` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn cache_missed_input_tokens(&self) -> Option<i64> {
        match self {
            Self::ModelChanged(value) => Some(value.cache_missed_input_tokens),
            Self::SystemChanged(value) => Some(value.cache_missed_input_tokens),
            Self::ToolsChanged(value) => Some(value.cache_missed_input_tokens),
            Self::MessagesChanged(value) => Some(value.cache_missed_input_tokens),
            Self::Unknown(value) => {
                crate::wire::valid_value(&value.as_json()["cache_missed_input_tokens"])
            }
            _ => None,
        }
    }
}

impl From<BetaCacheMissModelChanged> for BetaCacheMissReason {
    #[inline]
    fn from(value: BetaCacheMissModelChanged) -> Self {
        Self::ModelChanged(value)
    }
}

impl From<BetaCacheMissSystemChanged> for BetaCacheMissReason {
    #[inline]
    fn from(value: BetaCacheMissSystemChanged) -> Self {
        Self::SystemChanged(value)
    }
}

impl From<BetaCacheMissToolsChanged> for BetaCacheMissReason {
    #[inline]
    fn from(value: BetaCacheMissToolsChanged) -> Self {
        Self::ToolsChanged(value)
    }
}

impl From<BetaCacheMissMessagesChanged> for BetaCacheMissReason {
    #[inline]
    fn from(value: BetaCacheMissMessagesChanged) -> Self {
        Self::MessagesChanged(value)
    }
}

impl From<BetaCacheMissPreviousMessageNotFound> for BetaCacheMissReason {
    #[inline]
    fn from(value: BetaCacheMissPreviousMessageNotFound) -> Self {
        Self::PreviousMessageNotFound(value)
    }
}

impl From<BetaCacheMissUnavailable> for BetaCacheMissReason {
    #[inline]
    fn from(value: BetaCacheMissUnavailable) -> Self {
        Self::Unavailable(value)
    }
}

/// A `cache_miss_reason` for a request whose `system` differs from the previous request's.
///
/// See the [cache diagnostics guide](https://platform.claude.com/docs/en/build-with-claude/cache-diagnostics#cache-miss-reason-types)
/// to learn what to change for each reason.
///
/// On the wire: a JSON object with `"type": "system_changed"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "system_changed")]
#[non_exhaustive]
pub struct BetaCacheMissSystemChanged {
    /// Approximate number of input tokens that would have been read from cache had the prefix matched
    /// the previous request.
    pub cache_missed_input_tokens: i64,
    pub(crate) rest: Rest,
}

/// A `cache_miss_reason` for a request whose `tools` differ from the previous request's, for example
/// because tools were added, removed, or reordered.
///
/// See the [cache diagnostics guide](https://platform.claude.com/docs/en/build-with-claude/cache-diagnostics#cache-miss-reason-types)
/// to learn what to change for each reason.
///
/// On the wire: a JSON object with `"type": "tools_changed"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "tools_changed")]
#[non_exhaustive]
pub struct BetaCacheMissToolsChanged {
    /// Approximate number of input tokens that would have been read from cache had the prefix matched
    /// the previous request.
    pub cache_missed_input_tokens: i64,
    pub(crate) rest: Rest,
}

/// A `cache_miss_reason` for when the API can't give a diagnosis. The request itself was processed normally.
///
/// This includes a request whose `model`, `system`, and `tools` match the previous request's but whose
/// other prompt-affecting parameters, such as `thinking` or `tool_choice`, differ.
///
/// See the [cache diagnostics guide](https://platform.claude.com/docs/en/build-with-claude/cache-diagnostics#cache-miss-reason-types)
/// to learn what to change for each reason.
///
/// On the wire: a JSON object with `"type": "unavailable"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "unavailable")]
#[non_exhaustive]
pub struct BetaCacheMissUnavailable {
    pub(crate) rest: Rest,
}
