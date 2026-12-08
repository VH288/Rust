# Number matches

Modify [file_search](../src/bin/file_search.rs) to prefix each match with its one-based line number in the original file, followed by `: `. Keep the search case-sensitive.

Search for `rust` in the [sample file](../fixtures/search.txt). Check that the only output is `3: rust is lowercase`, not `1: rust is lowercase`.
