# Propose removing an allocation

Start with [trim_benchmark](../src/bin/trim_benchmark.rs). Identify a copy in the allocating path that the byte count does not need. From the workspace root, run `cargo run --quiet --release -p rust-unit-16 --bin trim_benchmark` several times before and after removing that copy in your local version. Keep the inputs, the 10,000 passes, and the borrowed comparison unchanged.

**Finish:** The equality assertion still passes and the program still prints `bytes per pass: 18`. Record the before and after release timings and explain whether the difference is consistent across your runs.
