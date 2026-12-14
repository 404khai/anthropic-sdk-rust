// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

/// A string, or values that convert into `T` in an array or a `Vec`. A string becomes a list of
/// one item.
///
/// This trait is sealed: it cannot be implemented outside this crate.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is neither a string nor a list of values that convert into `{T}`",
    note = "collect an iterator into a `Vec` first"
)]
#[expect(private_bounds, reason = "sealed")]
pub trait TextOrList<T>: sealed::IntoList<T> {}

#[diagnostic::do_not_recommend]
impl<T, L: sealed::IntoList<T>> TextOrList<T> for L {}

mod sealed {
    pub(crate) trait IntoList<T> {
        fn into_list(self) -> Vec<T>;
    }

    impl<T: From<String>> IntoList<T> for &str {
        fn into_list(self) -> Vec<T> {
            vec![self.to_owned().into()]
        }
    }

    impl<T: From<String>> IntoList<T> for &String {
        fn into_list(self) -> Vec<T> {
            vec![self.clone().into()]
        }
    }

    impl<T: From<String>> IntoList<T> for String {
        fn into_list(self) -> Vec<T> {
            vec![self.into()]
        }
    }

    impl<T, U: Into<T>> IntoList<T> for Vec<U> {
        fn into_list(self) -> Vec<T> {
            self.into_iter().map(Into::into).collect()
        }
    }

    impl<T, U: Into<T>, const N: usize> IntoList<T> for [U; N] {
        fn into_list(self) -> Vec<T> {
            self.into_iter().map(Into::into).collect()
        }
    }
}
