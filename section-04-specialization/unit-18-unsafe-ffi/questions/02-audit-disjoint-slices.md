# Audit disjoint slices

Start with [split_mut](../src/bin/split_mut.rs) and an unmodified `[1, 2, 3, 4]`. Predict the two slices, or `None`, for split indices `0`, `4` (the length), and `5`. In `main`, call the wrapper and print the returned `Option` for each index without unwrapping it. From the workspace root, run `cargo run -p rust-unit-18 --bin split_mut`.

**Finish:** At each valid boundary, one half is empty and the other contains the whole array in order; the empty half changes sides. The index beyond the length returns `None`. Use the two half-open index ranges to explain why no element is writable through both returned slices, including at the boundaries.
