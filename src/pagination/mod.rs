// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Paginated lists.
//!
//! The API returns long lists in pages. A list method returns a [`Call`]. Await it to get one
//! [`Page`], or read the whole list with [`auto_pager`](Call::auto_pager) or
//! [`pages`](Call::pages):
//!
//! ```no_run
//! # async fn run(client: anthropic::Client, params: anthropic::types::messages::batches::BatchListParams) -> anthropic::Result<()> {
//! let mut items = client.messages().batches().list(params).auto_pager();
//! while let Some(item) = items.try_next().await? {
//!     println!("{item:?}");
//! }
//! # Ok(())
//! # }
//! ```
//!
//! Each page is fetched only when it is needed, with the params and options of the original call.

mod cursors;
mod listing;
mod streams;
#[cfg(all(test, feature = "test-util"))]
mod tests;

use std::fmt;

use serde_json::{Map, Value};

use self::listing::{InvalidItems, Next, Split};
pub use self::streams::{AutoPager, Pages};
pub(crate) use self::{cursors::*, listing::Listing};
use crate::{call::Call, wire::MaskedMap};

impl<T: Clone> Clone for Page<T> {
    fn clone(&self) -> Self {
        Self {
            data: self.data.clone(),
            fields: self.fields.clone(),
            status: self.status,
            headers: self.headers.clone(),
            items_key: self.items_key,
            next: self.next.clone(),
            invalid: self.invalid.clone(),
        }
    }
}

/// One page of a list, returned by awaiting the [`Call`] of a list method.
///
/// ```no_run
/// # async fn run(client: anthropic::Client, params: anthropic::types::messages::batches::BatchListParams) -> anthropic::Result<()> {
/// let page = client.messages().batches().list(params).await?;
/// for item in &page {
///     println!("{item:?}");
/// }
///
/// if let Some(next) = page.next_page() {
///     let page = next.await?;
///     println!("{} on the second page", page.data.len());
/// }
/// # Ok(())
/// # }
/// ```
///
/// To iterate over a whole list, use [`Call::auto_pager`] or [`Call::pages`].
pub struct Page<T> {
    /// The items on this page.
    pub data: Vec<T>,
    fields: Map<String, Value>,
    status: http::StatusCode,
    headers: http::HeaderMap,
    items_key: ItemsKey,
    next: Option<Next<T>>,
    /// The items that failed to deserialize. Set only on pages fetched for `AutoPager` or `Pages`.
    /// Those streams yield the errors, so callers never see a page with this field set.
    invalid: Option<Box<InvalidItems>>,
}

impl<T> Page<T> {
    /// Returns the call for the next page, or `None` on the last page.
    ///
    /// The call has the params and options of the call that fetched this page.
    #[must_use]
    #[doc(alias = "get_next_page")]
    pub fn next_page(&self) -> Option<Call<Self>> {
        let Next { listing, read } = self.next.as_ref()?;
        let request = listing.request.for_next_page();
        Some(Call::from_parts(&listing.client, request).read_as(None, *read))
    }

    /// Returns an iterator over the items on this page.
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.data.iter()
    }

    /// Returns an iterator that allows modifying the items on this page.
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.data.iter_mut()
    }

    /// Returns the number of items on this page.
    #[must_use]
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Returns whether this page has no items. Another page may still follow.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Returns whether there is a next page.
    #[must_use]
    #[doc(alias = "has_more")]
    pub fn has_next_page(&self) -> bool {
        self.next.is_some()
    }

    /// Returns the cursor of the next page, or `None` on the last page.
    ///
    /// To resume the list later, call the list method again and set the param named by
    /// [`next_cursor_param`](Self::next_cursor_param) to this value.
    #[must_use]
    pub fn next_cursor(&self) -> Option<&str> {
        self.next.as_ref().map(|next| next.listing.cursor.as_str())
    }

    /// Returns the name of the list method's param that accepts
    /// [`next_cursor`](Self::next_cursor), or `None` on the last page.
    #[must_use]
    pub fn next_cursor_param(&self) -> Option<&str> {
        self.next.as_ref()?.listing.param
    }

    /// Returns the response's `first_id` field, or `None` if it has none.
    #[must_use]
    pub fn first_id(&self) -> Option<&str> {
        self.fields.get("first_id")?.as_str()
    }

    /// Returns the response's `last_id` field, or `None` if it has none.
    #[must_use]
    pub fn last_id(&self) -> Option<&str> {
        self.fields.get("last_id")?.as_str()
    }

    /// Returns the cursor of the previous page (the response's `prev_page` field), or `None` if the response
    /// has none.
    #[doc(alias = "prev_page")]
    #[must_use]
    pub fn prev_cursor(&self) -> Option<&str> {
        self.fields.get("prev_page")?.as_str()
    }

    /// Returns the response's `data_refreshed_at` field, or `None` if it has none.
    #[must_use]
    pub fn data_refreshed_at(&self) -> Option<crate::Timestamp> {
        self.fields.get("data_refreshed_at")?.as_str()?.parse().ok()
    }

    /// Returns a field of the response other than the items, by name, as JSON, or `None` if it is
    /// missing. For the items, use [`data`](Self::data).
    #[must_use]
    pub fn field(&self, name: &str) -> Option<Value> {
        self.fields.get(name).cloned()
    }

    /// Returns the status of the response. It can be compared with a number: `status() == 200`.
    #[must_use]
    pub fn status(&self) -> http::StatusCode {
        self.status
    }

    /// Returns the headers of the response.
    #[must_use]
    pub fn headers(&self) -> &http::HeaderMap {
        &self.headers
    }

    /// Returns the first value of a header, if it is present and valid UTF-8. The name is a
    /// `&str` or a constant from [`header`](crate::header).
    #[must_use]
    pub fn header(&self, name: impl http::header::AsHeaderName) -> Option<&str> {
        crate::dispatch::header_str(self.headers(), name)
    }

    /// Returns the id that the API assigned to the request. Include it when you report a
    /// problem with the request.
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        crate::dispatch::request_id(self.headers())
    }

    /// Returns the `anthropic-workspace-id` header of the response.
    #[doc(alias = "workspace_id")]
    #[must_use]
    pub fn request_workspace_id(&self) -> Option<&str> {
        self.header("anthropic-workspace-id")
    }
}

/// Iterates over the items on this page only. To include the following pages, use
/// [`into_auto_pager`](Page::into_auto_pager).
impl<T> IntoIterator for Page<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a Page<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut Page<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

/// Compares the items and the other fields of the page, but not the status or headers.
impl<T: PartialEq> PartialEq for Page<T> {
    fn eq(&self, other: &Self) -> bool {
        self.data == other.data && self.fields == other.fields
    }
}

/// Creates a page with these items and no next page, which is useful in tests.
impl<T> From<Vec<T>> for Page<T> {
    fn from(data: Vec<T>) -> Self {
        Self {
            data,
            fields: Map::new(),
            status: http::StatusCode::OK,
            headers: http::HeaderMap::new(),
            items_key: "data",
            next: None,
            invalid: None,
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for Page<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Page")
            .field("data", &self.data)
            .field("fields", &MaskedMap(&self.fields))
            .finish_non_exhaustive()
    }
}
