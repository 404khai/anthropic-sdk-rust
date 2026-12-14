// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{collections::BTreeMap, fmt, marker::PhantomData, ops::Range, sync::Arc};

use serde::{
    de::{Deserialize, Deserializer, IgnoredAny},
    ser::{Error as _, Serialize, Serializer},
};
use serde_json::{Map, Value};

use crate::{
    Date, Nullable, Timestamp,
    call::ResponseIds,
    error::{InvalidField, ParseJsonError, Sent},
    wire::{self, Decoded, JsonType, Shape, View, Wire},
};

/// A response kept as raw JSON, whose fields are validated only when they are accessed.
///
/// ```no_run
/// # async fn run<T: anthropic::types::Reply>(call: anthropic::Call<T>) -> anthropic::Result<()> {
/// let reply = call.unvalidated().await?;
/// println!("{}", reply.as_json_str());
/// let checked = T::try_from(reply)?;
/// # Ok(())
/// # }
/// ```
///
/// It is returned by [`Call::unvalidated`](crate::Call::unvalidated), and by
/// [`DecodeError::unvalidated`](crate::error::DecodeError::unvalidated) after a response failed
/// validation.
///
/// To load JSON that you saved, use `str::parse`, which keeps the original text and only trims
/// surrounding whitespace. `Deserialize` works too, but then [`as_json_str`](Self::as_json_str)
/// returns the JSON serialized again.
///
/// # Getters
///
/// `Unvalidated<T>` has one getter per field of `T`, named after the field. It returns the field's
/// value, or the [`ParseJsonError`] that [validation](crate::types#validation) reports for it. Nested
/// objects stay unvalidated. In the table, a union is an enum whose variants contain data (not a
/// Rust `union`).
///
/// | Field type | The getter returns a `Result` of |
/// |---|---|
/// | string, number, boolean, date, string enum, free-form JSON | the same type |
/// | struct or union `U` | `Unvalidated<U>` |
/// | `Option`, `Nullable`, `Vec` or map | the same container, with its items converted as above |
///
/// To `match` on a union, call `U::try_from` first.
///
/// Most unions are tagged: the docs of each variant show a tag such as `"type": "text"`. For a
/// tagged union `U`, `Unvalidated<U>` also has `kind()` and a method for each variant, such as
/// `as_text()`, which returns an `Option<Unvalidated<_>>`.
///
/// The getters are not listed on this page. See the fields of `T` for their names. A getter whose
/// name collides with a method below has a trailing underscore.
///
/// Every call to a getter scans the JSON text. To access many fields, call `T::try_from` once and use
/// the result. Cloning is cheap, because clones share the text.
#[doc(alias = "validate")]
pub struct Unvalidated<T> {
    json: JsonSlice,
    of: PhantomData<fn() -> T>,
}

/// A response type that has an [`Unvalidated`] form.
///
/// This trait is sealed: it cannot be implemented outside this crate.
#[allow(private_bounds, reason = "sealed")]
pub trait Reply:
    Wire
    + TryFrom<Unvalidated<Self>, Error = ParseJsonError>
    + for<'a> TryFrom<&'a Unvalidated<Self>, Error = ParseJsonError>
{
}

/// Implements [`Reply`] and `TryFrom`. The orphan rule refuses one impl for all types. The impls are
/// hidden because the page of `Unvalidated` would list two for each type.
macro_rules! impl_reply {
    ($name:ident) => {
        impl $crate::types::Reply for $name {}

        /// Deserializes the whole value, with the [validation](crate::types#validation) that an API
        /// call applies by default. Fails if a field does not pass it.
        #[cfg_attr(doc, doc(hidden))]
        impl std::convert::TryFrom<$crate::Unvalidated<Self>> for $name {
            type Error = $crate::error::ParseJsonError;

            #[inline]
            fn try_from(
                value: $crate::Unvalidated<Self>,
            ) -> Result<Self, $crate::error::ParseJsonError> {
                value.to_checked()
            }
        }

        /// Deserializes the whole value, with the [validation](crate::types#validation) that an API
        /// call applies by default. Fails if a field does not pass it.
        #[cfg_attr(doc, doc(hidden))]
        impl std::convert::TryFrom<&$crate::Unvalidated<Self>> for $name {
            type Error = $crate::error::ParseJsonError;

            #[inline]
            fn try_from(
                value: &$crate::Unvalidated<Self>,
            ) -> Result<Self, $crate::error::ParseJsonError> {
                value.to_checked()
            }
        }
    };
}
pub(crate) use impl_reply;

