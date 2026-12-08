# Unit 07 — Modules and crates

**Prerequisite:** [Unit 06 — Errors and file I/O](../../section-01-fundamentals/unit-06-errors-file-io/theory.md) for command-line arguments, file reads, and error handling.

A **package** is what a `Cargo.toml` describes. It can contain one library crate and multiple binary crates. A **crate** is a unit the compiler builds: a library offers code for other crates to call, and a binary has a `main` and produces an executable. A **module** is a namespace inside a crate, not a separate compilation unit. In this package, `src/lib.rs` is the library crate root, and `src/bin/search_cli.rs` is the root of a separate binary crate.

`mod matching;` in the library root loads `src/matching.rs` as a private module. `pub` on the function makes it eligible for export, and `pub use matching::matching_lines;` gives callers a public path at the crate root without opening the whole module. The binary imports `rust_unit_07::matching_lines`: the Rust library name uses underscores in place of the package name's hyphens.

For libraries from other packages, declare the package and its version requirement under `[dependencies]` in `Cargo.toml`. Cargo resolves and builds those dependencies; a Rust `use` statement brings a name into scope but does not add a dependency. The binary can use its own package's library without an entry in `[dependencies]`, and this unit uses no external packages.

**Common mistake:** Importing `rust_unit_07::matching::matching_lines` from the binary fails even though `matching_lines` is `pub`: the binary is a separate crate and cannot name the private module. Import `rust_unit_07::matching_lines` through the re-export instead.

## Walk through the example

Run [search_cli](src/bin/search_cli.rs) against the [sample file](fixtures/search.txt) from the curriculum root:

```sh
cargo run --quiet -p rust-unit-07 --bin search_cli -- Rust section-02-maintainable-rust/unit-07-modules-crates/fixtures/search.txt
cargo run --quiet -p rust-unit-07 --bin search_cli -- Rust section-02-maintainable-rust/unit-07-modules-crates/fixtures/missing.txt
```

1. The binary checks the arguments and reads the file, just as `file_search` did in Unit 06. A missing file yields a diagnostic naming the path on stderr and a nonzero exit status. The library does not read files or decide which arguments are valid.
2. The binary passes the text and needle to [the library function](src/matching.rs) through [the public re-export](src/lib.rs). The function builds an iterator that visits lines in input order and keeps those containing the needle. It yields borrowed slices of the original text instead of copying lines into a collection. The `move` closure keeps its own copy of the needle reference, not a copy of the needle string.
3. The binary consumes the iterator and prints `Rust is fun`. It skips `rust is lowercase` because matching is case-sensitive. A valid search with no matches succeeds without printing anything.

Read `impl Iterator<Item = &'a str> + 'a` as “an iterator of borrowed lines, with the concrete iterator type hidden from callers.” The shared `'a` marks how long both inputs must be available while the iterator is in use. Unit 09 covers opaque return types; Unit 10 covers lifetimes.

## Practice

1. [Case-insensitive library search](questions/01-case-insensitive-library.md)
2. [Visibility boundary](questions/02-visibility-boundary.md)

## References

- [The Rust Book: Managing Growing Projects with Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [The Cargo Book: Specifying Dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)
