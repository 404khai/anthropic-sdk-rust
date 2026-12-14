// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Log lines: `record` collects those of the current thread, `logged` those of a future.

use std::{
    cell::RefCell,
    fmt::{Debug, Write},
    io,
    sync::{Arc, LazyLock, Mutex, Once},
};

use tracing::{
    Dispatch, Event, Level, Metadata, Subscriber,
    field::{Field, Visit},
    instrument::WithSubscriber,
    span::{Attributes, Id, Record},
    subscriber::NoSubscriber,
};

thread_local! {
    static LINES: RefCell<Vec<Entry>> = const { RefCell::new(Vec::new()) };
}

struct Entry {
    level: Level,
    target: &'static str,
    text: String,
}

/// Returns the output of `work` and what the SDK logs meanwhile at `level` and above.
pub async fn logged<F: IntoFuture>(level: Level, work: F) -> (F::Output, String) {
    let (subscriber, lines) = capture(level);
    let output = work.into_future().with_subscriber(subscriber).await;
    (output, lines.text())
}

/// Returns a subscriber and the lines that it will have written.
pub fn capture(level: Level) -> (impl Subscriber + Send + Sync, Lines) {
    ask_every_subscriber();
    let lines = Lines::default();
    let writer = lines.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(format!("anthropic={level}"))
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .without_time()
        .finish();
    (subscriber, lines)
}

/// Makes tracing ask every subscriber about a callsite. While there is only one, a thread without it
/// disables each callsite that it is the first to reach, for all threads.
pub fn ask_every_subscriber() {
    static TWO: LazyLock<[Dispatch; 2]> =
        LazyLock::new(|| [(); 2].map(|()| Dispatch::new(NoSubscriber::new())));
    LazyLock::force(&TWO);
}

#[derive(Clone, Default)]
pub struct Lines(Arc<Mutex<Vec<u8>>>);

impl Lines {
    pub fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

impl io::Write for Lines {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Starts to record the lines of this thread. The subscriber is global and keeps the lines of each
/// thread apart.
pub fn record() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        tracing::subscriber::set_global_default(Recorder).unwrap();
        tracing::callsite::rebuild_interest_cache();
    });
    LINES.take();
}

/// Returns the recorded lines, each with its fields.
pub fn all() -> String {
    LINES.with_borrow(|lines| {
        lines
            .iter()
            .map(|line| format!("{}\n", line.text))
            .collect()
    })
}

pub fn at(level: Level) -> Vec<String> {
    LINES.with_borrow(|lines| {
        lines
            .iter()
            .filter(|line| line.level == level)
            .map(|line| line.text.clone())
            .collect()
    })
}

/// Counts the lines of `level` that contain `text`.
pub fn count(level: Level, text: &str) -> usize {
    at(level).iter().filter(|line| line.contains(text)).count()
}

fn push(level: Level, metadata: &'static Metadata<'static>, line: Line) {
    let entry = Entry {
        level,
        target: metadata.target(),
        text: line.0,
    };
    LINES.with_borrow_mut(|lines| lines.push(entry));
}

struct Recorder;

struct Line(String);

impl Visit for Line {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        write!(self.0, "{field}={value:?} ").unwrap();
    }
}

impl Subscriber for Recorder {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        *metadata.level() != Level::TRACE
    }

    fn new_span(&self, span: &Attributes<'_>) -> Id {
        let mut line = Line("span ".into());
        span.record(&mut line);
        push(Level::TRACE, span.metadata(), line);
        Id::from_u64(1)
    }

    fn event(&self, event: &Event<'_>) {
        let mut line = Line(String::new());
        event.record(&mut line);
        push(*event.metadata().level(), event.metadata(), line);
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}
    fn record_follows_from(&self, _: &Id, _: &Id) {}
    fn enter(&self, _: &Id) {}
    fn exit(&self, _: &Id) {}
}
