# Return just the borrowed key

Starting from [borrowed_pair.rs](../src/bin/borrowed_pair.rs), write `fn borrowed_key(input: &str) -> Option<&str>` for a caller that needs only the key. Reuse the parser's validation and return a slice of the input, not a new `String`.

Check the returned values: `name=Rust` should give `Some("name")`, but `name=` should give `None` even though it starts with the same key. Which part of your signature ties the returned key to the input when neither has a named lifetime?
