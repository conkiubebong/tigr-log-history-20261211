# Module map

Public API and dependency map for **tigr-log**, checked against `pylog.tg`.

- Distribution/import identifiers: `pylog`

## Source ownership

- `pylog.tg`

## Public API

- `pylog.tg` — `basic_config(level: int)`
- `pylog.tg` — `critical(self, msg: str)`
- `pylog.tg` — `debug(self, msg: str)`
- `pylog.tg` — `error(self, msg: str)`
- `pylog.tg` — `format(self, level: int, name: str, msg: str)`
- `pylog.tg` — `get_effective_level(self)`
- `pylog.tg` — `get_logger(name: str)`
- `pylog.tg` — `info(self, msg: str)`
- `pylog.tg` — `is_enabled_for(self, level: int)`
- `pylog.tg` — `level_name(level: int)`
- `pylog.tg` — `set_level(self, level: int)`
- `pylog.tg` — `warning(self, msg: str)`
- `pylog.tg` — `Logger`, `Formatter`, `NOTSET`, `DEBUG`, `INFO`, `WARNING`, `ERROR`, `CRITICAL`

`basic_config`, `get_logger` and `Logger.set_level` share the private `_Registry`. Each emit method checks the registry-derived threshold, then calls `Formatter.format` and prints the result.

## Dependencies

- `pylog.tg` → `time`
