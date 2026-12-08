# Unit 06 — Errors and file I/O

**Prerequisites:** [Unit 02 — Types and control flow](../unit-02-types-control-flow/theory.md) for functions and `match`, and [Unit 05 — Collections and strings](../unit-05-collections-strings/theory.md) for `String`, `&str`, and UTF-8.

A `Result<T, E>` holds either `Ok(value)` on success or `Err(error)` on failure. When a function returns `Result`, `?` takes the value out of `Ok` or returns early with the error, converting its type if needed. The caller can handle the error; `?` does not print it or panic.

A missing file or an invalid argument is a recoverable error: the program can explain what went wrong and let the user correct it. A panic is for a program bug or a broken assumption that prevents normal execution, not an expected input error.

Command-line arguments arrive as separate values. With `cargo run`, `--` separates Cargo's options from the example's arguments. In the example, `args_os().skip(1)` skips the program name. The needle must be UTF-8 because it is used as text; the file argument stays in the operating system's native representation. `fs::read_to_string` reads the whole file into a UTF-8 `String`; it fails if the file cannot be read or is not valid UTF-8.

**Common mistake:** Calling `unwrap()` on the file read panics if the user mistypes the path. Instead, attach the path to the error with `map_err`, propagate it with `?`, and let `main` print the diagnostic to stderr and return a failure status.

## Walk through the example

Run [file_search](src/bin/file_search.rs) against the [sample file](fixtures/search.txt) from the curriculum root:

```sh
cargo run --quiet -p rust-unit-06 --bin file_search -- Rust section-01-fundamentals/unit-06-errors-file-io/fixtures/search.txt
cargo run --quiet -p rust-unit-06 --bin file_search -- missing section-01-fundamentals/unit-06-errors-file-io/fixtures/search.txt
cargo run --quiet -p rust-unit-06 --bin file_search -- Rust section-01-fundamentals/unit-06-errors-file-io/fixtures/missing.txt
```

1. `run` checks for exactly two arguments and rejects an empty needle before reading the file.
2. The loop checks each line with `contains`, printing matches in file order. `Rust` matches `Rust is fun` but not `rust is lowercase`. A search for `missing` succeeds with no output because the file was read successfully.
3. For the nonexistent file, `?` returns the error before the loop runs. `main` prints the path and the reason to stderr, then returns a nonzero status.

## Practice

1. [Number matches](questions/01-number-matches.md)
2. [No-match status](questions/02-no-match-status.md)

## References

- [The Rust Book: Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [Standard library: `fs::read_to_string`](https://doc.rust-lang.org/std/fs/fn.read_to_string.html)
