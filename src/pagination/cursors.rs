// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Cursor-based pagination schemes.

use serde::{Serialize, Serializer, de::DeserializeOwned, ser::SerializeMap};
use serde_json::{Map, Value};

use super::{Listing, Page, Split};
use crate::wire;

pub(super) type ItemsKey = &'static str;

pub(crate) struct Scheme {
    pub(super) items: ItemsKey,
    /// Whether a page without the items field is a decode error.
    pub(super) requires_items: bool,
    /// The field that is false on the last page.
    pub(super) has_more: Option<&'static str>,
    pub(super) forward: Option<Cursor>,
    /// The cursor for paging toward earlier items. It is used instead of `forward` if the request
    /// sets this cursor's `param`.
    pub(super) backward: Option<Cursor>,
    /// Whether the cursor is sent in the body instead of the query.
    pub(super) in_body: bool,
    pub(super) empty_page_ends_list: bool,
}

/// The page field that contains the cursor, and the request param in which it is sent back.
pub(super) struct Cursor {
    pub(super) field: &'static str,
    pub(super) param: &'static str,
}

pub(crate) const PAGE: Scheme = Scheme {
    items: "data",
    requires_items: true,
    has_more: Some("has_more"),
    forward: Some(Cursor {
        field: "last_id",
        param: "after_id",
    }),
    backward: Some(Cursor {
        field: "first_id",
        param: "before_id",
    }),
    in_body: false,
    empty_page_ends_list: false,
};

pub(crate) const PAGE_CURSOR: Scheme = Scheme {
    items: "data",
    requires_items: true,
    has_more: None,
    forward: Some(Cursor {
        field: "next_page",
        param: "page",
    }),
    backward: None,
    in_body: false,
    empty_page_ends_list: false,
};

pub(crate) const BIDIRECTIONAL_PAGE_CURSOR_OPTIONAL_ITEMS: Scheme = Scheme {
    items: "data",
    requires_items: false,
    has_more: None,
    forward: Some(Cursor {
        field: "next_page",
        param: "page",
    }),
    backward: None,
    in_body: false,
    empty_page_ends_list: false,
};

pub(crate) const PAGE_CURSOR_OPTIONAL_ITEMS: Scheme = Scheme {
    items: "data",
    requires_items: false,
    has_more: None,
    forward: Some(Cursor {
        field: "next_page",
        param: "page",
    }),
    backward: None,
    in_body: false,
    empty_page_ends_list: false,
};

pub(crate) const REPORT_PAGE_CURSOR: Scheme = Scheme {
    items: "data",
    requires_items: true,
    has_more: Some("has_more"),
    forward: Some(Cursor {
        field: "next_page",
        param: "page",
    }),
    backward: None,
    in_body: false,
    empty_page_ends_list: false,
};

pub(crate) const BIDIRECTIONAL_PAGE_CURSOR: Scheme = Scheme {
    items: "data",
    requires_items: true,
    has_more: None,
    forward: Some(Cursor {
        field: "next_page",
        param: "page",
    }),
    backward: None,
    in_body: false,
    empty_page_ends_list: false,
};

impl Listing {
    pub(super) fn next(self, scheme: &Scheme, fields: &Map<String, Value>) -> Option<Self> {
        if scheme.has_more(fields) == Some(false) {
            return None;
        }
        let backward = scheme
            .backward
            .as_ref()
            .filter(|cursor| self.sends(scheme, cursor.param));
        let Cursor { field, param } = backward.or(scheme.forward.as_ref())?;
        self.with_cursor(scheme, param, fields.get(*field)?)
    }
}

pub(super) const KNOWN: &[&Scheme] = &[&PAGE, &REPORT_PAGE_CURSOR];

impl Scheme {
    /// Returns the page's `has_more` value, or `None` if it has none.
    pub(super) fn has_more(&self, fields: &Map<String, Value>) -> Option<bool> {
        fields.get(self.has_more?)?.as_bool()
    }

    /// Picks the pagination scheme for a page, normally `self`. For a custom request (such as
    /// `Client::get`), or a page that reports more items but lacks this scheme's cursor field (an
    /// older format), it is the first scheme in `KNOWN` whose cursor the page contains, if any.
    pub(super) fn of_page(
        &'static self,
        is_custom: bool,
        fields: &Map<String, Value>,
    ) -> &'static Self {
        let has = |cursor: &Cursor| {
            fields
                .get(cursor.field)
                .is_some_and(|value| !value.is_null() && value != "")
        };
        let own = self.forward.as_ref();
        let lacks_cursor = own.is_some_and(|own| !fields.contains_key(own.field));
        let has_more = |known: &Self| known.has_more(fields) == Some(true);
        KNOWN
            .iter()
            .copied()
            .find(|known| known.forward.as_ref().is_some_and(has))
            .filter(|known| is_custom || (lacks_cursor && has_more(known)))
            .unwrap_or(self)
    }
}

impl<T: DeserializeOwned> crate::call::FromResponse for Page<T> {}

impl<T: DeserializeOwned> crate::call::sealed::Sealed for Page<T> {
    fn read_from(call: crate::Call<()>) -> crate::Call<Self> {
        fn read<T: DeserializeOwned>(
            reply: crate::call::RawReply,
        ) -> Result<Page<T>, crate::CallError> {
            Page::read_with(reply, read, crate::call::decode_custom)
        }
        call.scheme(KNOWN[0]).read_as(None, read)
    }
}

/// Splits a page into its raw items and its other fields.
pub(super) fn split(page: &str, items: ItemsKey) -> serde_json::Result<Split<'_>> {
    let mut data = None;
    let mut fields = Map::new();
    for (name, value) in wire::members(page)? {
        if name != items {
            fields.insert(name, wire::from_str(value)?);
        } else if value == "null" {
            data = Some(Vec::new());
        } else {
            data = Some(wire::items(value)?);
        }
    }
    Ok((data, fields))
}

/// Serializes the page in the API's format.
impl<T: Serialize> Serialize for Page<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut page = serializer.serialize_map(Some(self.fields.len() + 1))?;
        page.serialize_entry(self.items_key, &self.data)?;
        for (name, value) in &self.fields {
            page.serialize_entry(name, value)?;
        }
        page.end()
    }
}
