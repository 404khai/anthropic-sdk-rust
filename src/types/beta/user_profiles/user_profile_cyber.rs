// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// A user profile's standing in the Cyber Verification Program, which relaxes cyber safeguards for requests
/// that name the profile.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaUserProfileCyberProgram {
    /// What a request that names the profile must allow to get the relaxed safeguards of every `active`
    /// tier. `null` when no tier is `active`, and wherever `tiers` is `{}`.
    #[wire(required, lazy)]
    pub requirements: Option<BetaUserProfileCyberRequirements>,
    /// `active` when at least one tier is `active`, or when the profile has the program's access to earlier
    /// models. That access is not a tier: a profile that has it alone reads `active` with every tier
    /// `inactive`, or with `tiers` `{}` on a response that does not report tiers. When nothing is `active`,
    /// `pending` means that an application or enrollment is under review, or that what Anthropic approved
    /// does not yet apply to this profile, and `rejected` means that the application or enrollment was declined.
    pub status: BetaUserProfileProgramStatus,
    /// The program's tiers, keyed by tier: `a` (Specialized Access), `b` (Red Team Access) and `c` (Defense
    /// Access). A response reports either every tier or none. When it reports them, as retrieving the
    /// profile normally does, every tier has a key, whether or not it applies to the profile. When it
    /// does not, as in the list of user profiles, `tiers` is `{}`, which does not mean that the tiers
    /// are inactive. No tier implies another, so read the tier you need. Anthropic may add tiers; ignore
    /// a key you do not recognize.
    #[wire(lazy)]
    pub tiers: BTreeMap<String, BetaUserProfileCyberTier>,
    pub(crate) rest: Rest,
}

/// What a request that names the profile must allow to get the relaxed safeguards of the profile's `active`
/// tiers. A field reads `true` when at least one of those tiers has the requirement and Anthropic has
/// not waived it on that tier for the profile. A request that does not meet a requirement is still served,
/// without the relaxed safeguards of the tiers that have it. The values differ between profiles and
/// can change, so read them rather than assuming them.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaUserProfileCyberRequirements {
    /// Whether Anthropic must be able to retain the request's inference data.
    pub data_retention: bool,
    /// Whether Anthropic personnel must be allowed to review the data retained from the request.
    pub human_review: bool,
    pub(crate) rest: Rest,
}

/// One tier of the Cyber Verification Program.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaUserProfileCyberTier {
    /// `active` when the tier applies to the profile, otherwise `inactive`. The response does not say
    /// why a tier is `inactive`: it can be in review, declined, withdrawn, never applied for, or approved
    /// but not applied to this profile.
    pub status: BetaUserProfileCyberTierStatus,
    pub(crate) rest: Rest,
}

/// `active` when the tier applies to the profile, otherwise `inactive`. The response does not say why
/// a tier is `inactive`: it can be in review, declined, withdrawn, never applied for, or approved but
/// not applied to this profile.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaUserProfileCyberTierStatus {
    /// Wire value: `active`.
    Active,
    /// Wire value: `inactive`.
    Inactive,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaUserProfileCyberTierStatus {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Inactive => "inactive",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["active", "inactive"]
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
            "active" => Some(Self::Active),
            "inactive" => Some(Self::Inactive),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaUserProfileCyberTierStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaUserProfileCyberTierStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaUserProfileCyberTierStatus {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaUserProfileCyberTierStatus {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaUserProfileCyberTierStatus {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaUserProfileCyberTierStatus {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}
