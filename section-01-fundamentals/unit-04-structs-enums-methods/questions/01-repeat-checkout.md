# Repeat checkout

Start with [`library_book.rs`](../src/bin/library_book.rs). After checking the book out to Ada, try checking it out to Grace before returning it. Use the checkout result to report who still has the book when the second checkout is rejected.

Run `cargo run -p rust-unit-04 --bin library_book` from the curriculum root. The second attempt should print `Checkout rejected: already checked out to Ada`, and `book.borrower()` should still return `Some("Ada")` until you return the book.
