// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{fmt, sync::Arc, time::Duration};

use super::BoxFuture;

/// A timer that the SDK uses for timeouts and retry delays. It isn't called for a timeout of
/// `None`.
///
/// [`TokioSleep`](super::TokioSleep) is the default. [`sleep_fn`] adapts another runtime's timer:
///
/// ```
/// # use anthropic::transport::{sleep_fn, AsyncSleep};
/// # mod async_io { pub struct Timer; impl Timer { pub fn after(_: std::time::Duration) -> std::future::Ready<()> { std::future::ready(()) } } }
/// fn smol_sleeper() -> impl AsyncSleep {
///     sleep_fn(|duration| async move {
///         async_io::Timer::after(duration).await;
///     })
/// }
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a timer",
    note = "implement `AsyncSleep` for it, wrap a closure `|duration| async move {{ ... }}` with `transport::sleep_fn`, or use `transport::TokioSleep` on tokio"
)]
pub trait AsyncSleep: Send + Sync + 'static {
    /// Returns a future that completes once `duration` has elapsed.
    fn sleep(&self, duration: Duration) -> impl Future<Output = ()> + Send;
}

impl<T: AsyncSleep> AsyncSleep for Arc<T> {
    fn sleep(&self, duration: Duration) -> impl Future<Output = ()> + Send {
        T::sleep(self, duration)
    }
}

/// Creates an [`AsyncSleep`] from a function or a closure, as in `sleep_fn(tokio::time::sleep)`.
///
/// The closure is cloned for each call to `sleep`, so the future that it returns can take ownership
/// of the captured values.
pub fn sleep_fn<F, Fut>(f: F) -> SleepFn<F>
where
    F: FnOnce(Duration) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = ()> + Send,
{
    SleepFn(f)
}

/// An [`AsyncSleep`] created by [`sleep_fn`].
#[derive(Clone, Copy)]
#[must_use = "a timer does nothing until it is passed to a client"]
pub struct SleepFn<F>(F);

impl<F, Fut> AsyncSleep for SleepFn<F>
where
    F: FnOnce(Duration) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = ()> + Send,
{
    fn sleep(&self, duration: Duration) -> impl Future<Output = ()> + Send {
        (self.0.clone())(duration)
    }
}

impl<F> fmt::Debug for SleepFn<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("SleepFn")
            .field(&std::any::type_name::<F>())
            .finish()
    }
}

trait DynSleep: Send + Sync + 'static {
    fn sleep_boxed(&self, duration: Duration) -> BoxFuture<'_, ()>;
}

impl<T: AsyncSleep> DynSleep for T {
    fn sleep_boxed(&self, duration: Duration) -> BoxFuture<'_, ()> {
        Box::pin(AsyncSleep::sleep(self, duration))
    }
}

/// An [`AsyncSleep`] that wraps a timer of any type and is cheap to clone.
#[derive(Clone)]
pub struct SharedAsyncSleep {
    inner: Arc<dyn DynSleep>,
    type_name: &'static str,
}

impl SharedAsyncSleep {
    /// Wraps a timer, or returns it unchanged if it is already a `SharedAsyncSleep`.
    #[must_use]
    pub fn new<T: AsyncSleep>(sleep: T) -> Self {
        if let Some(shared) = (&sleep as &dyn std::any::Any).downcast_ref::<Self>() {
            return shared.clone();
        }
        Self {
            inner: Arc::new(sleep),
            type_name: std::any::type_name::<T>(),
        }
    }

    #[cfg(test)]
    pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }

    /// Like `sleep`, but returns a boxed future, which can be stored in a struct field. With
    /// `Duration::MAX`, the future never completes.
    pub(crate) fn start(&self, duration: Duration) -> BoxFuture<'_, ()> {
        if duration == Duration::MAX {
            return Box::pin(std::future::pending());
        }
        self.inner.sleep_boxed(duration)
    }
}

impl AsyncSleep for SharedAsyncSleep {
    fn sleep(&self, duration: Duration) -> impl Future<Output = ()> + Send {
        self.start(duration)
    }
}

impl fmt::Debug for SharedAsyncSleep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SharedAsyncSleep({})", self.type_name)
    }
}
