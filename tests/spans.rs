//! Integration tests exercising `tigr-log` the way an external crate would: through its
//! public API only, in a separate test binary from the unit tests in `src/lib.rs`.
//!
//! These tests install their own capturing `tracing` subscriber directly (rather than relying
//! on the `tracing-test` crate, which some toolchains don't reliably capture output for across
//! a separate integration-test binary) so the assertions below are against the exact text a
//! real stderr subscriber would have printed.

use std::io::Write;
use std::sync::{Arc, Mutex};
use tigr_log::get_logger;
use tracing_subscriber::fmt::MakeWriter;

/// A `tracing_subscriber` writer that appends everything it receives to a shared, in-memory
/// buffer instead of stderr, so tests can assert on exactly what would have been printed.
#[derive(Clone, Default)]
struct CaptureWriter(Arc<Mutex<Vec<u8>>>);

impl Write for CaptureWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for CaptureWriter {
    type Writer = CaptureWriter;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

/// Run `f` with a dedicated `tracing` subscriber installed as the default for the current
/// thread only (via [`tracing::subscriber::with_default`]), capturing everything it formats,
/// and return that captured text.
fn capture_output<F: FnOnce()>(f: F) -> String {
    let writer = CaptureWriter::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(writer.clone())
        .with_ansi(false)
        .with_target(false)
        .with_max_level(tracing::Level::TRACE)
        .finish();

    tracing::subscriber::with_default(subscriber, f);

    let bytes = writer.0.lock().unwrap().clone();
    String::from_utf8(bytes).expect("captured log output must be valid UTF-8")
}

#[test]
fn logger_levels_all_emit_their_message() {
    let output = capture_output(|| {
        let logger = get_logger("integration.levels");
        logger.debug("debug message", &[("a", "1")]);
        logger.info("info message", &[("a", "1")]);
        logger.warning("warning message", &[("a", "1")]);
        logger.error("error message", &[("a", "1")]);
    });

    assert!(output.contains("debug message"), "missing debug line:\n{output}");
    assert!(output.contains("info message"), "missing info line:\n{output}");
    assert!(output.contains("warning message"), "missing warning line:\n{output}");
    assert!(output.contains("error message"), "missing error line:\n{output}");
}

#[test]
fn span_scopes_fields_to_its_lifetime() {
    let output = capture_output(|| {
        let logger = get_logger("integration.span_scope");

        logger.info("before span", &[]);
        {
            let _span = logger.span("work_item", &[("item_id", "item-42")]);
            logger.info("processing stage one", &[("stage", "validate")]);
            logger.info("processing stage two", &[("stage", "commit")]);
        }
        logger.info("after span", &[]);
    });

    assert!(output.contains("item_id=\"item-42\""), "missing span field:\n{output}");
    assert!(output.contains("stage=\"validate\""), "missing stage field:\n{output}");
    assert!(output.contains("stage=\"commit\""), "missing stage field:\n{output}");

    let before_line = output
        .lines()
        .find(|line| line.contains("before span"))
        .expect("missing 'before span' line");
    let after_line = output
        .lines()
        .find(|line| line.contains("after span"))
        .expect("missing 'after span' line");

    assert!(
        !before_line.contains("item-42"),
        "span field leaked before the span was entered: {before_line}"
    );
    assert!(
        !after_line.contains("item-42"),
        "span field leaked after the span exited: {after_line}"
    );
}
