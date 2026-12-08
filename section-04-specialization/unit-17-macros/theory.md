# Unit 17 — Macros

**Prerequisites:** Unit 05 (strings and slices), Unit 08 (assertions), and Unit 09 (traits).

## Expand code with `macro_rules!`

A function takes values when the program runs. A declarative macro matches Rust syntax against patterns and expands a matching template at compile time. The compiler then checks the generated code like any other Rust code. In this example, the macro expands at compile time, but the generated assertions run when the program does.

Run [table_assertions](src/bin/table_assertions.rs) from the workspace root:

```sh
cargo run -p rust-unit-17 --bin table_assertions
```

1. `$input:expr` and `$expected:expr` each match a Rust expression. The matcher `$(($input:expr, $expected:expr)),+` accepts one or more pairs separated by commas; `$(,)?` allows a trailing comma.
2. The template's `$( ... )+` emits a block for each pair, in order. Each block binds the input before calling `str::trim` and comparing the result with the expected value. The pairs check that `"  Rust  "` trims to `"Rust"` and `"   "` trims to `""`.
3. On a mismatch, `assert_eq!` reports the two compared values, and the custom message prints the original input with `{:?}` so tabs and newlines are visible as escapes. Only if both assertions pass does the program print `all cases passed`.

Macro hygiene keeps the local `input` binding introduced by the template separate from any `input` name used in an expression at the call site.

**Common mistake:** Substitute `$input` once to trim it and again in the failure message. On failure, a call such as `next_input()` would run twice, so the message could show a different value. Bind the expression once per case and use that binding for both purposes.

## Derives and procedural macros

`#[derive(Debug, PartialEq)]` uses built-in derives to generate trait implementations for a type: one for debug formatting and one for equality comparisons. Crates can also provide custom derives as procedural macros. Instead of matching a `macro_rules!` template, a procedural macro runs Rust code at compile time to read a stream of tokens and produce new tokens. Procedural macros can also be used as attributes or invoked with `!`.

## When a function is clearer

Prefer a function when you already have ordinary data to pass around. A function that takes a slice of pairs can loop over cases read at runtime, with no macro expansion to trace. Consider a macro when the call-site syntax or the code it generates matters, not just because the operation repeats.

## Practice

1. [Add a case to the macro](questions/01-add-macro-case.md)
2. [Compare the macro with a function](questions/02-macro-or-function.md)

**References:** The Rust Reference — [Macros by Example](https://doc.rust-lang.org/reference/macros-by-example.html) and [Procedural Macros](https://doc.rust-lang.org/reference/procedural-macros.html).
