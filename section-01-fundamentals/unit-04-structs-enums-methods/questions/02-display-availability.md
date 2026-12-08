# Display availability

Start with [`library_book.rs`](../src/bin/library_book.rs). Add a method to `Book` that returns a human-readable summary of its current state without changing the state. Replace the three debug prints in `main` with prints of that summary. Keep the same sequence: a new book, checkout to Ada, then return.

Run `cargo run -p rust-unit-04 --bin library_book` from the curriculum root. The three lines should be `Available`, `Checked out to Ada`, and `Available`, in that order.
