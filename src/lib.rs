//! `tigr-log` — structured, span-based logging prototype for the Tigr language.
//!
//! **Status note:** this crate is a standalone proof-of-concept. It is **not** wired into the
//! main Tigr compiler/stdlib yet. The main toolchain still ships its own, separate, simpler
//! `logging` stdlib module (flat strings, no fields, no spans). The purpose of this crate right
//! now is to prove out the structured-fields + span mechanism, built on top of the
//! battle-tested [`tracing`] ecosystem, as a small reviewable piece before that mechanism gets
//! bound into Tigr's own `logging` module. See the repository README for the full rationale.
//!
//! ## API shape
//!
//! Per `STANDARDS.md`'s API-mirroring rule, the public surface mirrors Python's `logging`
//! module wherever Python's `logging` already defines the shape:
//!
//! - [`get_logger`] stands in for `logging.getLogger`.
//! - [`Logger::debug`], [`Logger::info`], [`Logger::warning`], [`Logger::error`] stand in for
//!   `Logger.debug`/`.info`/`.warning`/`.error`.
//! - [`init`] stands in for attaching a [`Handler`]/[`Formatter`] pair (Python's
//!   `logging.basicConfig`), using [`tracing_subscriber`] under the hood.
//!
//! Structured fields and spans are the one genuinely new piece beyond plain Python `logging`
//! (which has no built-in span/context concept). [`Logger::span`] exposes `tracing`'s own
//! span mechanism — entering a span attaches its fields to every log emitted inside it, until
//! the returned guard is dropped (explicitly via `drop(guard)`, or implicitly at end of scope).
//!
//! ## Example
//!
//! ```
//! tigr_log::init();
//! let logger = tigr_log::get_logger("myapp.requests");
//!
//! logger.info("server started", &[("port", "8080")]);
//!
//! {
//!     let _span = logger.span("request", &[("request_id", "abc123")]);
//!     // Every log emitted while `_span` is alive carries request_id="abc123".
//!     logger.info("handling request", &[("method", "GET")]);
//! } // span exits here; request_id no longer attaches to later logs.
//!
//! logger.warning("no active request", &[]);
//! ```

use tracing::Level;
use tracing::span::EnteredSpan;

/// A single structured key-value field attached to a log line or a span.
///
/// Rust-level stand-in for the keyword fields Python's `logger.info(msg, extra={...})` (or,
/// once bound into Tigr, `logger.info(msg, key=value, ...)`) would carry. This crate takes
/// them as an explicit slice of pairs because Tigr's own keyword-argument binding does not
/// exist yet at this layer.
pub type Fields<'a> = &'a [(&'a str, &'a str)];

/// A guard representing an active logging span.
///
/// Dropping the guard (explicitly, or implicitly at the end of its enclosing scope) exits the
/// span. While the guard is alive, every log emitted through any [`Logger`] on the current
/// thread (or any thread that inherits the span) carries the span's fields in addition to its
/// own. This is the "genuinely new piece beyond plain Python `logging`" called out in the
/// repository README: Python's `logging` has no equivalent built-in concept.
pub type SpanGuard = EnteredSpan;

/// A named logger handle.
///
/// Rust-level stand-in for what `logging.getLogger(name)` returns in Python. Obtain one via
/// [`get_logger`]. Loggers are cheap, `Copy`, and carry no state of their own beyond their
/// name — all actual dispatch, filtering and formatting is handled by the global subscriber
/// installed via [`init`] (mirroring how Python's `logging` loggers delegate to handlers
/// attached at the root/module level).
#[derive(Debug, Clone, Copy)]
pub struct Logger {
    name: &'static str,
}

/// Return a logger handle for `name`.
///
/// Stands in for Python's `logging.getLogger(name)`. Loggers are cheap to create repeatedly;
/// there is no registry to populate or tear down.
///
/// # Examples
///
/// ```
/// let logger = tigr_log::get_logger("myapp");
/// ```
pub fn get_logger(name: &'static str) -> Logger {
    Logger { name }
}

