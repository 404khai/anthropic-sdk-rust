// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

/// A `(name, value)` pair from the HTTP headers of a webhook delivery.
///
/// The [methods that verify a delivery](crate::webhooks) accept any collection of such pairs as
/// their `headers` argument, such as a `&http::HeaderMap`, a `&HashMap<String, String>`, a
/// `Vec<(String, String)>` or a `&[(&str, &str)]`.
///
/// This trait is implemented for tuples of an `AsRef<str>` name and an `AsRef<[u8]>` value, and
/// for references to such tuples. It is sealed: it cannot be implemented outside this crate.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a webhook header (name, value) pair",
    label = "expected `(name, value)` pairs; for a header map, pass `&headers`",
    note = "pass a `&http::HeaderMap`, a `&HashMap<String, String>` or any collection of `(name, value)` tuples",
    note = "iterating over an owned `http::HeaderMap` yields `(Option<HeaderName>, HeaderValue)`; pass `&headers` instead"
)]
#[expect(private_bounds, reason = "sealed")]
pub trait WebhookHeader: sealed::Sealed {}

impl<K: AsRef<str>, V: AsRef<[u8]>> WebhookHeader for (K, V) {}

impl<K: AsRef<str>, V: AsRef<[u8]>> WebhookHeader for &(K, V) {}

pub(super) mod sealed {
    pub(crate) trait Sealed {
        fn name(&self) -> &str;
        fn value(&self) -> &[u8];
    }

    impl<K: AsRef<str>, V: AsRef<[u8]>> Sealed for (K, V) {
        fn name(&self) -> &str {
            self.0.as_ref()
        }

        fn value(&self) -> &[u8] {
            self.1.as_ref()
        }
    }

    impl<T: Sealed> Sealed for &T {
        fn name(&self) -> &str {
            T::name(self)
        }

        fn value(&self) -> &[u8] {
            T::value(self)
        }
    }
}
