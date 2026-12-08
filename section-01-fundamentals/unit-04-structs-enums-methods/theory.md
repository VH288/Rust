# Unit 04 — Structs, enums, and methods

**Prerequisites:** [Unit 02 — Types and control flow](../unit-02-types-control-flow/theory.md) for functions and `match`, and [Unit 03 — Ownership and borrowing](../unit-03-ownership-borrowing/theory.md) for `String`, `&str`, and borrows.

A **struct** groups named fields. Every `Book` has an `availability` field. An **enum** describes alternatives: each `Availability` value is either `Available` or `CheckedOut`. Only `CheckedOut` carries a `borrower` field, so an available book cannot carry a borrower by mistake.

An `impl Book` block defines functions associated with `Book`. `Book::new()` has no receiver because it creates a book. A method that reads an existing book takes `&self`; a method that changes its state takes `&mut self`. A `match` must cover every variant and can extract fields from the selected variant.

`Option<T>` is a standard enum: `Some(value)` holds a value of type `T`, and `None` means there is no value. `borrower` returns `Option<&str>` because there may be no borrower and the caller only needs to read the name.

**Common mistake:** Matching on `self.availability` and binding the owned `String` in a method that takes `&self` tries to move the name out of a borrowed book. Match on `&self.availability` instead. The pattern borrows the `String`, and `as_str()` gives the caller a slice without cloning the name.

## Walk through the example

Run [library_book](src/bin/library_book.rs) from the curriculum root:

```sh
cargo run -p rust-unit-04 --bin library_book
```

1. `Book::new()` sets `Available`, so `borrower()` returns `None`.
2. `checkout("Ada")` changes the enum to `CheckedOut` and stores an owned copy of the name. Checkout returns `true` on success and `false` if the book was already checked out, leaving that checkout unchanged. `borrower()` now returns `Some("Ada")`.
3. `return_book()` replaces the state with `Available`, discarding the stored name. `borrower()` returns `None` again. The print statements use `{:?}` so you can see the `Option` variants directly.

## Practice

1. [Repeat checkout](questions/01-repeat-checkout.md)
2. [Display availability](questions/02-display-availability.md)

## References

- [The Rust Book: Using Structs to Structure Related Data](https://doc.rust-lang.org/book/ch05-00-structs.html)
- [The Rust Book: Enums and Pattern Matching](https://doc.rust-lang.org/book/ch06-00-enums.html)
