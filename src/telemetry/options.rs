// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{fmt, num::NonZeroUsize, sync::Arc};

use opentelemetry::{
    global::ObjectSafeTracerProvider,
    trace::{Tracer, TracerProvider},
};

/// OpenTelemetry settings for
/// [`ClientBuilder::open_telemetry`](crate::ClientBuilder::open_telemetry).
///
/// ```
/// use anthropic::telemetry::{ContentMode, OpenTelemetry, Traces};
///
/// let traces = Traces::new().content_mode(ContentMode::Content);
/// let with_content = OpenTelemetry::new().traces(traces);
///
/// let mut from_env = OpenTelemetry::from_env();
/// from_env.traces.content_mode = ContentMode::Content;
/// ```
///
/// A `bool` converts into these settings: `true` gives the defaults and `false` disables spans.
/// Use [`from_env`](Self::from_env) to start from the settings in environment variables.
#[derive(Clone)]
pub struct OpenTelemetry {
    /// The settings of the client's spans.
    pub traces: Traces,
    /// Whether requests carry trace headers.
    pub propagation: bool,
    pub(super) provider: Option<Arc<dyn ObjectSafeTracerProvider + Send + Sync>>,
}

/// The settings of a client's spans. A `bool` converts into the defaults, with spans on or off.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Traces {
    /// Whether the client creates spans.
    pub enabled: bool,
    /// Whether spans capture the content of requests and responses.
    pub content_mode: ContentMode,
    /// The maximum size of the content that a span captures, in bytes.
    pub max_content_bytes: NonZeroUsize,
}

/// Whether spans capture the content of requests and responses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ContentMode {
    /// Spans record only metadata: names, ids, request parameters such as token limits, URLs,
    /// tool descriptions, counts and timings.
    #[default]
    MetadataOnly,
    /// Spans also capture the content of requests and responses.
    Content,
}

impl OpenTelemetry {
    /// Creates the default settings.
    ///
    /// Spans come from the global tracer provider and capture no content of requests or responses.
    /// Requests carry trace headers.
    #[must_use]
    pub fn new() -> Self {
        Self {
            traces: Traces::new(),
            propagation: true,
            provider: None,
        }
    }

    /// Creates settings from environment variables.
    ///
    /// [`ClientBuilder::from_env`](crate::ClientBuilder::from_env) starts from these settings.
    ///
    /// | Variable | Effect |
    /// |---|---|
    /// | `ANTHROPIC_OPEN_TELEMETRY=false` | no spans |
    /// | `ANTHROPIC_OPEN_TELEMETRY_PROPAGATION=false` | no trace headers |
    /// | `ANTHROPIC_OPEN_TELEMETRY_TRACES_CONTENT_MODE=content` | [`ContentMode::Content`] |
    /// | `ANTHROPIC_OPEN_TELEMETRY_TRACES_MAX_CONTENT_BYTES` | [`max_content_bytes`](Traces::max_content_bytes()), a positive integer |
    ///
    /// Values are case-insensitive, and unrecognized values are ignored.
    #[must_use]
    pub fn from_env() -> Self {
        Self::from_vars(|name| std::env::var(name).ok())
    }

    fn from_vars(var: impl Fn(&str) -> Option<String>) -> Self {
        let is = |name, word: &str| {
            var(name).is_some_and(|value| value.trim().eq_ignore_ascii_case(word))
        };
        let limit = var("ANTHROPIC_OPEN_TELEMETRY_TRACES_MAX_CONTENT_BYTES")
            .filter(|value| value.trim().bytes().all(|byte| byte.is_ascii_digit()))
            .and_then(|value| value.trim().parse().ok());
        let content_mode = if is("ANTHROPIC_OPEN_TELEMETRY_TRACES_CONTENT_MODE", "content") {
            ContentMode::Content
        } else {
            ContentMode::MetadataOnly
        };
        let traces = Traces {
            enabled: !is("ANTHROPIC_OPEN_TELEMETRY", "false"),
            content_mode,
            max_content_bytes: limit.unwrap_or(Traces::DEFAULT_MAX_CONTENT_BYTES),
        };
        Self::new()
            .traces(traces)
            .propagation(!is("ANTHROPIC_OPEN_TELEMETRY_PROPAGATION", "false"))
    }

    /// Replaces the settings of the client's spans. `false` turns spans off, and `true` gives the
    /// defaults.
    #[must_use]
    pub fn traces(mut self, traces: impl Into<Traces>) -> Self {
        self.traces = traces.into();
        self
    }

    /// Sets whether requests carry the headers of the global propagator, such as `traceparent`,
    /// `tracestate` and `baggage`. The default is `true`.
    ///
    /// The headers replace existing ones with the same names. Disable this setting if a custom
    /// [HTTP client](crate::transport::HttpClient) already adds them.
    #[must_use]
    pub fn propagation(mut self, on: bool) -> Self {
        self.propagation = on;
        self
    }

