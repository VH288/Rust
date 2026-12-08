# Unit 11 — Closures and iterators

**Prerequisites:** Unit 02 (loops), Unit 03 (ownership and borrowing), and Unit 05 (`Vec` and string slices).

## The same job with a loop and a chain

Run [loop_and_iterator](src/bin/loop_and_iterator.rs) from the workspace root:

```sh
cargo run -p rust-unit-11 --bin loop_and_iterator
```

Both versions turn `[1, 2, 3, 4]` into `[4, 8]`. The loop borrows the array, checks each number, and pushes a doubled value when the check passes. The chain gets values from the array with `into_iter()`, keeps even ones with `filter`, and doubles each survivor with `map`. The order matters: doubling before filtering would make every value even.

`filter` gives its predicate a reference to the item so it can inspect it without taking the item away from the iterator. Here `|&value|` unpacks that reference to a copyable integer. `map` receives each surviving item by value. These **adapters** are lazy: they describe how to get the next item rather than building intermediate collections. `collect()` pulls items through the chain and stores them in the requested collection. `Vec<_>` chooses a vector and leaves its element type to inference.

**Common mistake:** Call `values.iter().map(...)` and expect the original values to change. `map` describes a new sequence; nothing runs until an operation asks for items. Collect the sequence if you need a new collection, or use a loop over `iter_mut()` to update the original values in place.

## Choose how to visit a vector

| Method on a `Vec<T>` | Item | Effect on the vector |
|---|---|---|
| `iter()` | `&T` | Borrows elements for reading. |
| `iter_mut()` | `&mut T` | Borrows elements exclusively so you can change them. |
| `into_iter()` | `T` | Takes the owned vector; it cannot be used afterward. |

The last row assumes the receiver is the owned vector. A `for` loop uses `IntoIterator` on what follows `in`, so `for item in values` takes an owned vector, whereas `for item in &values` borrows it.

## A predicate that remembers a threshold

Run [closure_capture](src/bin/closure_capture.rs):

```sh
cargo run -p rust-unit-11 --bin closure_capture
```

A closure is a function-like value that can **capture** variables from its surroundings. `at_least_threshold` takes one parameter, a reference to the candidate number, and reads `threshold` from the surrounding scope. Because it only reads that variable, Rust captures a shared borrow; `filter` needs no separate threshold argument. With `threshold` set to `4`, the predicate rejects `1` and keeps `4` and `7`, producing `[4, 7]`.

Rust infers whether a closure borrows, mutably borrows, or takes a captured value based on how the body uses it. A `move` closure captures by value instead: a `Copy` value is copied, while an owned non-`Copy` value moves into the closure.

## Practice

1. [Trim lines and skip blanks](questions/01-filter-map-lines.md)
2. [Mutate a vector, then consume it](questions/02-mutate-then-consume.md)

**References:** The Rust Programming Language — [Closures](https://doc.rust-lang.org/book/ch13-01-closures.html) and [Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html).
