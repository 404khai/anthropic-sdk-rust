// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Carried by the [`ContentBlockParam::Image`], [`ToolResultBlockParamContentItem::Image`], and [`ContentBlockSourceContent::Image`] variants.
///
/// On the wire: a JSON object with `"type": "image"`.
///
/// [`ContentBlockParam::Image`]: variant@crate::types::messages::ContentBlockParam::Image
/// [`ContentBlockSourceContent::Image`]: variant@crate::types::messages::ContentBlockSourceContent::Image
/// [`ToolResultBlockParamContentItem::Image`]: variant@crate::types::messages::ToolResultBlockParamContentItem::Image
#[derive(Clone, Object)]
#[wire(request, tag = "image")]
#[non_exhaustive]
pub struct ImageBlockParam {
    /// The `source` field.
    pub source: ImageBlockParamSource,
    /// Create a cache control breakpoint at this content block.
    pub cache_control: Nullable<CacheControl>,
    /// Configures the transformations the server applies to this image before the model observes it.
    /// Each key names a condition the server transforms images for; its value selects the transformation
    /// applied. Omitted keys keep their default behavior, and an empty object is equivalent to omitting
    /// the field.
    pub transformations: Nullable<ImageTransformationsParam>,
    pub(crate) rest: Rest,
}

impl ImageBlockParam {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(source: impl Into<ImageBlockParamSource>) -> Self {
        Self {
            source: source.into(),
            cache_control: Nullable::Unset,
            transformations: Nullable::Unset,
            rest: Rest::NONE,
        }
    }

    /// Create a cache control breakpoint at this content block.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn cache_control(mut self, value: impl crate::IntoNullable<CacheControl>) -> Self {
        self.cache_control = value.into();
        self
    }

    /// Configures the transformations the server applies to this image before the model observes it.
    /// Each key names a condition the server transforms images for; its value selects the transformation
    /// applied. Omitted keys keep their default behavior, and an empty object is equivalent to omitting
    /// the field.
    ///
    /// Pass [`Nullable::Null`](crate::Nullable::Null) to send `null`.
    #[must_use]
    pub fn transformations(
        mut self,
        value: impl crate::IntoNullable<ImageTransformationsParam>,
    ) -> Self {
        self.transformations = value.into();
        self
    }
}