impl Logger {
    /// Emit a log line at `DEBUG` level with structured fields.
    ///
    /// Stands in for Python's `Logger.debug(msg, **fields)`.
    ///
    /// # Examples
    ///
    /// ```
    /// let logger = tigr_log::get_logger("myapp");
    /// logger.debug("cache miss", &[("key", "user:42")]);
    /// ```
    pub fn debug(&self, message: &str, fields: Fields) {
        self.emit(Level::DEBUG, message, fields);
    }

    /// Emit a log line at `INFO` level with structured fields.
    ///
    /// Stands in for Python's `Logger.info(msg, **fields)`.
    pub fn info(&self, message: &str, fields: Fields) {
        self.emit(Level::INFO, message, fields);
    }

    /// Emit a log line at `WARNING` level with structured fields.
    ///
    /// Stands in for Python's `Logger.warning(msg, **fields)`. Named `warning`, not `warn`,
    /// to mirror Python's `logging` method name exactly.
    pub fn warning(&self, message: &str, fields: Fields) {
        self.emit(Level::WARN, message, fields);
    }

    /// Emit a log line at `ERROR` level with structured fields.
    ///
    /// Stands in for Python's `Logger.error(msg, **fields)`.
    pub fn error(&self, message: &str, fields: Fields) {
        self.emit(Level::ERROR, message, fields);
    }

    /// Emit a log line at `CRITICAL` level with structured fields.
    ///
    /// Stands in for Python's `Logger.critical(msg, **fields)`. `tracing` has no level above
    /// `ERROR`, so this maps onto `ERROR` with an explicit `critical=true` field so it can
    /// still be told apart from an ordinary error if a consumer cares to filter on it.
    pub fn critical(&self, message: &str, fields: Fields) {
        let rendered = render_fields(fields);
        tracing::error!(
            target: "tigr_log",
            logger = self.name,
            critical = true,
            fields = %rendered,
            "{}", message,
        );
    }

    /// Enter a logging span named `name`, attaching `fields` to every log emitted inside it.
    ///
    /// This is the one piece of this crate's API that has no direct Python `logging`
    /// equivalent (Python's `logging` has no built-in span/context concept); it is designed
    /// to fill that gap per `STANDARDS.md`.
    ///
    /// Returns a [`SpanGuard`]. The span stays active, and its fields keep attaching to every
    /// log line emitted through any [`Logger`], until the guard is dropped — either explicitly
    /// with `drop(guard)`, or implicitly when it goes out of scope. Nesting spans is
    /// supported: an inner span's fields add to (without replacing) any outer span's fields
    /// for the duration the inner span is active.
    ///
    /// # Examples
    ///
    /// ```
    /// let logger = tigr_log::get_logger("myapp");
    /// {
    ///     let _span = logger.span("request", &[("request_id", "abc123")]);
    ///     logger.info("handling request", &[]); // carries request_id="abc123"
    /// }
    /// logger.info("idle", &[]); // does not carry request_id
    /// ```
    pub fn span(&self, name: &str, fields: Fields) -> SpanGuard {
        let rendered = render_fields(fields);
        let span = tracing::info_span!(
            target: "tigr_log",
            "span",
            logger = self.name,
            span_name = %name,
            fields = %rendered,
        );
        span.entered()
    }

    fn emit(&self, level: Level, message: &str, fields: Fields) {
        let rendered = render_fields(fields);
        match level {
            Level::DEBUG => tracing::debug!(
                target: "tigr_log", logger = self.name, fields = %rendered, "{}", message,
            ),
            Level::INFO => tracing::info!(
                target: "tigr_log", logger = self.name, fields = %rendered, "{}", message,
            ),
            Level::WARN => tracing::warn!(
                target: "tigr_log", logger = self.name, fields = %rendered, "{}", message,
            ),
            Level::ERROR => tracing::error!(
                target: "tigr_log", logger = self.name, fields = %rendered, "{}", message,
            ),
            Level::TRACE => tracing::trace!(
                target: "tigr_log", logger = self.name, fields = %rendered, "{}", message,
            ),
        }
    }
}

