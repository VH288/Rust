# Unit 15 — Configuration and observability

**Prerequisites:** Unit 04 (structs and `Option`), Unit 06 (`Result`, arguments, and file I/O), and Unit 09 (first use of `serde_json`).

## Decode a versioned config

Serde maps between Rust types and data formats. `#[derive(Deserialize)]` tells Serde how to build a `FileConfig` from named fields; `serde_json::from_str` supplies the JSON reader. The reverse operation, writing Rust values in a data format, is serialization. `#[serde(deny_unknown_fields)]` makes a typo such as `prot` an error instead of silently ignoring it.

The required `version` field describes the file format, not the Cargo package version. This reader knows only version `1`. Rejecting an unsupported version prevents the program from interpreting a newer file using older rules.

A file can omit `port`, but a present `port` must be a JSON integer from 1 through 65535. An ordinary `Option` deserializer treats both an omitted field and `null` as `None`. Here `#[serde(default)]` gives only an omitted field `None`; the custom deserializer reads a present value as `NonZeroU16`, which excludes zero and numbers outside the `u16` range. The CLI uses the same Rust type when parsing `--port`.

## Walk through startup

Run [app_config](src/bin/app_config.rs) from the workspace root:

```sh
unit=section-03-production-rust/unit-15-config-observability
cargo run --quiet -p rust-unit-15 --bin app_config -- --config "$unit/fixtures/config.json"
cargo run --quiet -p rust-unit-15 --bin app_config -- --port 0
```

1. Parse `--config <path>` and `--port <value>` in either order. Each can appear at most once. The second command stops here with `invalid port` on stderr, a nonzero exit status, and no stdout.
2. When given a path, read the file, decode its JSON, and validate its version before choosing a port. Read and decode errors include the path and the underlying error; the [version 2 fixture](fixtures/unsupported.json) gets an unsupported-version diagnostic.
3. Choose a valid CLI port first, then a port from the file, then `8080`. The first command prints `port=8000` from the [version 1 fixture](fixtures/config.json). A valid file without a port leaves that choice to the CLI or the default.

**Common mistake:** Only load the file if `--port` is absent. Precedence decides which valid value wins; it does not make bad input valid. Validate any requested file before choosing a port.

## Observe the decision

`tracing::info!` emits a structured event with `port` and `source` fields. The `tracing-subscriber` formatter sends the log to stderr with `.with_writer(io::stderr)`. In the first run, look for `source=file`; the other possible values are `cli` and `default`. Keeping logs separate leaves stdout usable as a single result line even when both streams appear in the same terminal. No selection event is emitted when startup fails.

## Practice

1. [Predict precedence cases](questions/01-precedence-cases.md)
2. [Validate a required name](questions/02-validation-field.md)

**References:** Serde — [Field attributes](https://serde.rs/field-attrs.html); tracing — [`tracing_subscriber::fmt`](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/fmt/index.html).
