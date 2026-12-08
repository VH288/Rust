# Case-insensitive library search

Add a library function in [matching.rs](../src/matching.rs) that finds substrings without distinguishing uppercase and lowercase ASCII letters. Keep the original case-sensitive function available. Re-export the new function from [lib.rs](../src/lib.rs) and call it from [search_cli](../src/bin/search_cli.rs) without changing the arguments.

Search for `rUsT` in the [sample file](../fixtures/search.txt). Check that stdout contains exactly `Rust is fun` followed by `rust is lowercase` on the next line, with the original spelling and file order preserved.
