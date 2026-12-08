# Add subtraction to the expression tree

Start with [boxed_expression.rs](../src/bin/boxed_expression.rs). Add a binary subtraction variant with two boxed children, and extend `evaluate` to subtract the right child's value from the left child's value. Change the expression in `main` to `(2 + 3) - (4 * 2)`.

**Check:** From the workspace root, run `cargo run -p rust-unit-12 --bin boxed_expression`. It should print `-3`.
