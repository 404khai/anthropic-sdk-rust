// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// How hard Claude works on each turn. Sets `output_config.effort` on every Messages call the session makes.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsEffort {
    /// Low effort. Favors latency over reasoning depth.
    ///
    /// `"type": "low"`
    #[wire("low")]
    Low(BetaManagedAgentsEffortLow),
    /// Medium effort. Balances latency and reasoning depth.
    ///
    /// `"type": "medium"`
    #[wire("medium")]
    Medium(BetaManagedAgentsEffortMedium),
    /// High effort. Favors reasoning depth.
    ///
    /// `"type": "high"`
    #[wire("high")]
    High(BetaManagedAgentsEffortHigh),
    /// Extra-high effort. Not all models accept this level.
    ///
    /// `"type": "xhigh"`
    #[wire("xhigh", getter_name = "as_xhigh")]
    XHigh(BetaManagedAgentsEffortXHigh),
    /// Maximum effort. Favors reasoning depth over latency.
    ///
    /// `"type": "max"`
    #[wire("max")]
    Max(BetaManagedAgentsEffortMax),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsEffort {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Low(_) => "low",
            Self::Medium(_) => "medium",
            Self::High(_) => "high",
            Self::XHigh(_) => "xhigh",
            Self::Max(_) => "max",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsEffortLow> for BetaManagedAgentsEffort {
    #[inline]
    fn from(value: BetaManagedAgentsEffortLow) -> Self {
        Self::Low(value)
    }
}

impl From<BetaManagedAgentsEffortMedium> for BetaManagedAgentsEffort {
    #[inline]
    fn from(value: BetaManagedAgentsEffortMedium) -> Self {
        Self::Medium(value)
    }
}

impl From<BetaManagedAgentsEffortHigh> for BetaManagedAgentsEffort {
    #[inline]
    fn from(value: BetaManagedAgentsEffortHigh) -> Self {
        Self::High(value)
    }
}

impl From<BetaManagedAgentsEffortXHigh> for BetaManagedAgentsEffort {
    #[inline]
    fn from(value: BetaManagedAgentsEffortXHigh) -> Self {
        Self::XHigh(value)
    }
}

impl From<BetaManagedAgentsEffortMax> for BetaManagedAgentsEffort {
    #[inline]
    fn from(value: BetaManagedAgentsEffortMax) -> Self {
        Self::Max(value)
    }
}

/// High effort. Favors reasoning depth.
///
/// On the wire: a JSON object with `"type": "high"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "high")]
#[non_exhaustive]
pub struct BetaManagedAgentsEffortHigh {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsEffortHigh {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// How hard Claude works on each turn. Higher levels favor reasoning depth over latency. Not all models
/// accept every level; invalid combinations are rejected at create time.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaManagedAgentsEffortLevel {
    /// Low effort. Favors latency over reasoning depth.
    ///
    /// Wire value: `low`.
    Low,
    /// Medium effort. Balances latency and reasoning depth.
    ///
    /// Wire value: `medium`.
    Medium,
    /// High effort. Favors reasoning depth.
    ///
    /// Wire value: `high`.
    High,
    /// Extra-high effort. Not all models accept this level.
    ///
    /// Wire value: `xhigh`.
    XHigh,
    /// Maximum effort. Favors reasoning depth over latency.
    ///
    /// Wire value: `max`.
    Max,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaManagedAgentsEffortLevel {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::XHigh => "xhigh",
            Self::Max => "max",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["low", "medium", "high", "xhigh", "max"]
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
            "low" => Some(Self::Low),
            "medium" => Some(Self::Medium),
            "high" => Some(Self::High),
            "xhigh" => Some(Self::XHigh),
            "max" => Some(Self::Max),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaManagedAgentsEffortLevel {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaManagedAgentsEffortLevel {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaManagedAgentsEffortLevel {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaManagedAgentsEffortLevel {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaManagedAgentsEffortLevel {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaManagedAgentsEffortLevel {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Low effort. Favors latency over reasoning depth.
///
/// On the wire: a JSON object with `"type": "low"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "low")]
#[non_exhaustive]
pub struct BetaManagedAgentsEffortLow {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsEffortLow {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Maximum effort. Favors reasoning depth over latency.
///
/// On the wire: a JSON object with `"type": "max"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "max")]
#[non_exhaustive]
pub struct BetaManagedAgentsEffortMax {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsEffortMax {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Medium effort. Balances latency and reasoning depth.
///
/// On the wire: a JSON object with `"type": "medium"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "medium")]
#[non_exhaustive]
pub struct BetaManagedAgentsEffortMedium {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsEffortMedium {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The type of the [`BetaManagedAgentsModelConfigParams::effort`] and [`BetaManagedAgentsBedrockModelConfigParams::effort`] fields.
///
/// [`BetaManagedAgentsModelConfigParams::effort`]: field@crate::types::beta::agents::BetaManagedAgentsModelConfigParams::effort
/// [`BetaManagedAgentsBedrockModelConfigParams::effort`]: field@crate::types::beta::bedrock::agents::BetaManagedAgentsBedrockModelConfigParams::effort
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request)]
#[non_exhaustive]
pub enum BetaManagedAgentsEffortParams {
    /// How hard Claude works on each turn. Higher levels favor reasoning depth over latency. Not all
    /// models accept every level; invalid combinations are rejected at create time.
    Level(BetaManagedAgentsEffortLevel),
    /// Low effort. Favors latency over reasoning depth.
    Low(BetaManagedAgentsEffortLow),
    /// Medium effort. Balances latency and reasoning depth.
    Medium(BetaManagedAgentsEffortMedium),
    /// High effort. Favors reasoning depth.
    High(BetaManagedAgentsEffortHigh),
    /// Extra-high effort. Not all models accept this level.
    XHigh(BetaManagedAgentsEffortXHigh),
    /// Maximum effort. Favors reasoning depth over latency.
    Max(BetaManagedAgentsEffortMax),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsEffortParams {
    /// Accepts any JSON. Use it to send a variant or field that this version of the SDK does not
    /// know. JSON of a known variant becomes that variant, and other JSON `Unknown`. If a tag
    /// such as `type` names the variant, nothing else is checked: a field that is missing or does
    /// not fit reads as empty, and is sent as given until it is set.
    #[inline]
    #[must_use]
    pub fn from_raw(json: serde_json::Value) -> Self {
        crate::wire::from_value(json)
    }

    /// Returns the `type` of the variant, or `""` if it has none (for example, if the value is not
    /// a JSON object). For `Unknown`, returns the `type` field of the JSON.
    #[must_use]
    #[inline]
    pub fn kind(&self) -> &str {
        match self {
            Self::Level(_) => "",
            Self::Low(_) => "low",
            Self::Medium(_) => "medium",
            Self::High(_) => "high",
            Self::XHigh(_) => "xhigh",
            Self::Max(_) => "max",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsEffortLevel> for BetaManagedAgentsEffortParams {
    #[inline]
    fn from(value: BetaManagedAgentsEffortLevel) -> Self {
        Self::Level(value)
    }
}

impl From<BetaManagedAgentsEffortLow> for BetaManagedAgentsEffortParams {
    #[inline]
    fn from(value: BetaManagedAgentsEffortLow) -> Self {
        Self::Low(value)
    }
}

impl From<BetaManagedAgentsEffortMedium> for BetaManagedAgentsEffortParams {
    #[inline]
    fn from(value: BetaManagedAgentsEffortMedium) -> Self {
        Self::Medium(value)
    }
}

impl From<BetaManagedAgentsEffortHigh> for BetaManagedAgentsEffortParams {
    #[inline]
    fn from(value: BetaManagedAgentsEffortHigh) -> Self {
        Self::High(value)
    }
}

impl From<BetaManagedAgentsEffortXHigh> for BetaManagedAgentsEffortParams {
    #[inline]
    fn from(value: BetaManagedAgentsEffortXHigh) -> Self {
        Self::XHigh(value)
    }
}

impl From<BetaManagedAgentsEffortMax> for BetaManagedAgentsEffortParams {
    #[inline]
    fn from(value: BetaManagedAgentsEffortMax) -> Self {
        Self::Max(value)
    }
}

impl TryFrom<serde_json::Value> for BetaManagedAgentsEffortParams {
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

impl<T: Into<BetaManagedAgentsEffortParams>> From<T> for Nullable<BetaManagedAgentsEffortParams> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// Extra-high effort. Not all models accept this level.
///
/// On the wire: a JSON object with `"type": "xhigh"`.
#[derive(Clone, Default, Object)]
#[wire(both, tag = "xhigh")]
#[non_exhaustive]
pub struct BetaManagedAgentsEffortXHigh {
    pub(crate) rest: Rest,
}

impl BetaManagedAgentsEffortXHigh {
    /// Creates a value. This type has no fields to set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
}
