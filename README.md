# tigr-log

Create and format application logging records.

## Install

Run from the consumer project's directory.

```sh
daomai install tigr-log
```

You can also pass the ZIP URL from the [latest release](https://github.com/conkiubebong/tigr-log/releases/latest) to `daomai install`.

## Import

Save as `app.tg` and run `daomai run app.tg` after installation.

```tigr
from pylog import INFO, basic_config, get_logger

basic_config(INFO)
logger = get_logger("app.worker")
logger.debug("hidden")
logger.info("ready")
```

The program prints `INFO app.worker: ready` to standard output. The `tigr-log` distribution exposes `pylog.tg` as `pylog` and uses the compiler's built-in `time` module for optional timestamps.

## Test

Run the release-profile test from this checkout.

```sh
daomai build tests/probe.tg --path . --release -o module-test
./module-test
```

On Windows use `module-test.exe` for the output and executable. Verified native hosts: windows-x64, linux-x64.

## Metadata and license

[update.json](update.json) records the release ZIP, SHA-256, public imports and dependencies.

[LICENSE](LICENSE)

## API reference

Import public names with `from pylog import <name>`.

| API | Behavior |
| --- | --- |
| `NOTSET`, `DEBUG`, `INFO`, `WARNING`, `ERROR`, `CRITICAL` | Level constants `0`, `10`, `20`, `30`, `40` and `50`. `NOTSET` inherits the nearest configured ancestor severity. |
| `level_name(level)` | Return the highest named severity at or below the supplied level, defaulting to `NOTSET`. |
| `basic_config(level)` | Set the root threshold. The initial root threshold is `WARNING`. |
| `get_logger(name)`, `Logger(name)` | Create a handle with the given name. Handles for the same name share configuration. An empty name denotes the root. |
| `Logger.set_level(level)` | Set a named threshold or use `NOTSET` to inherit. |
| `Logger.get_effective_level()` | Read the threshold inherited through dotted parents or from the root. |
| `Logger.is_enabled_for(level)` | Test whether the supplied severity meets the effective threshold. |
| `Logger.debug(msg)`, `Logger.info(msg)`, `Logger.warning(msg)`, `Logger.error(msg)`, `Logger.critical(msg)` | Log at the respective severity. Enabled records print to standard output as `LEVEL name: message`. |
| `Formatter(include_timestamp).format(level, name, msg)` | Format a record without emitting it. An empty name displays as `root`. A timestamp-enabled formatter prefixes the runtime clock value. |


## Module map

See [MODULE_MAP.md](MODULE_MAP.md) for source ownership, public API signatures and import/dependency edges.

