# Report worker errors in input order

Start with [parallel_words](../src/bin/parallel_words.rs). Change how the main thread handles worker results so it reports every read error in the order the file paths were passed, regardless of which worker sends first.

From the workspace root, use two paths that do not exist:

```sh
unit=section-03-production-rust/unit-13-threads-synchronization
cargo run -p rust-unit-13 --bin parallel_words -- "$unit/fixtures/missing-z.txt" "$unit/fixtures/missing-a.txt"
```

Check that stderr names `missing-z.txt` before `missing-a.txt`, the exit status is nonzero, and stdout contains no totals. Repeat with the paths reversed and check that the error order reverses too.
