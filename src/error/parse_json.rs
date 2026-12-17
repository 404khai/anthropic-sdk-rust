// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{error::Error as StdError, fmt, sync::Arc};

use super::excerpt::{write_excerpt, write_request_id};
use crate::{
    Unvalidated,
    types::Reply,
    unvalidated::{Head, JsonSlice},
    wire::{InvalidField, InvalidFields, short_name},
};

/// An error for JSON that could not be parsed, or that does not fit a type
/// ([`Error::ParseJson`](crate::Error::ParseJson)).
///
/// Functions that only parse return it, such as `try_from` and the getters of [`Unvalidated`]. It
/// has no status and no headers. If the response of a call or a stream does not fit, the error is a
/// [`DecodeError`](super::DecodeError), which has the status and the headers too.
#[derive(Clone)]
pub struct ParseJsonError(Box<Inner>);

#[derive(Clone)]
struct Inner {
    cause: Cause,
    text: JsonSlice,
    /// The JSON that `unvalidated` returns, and the name of the SDK type that it represents (`None`
    /// for a type that the caller chose).
    reply: Option<(JsonSlice, Option<&'static str>)>,
    /// Used when no request id is stored with `text`.
    request_id: Option<String>,
}

#[derive(Clone)]
enum Cause {
    Invalid {
        type_name: &'static str,
        fields: InvalidFields,
    },
    Parse {
        subject: &'static str,
        source: Arc<serde_json::Error>,
    },
}

impl ParseJsonError {
    /// Returns the fields that are missing or do not fit, up to 100. The slice is empty if the text
    /// could not be parsed, or if the caller chose the type to deserialize.
    #[must_use]
    pub fn invalid_fields(&self) -> &[InvalidField] {
        match &self.0.cause {
            Cause::Invalid { fields, .. } => &fields.0,
            Cause::Parse { .. } => &[],
        }
    }

    /// Returns the value as an [`Unvalidated`], which can be read field by field.
    ///
    /// Returns `None` if the error contains no value of type `T`: the text is not JSON, it does not
    /// have the shape of the type at all, or `T` is not the type that failed to deserialize. It
    /// also returns `None` if the caller chose that type, for example to parse a part of a
    /// response, unless the function that failed says otherwise.
    #[must_use]
    pub fn unvalidated<T: Reply>(&self) -> Option<Unvalidated<T>> {
        match self.0.reply.as_ref()? {
            (reply, Some(name)) => (*name == T::name()).then(|| reply.clone()),
            (reply, None) => reply.is_json().then(|| reply.trimmed()),
        }
        .map(JsonSlice::unvalidated)
    }

    /// Returns the text that could not be deserialized.
    #[must_use]
    pub fn raw_text(&self) -> &str {
        self.0.text.text()
    }
}

impl fmt::Display for ParseJsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_message(f)?;
        write_request_id(f, self.request_id())
    }
}

// The text is omitted, because it can contain a token or a signing secret.
impl fmt::Debug for ParseJsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ParseJsonError")
            .field("message", &self.to_string())
            .field("raw_text", &format_args!("{} bytes", self.raw_text().len()))
            .finish_non_exhaustive()
    }
}

impl StdError for ParseJsonError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        super::source_after(&self.to_string(), self.shown_cause()?)
    }
}

impl ParseJsonError {
    /// Creates the error for text that `serde_json` refused. The id is that of the response from
    /// which the text was taken, for the message.
    pub(crate) fn new(
        subject: &'static str,
        source: serde_json::Error,
        text: impl Into<String>,
        request_id: Option<&str>,
    ) -> Self {
        let text = JsonSlice::new(text.into(), None);
        let mut error = Self::from_cause(Cause::parse(subject, source), text, None);
        error.0.request_id = request_id.map(str::to_owned);
        error
    }

    pub(crate) fn parse(source: serde_json::Error, text: JsonSlice) -> Self {
        let subject = if text.head().is_some() {
            "the response"
        } else {
            "the JSON"
        };
        Self::from_cause(Cause::parse(subject, source), text, None)
    }

    /// Creates the error for a response type that the caller chose, whose name is unknown.
    pub(crate) fn custom(source: serde_json::Error, text: JsonSlice) -> Self {
        let reply = source.is_data().then(|| (text.clone(), None));
        Self::from_cause(Cause::parse("the response", source), text, reply)
    }

