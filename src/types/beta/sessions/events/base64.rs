// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// Base64-encoded document data.
///
/// On the wire: a JSON object with `"type": "base64"`.
#[derive(Clone, Object)]
#[wire(both, tag = "base64")]
#[non_exhaustive]
pub struct BetaManagedAgentsBase64DocumentSource {
    /// Base64-encoded document data.
    #[wire(base64)]
    pub data: String,
    /// MIME type of the document (e.g., "application/pdf").
    pub media_type: String,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaManagedAgentsBase64DocumentSource`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `media_type`
/// - `data`
#[must_use]
pub struct BetaManagedAgentsBase64DocumentSourceBuilder<_S>(
    BetaManagedAgentsBase64DocumentSource,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum media_type {}

    #[derive(Debug)]
    pub enum data {}

    impl BetaManagedAgentsBase64DocumentSource {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsBase64DocumentSourceBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaManagedAgentsBase64DocumentSourceBuilder<(Unset<media_type>, Unset<data>)> {
            let blank = Self {
                data: Wire::empty(),
                media_type: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsBase64DocumentSourceBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaManagedAgentsBase64DocumentSourceBuilder<(_S1, _S2)> {
    /// Base64-encoded document data.
    #[inline]
    pub fn data(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsBase64DocumentSourceBuilder<(_S1, Set)> {
        self.0.data = value.into();
        BetaManagedAgentsBase64DocumentSourceBuilder(self.0, PhantomData)
    }

    /// MIME type of the document (e.g., "application/pdf").
    #[inline]
    pub fn media_type(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsBase64DocumentSourceBuilder<(Set, _S2)> {
        self.0.media_type = value.into();
        BetaManagedAgentsBase64DocumentSourceBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsBase64DocumentSource
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsBase64DocumentSourceBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaManagedAgentsBase64DocumentSource::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsBase64DocumentSourceBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsBase64DocumentSourceBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsBase64DocumentSourceBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Base64-encoded image data.
///
/// On the wire: a JSON object with `"type": "base64"`.
#[derive(Clone, Object)]
#[wire(both, tag = "base64")]
#[non_exhaustive]
pub struct BetaManagedAgentsBase64ImageSource {
    /// Base64-encoded image data.
    #[wire(base64)]
    pub data: String,
    /// MIME type of the image (e.g., "image/png", "image/jpeg", "image/gif", "image/webp").
    pub media_type: String,
    pub(crate) rest: Rest,
}

/// A builder for [`BetaManagedAgentsBase64ImageSource`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `media_type`
/// - `data`
#[must_use]
pub struct BetaManagedAgentsBase64ImageSourceBuilder<_S>(
    BetaManagedAgentsBase64ImageSource,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum media_type {}

    #[derive(Debug)]
    pub enum data {}

    impl BetaManagedAgentsBase64ImageSource {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaManagedAgentsBase64ImageSourceBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder()
        -> BetaManagedAgentsBase64ImageSourceBuilder<(Unset<media_type>, Unset<data>)> {
            let blank = Self {
                data: Wire::empty(),
                media_type: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaManagedAgentsBase64ImageSourceBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2> BetaManagedAgentsBase64ImageSourceBuilder<(_S1, _S2)> {
    /// Base64-encoded image data.
    #[inline]
    pub fn data(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsBase64ImageSourceBuilder<(_S1, Set)> {
        self.0.data = value.into();
        BetaManagedAgentsBase64ImageSourceBuilder(self.0, PhantomData)
    }

    /// MIME type of the image (e.g., "image/png", "image/jpeg", "image/gif", "image/webp").
    #[inline]
    pub fn media_type(
        mut self,
        value: impl Into<String>,
    ) -> BetaManagedAgentsBase64ImageSourceBuilder<(Set, _S2)> {
        self.0.media_type = value.into();
        BetaManagedAgentsBase64ImageSourceBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaManagedAgentsBase64ImageSource
    where
        _S1: IsSet,
        _S2: IsSet,
    {
        self.0
    }
}

impl<_S> BetaManagedAgentsBase64ImageSourceBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaManagedAgentsBase64ImageSource::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaManagedAgentsBase64ImageSourceBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaManagedAgentsBase64ImageSourceBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaManagedAgentsBase64ImageSourceBuilder")
            .field(&self.0)
            .finish()
    }
}
