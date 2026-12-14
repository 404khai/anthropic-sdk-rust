// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    fmt,
    pin::Pin,
    task::{Context, Poll, ready},
};

use futures_util::{Stream, stream::FusedStream};

use super::Page;
use crate::{
    call::{Call, CallFuture},
    error::{CallError, DecodeError},
};

impl<T> Page<T> {
    /// Returns a stream of the items on this page and the following pages. Each following page is
    /// fetched only when it is needed.
    pub fn into_auto_pager(self) -> AutoPager<T> {
        AutoPager::new(self.into_pages())
    }

    /// Returns a stream of this page and the following pages. Each following page is fetched only
    /// when it is needed.
    pub fn into_pages(self) -> Pages<T> {
        Pages {
            first: Some(self),
            next: None,
            has_ended: false,
        }
    }
}

impl<T> Call<Page<T>> {
    /// Returns a stream of all items in the list.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client, params: anthropic::types::messages::batches::BatchListParams) -> anthropic::Result<()> {
    /// let all: Vec<_> = client.messages().batches().list(params).auto_pager().try_collect().await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// Each page is fetched only when it is needed. Timeouts and retries apply to each page
    /// separately.
    #[doc(alias("auto_paging", "iter"))]
    pub fn auto_pager(self) -> AutoPager<T> {
        AutoPager::new(self.pages())
    }

    /// Returns a stream of all pages of the list.
    ///
    /// ```no_run
    /// # async fn run(client: anthropic::Client, params: anthropic::types::messages::batches::BatchListParams) -> anthropic::Result<()> {
    /// let mut pages = client.messages().batches().list(params).pages();
    /// while let Some(page) = pages.try_next().await? {
    ///     println!("{} items", page.data.len());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// Each page is fetched only when it is needed. Timeouts and retries apply to each page
    /// separately.
    #[doc(alias = "iter_pages")]
    pub fn pages(self) -> Pages<T> {
        Pages {
            first: None,
            next: Some(self.for_stream().send()),
            has_ended: false,
        }
    }
}

/// A stream of the items of a list, created by [`Call::auto_pager`] or [`Page::into_auto_pager`].
///
/// If an item fails to deserialize, the stream yields a [`CallError::Decode`] instead of the item and
/// continues with the next item. Any other error ends the stream, including a `CallError::Decode` for
/// a response body that cannot be parsed as a page.
#[must_use = "streams do nothing unless polled"]
pub struct AutoPager<T> {
    page: std::vec::IntoIter<T>,
    invalid: std::iter::Peekable<std::vec::IntoIter<(usize, DecodeError)>>,
    index: usize,
    pages: Pages<T>,
}

impl<T> AutoPager<T> {
    fn new(pages: Pages<T>) -> Self {
        Self {
            page: Vec::new().into_iter(),
            invalid: Vec::new().into_iter().peekable(),
            index: 0,
            pages,
        }
    }

    fn left_on_page(&self) -> usize {
        self.page.len() + self.invalid.len()
    }

    /// Returns the next item, or `None` at the end.
    ///
    /// This method is cancel safe: if its future is dropped, no item is lost.
    ///
    /// # Errors
    ///
    /// Fails if the request for a page fails. Returns [`CallError::Decode`] for an item that fails to
    /// deserialize.
    pub async fn try_next(&mut self) -> Result<Option<T>, CallError> {
        futures_util::TryStreamExt::try_next(self).await
    }

    /// Collects the remaining items into a `Vec` or another collection.
    ///
    /// # Errors
    ///
    /// Returns the first error that [`try_next`](Self::try_next) returns.
    pub async fn try_collect<C: Default + Extend<T>>(self) -> Result<C, CallError> {
        futures_util::TryStreamExt::try_collect(self).await
    }
}

