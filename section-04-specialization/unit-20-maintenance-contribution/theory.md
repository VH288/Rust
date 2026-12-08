# Unit 20 — Maintenance and contribution

**Prerequisites:** Unit 07 (library and binary crates), Unit 08 (integration tests), and Unit 16 (API invariants and compatibility).

## Follow a local issue from report to review

Work in your own copy of the curriculum. Run the commands from the workspace root. No hosting account or remote repository is needed.

### 1. Describe the issue and reproduce it

A caller asks for every remaining item in a four-item collection, starting at index `2`, by passing `usize::MAX` as the page limit. The expected half-open range is `2..4`: it includes indices `2` and `3` but excludes `4`. In the old implementation, adding the limit to the start with `+` overflowed in a debug build.

Open the [helper](src/lib.rs) and its [integration tests](tests/pagination_regression.rs). The starter code already contains the fix and the regression test. To recreate the old bug in your copy, replace `start.saturating_add(limit).min(len)` with `(start + limit).min(len)`, then run this focused test target without `--release`:

```sh
cargo test -p rust-unit-20 --test pagination_regression
```

The `oversized_limit_stops_at_collection_end` test should fail with an overflow panic, not a wrong-range assertion. The other tests check an offset past the end (`4..4`) and a zero limit (`2..2`); they should still pass. A regression test turns the issue's reproduction into a repeatable check of the public API.

### 2. Restore the minimal fix and verify it

Restore `start.saturating_add(limit).min(len)` and rerun the same test command. All three tests should pass. `offset.min(len)` keeps the start within the collection. Saturating addition stops at `usize::MAX` instead of overflowing, and the final `.min(len)` caps the end at the collection length. Together they keep `0 <= start <= end <= len`, so the range can be used to slice a collection of that length.

**Common mistake:** Clamping `(start + limit)` after adding looks safe, but `.min(len)` cannot prevent overflow that already happened in the addition. Saturate before clamping.

Run the [demo](src/bin/pagination_demo.rs) to see the same call through a binary consumer:

```sh
cargo run -p rust-unit-20 --bin pagination_demo
```

It prints `2..4`.

### 3. Review the change and note compatibility

Review the helper and the regression side by side. Does the test fail for the reason named in the issue? Does the fix preserve the range invariant without a special case for one input? Leave unrelated renames and refactors out of the patch so a reviewer can check those two points directly.

Record what callers will notice: the function signature is unchanged, and requests that did not overflow keep their previous ranges. Oversized requests now return the remaining range instead of panicking with overflow checks enabled or potentially producing a wrong range when checks are disabled.

## Practice

1. [Check an empty collection](questions/01-empty-collection.md)
2. [Write a contribution](questions/02-write-a-contribution.md)

## References

- [Rust standard library: `usize::saturating_add`](https://doc.rust-lang.org/std/primitive.usize.html#method.saturating_add)
- [The Rust Programming Language: test organization](https://doc.rust-lang.org/book/ch11-03-test-organization.html)
