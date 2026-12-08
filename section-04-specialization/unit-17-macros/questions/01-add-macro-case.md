# Add a case to the macro

Start with [table_assertions](../src/bin/table_assertions.rs). Add a third pair with `"\tCargo\n"` as the input. Use `"wrong"` as the expected value for the first run, then correct the expected value and run again. From the workspace root, use `cargo run -p rust-unit-17 --bin table_assertions` for both runs.

**Finish:** The incorrect expectation exits nonzero, shows the original input with its tab and newline escaped, and does not print `all cases passed`. The corrected run prints `all cases passed`.
