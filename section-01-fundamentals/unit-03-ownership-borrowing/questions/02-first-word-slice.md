# Return a first-word slice

Use [`borrowed_words.rs`](../src/bin/borrowed_words.rs) as your starting point. Add a function with the signature `fn first_word(input: &str) -> Option<&str>`. Treat words as nonempty runs of non-whitespace characters. Return `Some(word)` with a slice of the original text when a word exists and `None` otherwise. Do not allocate a new string.

Check that `"  hello Rust"` gives `Some("hello")`, `"café Rust"` gives `Some("café")`, and `""` gives `None`.
