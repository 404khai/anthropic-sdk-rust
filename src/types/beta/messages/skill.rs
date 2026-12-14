// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Specification for a skill to be loaded in a container.
#[derive(Clone, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct BetaSkillParams {
    /// Skill ID
    pub skill_id: String,
    /// Type of skill \- either 'anthropic' (built-in) or 'custom' (user-defined)
    #[wire(rename = "type")]
    pub skill_type: BetaSkillParamsType,
    /// Skill version or 'latest' for most recent version
    pub version: Option<String>,
    pub(crate) rest: Rest,
}

impl BetaSkillParams {
    /// Skill version or 'latest' for most recent version
    #[must_use]
    pub fn version(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.version = value.into_option();
        self
    }
}

/// A builder for [`BetaSkillParams`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `skill_id`
/// - `skill_type`
#[must_use]
pub struct BetaSkillParamsBuilder<_S>(BetaSkillParams, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum skill_id {}

    #[derive(Debug)]
    pub enum skill_type {}

    impl BetaSkillParams {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaSkillParamsBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaSkillParamsBuilder<(Unset<skill_id>, Unset<skill_type>)> {
            let blank = Self {
                skill_id: Wire::empty(),
                skill_type: Wire::empty(),
                version: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaSkillParamsBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaSkillParamsBuilder<(_S1, _S2)> {
    /// Skill ID
    #[inline]
    pub fn skill_id(mut self, value: impl Into<String>) -> BetaSkillParamsBuilder<(Set, _S2)> {
        self.0.skill_id = value.into();
        BetaSkillParamsBuilder(self.0, PhantomData)
    }

    /// Type of skill \- either 'anthropic' (built-in) or 'custom' (user-defined)
    #[inline]
    pub fn skill_type(
        mut self,
        value: impl Into<BetaSkillParamsType>,
    ) -> BetaSkillParamsBuilder<(_S1, Set)> {
        self.0.skill_type = value.into();
        BetaSkillParamsBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaSkillParams
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaSkillParamsBuilder<_S> {
    /// Skill version or 'latest' for most recent version
    #[inline]
    pub fn version(mut self, value: impl crate::IntoOption<String>) -> Self {
        self.0 = self.0.version(value);
        self
    }

    /// Sets a field by its JSON name, as [`BetaSkillParams::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaSkillParamsBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaSkillParamsBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaSkillParamsBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Type of skill \- either 'anthropic' (built-in) or 'custom' (user-defined)
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaSkillParamsType {
    /// Wire value: `anthropic`.
    Anthropic,
    /// Wire value: `custom`.
    Custom,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaSkillParamsType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Anthropic => "anthropic",
            Self::Custom => "custom",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["anthropic", "custom"]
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
            "anthropic" => Some(Self::Anthropic),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaSkillParamsType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaSkillParamsType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaSkillParamsType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaSkillParamsType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaSkillParamsType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaSkillParamsType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
