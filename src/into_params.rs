// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What an API method accepts as its params.

use std::borrow::Borrow;

/// A value that an API method accepts as its params `P`: the struct, a reference to it, or, for
/// some methods, the only required value alone.
///
/// Implement it to pass a type of your own, such as an id:
///
/// ```
/// use std::borrow::Borrow;
///
/// use anthropic::IntoParams;
///
/// # struct DeleteParams(String);
/// # impl DeleteParams {
/// #     fn new(id: String) -> Self {
/// #         Self(id)
/// #     }
/// # }
/// struct Id(u64);
///
/// impl IntoParams<DeleteParams> for Id {
///     fn into_params(self) -> impl Borrow<DeleteParams> {
///         DeleteParams::new(self.0.to_string())
///     }
/// }
/// ```
#[diagnostic::on_unimplemented(
    message = "expected `{P}` or a reference to it, found `{Self}`",
    note = "some methods also accept their only required value alone, such as an id"
)]
pub trait IntoParams<P> {
    /// Returns the params, or a reference to them.
    fn into_params(self) -> impl Borrow<P>;
}

#[diagnostic::do_not_recommend]
impl<P, T: Borrow<P>> IntoParams<P> for T {
    fn into_params(self) -> impl Borrow<P> {
        self
    }
}