// A getter gets a trailing underscore if a method has its name, so a new method can rename a getter
// and break callers. Start new names with to_, into_ or response_, which fields rarely use.
impl<T: Reply> Unvalidated<T> {
    pub(crate) fn to_checked(&self) -> Result<T, ParseJsonError> {
        let mut value = T::empty();
        match self.json.fill(&mut value) {
            Ok(()) => Ok(value),
            Err(invalid) => Err(decode_error(self, invalid)),
        }
    }

    /// Deserializes the whole value, and leaves invalid fields empty: zero, `""`, `false`, `None`,
    /// an empty collection, or 1970-01-01 for a date or a time.
    ///
    /// The returned value also stores the original JSON of each invalid field and writes that JSON
    /// back when the value is serialized, so the value can be sent in the next request. Every field
    /// is empty if `T` is a struct and the JSON is not an object, or if the JSON cannot be
    /// deserialized at all.
    ///
    /// Nothing is logged. To list the invalid fields, call
    /// [`invalid_fields`](Self::invalid_fields).
    #[allow(dead_code, reason = "not every API has a caller")]
    pub(crate) fn lenient(&self) -> T {
        let mut value = T::empty();
        drop(self.json.fill(&mut value));
        value
    }

    /// Returns up to 100 fields, at any depth, that are missing or invalid.
    ///
    /// The list also includes problems that `try_from` tolerates under the
    /// [validation rules](crate::types#validation), such as a `type` that is null.
    #[must_use]
    pub fn invalid_fields(&self) -> Vec<InvalidField> {
        let mut value = T::empty();
        match self.json.fill(&mut value) {
            Err(whole) if whole.iter().any(InvalidField::is_top_level_mismatch) => whole,
            _ => wire::reported_fields(value.view()),
        }
    }
}

impl<T> Unvalidated<T> {
    /// Returns a field by its JSON name, whether or not this version of the SDK knows the field.
    #[must_use]
    pub fn field(&self, name: &str) -> Option<Value> {
        wire::from_str(self.json.member(name).ok()??.text()).ok()
    }

    /// Returns the raw JSON.
    #[must_use]
    pub fn as_json_str(&self) -> &str {
        self.json.text()
    }

    /// Returns the first value of a response header. The name is a `&str` or a constant from
    /// [`header`](crate::header).
    #[must_use]
    pub fn header(&self, name: impl ::http::header::AsHeaderName) -> Option<&str> {
        crate::dispatch::header_str(&self.json.head()?.headers, name)
    }

    /// Returns the request id. Include it when you report a problem with a request.
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        self.json.request_id()
    }

    /// Returns the `anthropic-workspace-id` header of the response that this value came from.
    #[doc(alias = "workspace_id")]
    #[inline]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        self.json.ids()?.request_workspace_id.as_deref()
    }
}

/// The shared implementation of the generated getters.
pub(crate) fn read<T: Reply, F: FromJsonSlice>(
    from: &Unvalidated<T>,
    shape: &Shape,
    field: &str,
) -> Result<F, ParseJsonError> {
    let field = shape.field(field);
    let read = from.json.member(field.name).and_then(|json| {
        let json = match (json, field.default) {
            (Some(json), Some(_)) if json.text() != "null" => Some(json),
            (_, Some(default)) => Some(JsonSlice::new(default.to_owned(), None)),
            (json, None) => json,
        };
        let value = match json {
            Some(json) => F::read(json),
            None => F::absent().ok_or_else(InvalidField::missing),
        };
        value.map_err(|invalid| invalid.under(field.name))
    });
    read.map_err(|invalid| decode_error(from, vec![invalid]))
}

