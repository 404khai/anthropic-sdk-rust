// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The macros that implement generated types from a description of their JSON form. The derives
//! in `derive/` call them.

/// Implements the JSON form of a struct.
///
/// The input consists of, in this order:
///
/// - the role: `reply` (used in responses), `request` (used in requests), `both`, `sent` (like
///   `request`, but without `Deserialize`) or `upload` (like `sent`, but contains a file),
/// - the name, and in `[…]` the constants (keys with one fixed value, such as `type`),
/// - the fields. A `=>` is followed by the return type of the field's getter on
///   [`Unvalidated`](crate::Unvalidated), and `as` names the getter if it is not named after the
///   field,
/// - after `beside`, the fields that are not part of the JSON, such as headers,
/// - after `ignoring`, a key that deserialization drops.
macro_rules! object {
    (
        $role:ident $name:ident
        $([$($constant:literal $(: $optional:ident)? = $value:literal),+ $(,)?])?
        {$(
            $field:ident: $presence:ident $(.$fact:ident($($given:literal)?))*
            $(=> $type:ty $(; as $getter:ident)?)?
        ),* $(,)?}
        $(beside {$($beside:ident $(: $($shown:ident)+)?),+ $(,)?})?
        $(ignoring $ignored:literal)?
    ) => {
        impl $name {
            pub(crate) const SHAPE: &'static $crate::wire::Shape = &$crate::wire::Shape::new(
                &[$($crate::wire::Field::$presence(stringify!($field))$(.$fact($($given)?))*),*],
                &[$($($crate::wire::Constant::required($constant, $value)$(.$optional())?),+)?],
            ).role(stringify!($role))$(.ignoring($ignored))?;

            /// Returns a field by its JSON name, even if this version of the SDK does not know it.
            #[inline]
            #[must_use]
            pub fn field(&self, name: &str) -> Option<serde_json::Value> {
                $crate::wire::field($crate::wire::view_of(self), name)
            }

            /// Returns the fields that this version of the SDK does not know, and those set with
            /// `extra_field` if the type has it.
            #[inline]
            #[must_use]
            pub fn extra_fields(&self) -> &serde_json::Map<String, serde_json::Value> {
                self.rest.unknown_fields()
            }
        }

        impl $crate::wire::Object for $name {
            #[inline]
            fn shape(&self) -> &'static $crate::wire::Shape {
                Self::SHAPE
            }

            #[inline]
            fn fields<'a>(
                &'a self,
                visit: &mut dyn FnMut(&[&'a dyn $crate::wire::Wire], &'a $crate::wire::Rest),
            ) {
                visit(&[$(&self.$field),*], &self.rest);
            }

            #[inline]
            fn fields_mut(
                &mut self,
                fill: &mut dyn FnMut(&mut [&mut dyn $crate::wire::Wire], &mut $crate::wire::Rest),
            ) {
                fill(&mut [$(&mut self.$field),*], &mut self.rest);
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
                $crate::wire::view_of(self).serialize(to)
            }
        }

        impl std::fmt::Debug for $name {
            #[inline]
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                $crate::wire::debug(
                    f,
                    stringify!($name),
                    &[$($((stringify!($beside), $crate::wire::object!(@shown self.$beside $(, $($shown)+)?))),+)?],
                    self,
                )
            }
        }

        $crate::wire::object!(@eq $role $name {$($($beside),+)?});
        $crate::wire::object!(@$role $name {$($field),*} {$($($beside),+)?});

        // Hidden from the docs, because rustdoc would list the getters of all types on one page.
        #[cfg_attr(doc, doc(hidden))]
        impl $crate::Unvalidated<$name> {
            $($($crate::wire::object!(@getter $name $field $type $(, $getter)?);)?)*
        }
    };
    (@getter $name:ident $field:ident $type:ty) => {
        $crate::wire::object!(@getter $name $field $type, $field);
    };
    (@getter $name:ident $field:ident $type:ty, $getter:ident) => {
        #[doc = concat!("Validates and returns `", stringify!($field), "`.")]
        #[allow(
            clippy::missing_errors_doc,
            clippy::new_ret_no_self,
            reason = "`Unvalidated` documents the errors, and a getter named `new` is not a constructor"
        )]
        #[inline]
        pub fn $getter(&self) -> Result<$type, $crate::error::ParseJsonError> {
            $crate::unvalidated::read(self, $name::SHAPE, stringify!($field))
        }
    };
    (@eq upload $name:ident $beside:tt) => {};
    (@eq $role:ident $name:ident {$($beside:ident),*}) => {
        impl PartialEq for $name {
            #[inline]
            fn eq(&self, other: &Self) -> bool {
                $(self.$beside == other.$beside &&)* $crate::wire::view_of(self) == $crate::wire::view_of(other)
            }
        }
    };
    (@upload $name:ident $fields:tt $beside:tt) => {
        $crate::wire::object!(@sent $name $fields $beside);
    };
    (@shown $value:expr) => {
        Some(&$value)
    };
    (@shown $value:expr, secret) => {
        Some(&$crate::wire::Redacted)
    };
    (@shown $value:expr, optional $($secret:ident)?) => {
        if $value.is_some() { $crate::wire::object!(@shown $value $(, $secret)?) } else { None }
    };
    (@reply $name:ident $fields:tt $beside:tt) => {
        $crate::wire::object!(@read $name deserialize_reply $fields $beside);

        $crate::unvalidated::impl_reply!($name);

        /// Creates a value whose fields are empty or have the API's default, for example as test
        /// data. An enum field that is not an `Option` and has no default is `Unknown`, with an
        /// empty string as its value or tag.
        impl Default for $name {
            #[inline]
            fn default() -> Self {
                $crate::wire::default_value()
            }
        }
    };
    (@both $name:ident $fields:tt $beside:tt) => {
        $crate::wire::object!(@read $name deserialize_reply $fields $beside);
        $crate::wire::object!(@sent $name $fields $beside);

        $crate::unvalidated::impl_reply!($name);
    };
    (@request $name:ident $fields:tt $beside:tt) => {
        $crate::wire::object!(@read $name deserialize_request $fields $beside);
        $crate::wire::object!(@sent $name $fields $beside);
    };
    (@sent $name:ident $fields:tt $beside:tt) => {
        impl $name {
            /// Sets a field by its JSON name.
            ///
            /// Use it for a field that this version of the SDK does not know, or for a value that
            /// the typed field cannot represent.
            ///
            /// If the struct has a field or a fixed key such as `type` with this JSON name, the value
            /// set here is sent in its place, even if the field is set afterwards. The field itself
            /// does not change. To undo this, call [`remove_field`](Self::remove_field) and set the
            /// field again (a fixed key with `extra_field`). Path, query and header parameters and
            /// files are not replaced.
            #[must_use]
            pub fn extra_field(
                mut self,
                name: impl Into<String>,
                value: impl Into<serde_json::Value>,
            ) -> Self {
                self.rest.unknown_fields_mut().insert(name.into(), value.into());
                self
            }

            /// Omits a field from the request, even a required one.
            ///
            /// The field is sent again once its setter is called, or once a value that is not
            /// empty is assigned to it. For an `Option` or a `Nullable`, empty means `None` or
            /// `Unset`. For other fields, it means zero, `""`, `false`, an empty collection or the
            /// default that the API declares. For a `serde_json::Value` or an enum whose variants
            /// contain data, only JSON `null` and the default are empty.
            #[must_use]
            pub fn remove_field(mut self, name: &str) -> Self {
                $crate::wire::remove_field(&mut self, name);
                self
            }
        }
    };
    (@read $name:ident $deserialize:ident {$($field:ident),*} {$($beside:ident),*}) => {
        impl $crate::wire::EmptyObject for $name {
            #[inline]
            fn empty() -> Self {
                Self {
                    $($field: $crate::wire::Wire::empty(),)*
                    $($beside: None,)*
                    rest: $crate::wire::Rest::absent(Self::SHAPE),
                }
            }
        }

        $crate::wire::object!(@deserialize $name $deserialize);
    };
    (@deserialize $name:ident $deserialize:ident) => {
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
                $crate::wire::$deserialize(from)
            }
        }
    };
}
pub(crate) use object;

