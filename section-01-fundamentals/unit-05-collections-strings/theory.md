# Unit 05 — Collections and strings

**Prerequisites:** [Unit 02 — Types and control flow](../unit-02-types-control-flow/theory.md) for loops and mutable bindings, and [Unit 03 — Ownership and borrowing](../unit-03-ownership-borrowing/theory.md) for slices and borrowed data.

A `Vec<T>` stores values of one type in order and can grow as you `push` new values. Use a vector when position or order matters. A `HashMap<K, V>` stores one value per distinct key: look up a count by word rather than by position. Its iteration order is unspecified, so sort the entries before printing when the output needs a predictable order.

A `String` owns a growable UTF-8 buffer. A `&str` borrows UTF-8 text; it can come from a string literal or a slice of a `String`. Borrow when you only need to read the text. Splitting a `&str` on whitespace gives borrowed slices without copying the words.

**Common mistake:** `text.len()` counts UTF-8 bytes, not Unicode scalar values, and Rust does not let you use `text[0]` to index a string. For scalar values, iterate with `text.chars()`. Even that count is not necessarily the number of graphemes a reader sees: `e` followed by a combining acute accent uses two scalar values but looks like one letter with an accent.

## Walk through the examples

Run [unicode_lengths](src/bin/unicode_lengths.rs) and [word_counter](src/bin/word_counter.rs) from the curriculum root:

```sh
cargo run -p rust-unit-05 --bin unicode_lengths
cargo run -p rust-unit-05 --bin word_counter
```

- `unicode_lengths`: `c`, `a`, and `f` each take one UTF-8 byte, while `é` takes two. The literal `café` has five bytes and four Unicode scalar values.
- `word_counter`: `split_whitespace()` yields `pear`, `café`, and `pear`. For each borrowed word, `entry(word).or_insert(0)` returns a mutable reference to its count, inserting zero only if the word is new. Dereferencing that reference lets the loop add one. The program collects the map entries into a vector and sorts by word, so `café: 1` prints before `pear: 2`.

## Practice

1. [Unique in order](questions/01-unique-in-order.md)
2. [Frequency ranking](questions/02-frequency-ranking.md)

## References

- [The Rust Book: Common Collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html)
- [Standard library: `str::chars`](https://doc.rust-lang.org/std/primitive.str.html#method.chars)
