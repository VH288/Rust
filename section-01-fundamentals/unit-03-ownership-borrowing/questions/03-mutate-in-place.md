# Mutate a string in place

Start with [`mutable_string.rs`](../src/bin/mutable_string.rs). Replace the greeting helper with one that takes `&mut String`, adds a trailing `!` only when one is missing, and returns no value. Keep the initial string `Hello`.

Call the helper twice on the same `String` and print it after each call. Both lines should be `Hello!`: the first call adds the punctuation and the second leaves it unchanged.
