// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What the setters of fields that can be left out take.

/// A value for a field that can be left out, or an `Option` of one. `None` leaves the field out.
///
/// ```
/// fn set_name(_: impl anthropic::IntoOption<String>) {}
///
/// let maybe: Option<&str> = None;
/// set_name("Ada");
/// set_name(maybe);
/// ```
///
/// A list is given as an array or a `Vec`, and a map as a map, or as an array or a `Vec` of pairs.
/// Collect an iterator first. A `None` that Rust can't infer the type of needs one, as in
/// `None::<String>`.
///
/// This trait is sealed: it cannot be implemented outside this crate.
#[diagnostic::on_unimplemented(
    message = "a field of type `{T}` can't be set to `{Self}`",
    note = "convert it first, for example with `i64::from(number)` or `String::from(text)`",
    note = "collect an iterator into a `Vec` first"
)]
#[expect(private_bounds, reason = "sealed")]
pub trait IntoOption<T>: sealed::IntoOption<T> {}

// Hidden, because rustdoc would list it on the page of every type.
#[doc(hidden)]
#[diagnostic::do_not_recommend]
impl<T, V: sealed::IntoOption<T>> IntoOption<T> for V {}

/// Lets setters take what converts into a type of the API, or an `Option` of it. These impls can't be
/// generic over the type: a type that an `Option` converts into would get both.
macro_rules! values {
    ($($type:ty),*) => {$(
        impl<_V: Into<$type>> crate::optional::sealed::IntoOption<$type> for _V {
            fn into_option(self) -> Option<$type> {
                Some(self.into())
            }
        }

        impl<_V: Into<$type>> crate::optional::sealed::IntoOption<$type> for Option<_V> {
            fn into_option(self) -> Option<$type> {
                self.map(Into::into)
            }
        }
    )*};
}

/// Lets the setters of a list take text that stands for one item.
macro_rules! text_items {
    ($item:ty) => {
        crate::optional::text_items!($item: &str, &String, String);
    };
    ($item:ty: $($text:ty),*) => {$(
        impl crate::optional::sealed::IntoOption<Vec<$item>> for $text {
            fn into_option(self) -> Option<Vec<$item>> {
                Some(vec![String::from(self).into()])
            }
        }

        impl crate::optional::sealed::IntoOption<Vec<$item>> for Option<$text> {
            fn into_option(self) -> Option<Vec<$item>> {
                self.map(|text| vec![String::from(text).into()])
            }
        }
    )*};
}

pub(crate) use text_items;
pub(crate) use values;

values!(crate::Date, crate::Timestamp, crate::Upload);

pub(crate) mod sealed {
    use std::{
        borrow::Cow,
        collections::{BTreeMap, HashMap},
    };

    use serde_json::{Map, Value};

    pub(crate) trait IntoOption<T> {
        fn into_option(self) -> Option<T>;
    }

    /// A type that setters take only as it is: Rust would turn `true` into any number, and an `Option`
    /// into JSON.
    trait Exact {}

    macro_rules! exact {
        ($($type:ty),*) => {$(impl Exact for $type {})*};
    }

    exact!(bool, i32, i64, f32, f64, Map<String, Value>, Value);

    impl<T: Exact> IntoOption<T> for T {
        fn into_option(self) -> Option<T> {
            Some(self)
        }
    }

    impl<T: Exact> IntoOption<T> for Option<T> {
        fn into_option(self) -> Option<T> {
            self
        }
    }

    /// What sets a `String`. Not all that converts into one, since an `Option` could some day.
    trait IntoText: Into<String> {}

    macro_rules! texts {
        ($($type:ty),*) => {$(impl IntoText for $type {})*};
    }

    texts!(&str, &String, String, Box<str>, Cow<'_, str>, char);

    impl<V: IntoText> IntoOption<String> for V {
        fn into_option(self) -> Option<String> {
            Some(self.into())
        }
    }

    impl<V: IntoText> IntoOption<String> for Option<V> {
        fn into_option(self) -> Option<String> {
            self.map(Into::into)
        }
    }

    /// What sets a list. An `Option` is an iterator too, so this does not take every iterator.
    trait Items: IntoIterator {}

    impl<V> Items for Vec<V> {}
    impl<V, const N: usize> Items for [V; N] {}
    impl<V> Items for &Vec<V> {}
    impl<V> Items for &[V] {}
    impl<V, const N: usize> Items for &[V; N] {}

    impl<T, L: Items<Item: Into<T>>> IntoOption<Vec<T>> for L {
        fn into_option(self) -> Option<Vec<T>> {
            Some(self.into_iter().map(Into::into).collect())
        }
    }

    impl<T, L: Items<Item: Into<T>>> IntoOption<Vec<T>> for Option<L> {
        fn into_option(self) -> Option<Vec<T>> {
            self.map(|items| items.into_iter().map(Into::into).collect())
        }
    }

    /// What sets a map.
    trait Pairs: IntoIterator {}

    impl<K, V> Pairs for BTreeMap<K, V> {}
    impl<K, V> Pairs for &BTreeMap<K, V> {}
    impl<K, V, S> Pairs for HashMap<K, V, S> {}
    impl<K, V, S> Pairs for &HashMap<K, V, S> {}
    impl<K, V> Pairs for Vec<(K, V)> {}
    impl<K, V, const N: usize> Pairs for [(K, V); N] {}

    impl<T, K, V, P> IntoOption<BTreeMap<String, T>> for P
    where
        K: Into<String>,
        V: Into<T>,
        P: Pairs<Item = (K, V)>,
    {
        fn into_option(self) -> Option<BTreeMap<String, T>> {
            Some(map_of(self))
        }
    }

    impl<T, K, V, P> IntoOption<BTreeMap<String, T>> for Option<P>
    where
        K: Into<String>,
        V: Into<T>,
        P: Pairs<Item = (K, V)>,
    {
        fn into_option(self) -> Option<BTreeMap<String, T>> {
            self.map(map_of)
        }
    }

    fn map_of<T, K: Into<String>, V: Into<T>>(
        pairs: impl IntoIterator<Item = (K, V)>,
    ) -> BTreeMap<String, T> {
        pairs
            .into_iter()
            .map(|(key, value)| (key.into(), value.into()))
            .collect()
    }
}
