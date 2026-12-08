# Unit 02 — Types and control flow

## Prerequisites

Read Unit 01 and be able to run Cargo examples from the curriculum root. This unit uses terminal input, `let`, functions, and basic values.

## Values, types, and functions

Every value has a type. Rust can infer many types from context, but an annotation such as `let target: i32 = 42;` makes the intended signed integer explicit. Bindings are immutable unless declared with `mut`; prefer immutable bindings when a value does not change. Functions declare parameter and return types, and their final expression (without a semicolon) is the return value. Statements perform actions; expressions produce values.

`if` is an expression, so its branches can produce a value of the same type. Use `match` when a value has several meaningful cases, such as the `Result` returned by parsing text. The `Ok` case contains a parsed integer; `Err` means the text was not a valid integer.

## Loops and input

`loop` repeats until a `break`; `while` repeats while a condition is true; `for` visits each item in an iterator. `guessing_game` uses `for` over standard input lines, so each line is handled once and end-of-file ends the loop naturally. Its fixed teaching target is 42. Parsing distinguishes invalid text from a valid integer, and guarded `match` arms compare valid guesses with the target. Invalid input does not crash or prevent later lines from being read.

Run it from the curriculum root:

```sh
cargo run -p rust-unit-02 --bin guessing_game
```

Enter one guess per line. For example, `oops`, `20`, `80`, and `42` produce `invalid guess`, `too low`, `too high`, and `correct`. End input with Ctrl-D on Unix-like terminals or Ctrl-Z then Enter on Windows. Empty input (EOF immediately) produces no output and exits cleanly.

## Common mistake

Parsing user text with `.unwrap()` panics on malformed input. Match on the `Result` instead: handle `Ok(value)` and `Err(_)` explicitly, as this example does. Also note that an integer that is syntactically valid but outside the chosen `i32` range fails parsing and is reported as invalid.

## Practice

1. [Classify an integer](questions/01-classify-integer.md)
2. [Bounded guesses](questions/02-bounded-guesses.md)

## Official references

- [The Rust Book: Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html)
- [The Rust Book: Control Flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html)