fn decode_error<T: Reply>(reply: &Unvalidated<T>, invalid: Vec<InvalidField>) -> ParseJsonError {
    ParseJsonError::invalid(T::name(), invalid, reply.json.clone())
}

pub(crate) fn tag<T>(of: &Unvalidated<T>, name: &str) -> Option<String> {
    wire::from_str(of.json.member(name).ok()??.text()).ok()
}

pub(crate) fn cast<T, U>(from: &Unvalidated<T>) -> Unvalidated<U> {
    from.json.clone().unvalidated()
}

impl<T> Clone for Unvalidated<T> {
    fn clone(&self) -> Self {
        cast(self)
    }
}

/// Prints only the size of the JSON, because the JSON may contain secrets.
impl<T> fmt::Debug for Unvalidated<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = wire::short_name(std::any::type_name::<T>());
        write!(f, "Unvalidated<{name}>({} bytes)", self.json.range.len())
    }
}

/// Accepts any valid JSON and keeps the original text, without surrounding whitespace.
impl<T: Reply> std::str::FromStr for Unvalidated<T> {
    type Err = ParseJsonError;

    fn from_str(json: &str) -> Result<Self, ParseJsonError> {
        JsonSlice::parse(json, None).map(JsonSlice::unvalidated)
    }
}

impl<T: Reply> From<&T> for Unvalidated<T> {
    fn from(value: &T) -> Self {
        JsonSlice::of_reply(value).unvalidated()
    }
}

impl<T> Serialize for Unvalidated<T> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let json: Value = wire::from_str(self.json.text()).map_err(S::Error::custom)?;
        json.serialize(to)
    }
}

/// Accepts any JSON value that the deserializer can read.
impl<'de, T> Deserialize<'de> for Unvalidated<T> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let wire::Json(json) = wire::Json::deserialize(from)?;
        Ok(JsonSlice::new(json.to_string(), None).unvalidated())
    }
}

/// The status and the headers of a response.
pub(crate) struct Head {
    pub(crate) status: http::StatusCode,
    pub(crate) headers: http::HeaderMap,
    pub(crate) hides_text: bool,
    ids: ResponseIds,
}

impl Head {
    /// Reuses the `Head` that a stream stores in the response's extensions, so that all items of
    /// the stream share one copy.
    pub(crate) fn of(head: &http::response::Parts) -> Arc<Self> {
        head.extensions.get().cloned().unwrap_or_else(|| {
            Arc::new(Self {
                status: head.status,
                headers: head.headers.clone(),
                hides_text: (head.extensions.get()).is_some_and(|sent: &Sent| sent.hides_text),
                ids: ResponseIds::of(&head.headers),
            })
        })
    }

    pub(crate) fn request_id(&self) -> Option<&str> {
        self.ids.request_id.as_deref()
    }
}

/// A range of shared JSON text.
#[derive(Clone)]
pub(crate) struct JsonSlice {
    whole: Arc<JsonText>,
    range: Range<usize>,
    /// Whether this is the body of a response, which may be an error body.
    is_body: bool,
}

struct JsonText {
    text: String,
    head: Option<Arc<Head>>,
    /// The ids of the response, used if `head` is `None`.
    ids: Option<ResponseIds>,
}

impl JsonSlice {
    pub(crate) fn new(text: String, head: Option<Arc<Head>>) -> Self {
        Self::whole(JsonText {
            text,
            head,
            ids: None,
        })
    }

    fn whole(json: JsonText) -> Self {
        Self {
            range: 0..json.text.len(),
            whole: Arc::new(json),
            is_body: false,
        }
    }

    pub(crate) fn body(self) -> Self {
        Self {
            is_body: true,
            ..self
        }
    }

    pub(crate) fn unvalidated<T>(self) -> Unvalidated<T> {
        Unvalidated {
            json: self,
            of: PhantomData,
        }
    }

    pub(crate) fn parse(text: &str, head: Option<Arc<Head>>) -> Result<Self, ParseJsonError> {
        let json = Self::new(text.to_owned(), head);
        match serde_json::from_str(text) {
            Ok(IgnoredAny) => Ok(json.trimmed()),
            Err(source) => Err(ParseJsonError::parse(source, json)),
        }
    }

