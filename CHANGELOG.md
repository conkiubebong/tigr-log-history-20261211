# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project
adheres to [Semantic Versioning](https://semver.org/) (`0.x` releases may still contain
breaking changes, which are called out explicitly below, per `STANDARDS.md`).

## [0.1.0] - 2026-12-01

Initial implementation. This is a standalone prototype, **not yet integrated** into the main
Tigr compiler/stdlib, which still ships its own separate, simpler `logging` module. The goal of
this release is to prove out the structured-fields-and-spans mechanism on top of the `tracing`
crate as a small, reviewable piece, ahead of binding it into Tigr's own `logging` module.

### Added

- `get_logger(name)` — returns a cheap, `Copy` `Logger` handle. Stands in for Python's
  `logging.getLogger(name)`.
- `Logger::debug` / `Logger::info` / `Logger::warning` / `Logger::error` — emit a log line at
  the corresponding level with an explicit slice of `(&str, &str)` structured fields. Mirror
  Python's `logging.Logger.debug`/`.info`/`.warning`/`.error` method names (`warning`, not
  `warn`).
- `Logger::critical` — emits at `tracing`'s `ERROR` level (the highest `tracing` has) with an
  additional `critical=true` marker field, mirroring Python's `logging.Logger.critical`.
- `Logger::span(name, fields)` — enters a `tracing` span, returning a `SpanGuard`. Fields
  passed here attach to every log line emitted (through any `Logger`) until the guard is
  dropped. This is the one part of the API with no direct Python `logging` equivalent, per
  `STANDARDS.md`'s guidance to design new surface for parts Python's standard module doesn't
  cover.
- `init()` — installs a default global `tracing-subscriber` that formats to stderr as plain
  text, including structured fields and active span context. Honors `RUST_LOG` for level
  filtering (default `info`). Stands in for Python's `logging.basicConfig()`.
- Unit tests (in `src/lib.rs`, using `tracing-test`) and integration tests (in `tests/spans.rs`,
  using a hand-rolled capturing `tracing_subscriber::fmt` writer) covering: each log level with
  fields, the `critical` marker, span fields attaching to logs emitted inside the span, span
  fields *not* leaking to logs emitted after the span exits, and nested spans combining fields.

### Notes

- Built on `tracing` 0.1 + `tracing-subscriber` 0.3 rather than reimplementing span/field
  machinery from scratch, per the project directive for this crate.
- Not yet integrated into the main Tigr toolchain; the main stdlib's `logging` module is
  unaffected by this crate for now.
