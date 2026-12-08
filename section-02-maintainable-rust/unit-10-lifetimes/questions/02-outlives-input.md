# When the pair outlives its input

In a copy of [borrowed_pair.rs](../src/bin/borrowed_pair.rs), declare a variable for the parsed pair outside an inner block. Inside that block create a `String` containing `name=Rust`, parse a pair from it, and assign the pair to the outer variable. After the block, print the key and value. Use a `String`, not a string literal, so the block really owns the bytes.

Before compiling, predict which value is dropped at the closing brace and which later use needs it. Compare your prediction with `cargo check -p rust-unit-10 --bin borrowed_pair` in your workspace copy. Then demonstrate two repairs: keep the source alive without copying the text, and separately let the source drop but give the result owned strings. Both versions should print `name: Rust` after the inner block. Explain why only one needs independent storage for the text.