/// Implements the JSON form of a union. The input starts as in [`object`], and `by` names the tag
/// field, if any.
///
/// A payload type and a name after a variant give `Unvalidated` an accessor for it. A variant with
/// several tag values lists them with `|`. `words` lists unit variants, each matching one fixed
/// string. A tagged union must define `kind`.
macro_rules! union_enum {
    (
        $role:ident $name:ident by $tag:literal {
            $(
                $variant:ident $(($payload:ty, $accessor:ident))?
                = $kind:literal $(| $other:literal)*
            ),* $(,)?
        }
    ) => {
        $crate::wire::union_enum!(@wire $role $name Some($tag), {} $($variant [$kind $(, $other)*]),*);
        $crate::wire::union_enum!(
            @getters $role $name $tag {$([$($payload, $accessor)?] [$kind $(| $other)*])*}
        );
    };
    (@getters request $($rest:tt)*) => {};
    (@getters $role:ident $name:ident $tag:literal {$($own:tt $kinds:tt)*}) => {
        #[cfg_attr(doc, doc(hidden))]
        impl $crate::Unvalidated<$name> {
            #[doc = concat!("Returns the `", $tag, "` of the value, or `\"\"` if it has none.")]
            #[inline]
            #[must_use]
            pub fn kind(&self) -> String {
                $crate::unvalidated::tag(self, $tag)
                    .unwrap_or_else(|| self.lenient().kind().to_owned())
            }

            $($crate::wire::union_enum!(@getter $tag $own $kinds);)*
        }
    };
    (@getter $tag:literal [] $kinds:tt) => {};
    (@getter $tag:literal [$payload:ty, $accessor:ident] [$kind:literal $(| $other:literal)*]) => {
        #[doc = concat!("Returns the inner value if the `", $tag, "` field is `", $kind, $("` or `", $other,)* "`.")]
        #[inline]
        #[must_use]
        pub fn $accessor(&self) -> Option<$crate::Unvalidated<$payload>> {
            matches!(&*self.kind(), $kind $(| $other)*).then(|| $crate::unvalidated::cast(self))
        }
    };
    (
        $role:ident $name:ident {
            $($variant:ident),* $(,)?
        }
        $(words {$($word:ident = $text:literal),+ $(,)?})?
    ) => {
        $crate::wire::union_enum!(
            @wire $role $name None, {$($($word $text),+)?} $($variant [stringify!($variant)]),*
        );
    };
    (
        @wire $role:ident $name:ident $tag:expr,
        {$($word:ident $text:literal),*} $($variant:ident [$($member:expr),+]),*
    ) => {
        impl $name {
            const UNION: &'static $crate::wire::UnionShape = &$crate::wire::UnionShape {
                tag: $tag,
                members: &[$(stringify!($word),)* $($($member),+),*],
                accepts_array: $crate::wire::accepts_array::<Self>,
            };

            /// Returns a field of any variant by its JSON name, even if this version of the SDK
            /// does not know it.
            #[inline]
            #[must_use]
            pub fn field(&self, name: &str) -> Option<serde_json::Value> {
                $crate::wire::field($crate::wire::Wire::view(self), name)
            }
        }

        impl $crate::wire::Wire for $name {
            #[inline]
            fn empty() -> Self {
                Self::Unknown($crate::types::UnknownVariant::EMPTY)
            }

            #[inline]
            fn view(&self) -> $crate::wire::View<'_> {
                match self {
                    $(Self::$word => $crate::wire::View::Str($text),)*
                    $(Self::$variant(value) => $crate::wire::Wire::view(value),)*
                    Self::Unknown(value) => {
                        $crate::wire::View::Unknown { json: value.as_json(), of: Self::UNION }
                    }
                }
            }

            #[inline]
            fn slot(&mut self) -> $crate::wire::Slot<'_> {
                $crate::wire::Slot::Union(self)
            }

            #[inline]
            fn is_empty_value(&self) -> bool {
                matches!(self, Self::Unknown(value) if value.as_json().is_null())
            }
        }

        impl $crate::wire::Union for $name {
            #[inline]
            fn shape(&self) -> &'static $crate::wire::UnionShape {
                Self::UNION
            }

            #[inline]
            fn start(&mut self, member: &str) -> Option<$crate::wire::Slot<'_>> {
                $(if member == stringify!($word) {
                    *self = Self::$word;
                } else)* $(if $(member == $member)||+ {
                    *self = Self::$variant($crate::wire::Wire::empty());
                } else)* {
                    return None;
                }
                $crate::wire::Union::member(self)
            }

            #[inline]
            fn member(&mut self) -> Option<$crate::wire::Slot<'_>> {
                match self {
                    $(Self::$word => Some($crate::wire::Slot::Constant($text)),)*
                    $(Self::$variant(value) => Some($crate::wire::Wire::slot(value)),)*
                    Self::Unknown(_) => None,
                }
            }

            #[inline]
            fn set_unknown(&mut self, json: serde_json::Value) {
                *self = Self::Unknown($crate::types::UnknownVariant::new(json));
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
                $crate::wire::Wire::view(self).serialize(to)
            }
        }

        $crate::wire::union_enum!(@$role $name);
    };
    (@reply $name:ident) => {
        $crate::wire::object!(@deserialize $name deserialize_reply);

        $crate::unvalidated::impl_reply!($name);
    };
    (@both $name:ident) => {
        $crate::wire::union_enum!(@reply $name);
    };
    (@request $name:ident) => {
        $crate::wire::object!(@deserialize $name deserialize_request);
    };
}
pub(crate) use union_enum;

