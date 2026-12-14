// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

/// A value that is text or null: a string, or an `Option<String>`.
///
/// Setters for required text that can be null accept it. They refuse a
/// [`Nullable`](crate::Nullable), since such a field cannot be left out:
///
/// ```compile_fail,E0277
/// fn set(_: impl anthropic::types::TextOrNull) {}
/// set(anthropic::Nullable::<String>::Unset);
/// ```
///
/// Setters for maps whose values can be null, such as `metadata` in some update params, accept
/// values of any type that implements this trait. Passing `[("team", "search")]` sets a key, and
/// `[("old", None)]` sends `null` as the value of a key. What `null` does depends on the field: it
/// usually deletes the key. To do both in one array, write
/// `[("team", Some("search".into())), ("old", None)]`.
///
/// This trait is sealed: it cannot be implemented outside this crate.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is neither a string nor an `Option<String>`",
    note = "write `Some(\"…\".into())` to wrap a string literal in an `Option`"
)]
#[expect(private_bounds, reason = "sealed")]
pub trait TextOrNull: sealed::IntoOption {}

#[diagnostic::do_not_recommend]
impl<T: sealed::IntoOption> TextOrNull for T {}

mod sealed {
    use std::borrow::Cow;

    pub(crate) trait IntoOption {
        fn into_option(self) -> Option<String>;
    }

    macro_rules! texts {
        ($($text:ty),*) => {$(
            impl IntoOption for $text {
                fn into_option(self) -> Option<String> {
                    Some(self.into())
                }
            }
        )*};
    }

    texts!(&str, &String, String, Box<str>, Cow<'_, str>);

    // With an impl for a second `Option` type, such as `Option<&str>`, the type of a bare `None`
    // could not be inferred.
    impl IntoOption for Option<String> {
        fn into_option(self) -> Option<String> {
            self
        }
    }

    impl IntoOption for &Option<String> {
        fn into_option(self) -> Option<String> {
            self.clone()
        }
    }
}
