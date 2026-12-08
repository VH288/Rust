# Rust curriculum

[Bahasa Indonesia](README.id.md)

## Install Rust

Follow the [official installation instructions](https://www.rust-lang.org/tools/install) to install the stable toolchain with `rustup`. If the installer asks for platform build tools, follow its instructions, then open a new terminal. With an existing `rustup` installation, run `rustup update stable`. Check that Rust and Cargo are available:

```sh
rustc --version
cargo --version
```

Use Rust 1.85 or newer for the 2024 edition. If `cargo fmt` or `cargo clippy` is missing, run `rustup component add rustfmt clippy`.

From this directory, run the first example:

```sh
cargo run -p rust-unit-01 --bin hello_cargo
```

Run the tests introduced in Unit 08:

```sh
cargo test -p rust-unit-08
```

## Study order

Follow the sections and units in numeric order. In each unit, read the theory, run the examples from this directory, then try the practice prompts.

1. **Write small programs** (Units 01–06)
   - [Unit 01 — Setup and Cargo](section-01-fundamentals/unit-01-setup-cargo/theory.md)
   - [Unit 02 — Types and control flow](section-01-fundamentals/unit-02-types-control-flow/theory.md)
   - [Unit 03 — Ownership and borrowing](section-01-fundamentals/unit-03-ownership-borrowing/theory.md)
   - [Unit 04 — Structs, enums, and methods](section-01-fundamentals/unit-04-structs-enums-methods/theory.md)
   - [Unit 05 — Collections and strings](section-01-fundamentals/unit-05-collections-strings/theory.md)
   - [Unit 06 — Errors and file I/O](section-01-fundamentals/unit-06-errors-file-io/theory.md)
2. **Build maintainable Rust** (Units 07–12)
   - [Unit 07 — Modules and crates](section-02-maintainable-rust/unit-07-modules-crates/theory.md)
   - [Unit 08 — Tests and documentation](section-02-maintainable-rust/unit-08-tests-documentation/theory.md)
   - [Unit 09 — Generics and traits](section-02-maintainable-rust/unit-09-generics-traits/theory.md)
   - [Unit 10 — Lifetimes](section-02-maintainable-rust/unit-10-lifetimes/theory.md)
   - [Unit 11 — Closures and iterators](section-02-maintainable-rust/unit-11-closures-iterators/theory.md)
   - [Unit 12 — Smart pointers](section-02-maintainable-rust/unit-12-smart-pointers/theory.md)
3. **Write production Rust** (Units 13–16)
   - [Unit 13 — Threads and synchronization](section-03-production-rust/unit-13-threads-synchronization/theory.md)
   - [Unit 14 — Async Rust](section-03-production-rust/unit-14-async-rust/theory.md)
   - [Unit 15 — Configuration and observability](section-03-production-rust/unit-15-config-observability/theory.md)
   - [Unit 16 — Performance and API design](section-03-production-rust/unit-16-performance-api-design/theory.md)
4. **Develop expertise** (Units 17–20)
   - [Unit 17 — Macros](section-04-specialization/unit-17-macros/theory.md)
   - [Unit 18 — Unsafe Rust and FFI](section-04-specialization/unit-18-unsafe-ffi/theory.md)
   - [Unit 19 — Specialization project](section-04-specialization/unit-19-specialization/theory.md)
   - [Unit 20 — Maintenance and contribution](section-04-specialization/unit-20-maintenance-contribution/theory.md)
