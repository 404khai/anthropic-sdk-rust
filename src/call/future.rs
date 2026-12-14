// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{
    fmt,
    pin::Pin,
    task::{Context, Poll, ready},
};

use sync_wrapper::SyncFuture;

use super::{RawReply, Reader};
use crate::{error::CallError, transport::BoxFuture};

/// The future returned by [`Call::send`](super::Call::send).
///
/// Dropping it cancels the request.
#[must_use = "futures do nothing unless awaited or polled"]
pub struct CallFuture<T> {
    pub(super) exchange: SyncFuture<BoxFuture<'static, Result<RawReply, CallError>>>,
    pub(super) reader: Option<Reader<T>>,
}

impl<T> Future for CallFuture<T> {
    type Output = Result<T, CallError>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let reply = ready!(Pin::new(&mut self.exchange).poll(cx))?;
        let reader = self
            .reader
            .take()
            .expect("CallFuture polled after completion");
        Poll::Ready(reader.finish(reply))
    }
}

impl<T> fmt::Debug for CallFuture<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CallFuture").finish_non_exhaustive()
    }
}
