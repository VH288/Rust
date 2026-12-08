# Unit 08 — Tests and documentation

**Prerequisite:** [Unit 07 — Modules and crates](../unit-07-modules-crates/theory.md) for library crates and public imports.

A **unit test** lives alongside the code it tests. In this library, `#[cfg(test)]` includes the `tests` module only in test builds, and `#[test]` marks a function for the test runner. Because the module is part of the library crate, it can also test private code when needed.

An **integration test** under `tests/` compiles as a separate crate. It imports the library by name, just like a downstream caller, so it can check what the public API exposes but cannot reach private helpers.

A **doc test** is a Rust example in a documentation comment (`///`). Rustdoc compiles and runs ordinary Rust code blocks in library docs during `cargo test`. An assertion makes the example check its result instead of just showing a call.

Document what callers can rely on: `count_matches` counts matching lines, not occurrences; matching is case-sensitive; and an empty pattern is an error. The order of iterator methods is an implementation detail, not a promise to callers.

**Common mistake:** Checking only `is_err()` when the specific error is part of the contract. Use `assert_eq!(result, Err(EmptyPattern))` to verify exactly what the public call returns.

## Walk through the example

From the curriculum root:

```sh
cargo run -p rust-unit-08 --bin count_matches
cargo test -p rust-unit-08
```

1. The [binary](src/bin/count_matches.rs) calls the [library](src/lib.rs) with three lines. The first and third contain `Rust`, so the binary prints `2`.
2. The library's unit test passes empty text with a nonempty pattern and checks `Ok(0)`. An empty input is a valid search, distinct from an empty pattern.
3. The [integration test](tests/rejects_empty_pattern.rs) imports `count_matches` and `EmptyPattern` through the public API and checks that an empty pattern returns `Err(EmptyPattern)`, even with empty text.
4. The library docs show a successful search and assert `Ok(2)` on a different sample. Look for the separate `Doc-tests rust_unit_08` group in the test output.

## Practice

1. [Repeated matches on one line](questions/01-repeat-on-one-line.md)
2. [Document case-sensitive usage](questions/02-doc-usage.md)

## References

- [The Rust Book: Test Organization](https://doc.rust-lang.org/book/ch11-03-test-organization.html)
- [The rustdoc book: Documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)