/// Implements `Wire` for the `Box` that gives a recursive union a finite size.
#[cfg(test)]
macro_rules! impl_boxed_union {
    ($name:ident) => {
        impl $crate::wire::Wire for Box<$name> {
            #[inline]
            fn empty() -> Self {
                Self::new($crate::wire::Wire::empty())
            }

            #[inline]
            fn view(&self) -> $crate::wire::View<'_> {
                <$name as $crate::wire::Wire>::view(self)
            }

            #[inline]
            fn slot(&mut self) -> $crate::wire::Slot<'_> {
                <$name as $crate::wire::Wire>::slot(self)
            }
        }
    };
}
#[cfg(test)]
pub(crate) use impl_boxed_union;

/// Implements the JSON form of an enum of strings, and `==` with text. The enum must define
/// `as_str` and `known`, which gives the variant of a listed value. A leading `open` means that
/// unlisted values are valid too, and are `Other`.
macro_rules! string_enum {
    (open $name:ident) => {
        $crate::wire::string_enum!(@all $name true
            value [$name::Other($crate::types::OtherValue(value))]
        );
    };
    ($name:ident) => {
        $crate::wire::string_enum!(@all $name false value [$name::Unknown(value)]);
    };
    (@all $name:ident $open:literal $value:ident [$($unlisted:tt)*]) => {
        impl $name {
            #[inline]
            fn unlisted($value: $crate::types::UnknownValue) -> Self {
                $($unlisted)*
            }
        }

        $crate::wire::string_enum!(@eq $name str);
        $crate::wire::string_enum!(@eq $name &str);
        $crate::wire::string_enum!(@eq $name String);

        impl $crate::wire::Wire for $name {
            #[inline]
            fn empty() -> Self {
                Self::unlisted($crate::types::UnknownValue::EMPTY)
            }

            #[inline]
            fn view(&self) -> $crate::wire::View<'_> {
                match self {
                    $($unlisted)* => $value.view($open),
                    #[allow(unreachable_patterns)]
                    _ => $crate::wire::View::Enum { value: self.as_str(), is_known: true },
                }
            }

            #[inline]
            fn slot(&mut self) -> $crate::wire::Slot<'_> {
                $crate::wire::Slot::StringLike(self)
            }
        }

        impl $crate::wire::StringLike for $name {
            #[inline]
            fn set(&mut self, text: std::borrow::Cow<'_, str>) {
                *self = Self::known(&text).unwrap_or_else(|| {
                    Self::unlisted($crate::types::UnknownValue::new(text.into_owned()))
                });
            }

            #[inline]
            fn keep(&mut self, json: serde_json::Value) {
                *self = Self::unlisted($crate::types::UnknownValue::non_string(json));
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
                $crate::wire::Wire::view(self).serialize(to)
            }
        }

        $crate::wire::object!(@deserialize $name deserialize_request);
        $crate::unvalidated::impl_eager!($name);
    };
    (@eq $name:ident $text:ty) => {
        impl PartialEq<$text> for $name {
            #[inline]
            fn eq(&self, text: &$text) -> bool {
                self.as_str() == AsRef::<str>::as_ref(text)
            }
        }
    };
}
pub(crate) use string_enum;