    pub(crate) fn is_json(&self) -> bool {
        serde_json::from_str::<IgnoredAny>(self.text()).is_ok()
    }

    pub(crate) fn trimmed(&self) -> Self {
        self.part(self.text().trim_ascii())
    }

    /// Serializes a value that was deserialized earlier. The result has the ids of the value's
    /// response, but no `Head`.
    pub(crate) fn of_reply(value: &dyn Wire) -> Self {
        Self::whole(JsonText {
            text: serde_json::to_string(&value.view()).expect("object keys are strings"),
            head: None,
            ids: wire::response_ids(value).cloned(),
        })
    }

    pub(crate) fn text(&self) -> &str {
        &self.whole.text[self.range.clone()]
    }

    pub(crate) fn head(&self) -> Option<&Head> {
        self.whole.head.as_deref()
    }

    fn ids(&self) -> Option<&ResponseIds> {
        let of_head = self.head().map(|head| &head.ids);
        of_head.or(self.whole.ids.as_ref())
    }

    pub(crate) fn request_id(&self) -> Option<&str> {
        self.ids()?.request_id.as_deref()
    }

    /// Narrows the range to `part`, which must be a subslice of `self.text()`.
    fn part(&self, part: &str) -> Self {
        let start = part.as_ptr().addr() - self.whole.text.as_ptr().addr();
        debug_assert!(self.range.start <= start && start + part.len() <= self.range.end);
        Self {
            whole: Arc::clone(&self.whole),
            range: start..start + part.len(),
            is_body: false,
        }
    }

    /// Returns the value of a key. If the key is repeated, the last value wins.
    fn member(&self, name: &str) -> Result<Option<Self>, InvalidField> {
        let members = wire::members(self.text()).map_err(|_| self.mismatch("an object", '{'))?;
        let member = members.iter().rfind(|(key, _)| key == name);
        Ok(member.map(|(_, value)| self.part(value.trim_ascii())))
    }

    fn mismatch(&self, expected: &str, opening: char) -> InvalidField {
        if self.text().starts_with(opening) {
            InvalidField::unreadable()
        } else {
            InvalidField::mistyped(expected, JsonType::of_text(self.text()))
        }
    }

    /// Deserializes a value that did not come in a response, such as a webhook payload.
    pub(crate) fn read<T: Wire>(self, lenient: bool) -> Result<T, ParseJsonError> {
        let mut value = T::empty();
        match wire::fill_from_str(&mut value, self.text()) {
            Ok(decoded) => match decoded.into_result(lenient, T::name(), || None) {
                Ok(()) => Ok(value),
                Err(invalid) => Err(ParseJsonError::invalid(T::name(), invalid, self)),
            },
            Err(source) => Err(ParseJsonError::parse(source, self)),
        }
    }

    fn fill(&self, value: &mut dyn Wire) -> Result<(), Vec<InvalidField>> {
        let decoded = wire::fill_from_str(value, self.text()).unwrap_or_else(|_| {
            wire::clear(value.slot());
            Decoded::Mismatch(InvalidField::unreadable())
        });
        if let Some(ids) = self.ids() {
            wire::set_response_ids(value, || ids.clone());
        }
        match decoded {
            _ if self.is_body && wire::is_error_envelope(value.view()) => {
                Err(vec![InvalidField::error_body()])
            }
            Decoded::Complete | Decoded::Tolerated(_) => Ok(()),
            Decoded::Partial(invalid) => Err(invalid),
            Decoded::Mismatch(invalid) => Err(vec![invalid]),
        }
    }
}

/// A type that a getter can return.
pub(crate) trait FromJsonSlice: Sized {
    fn read(json: JsonSlice) -> Result<Self, InvalidField>;
    /// Returns the value to use for a missing field, or `None` if the field must be present.
    fn absent() -> Option<Self> {
        None
    }
    fn has_unknown_type(_: &JsonSlice) -> bool {
        false
    }
}