    pub(crate) fn invalid(
        type_name: &'static str,
        fields: Vec<InvalidField>,
        text: JsonSlice,
    ) -> Self {
        let is_recoverable = !fields.iter().any(InvalidField::is_top_level_mismatch);
        let reply = is_recoverable.then(|| (text.clone(), Some(type_name)));
        let fields = InvalidFields(fields);
        Self::from_cause(Cause::Invalid { type_name, fields }, text, reply)
    }

    pub(crate) fn with_reply<T: Reply>(mut self, reply: &T) -> Self {
        self.0.reply = Some((JsonSlice::of_reply(reply), Some(T::name())));
        self
    }

    fn from_cause(
        cause: Cause,
        text: JsonSlice,
        reply: Option<(JsonSlice, Option<&'static str>)>,
    ) -> Self {
        Self(Box::new(Inner {
            cause,
            text,
            reply,
            request_id: None,
        }))
    }

    pub(super) fn set_subject(&mut self, name: &'static str) {
        if let Cause::Parse { subject, .. } = &mut self.0.cause {
            *subject = name;
        }
    }

    pub(super) fn set_text(&mut self, text: JsonSlice) {
        self.0.text = text;
        self.0.reply = None;
    }

    /// Attaches the response's status and headers to the JSON that does not have any yet.
    pub(super) fn set_head(&mut self, head: &Arc<Head>) {
        let reply = self.0.reply.as_mut().map(|(reply, _)| reply);
        for json in reply.into_iter().chain([&mut self.0.text]) {
            if json.head().is_none() {
                *json = JsonSlice::new(json.text().to_owned(), Some(Arc::clone(head)));
            }
        }
    }

    pub(super) fn has_head(&self) -> bool {
        self.0.text.head().is_some()
    }

    pub(super) fn is_recoverable(&self) -> bool {
        self.0.reply.is_some()
    }

    /// Returns the name of the type whose fields are invalid, or `None` if `serde_json` refused the
    /// text.
    pub(super) fn invalid_type(&self) -> Option<&'static str> {
        match self.0.cause {
            Cause::Invalid { type_name, .. } => Some(type_name),
            Cause::Parse { .. } => None,
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        matches!(&self.0.cause, Cause::Parse { source, .. } if source.is_eof())
            && self.raw_text().trim().is_empty()
    }

    pub(super) fn request_id(&self) -> Option<&str> {
        self.0.text.request_id().or(self.0.request_id.as_deref())
    }

    pub(super) fn cause(&self) -> Option<&(dyn StdError + 'static)> {
        match &self.0.cause {
            Cause::Parse { source, .. } => Some(&**source),
            Cause::Invalid { .. } => None,
        }
    }

    pub(super) fn shown_cause(&self) -> Option<&(dyn StdError + 'static)> {
        self.cause().filter(|_| !self.hides_text())
    }

    /// Whether the text is from a token response. The parser's message can then quote the token,
    /// and the path of a field can hold a key of the response.
    pub(super) fn hides_text(&self) -> bool {
        let is_hidden = self.0.text.head().is_some_and(|head| head.hides_text);
        is_hidden && !self.raw_text().trim().is_empty()
    }

    pub(super) fn write_message(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0.cause {
            Cause::Invalid { type_name, .. } if self.hides_text() => {
                write!(f, "not a valid {}", short_name(type_name))
            }
            Cause::Invalid { type_name, fields } => {
                // Escaped and truncated, because a field path can contain a key from the JSON.
                let fields = fields.to_string();
                write!(f, "not a valid {}: ", short_name(type_name))?;
                write_excerpt(f, &fields, &fields, "invalid_fields()")
            }
            Cause::Parse { subject, .. } if self.is_empty() => {
                write!(f, "could not parse {subject}: it is empty")
            }
            Cause::Parse { subject, source } => {
                // Escaped and truncated, because the parser's message can quote the text.
                let message = if !self.hides_text() {
                    source.to_string()
                } else if source.is_data() {
                    "it has another shape".to_owned()
                } else {
                    "it is not JSON".to_owned()
                };
                write!(f, "could not parse {subject}: ")?;
                write_excerpt(f, &message, &message, "source()")
            }
        }
    }
}

impl Cause {
    fn parse(subject: &'static str, source: serde_json::Error) -> Self {
        let source = Arc::new(source);
        Self::Parse { subject, source }
    }
}
