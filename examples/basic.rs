//! Run with: `cargo run --example basic`
//!
//! Demonstrates the usage shown in the README: installing the default stderr subscriber,
//! logging with structured fields, and entering/exiting a span.

fn main() {
    tigr_log::init();

    let logger = tigr_log::get_logger("myapp.requests");

    logger.info("server started", &[("port", "8080")]);

    {
        let _span = logger.span("request", &[("request_id", "abc123")]);
        logger.info("handling request", &[("method", "GET")]);
        logger.warning("slow downstream call", &[("latency_ms", "900")]);
    }

    logger.error("no active request", &[("code", "404")]);
}
