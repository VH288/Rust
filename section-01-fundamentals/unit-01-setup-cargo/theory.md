# Unit 01 — Setup and Cargo

## Prerequisites

No programming experience needed. You'll use a text editor and a terminal. Follow the [setup instructions](../../README.md#install-rust) and check that `rustc --version` and `cargo --version` work. Run the unit commands from the curriculum root, the directory containing `README.md` and the workspace `Cargo.toml`.

## What Cargo does

`rustc` is the Rust compiler. Cargo manages packages and calls the compiler for you. To create a standalone executable package, run `cargo new first-rust` **outside this curriculum**. Cargo creates a `Cargo.toml` manifest with the package name and Rust edition, and a `src/main.rs` with the default executable's entry point. Run `cargo run` inside that standalone package to build and run it.

This curriculum's root `Cargo.toml` defines a workspace: it lists member packages and isn't itself a package. This unit's own [`Cargo.toml`](Cargo.toml) defines `rust-unit-01`. It has two executables under `src/bin/`, with names taken from the filenames. From the workspace root, `-p` selects the package and `--bin` selects the executable. The workspace shares `Cargo.lock`, which records resolved dependency versions, and `target/`, which holds build output rather than source files.

## Run the examples

```sh
cargo run -p rust-unit-01 --bin hello_cargo
cargo run -p rust-unit-01 --bin temperature
```

- [`hello_cargo.rs`](src/bin/hello_cargo.rs): Rust starts in `main`. `println!` prints the greeting and adds a newline. Expect `Hello, Rust!`.
- [`temperature.rs`](src/bin/temperature.rs): `let` names the input and result. The program multiplies 25 by 9/5 and adds 32, using decimal literals so the calculation can represent fractional temperatures. `println!` substitutes the two named values inside the braces. Expect `25 °C = 77 °F`.

Use these commands when editing the examples:

| Command | What it does |
|---|---|
| `cargo check -p rust-unit-01` | Checks whether the code compiles without producing runnable executables. |
| `cargo fmt -p rust-unit-01` | Rewrites the source using standard Rust formatting. |
| `cargo clippy -p rust-unit-01` | Checks the code and suggests ways to avoid common mistakes or simplify it. |

## Read a compiler diagnostic

A common first mistake is omitting the `!` in `println!`. With `println` instead, `cargo check` reports `error[E0423]: expected function, found macro 'println'` (the compiler displays the name in backticks). Read the first error and the file, line, and column below it. Here the compiler found a macro where the call syntax asked for a function. Restore `!` at the marked call, then run `cargo check -p rust-unit-01` again.

## Practice

1. [Change the greeting](questions/01-hello-message.md)
2. [Check the freezing point](questions/02-freezing-point.md)

## Official references

- [The Rust Book: Installation](https://doc.rust-lang.org/book/ch01-01-installation.html)
- [The Cargo Book: Getting Started](https://doc.rust-lang.org/cargo/getting-started/first-steps.html)
