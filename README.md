# tigr-log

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

Planning / early implementation. Not yet integrated into the main Tigr toolchain.

## Scope (first cut)

- `get_logger(name)` returning a logger object
- `.debug()`/`.info()`/`.warning()`/`.error()` with structured keyword fields
- At least one handler (stderr) and one formatter (plain text, including the fields)
- A notion of a "span"/context that attaches fields to every log line emitted inside it

## License

Not yet decided — private/internal while under development.
