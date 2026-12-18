// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`BetaImageBlockParamSource::Base64`], [`BetaMcpToolResultImageBlockSource::Base64`],
/// and [`BetaMcpToolResultImageBlockParamSource::Base64`] variants.
///
/// On the wire: a JSON object with `"type": "base64"`.
///
/// [`BetaImageBlockParamSource::Base64`]: variant@crate::types::beta::messages::BetaImageBlockParamSource::Base64
/// [`BetaMcpToolResultImageBlockParamSource::Base64`]: variant@crate::types::beta::messages::BetaMcpToolResultImageBlockParamSource::Base64
/// [`BetaMcpToolResultImageBlockSource::Base64`]: variant@crate::types::beta::messages::BetaMcpToolResultImageBlockSource::Base64
#[derive(Clone, Object)]
#[wire(both, tag = "base64")]
#[non_exhaustive]
pub struct BetaBase64ImageSource {
    /// The `data` field.
    #[wire(base64)]
    pub data: String,
    /// The `media_type` field.
    pub media_type: BetaBase64ImageSourceMediaType,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaBase64ImageSource`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `data`
/// - `media_type`
#[must_use]
pub struct BetaBase64ImageSourceBuilder<_S>(BetaBase64ImageSource, PhantomData<fn() -> _S>);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum data {}

    #[derive(Debug)]
    pub enum media_type {}

    impl BetaBase64ImageSource {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaBase64ImageSourceBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaBase64ImageSourceBuilder<(Unset<data>, Unset<media_type>)> {
            let blank = Self {
                data: Wire::empty(),
                media_type: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaBase64ImageSourceBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaBase64ImageSourceBuilder<(_S1, _S2)> {
    /// Sets [`data`](field@BetaBase64ImageSource::data).
    #[inline]
    pub fn data(mut self, value: impl Into<String>) -> BetaBase64ImageSourceBuilder<(Set, _S2)> {
        self.0.data = value.into();
        BetaBase64ImageSourceBuilder(self.0, PhantomData)
    }

    /// Sets [`media_type`](field@BetaBase64ImageSource::media_type).
    #[inline]
    pub fn media_type(
        mut self,
        value: impl Into<BetaBase64ImageSourceMediaType>,
    ) -> BetaBase64ImageSourceBuilder<(_S1, Set)> {
        self.0.media_type = value.into();
        BetaBase64ImageSourceBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaBase64ImageSource
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaBase64ImageSourceBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaBase64ImageSource::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaBase64ImageSourceBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaBase64ImageSourceBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaBase64ImageSourceBuilder")
            .field(&self.0)
            .finish()
    }
}

/// The type of the [`BetaBase64ImageSource::media_type`] field.
///
/// [`BetaBase64ImageSource::media_type`]: field@crate::types::beta::messages::BetaBase64ImageSource::media_type
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum BetaBase64ImageSourceMediaType {
    /// Wire value: `image/jpeg`.
    Jpeg,
    /// Wire value: `image/png`.
    Png,
    /// Wire value: `image/gif`.
    Gif,
    /// Wire value: `image/webp`.
    WebP,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl BetaBase64ImageSourceMediaType {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Gif => "image/gif",
            Self::WebP => "image/webp",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["image/jpeg", "image/png", "image/gif", "image/webp"]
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
            "image/jpeg" => Some(Self::Jpeg),
            "image/png" => Some(Self::Png),
            "image/gif" => Some(Self::Gif),
            "image/webp" => Some(Self::WebP),
            _ => None,
        }
    }
}

impl TryFrom<&str> for BetaBase64ImageSourceMediaType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for BetaBase64ImageSourceMediaType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for BetaBase64ImageSourceMediaType {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for BetaBase64ImageSourceMediaType {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for BetaBase64ImageSourceMediaType {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for BetaBase64ImageSourceMediaType {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

/// Carried by the [`BetaRequestDocumentBlockSource::Base64`] and [`BetaDocumentBlockSource::Base64`] variants.
///
/// On the wire: a JSON object with `"type": "base64"` and `"media_type": "application/pdf"`.
///
/// [`BetaRequestDocumentBlockSource::Base64`]: variant@crate::types::beta::messages::BetaRequestDocumentBlockSource::Base64
/// [`BetaDocumentBlockSource::Base64`]: variant@crate::types::beta::messages::BetaDocumentBlockSource::Base64
#[derive(Clone, Object)]
#[wire(both, tag = "base64", constant("media_type" = "application/pdf"))]
#[non_exhaustive]
pub struct BetaBase64PdfSource {
    /// The `data` field.
    #[wire(base64)]
    pub data: String,
    pub(crate) rest: Rest,
}

impl BetaBase64PdfSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(data: impl Into<String>) -> Self {
        Self {
            data: data.into(),
            rest: Rest::NONE,
        }
    }

    /// Returns the `media_type` field. It is normally `application/pdf`, but a newer version of the
    /// API may send another value.
    #[must_use]
    #[inline]
    pub fn media_type(&self) -> &str {
        self.rest.constant(Self::SHAPE, "media_type")
    }
}
