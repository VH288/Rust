# Predict a move error

Start with [`borrowed_words.rs`](../src/bin/borrowed_words.rs). In your copy, change the parameter of `count_words` from `&str` to `String` and pass `input` instead of `&input`. Leave both print statements in place.

Before running `cargo check -p rust-unit-03 --bin borrowed_words`, predict which line the compiler will reject and explain where ownership moves. Compare your prediction with the diagnostic, then repair the call and signature by borrowing instead of cloning. You're done when `cargo run -p rust-unit-03 --bin borrowed_words` again prints `words: 2` followed by `input: hello Rust`.