/// Render a field slice into the stable `key="value" key2="value2"` text form used in
/// formatted output. Kept internal: the wire/text representation is not a committed API yet.
fn render_fields(fields: Fields) -> String {
    fields
        .iter()
        .map(|(key, value)| format!("{key}={value:?}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Install a default global subscriber that formats log lines as plain text to stderr,
/// including structured fields and active span context.
///
/// Stands in for Python's `logging.basicConfig()` — a one-call default setup (a "handler" +
/// "formatter" pair in `logging` terms) good enough to see output immediately. Respects the
/// `RUST_LOG` environment variable for level/target filtering (falling back to `info` if unset
/// or invalid), mirroring how a real binding would eventually expose level configuration.
///
/// Calling this more than once in the same process is safe: later calls are silently ignored
/// if a global subscriber is already installed (this matters for tests, which may each want
/// to call it).
///
/// # Examples
///
/// ```
/// tigr_log::init();
/// tigr_log::get_logger("myapp").info("ready", &[]);
/// ```
pub fn init() {
    use tracing_subscriber::EnvFilter;

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    let _ = tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(filter)
        .with_target(false)
        .try_init();
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracing_test::traced_test;

    #[traced_test]
    #[test]
    fn debug_log_includes_message_and_fields() {
        let logger = get_logger("test.debug");
        logger.debug("cache miss", &[("key", "user:42")]);
        assert!(logs_contain("cache miss"));
        assert!(logs_contain("key=\"user:42\""));
    }

    #[traced_test]
    #[test]
    fn info_log_includes_message_and_fields() {
        let logger = get_logger("test.info");
        logger.info("server started", &[("port", "8080")]);
        assert!(logs_contain("server started"));
        assert!(logs_contain("port=\"8080\""));
    }

    #[traced_test]
    #[test]
    fn warning_log_includes_message_and_fields() {
        let logger = get_logger("test.warning");
        logger.warning("disk almost full", &[("free_pct", "4")]);
        assert!(logs_contain("disk almost full"));
        assert!(logs_contain("free_pct=\"4\""));
    }

    #[traced_test]
    #[test]
    fn error_log_includes_message_and_fields() {
        let logger = get_logger("test.error");
        logger.error("request failed", &[("status", "500")]);
        assert!(logs_contain("request failed"));
        assert!(logs_contain("status=\"500\""));
    }

    #[traced_test]
    #[test]
    fn critical_log_is_marked_distinctly() {
        let logger = get_logger("test.critical");
        logger.critical("out of memory", &[("rss_mb", "4096")]);
        assert!(logs_contain("out of memory"));
        assert!(logs_contain("critical=true"));
        assert!(logs_contain("rss_mb=\"4096\""));
    }

    #[traced_test]
    #[test]
    fn span_fields_attach_to_logs_emitted_inside_it() {
        let logger = get_logger("test.span.inside");
        {
            let _span = logger.span("request", &[("request_id", "abc123")]);
            logger.info("handling request", &[("method", "GET")]);
        }
        assert!(logs_contain("handling request"));
        assert!(logs_contain("request_id=\"abc123\""));
        assert!(logs_contain("method=\"GET\""));
    }

    #[traced_test]
    #[test]
    fn span_fields_do_not_leak_after_the_span_exits() {
        let logger = get_logger("test.span.after");
        {
            let _span = logger.span("request", &[("request_id", "zzz999")]);
            logger.info("inside span", &[]);
        }
        logger.info("after span exited", &[]);

        // The log emitted after the span exited must not carry the span's field. We can't
        // simply search the whole captured buffer for "zzz999" (it legitimately appears on
        // the "inside span" line) — we need to isolate the line for "after span exited".
        logs_assert(|lines: &[&str]| {
            let after_line = lines
                .iter()
                .find(|line| line.contains("after span exited"))
                .expect("expected a log line for 'after span exited'");
            if after_line.contains("zzz999") {
                Err(format!(
                    "span field leaked into log emitted after span exit: {after_line}"
                ))
            } else {
                Ok(())
            }
        });
    }

    #[traced_test]
    #[test]
    fn nested_spans_combine_fields() {
        let logger = get_logger("test.span.nested");
        {
            let _outer = logger.span("request", &[("request_id", "outer1")]);
            {
                let _inner = logger.span("db_query", &[("query", "SELECT 1")]);
                logger.info("querying", &[]);
            }
        }
        assert!(logs_contain("querying"));
        assert!(logs_contain("request_id=\"outer1\""));
        assert!(logs_contain("query=\"SELECT 1\""));
    }
}
