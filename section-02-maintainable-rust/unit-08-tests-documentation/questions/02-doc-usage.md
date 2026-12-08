# Document case-sensitive usage

In the `# Examples` section of [`count_matches`](../src/lib.rs), add a runnable Rust doc example that searches `"Rust\nrust"` for `"Rust"`. The assertion should show that only the uppercase spelling matches.

You're done when `cargo test -p rust-unit-08 --doc` runs the new example and its assertion passes with `Ok(1)`.
