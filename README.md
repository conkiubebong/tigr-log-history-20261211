# tigr-log

## Tigr source module

The package installs the standalone `pylog` module. It provides logger names, inherited levels, formatting and severity methods. The native implementation writes log lines to stdout.

```sh
daomai install tigr-log@v0.1.1
```

```python
from pylog import WARNING, basic_config, get_logger

basic_config(WARNING)
get_logger("app.device").warning("device disconnected")
```

Build or run the example from a project that has installed the package. Bootstrap installations store dependencies under `modules/`. The release comes as one STORED ZIP containing the Tigr source, module metadata, and MIT license.

## Original Rust prototype

Structured, span-based logging for the [Tigr](https://github.com/conkiubebong/Tigr) language.

## Why this exists

Tigr's main stdlib already has a minimal `logging` module (debug/info/warn/error to stderr,
flat strings only). Every real project surveyed to prioritize this stdlib work uses structured
logging with fields and spans (e.g. "this log line belongs to request #123, device X") for
production diagnostics — more than the existing flat-string module supports. This gets its own
repo so the (eventually larger) structured-logging machinery — fields, levels, subscribers/
handlers, span context — can be built and reviewed independently before folding it into, or
replacing, the main stdlib's `logging` module.

## Design principle

Tigr aims for "~99% Python feel, Rust performance." This library's **public API is modeled on
Python's `logging` module** (`getLogger`, `Logger.info`/`.warning`/`.error` with keyword
fields, `Handler`, `Formatter`) rather than any Rust crate's API, so Tigr code using it reads
like the Python a Tigr programmer already knows. The *implementation* underneath is free to
use fast, correct Rust logging primitives.

## Implementation note

This isn't meant to become a second, parallel logging system living alongside the main
stdlib's existing (simpler) `logging` module forever — the intent is to build the structured/
span machinery here, then fold it into (or have it replace) that module once it's solid, so
Tigr ends up with one logging module, not two. Reuse the main stdlib's existing
`Machine.stderr` incremental-output mechanism rather than adding a second output path.

## Status

**0.1.0 — initial implementation of the standalone prototype.** This crate is a real, working
Rust implementation of the structured-fields-and-spans mechanism described above, built on top
of [`tracing`](https://docs.rs/tracing) and [`tracing-subscriber`](https://docs.rs/tracing-subscriber).

**This is explicitly NOT yet integrated into the main Tigr compiler/toolchain.** The main
stdlib still has, and continues to use, its own separate, simpler `logging` module (flat
strings, no fields, no spans). Nothing here changes that today. This crate exists so the
structured/span mechanism can be built, tested and reviewed on its own, before a later task
folds it into (or replaces) the main stdlib's `logging` module per the "Implementation note"
above.

## Scope (first cut)

- [x] `get_logger(name)` returning a logger handle
- [x] `.debug()` / `.info()` / `.warning()` / `.error()` (and `.critical()`) with structured
      key-value fields
- [x] At least one handler (stderr) and one formatter (plain text, including the fields), via
      `init()`
- [x] A "span" concept that attaches fields to every log line emitted inside it, until it's
      exited — built directly on `tracing`'s own span mechanism, not reimplemented

## Usage

Add the dependency (from a local path checkout, or `git` dependency, until this is published
to a registry):

```toml
[dependencies]
tigr-log = "0.1"
```

```rust
fn main() {
    // Install a default stderr subscriber (plain text, with fields). Mirrors Python's
    // `logging.basicConfig()`. Respects `RUST_LOG` for level filtering (default: info).
    tigr_log::init();

    // Mirrors Python's `logging.getLogger(name)`.
    let logger = tigr_log::get_logger("myapp.requests");

    logger.info("server started", &[("port", "8080")]);

    {
        // Entering a span attaches its fields to every log emitted inside it. This is the
        // one piece with no direct Python `logging` equivalent.
        let _span = logger.span("request", &[("request_id", "abc123")]);

        // Carries request_id="abc123" automatically.
        logger.info("handling request", &[("method", "GET")]);
        logger.warning("slow downstream call", &[("latency_ms", "900")]);
    } // span exits here; request_id no longer attaches to later logs.

    logger.error("no active request", &[("code", "404")]);
}
```

Running the above with `init()` installed (`cargo run --example basic`, actual captured output)
produces plain-text lines on stderr like:

```text
2026-12-01T08:44:31.456403Z  INFO server started logger="myapp.requests" fields=port="8080"
2026-12-01T08:44:31.457039Z  INFO span{logger="myapp.requests" span_name=request fields=request_id="abc123"}: handling request logger="myapp.requests" fields=method="GET"
2026-12-01T08:44:31.457114Z  WARN span{logger="myapp.requests" span_name=request fields=request_id="abc123"}: slow downstream call logger="myapp.requests" fields=latency_ms="900"
2026-12-01T08:44:31.457191Z ERROR no active request logger="myapp.requests" fields=code="404"
```

Note how the `request_id` field (shown via the `span{...}` scope that `tracing-subscriber`
prints automatically before the message) appears on the two lines logged inside the span, and
is gone from the final `error` line logged after the span exited.

See `src/lib.rs` for full API docs (`cargo doc --open`), `examples/basic.rs` for this exact
runnable example, and `tests/spans.rs` for a runnable integration test that asserts this exact
leak-free behavior.

## Running the tests

```powershell
cargo test
```

Covers: each log level with fields, the `critical` marker field, span fields attaching to logs
emitted inside a span, span fields *not* leaking to logs emitted after the span exits, and
nested spans combining fields from multiple active scopes.

## Compatibility notes

- API reference: Python's `logging` module (`getLogger`, `Logger.debug`/`.info`/`.warning`/
  `.error`/`.critical`) for everything that has a direct Python equivalent, per `STANDARDS.md`.
- `Handler`/`Formatter`-equivalent: `init()` currently installs one fixed stderr + plain-text
  combination (the "at least one output path" required for this first cut). Pluggable
  handler/formatter objects mirroring Python's `Handler`/`Formatter` classes are not yet
  implemented.
- Spans/structured fields: new surface beyond Python's `logging`, per `STANDARDS.md`'s
  guidance that this is the one genuinely new piece. Implemented directly on `tracing`'s own
  span/field model rather than a reimplementation.
- Field values are currently `&str` only (no typed/numeric field values yet).

## License

MIT. See `LICENSE`.
