// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The states of the builders that set each field of a request by name.
//!
//! A type with two or more required values has a `builder()`, and most of them have no `new()`.
//! Its `build` method compiles only after every required field is set, in any order, so it cannot
//! fail at run time. The builder's type parameter records which fields are set. The type of a
//! half-built builder should not be written out, because its shape can change between releases.
//!
//! A required value cannot be set in one branch of an `if`. Compute the value first, or set it
//! again on the built value.

use std::marker::PhantomData;

/// Marks a required field that is set.
#[derive(Debug)]
pub enum Set {}

/// Marks a required field that is not set yet. `F` has the name of the field.
#[derive(Debug)]
pub struct Unset<F>(PhantomData<F>);

/// Implemented by [`Set`] only: what `build` asks of each required field.
///
/// ```compile_fail,E0277
/// use anthropic::builder::{IsSet, Unset};
///
/// fn build<S: IsSet>() {}
/// build::<Unset<()>>();
/// ```
#[diagnostic::on_unimplemented(
    message = "a required field is not set: `{Self}`",
    label = "call the method that sets this field before `build`"
)]
pub trait IsSet: sealed::Sealed {}

impl IsSet for Set {}

mod sealed {
    pub trait Sealed {}

    impl Sealed for super::Set {}
}