    /// Sets the tracer provider to use instead of the global one.
    ///
    /// Trace headers still come from the global propagator.
    #[must_use]
    pub fn tracer_provider<P>(mut self, provider: P) -> Self
    where
        P: TracerProvider + Send + Sync + 'static,
        P::Tracer: Send + Sync + 'static,
        <P::Tracer as Tracer>::Span: Send + Sync + 'static,
    {
        self.provider = Some(Arc::new(provider));
        self
    }
}

impl Traces {
    /// The default of [`max_content_bytes`](Self::max_content_bytes()): 750,000.
    pub const DEFAULT_MAX_CONTENT_BYTES: NonZeroUsize = NonZeroUsize::new(750_000).unwrap();

    /// Creates the default settings: spans are on, and capture no content.
    #[must_use]
    pub fn new() -> Self {
        Self {
            enabled: true,
            content_mode: ContentMode::default(),
            max_content_bytes: Self::DEFAULT_MAX_CONTENT_BYTES,
        }
    }

    /// Sets whether the client creates spans. The default is `true`. Without spans, no trace
    /// headers are sent.
    #[must_use]
    pub fn enabled(mut self, on: bool) -> Self {
        self.enabled = on;
        self
    }

    /// Sets whether spans capture the content of requests and responses. The default is
    /// [`ContentMode::MetadataOnly`].
    ///
    /// The span of a message then has the system prompt, the stop sequences, the messages and the
    /// reply. A streamed reply is recorded only if you call [`accumulate`](crate::Call::accumulate),
    /// or if the call [can resume its turn](crate::ClientBuilder::beta_max_resumes).
    /// Images and documents are left out. The client keeps a copy of this content until the span ends.
    ///
    /// Unlike logs, spans do not redact secret fields in the content.
    #[must_use]
    pub fn content_mode(mut self, mode: ContentMode) -> Self {
        self.content_mode = mode;
        self
    }

    /// Sets the maximum size of the content that a span captures, in bytes. The default is
    /// [`DEFAULT_MAX_CONTENT_BYTES`](Self::DEFAULT_MAX_CONTENT_BYTES).
    ///
    /// A collector can refuse a batch of spans over its size limit, with your own spans in it.
    /// A span whose content was truncated has the attribute
    /// `anthropic.content.truncated`.
    #[must_use]
    pub fn max_content_bytes(mut self, limit: NonZeroUsize) -> Self {
        self.max_content_bytes = limit;
        self
    }
}

impl Default for Traces {
    fn default() -> Self {
        Self::new()
    }
}

impl From<bool> for Traces {
    fn from(enabled: bool) -> Self {
        Self::new().enabled(enabled)
    }
}

impl Default for OpenTelemetry {
    fn default() -> Self {
        Self::new()
    }
}

impl From<bool> for OpenTelemetry {
    fn from(traces: bool) -> Self {
        Self::new().traces(traces)
    }
}

impl fmt::Debug for OpenTelemetry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenTelemetry")
            .field("traces", &self.traces)
            .field("propagation", &self.propagation)
            .field("custom_tracer_provider", &self.provider.is_some())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(name: &str, value: &str) -> OpenTelemetry {
        let name = format!("ANTHROPIC_OPEN_TELEMETRY{name}");
        OpenTelemetry::from_vars(|asked| (asked == name).then(|| value.to_owned()))
    }

    #[test]
    fn only_false_turns_spans_or_trace_headers_off() {
        for (value, on) in [
            ("false", false),
            (" FALSE\n", false),
            ("0", true),
            ("", true),
            ("true", true),
        ] {
            let (spans, headers) = (with("", value), with("_PROPAGATION", value));
            assert_eq!(
                (spans.traces.enabled, spans.propagation),
                (on, true),
                "{value}"
            );
            assert_eq!(
                (headers.traces.enabled, headers.propagation),
                (true, on),
                "{value}"
            );
        }
    }

    #[test]
    fn only_content_turns_content_on() {
        let mode = |name, value| with(name, value).traces.content_mode;
        assert_eq!(
            mode("_TRACES_CONTENT_MODE", "Content"),
            ContentMode::Content
        );
        assert_eq!(
            mode("_TRACES_CONTENT_MODE", "all"),
            ContentMode::MetadataOnly
        );
        assert_eq!(mode("_CONTENT_MODE", "content"), ContentMode::MetadataOnly);
    }

    #[test]
    fn the_limit_is_a_whole_number_from_one() {
        let limit = |value| {
            with("_TRACES_MAX_CONTENT_BYTES", value)
                .traces
                .max_content_bytes
        };
        assert_eq!((limit("1").get(), limit(" 0042 ").get()), (1, 42));
        for value in [
            "0",
            "-1",
            "+1",
            "1.5",
            "1e3",
            "0x10",
            "many",
            "",
            "99999999999999999999999",
        ] {
            assert_eq!(limit(value), Traces::DEFAULT_MAX_CONTENT_BYTES, "{value}");
        }
    }
}
