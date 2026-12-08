# No-match status

Modify [file_search](../src/bin/file_search.rs) so callers can distinguish a match, no match, and a missing file by exit status. In a shell, inspect the status with `echo $?` immediately after each run.

| Needle | File | Expected status | Expected output |
|---|---|---:|---|
| `Rust` | [search.txt](../fixtures/search.txt) | 0 | `Rust is fun` on stdout |
| `missing` | [search.txt](../fixtures/search.txt) | 1 | No output |
| `Rust` | Nonexistent `missing.txt` beside the fixture | 2 | Diagnostic naming the path on stderr; nothing on stdout |
