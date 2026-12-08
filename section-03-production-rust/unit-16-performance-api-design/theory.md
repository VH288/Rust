# Unit 16 — Performance and API design

**Prerequisites:** Unit 03 (ownership and borrowing), Unit 05 (strings and byte lengths), Unit 07 (public APIs), and Unit 11 (iterators).

## Compare allocation with borrowing

`str::trim` returns a `&str` that points into the original input. Calling `.to_owned()` on it creates a `String`, allocating a heap buffer and copying the bytes if the slice is nonempty. If all you need is `.len()`, the borrowed slice gives you the same UTF-8 byte count without that allocation. Owning the bytes makes sense when the result needs to outlive the input.

Run [trim_benchmark](src/bin/trim_benchmark.rs) from the workspace root:

```sh
cargo run --quiet --release -p rust-unit-16 --bin trim_benchmark
```

1. Both implementations trim the same four inputs. The lengths are `4 + 5 + 0 + 9 = 18` bytes. The whitespace-only input becomes empty in both paths; an empty `String` needs no heap buffer.
2. `measure` times 10,000 passes per implementation with `Instant`. Both paths pass the inputs, trimmed slices, and per-pass totals through `black_box` so the optimizer is less likely to skip the work. This is a best-effort barrier, not a guarantee about the generated code.
3. The program asserts that the last pass of each loop returned the same total before printing `bytes per pass: 18` and the two elapsed durations. The exercise does not require either path to be faster.

## Measure under consistent conditions

Profiling answers *where* a real program spends CPU time or makes allocations. Benchmarking asks *how much* a defined workload costs and lets you compare versions. Use a profile of a representative run to decide what is worth measuring.

**Common mistake:** Compare a default `cargo run` before the change with `cargo run --release` after it. Cargo's default development profile disables optimization; its release profile enables it. Use the same release profile, toolchain, machine, and inputs on both sides. Repeat the runs and record how much the results vary. This example always measures the allocating path first and uses a tiny fixed input. Treat it as a stopwatch demonstration, not as a rigorous benchmark or evidence about other workloads.

## Keep the public contract

An API invariant is a condition callers can rely on each time they use the API. A function returning trimmed lines might promise one result per input in the original order, including an empty result for a whitespace-only line. Tests can preserve that promise while you change the implementation. The public return type is also part of the contract: callers can rely on operations it provides and on whether results own their data or borrow it.

Semantic Versioning (SemVer) communicates compatibility. For a stable `1.x` crate, a patch release can fix a bug without breaking callers, a minor release can add compatible features, and a breaking change requires a new major version. Cargo treats pre-1.0 versions differently: for example, `0.2.0` is outside the default compatibility range for a dependency declared as `"0.1.0"`.

## Practice

1. [Propose removing an allocation](questions/01-allocation-proposal.md)
2. [Plan a public API change](questions/02-api-evolution.md)

**References:** Cargo — [Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html) and [SemVer Compatibility](https://doc.rust-lang.org/cargo/reference/semver.html).
