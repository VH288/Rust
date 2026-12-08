# Check an empty collection

Start in [`tests/pagination_regression.rs`](../tests/pagination_regression.rs). Add a regression test that calls `page_range` with length `0`, offset `2`, and limit `5`. The expected range is `0..0`.

You're done when `cargo test -p rust-unit-20 --test pagination_regression` passes with the new case and you can explain which bounds invariant the assertion protects for an empty collection.
