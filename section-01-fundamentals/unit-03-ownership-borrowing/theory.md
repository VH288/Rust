# Unit 03 — Ownership and borrowing

## Prerequisites

Read Units 01 and 02. You should be able to run a Cargo binary from the curriculum root and read a function signature and a `let mut` binding.

## Ownership, scope, and moves

An owned `String` is responsible for its text buffer. When its owner goes out of scope, usually at the end of a block, Rust drops the value and releases its buffer. Assigning a `String` to another binding or passing it to a function that takes `String` by value moves ownership. The old binding can no longer be used to access that value. A move does not copy the text buffer.

Types that implement `Copy`, such as `i32` and `bool`, are copied instead of moved in those situations, so both bindings remain usable. `String` is not `Copy`. Calling `.clone()` on it explicitly creates an independent string and copies the text. Clone when you need two independently owned strings, not just to read one.

## Borrows and slices

A reference lets a function use a value without taking ownership. An immutable borrow (`&T`) lets you read it; a mutable borrow (`&mut T`) lets you change it. For the same value, you can have multiple shared borrows in use at once, or one exclusive mutable borrow, but not both. A borrow cannot outlive the data it refers to and can end before the block ends, once it is no longer used.

A slice is a view of a contiguous part of existing data. A `&str` is a borrowed view of UTF-8 text: it can cover a whole string or just part of it, with no copy. A string literal such as `"hello Rust"` already has type `&str`. When a function expects `&str`, Rust can turn a borrowed `&String` into a view of its text. If you slice text by byte indices, both endpoints must fall on UTF-8 character boundaries; a single character can span several bytes.

## Run the examples

From the curriculum root:

```sh
cargo run -p rust-unit-03 --bin borrowed_words
cargo run -p rust-unit-03 --bin mutable_string
```

- [`borrowed_words`](src/bin/borrowed_words.rs) passes `&input` to `count_words`. The function splits its `&str` on whitespace and returns only the count. The program prints `words: 2` and then `input: hello Rust` from the original `String`, which `main` still owns.
- [`mutable_string`](src/bin/mutable_string.rs) lends `&mut message` to `append_greeting`. The function appends `, Rust!` to the caller's `String`. The exclusive borrow ends with the call, so `main` can read the updated value and print `Hello, Rust!`.

## Common mistakes

Passing `input` to a function that takes `String` by value and then printing it gives a diagnostic like:

```text
error[E0382]: borrow of moved value: `input`
```

If the function only needs to read the text, take `&str` and pass `&input`, as in `borrowed_words`.

Keeping a shared reference to `message` that you will use after taking `&mut message` gives a different diagnostic:

```text
error[E0502]: cannot borrow `message` as mutable because it is also borrowed as immutable
```

Finish using the shared reference before taking the mutable borrow. If you need to read the updated text, borrow it again after the mutation.

## Practice

1. [Predict a move error](questions/01-predict-move.md)
2. [Return a first-word slice](questions/02-first-word-slice.md)
3. [Mutate a string in place](questions/03-mutate-in-place.md)

## Official references

- [The Rust Book: Ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
- [The Rust Book: The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)
