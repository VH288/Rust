# Repeated matches on one line

In the test module in [`src/lib.rs`](../src/lib.rs), add a regression test for text `"Rust Rust\nCargo"` and needle `"Rust"`. Check that the result is `Ok(1)`: both occurrences belong to the same line. Leave the library implementation unchanged.

You're done when `cargo test -p rust-unit-08 --lib` passes and the assertion would fail if the function counted occurrences instead of lines.