/// The type of the [`ImageBlockParam::source`] field.
///
/// [`ImageBlockParam::source`]: field@crate::types::messages::ImageBlockParam::source
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(request, by = "type")]
#[non_exhaustive]
pub enum ImageBlockParamSource {
    /// `"type": "base64"`
    #[wire("base64")]
    Base64(Base64ImageSource),
    /// `"type": "url"`
    #[wire("url")]
    Url(UrlImageSource),
    /// `"type": "file"`
    #[wire("file")]
    File(FileImageSource),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl ImageBlockParamSource {
    /// Creates a value whose `type` field is `base64`.
    #[must_use]
    pub fn base64(
        data: impl Into<String>,
        media_type: impl Into<Base64ImageSourceMediaType>,
    ) -> Self {
        Self::Base64(
            Base64ImageSource::builder()
                .data(data)
                .media_type(media_type)
                .build(),
        )
    }

    /// Creates a value whose `type` field is `url`.
    #[must_use]
    pub fn url(url: impl Into<String>) -> Self {
        Self::Url(UrlImageSource::new(url))
    }

    /// Creates a value whose `type` field is `file`.
    #[must_use]
    pub fn file(file_id: impl Into<String>) -> Self {
        Self::File(FileImageSource::new(file_id))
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
            Self::Base64(_) => "base64",
            Self::Url(_) => "url",
            Self::File(_) => "file",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<Base64ImageSource> for ImageBlockParamSource {
    #[inline]
    fn from(value: Base64ImageSource) -> Self {
        Self::Base64(value)
    }
}

impl From<UrlImageSource> for ImageBlockParamSource {
    #[inline]
    fn from(value: UrlImageSource) -> Self {
        Self::Url(value)
    }
}

impl From<FileImageSource> for ImageBlockParamSource {
    #[inline]
    fn from(value: FileImageSource) -> Self {
        Self::File(value)
    }
}

impl TryFrom<serde_json::Value> for ImageBlockParamSource {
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

/// The longest side of one or more images in the request exceeds the image size limit. Scale each image
/// in `paths` so that neither side exceeds `max_side_length_pixels`, or remove it, then retry.
///
/// On the wire: a JSON object with `"error_code": "image_dimensions_too_large"`.
#[derive(Clone, Object)]
#[wire(reply, constant("error_code" = "image_dimensions_too_large"))]
#[non_exhaustive]
pub struct ImageDimensionsTooLargeErrorDetails {
    /// The limit the images exceeded: the largest width or height, in pixels, that an image on this request
    /// may have.
    pub max_side_length_pixels: i64,
    /// The position of every image over the limit, in the order you sent them, nested blocks included,
    /// such as `messages.0.content.1`, or `messages.0.content.1.content.0` for an image in a `tool_result` block.
    pub paths: Vec<String>,
    pub(crate) rest: Rest,
}

impl ImageDimensionsTooLargeErrorDetails {
    /// Returns the `error_code` field. It is normally `image_dimensions_too_large`, but a newer version
    /// of the API may send another value.
    #[must_use]
    #[inline]
    pub fn error_code(&self) -> &str {
        self.rest.constant(Self::SHAPE, "error_code")
    }
}

/// Configures the transformations the server applies to this image before the model observes it. Each
/// key names a condition the server transforms images for; its value selects the transformation applied.
/// Omitted keys keep their default behavior, and an empty object is equivalent to omitting the field.
#[derive(Clone, Default, Object)]
#[wire(request)]
#[non_exhaustive]
pub struct ImageTransformationsParam {
    /// What the server does when this image exceeds the model's maximum image size. `"downsize"` (the
    /// default) scales the image down to fit, which changes the dimensions the model observes without
    /// telling you. `"error"` instead rejects the request with a 400 error naming the image's dimensions
    /// and the largest dimensions that fit, so you can scale the image deliberately — your image is
    /// never silently scaled down.
    pub oversized_image: Option<ImageTransformationsParamOversizedImage>,
    pub(crate) rest: Rest,
}

impl ImageTransformationsParam {
    /// Creates a value with no optional fields set.
    #[must_use]
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// What the server does when this image exceeds the model's maximum image size. `"downsize"` (the
    /// default) scales the image down to fit, which changes the dimensions the model observes without
    /// telling you. `"error"` instead rejects the request with a 400 error naming the image's dimensions
    /// and the largest dimensions that fit, so you can scale the image deliberately — your image is
    /// never silently scaled down.
    #[must_use]
    pub fn oversized_image(
        mut self,
        value: impl crate::IntoOption<ImageTransformationsParamOversizedImage>,
    ) -> Self {
        self.oversized_image = value.into_option();
        self
    }
}

impl<T: Into<ImageTransformationsParam>> From<T> for Nullable<ImageTransformationsParam> {
    fn from(value: T) -> Self {
        Self::Some(value.into())
    }
}

/// What the server does when this image exceeds the model's maximum image size. `"downsize"` (the default)
/// scales the image down to fit, which changes the dimensions the model observes without telling you.
/// `"error"` instead rejects the request with a 400 error naming the image's dimensions and the largest
/// dimensions that fit, so you can scale the image deliberately — your image is never silently scaled down.
#[derive(Clone, Debug, PartialEq, Eq, Hash, StringEnum)]
#[non_exhaustive]
pub enum ImageTransformationsParamOversizedImage {
    /// Wire value: `downsize`.
    Downsize,
    /// Wire value: `error`.
    Error,
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownValue),
}

impl ImageTransformationsParamOversizedImage {
    /// Returns the string that the API uses for the value.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Downsize => "downsize",
            Self::Error => "error",
            Self::Unknown(value) => value.as_str(),
        }
    }

    /// Returns the values that this version of the SDK knows.
    #[inline]
    #[must_use]
    pub const fn values() -> &'static [&'static str] {
        &["downsize", "error"]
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
            "downsize" => Some(Self::Downsize),
            "error" => Some(Self::Error),
            _ => None,
        }
    }
}

impl TryFrom<&str> for ImageTransformationsParamOversizedImage {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &str) -> Result<Self, crate::error::ParseEnumError> {
        Self::known(text).ok_or_else(|| crate::error::ParseEnumError::new(text, Self::values()))
    }
}

impl TryFrom<String> for ImageTransformationsParamOversizedImage {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl TryFrom<&String> for ImageTransformationsParamOversizedImage {
    type Error = crate::error::ParseEnumError;

    /// Fails if the string is not one of the [`values`](Self::values), so it never returns
    /// `Unknown`. To accept any string, use [`from_raw`](Self::from_raw).
    #[inline]
    fn try_from(text: &String) -> Result<Self, crate::error::ParseEnumError> {
        text.as_str().try_into()
    }
}

impl From<&Self> for ImageTransformationsParamOversizedImage {
    #[inline]
    fn from(value: &Self) -> Self {
        value.clone()
    }
}

impl AsRef<str> for ImageTransformationsParamOversizedImage {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for ImageTransformationsParamOversizedImage {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

crate::optional::values!(ImageTransformationsParamOversizedImage);