impl<T> Stream for AutoPager<T> {
    type Item = Result<T, CallError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        loop {
            let index = self.index;
            self.index += 1;
            if let Some((_, error)) = self.invalid.next_if(|(invalid, _)| *invalid == index) {
                return Poll::Ready(Some(Err(CallError::Decode(error))));
            }
            if let Some(item) = self.page.next() {
                return Poll::Ready(Some(Ok(item)));
            }
            let Some(page) = ready!(self.pages.poll_page(cx)?) else {
                return Poll::Ready(None);
            };
            self.page = page.data.into_iter();
            let invalid = page.invalid.map(|invalid| invalid.items);
            self.invalid = invalid.unwrap_or_default().into_iter().peekable();
            self.index = 0;
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let first = self.pages.first.as_ref().map_or(0, |page| page.data.len());
        let left = self.left_on_page() + first;
        let is_last = self.pages.first.is_none() && self.pages.next.is_none();
        (left, is_last.then_some(left))
    }
}

impl<T> FusedStream for AutoPager<T> {
    fn is_terminated(&self) -> bool {
        self.pages.is_terminated()
    }
}

// Values of `T` are never pinned, so the stream is `Unpin` whatever `T` is.
impl<T> Unpin for AutoPager<T> {}

impl<T> fmt::Debug for AutoPager<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AutoPager").finish_non_exhaustive()
    }
}

/// A stream of the pages of a list, created by [`Call::pages`] or [`Page::into_pages`].
///
/// If an item fails to deserialize, the stream yields a [`CallError::Decode`] instead of the page that
/// contains the item, and continues with the next page. Any other error ends the stream,
/// including a `CallError::Decode` for a response body that cannot be parsed as a page.
#[must_use = "streams do nothing unless polled"]
pub struct Pages<T> {
    first: Option<Page<T>>,
    next: Option<CallFuture<Page<T>>>,
    /// Whether the stream has returned `None` or an error that ends it.
    has_ended: bool,
}

impl<T> Pages<T> {
    /// Returns the next page, or `None` at the end.
    ///
    /// This method is cancel safe: if its future is dropped, no page is lost.
    ///
    /// # Errors
    ///
    /// Fails if the request for the page fails. Returns [`CallError::Decode`] for a page with an item
    /// that fails to deserialize.
    pub async fn try_next(&mut self) -> Result<Option<Page<T>>, CallError> {
        futures_util::TryStreamExt::try_next(self).await
    }

    /// Collects the remaining pages into a `Vec` or another collection.
    ///
    /// # Errors
    ///
    /// Returns the first error that [`try_next`](Self::try_next) returns.
    pub async fn try_collect<C: Default + Extend<Page<T>>>(self) -> Result<C, CallError> {
        futures_util::TryStreamExt::try_collect(self).await
    }

    fn poll_page(&mut self, cx: &mut Context<'_>) -> Poll<Option<<Self as Stream>::Item>> {
        let page = match (self.first.take(), &mut self.next) {
            (Some(first), _) => Ok(first),
            (None, Some(call)) => ready!(Pin::new(call).poll(cx)),
            (None, None) => {
                self.has_ended = true;
                return Poll::Ready(None);
            }
        };
        self.has_ended = page.is_err();
        self.next = page
            .as_ref()
            .ok()
            .and_then(Page::next_page)
            .map(|call| call.for_stream().send());
        Poll::Ready(Some(page))
    }
}

impl<T> Stream for Pages<T> {
    type Item = Result<Page<T>, CallError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let page = ready!(self.poll_page(cx)?);
        Poll::Ready(page.map(|page| match page.invalid {
            Some(invalid) => Err(CallError::Decode(invalid.page)),
            None => Ok(page),
        }))
    }
}

impl<T> FusedStream for Pages<T> {
    fn is_terminated(&self) -> bool {
        self.has_ended
    }
}

impl<T> Unpin for Pages<T> {}

impl<T> fmt::Debug for Pages<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pages").finish_non_exhaustive()
    }
}
