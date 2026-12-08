# Audit the C boundary

Start with [checked_c_abs](../src/bin/checked_c_abs.rs). Keep the minimum-value guard in place. Predict the results for `0` and `c_int::MAX`, then add calls for both values in `main`. From the workspace root, run `cargo run -p rust-unit-18 --bin checked_c_abs` to compare the results with your predictions.

**Finish:** Both new calls return their input inside `Some`, and the minimum still returns `None`. Explain why calling C first and inspecting its result afterward would not protect the caller. Do not send the minimum directly to C to test that idea.
