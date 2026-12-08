# Visibility boundary

In the original [matching module](../src/matching.rs), move the case-sensitive substring check out of the filter closure into a private helper in the same module. Leave the [library re-export](../src/lib.rs) and the [binary import](../src/bin/search_cli.rs) unchanged.

Run the `Rust` search against the [sample file](../fixtures/search.txt) and check that it still prints only `Rust is fun`. Predict whether a caller outside the library crate can import the helper directly or through `matching`, and explain why it can still import `matching_lines` from the crate root.