impl<T: Reply> FromJsonSlice for Unvalidated<T> {
    fn read(json: JsonSlice) -> Result<Self, InvalidField> {
        // What a union holds is checked later, so that one odd item does not hide a whole list.
        if json.text().starts_with('{') || matches!(T::empty().view(), View::Unknown { .. }) {
            Ok(json.unvalidated())
        } else {
            Err(json.mismatch("an object", '{'))
        }
    }

    fn has_unknown_type(json: &JsonSlice) -> bool {
        wire::declared_type(T::empty().view()).is_some_and(|(tag, kind)| {
            let given = json.member(tag).ok().flatten();
            let given = given.and_then(|given| wire::from_str::<String>(given.text()).ok());
            given.is_some_and(|given| given != kind)
        })
    }
}

impl<F: FromJsonSlice> FromJsonSlice for Option<F> {
    fn read(json: JsonSlice) -> Result<Self, InvalidField> {
        let is_none = json.text() == "null" || F::has_unknown_type(&json);
        (!is_none).then(|| F::read(json)).transpose()
    }

    fn absent() -> Option<Self> {
        Some(None)
    }
}

impl<F: FromJsonSlice> FromJsonSlice for Nullable<F> {
    fn read(json: JsonSlice) -> Result<Self, InvalidField> {
        if json.text() == "null" {
            Ok(Self::Null)
        } else {
            Option::read(json).map(Self::some_or_unset)
        }
    }

    fn absent() -> Option<Self> {
        Some(Self::Unset)
    }
}

impl<F: FromJsonSlice> FromJsonSlice for Vec<F> {
    fn read(json: JsonSlice) -> Result<Self, InvalidField> {
        let items = wire::items(json.text()).map_err(|_| json.mismatch("an array", '['))?;
        let read = |(index, item): (usize, &str)| {
            F::read(json.part(item.trim_ascii()))
                .map_err(|invalid| invalid.under(format_args!("[{index}]")))
        };
        items.into_iter().enumerate().map(read).collect()
    }

    fn has_unknown_type(json: &JsonSlice) -> bool {
        let mut items = wire::items(json.text()).into_iter().flatten();
        items.any(|item| F::has_unknown_type(&json.part(item.trim_ascii())))
    }
}

impl<F: FromJsonSlice> FromJsonSlice for BTreeMap<String, F> {
    fn read(json: JsonSlice) -> Result<Self, InvalidField> {
        let members = wire::members(json.text()).map_err(|_| json.mismatch("an object", '{'))?;
        let read = |(key, value): (String, &str)| match F::read(json.part(value.trim_ascii())) {
            Ok(value) => Ok((key, value)),
            Err(invalid) => Err(invalid.under(key)),
        };
        members.into_iter().map(read).collect()
    }

    fn has_unknown_type(json: &JsonSlice) -> bool {
        let mut members = wire::members(json.text()).into_iter().flatten();
        members.any(|(_, value)| F::has_unknown_type(&json.part(value.trim_ascii())))
    }
}

pub(crate) fn read_eagerly<T: Wire>(json: &JsonSlice) -> Result<T, InvalidField> {
    let mut value = T::empty();
    match json.fill(&mut value) {
        Err(mut invalid) => Err(invalid.swap_remove(0)),
        Ok(()) => Ok(value),
    }
}

/// Implements `FromJsonSlice` for types that a getter validates immediately.
macro_rules! impl_eager {
    ($($type:ty),*) => {$(
        impl $crate::unvalidated::FromJsonSlice for $type {
            #[inline]
            fn read(
                json: $crate::unvalidated::JsonSlice,
            ) -> Result<Self, $crate::error::InvalidField> {
                $crate::unvalidated::read_eagerly(&json)
            }
        }
    )*};
}
pub(crate) use impl_eager;

impl_eager!(bool, i32, i64, f32, f64, String, Timestamp, Date, Value, Map<String, Value>);

const _: () = {
    const fn assert_send_sync<T: Send + Sync + Unpin + 'static>() {}
    assert_send_sync::<Unvalidated<std::rc::Rc<()>>>();
};
