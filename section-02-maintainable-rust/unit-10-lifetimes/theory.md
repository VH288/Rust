# Unit 10 — Lifetimes

**Prerequisites:** Unit 03 (ownership and string slices) and Unit 04 (structs and `Option`).

## One argument, two borrowed slices

Run [borrowed_pair](src/bin/borrowed_pair.rs) from the workspace root:

```sh
cargo run -p rust-unit-10 --bin borrowed_pair -- name=Rust
```

The output is `name: Rust`. In `main`, `input` owns the command-line argument. `parse_pair` receives a `&str` view of its text. `split_once('=')` returns slices on either side of the first `=`: for `name=Rust`, the key borrows the first four bytes and the value borrows the last four. The parser checks that neither slice is empty, then stores them in a `Pair` without copying either string. A second `=` belongs to the value.

## What the lifetime says

In `Pair<'a>`, both fields have type `&'a str`. The name `'a` relates the two fields to the time for which the pair needs their text to be valid. It does not mean that their owners must be created or dropped at the same time. Here both slices happen to come from one owner.

The signature `fn parse_pair(input: &str) -> Option<Pair<'_>>` leaves the lifetime relationship for Rust to fill in. This is **lifetime elision**: with one input reference, Rust can use its lifetime for the output. Written explicitly, the signature is `fn parse_pair<'a>(input: &'a str) -> Option<Pair<'a>>`. Read it as: “If the caller gets a pair, it can use that pair only while the input remains borrowed.” If a free function takes two independent string references and returns a slice of the first, name the same lifetime on the first input and the output; the second input need not be borrowed that long.

**Common mistake:** Store a pair outside the block that owns its input, then try to print it. Moving the pair out moves the references, not the bytes. Adding a longer lifetime annotation cannot keep dropped bytes alive. Keep the owner in an enclosing scope until the last use of the pair, or store owned strings if the result must survive independently.

## Check the parser

```sh
cargo run -p rust-unit-10 --bin borrowed_pair -- 'query=a=b'
cargo run -p rust-unit-10 --bin borrowed_pair -- 'name='
```

The first command prints `query: a=b`. The second prints `expected key=value` to stderr and exits unsuccessfully: a separator alone does not guarantee a value. A missing separator, an empty key, or anything other than one argument gets the same diagnostic.

## Practice

1. [Return just the borrowed key](questions/01-borrowed-key.md)
2. [When the pair outlives its input](questions/02-outlives-input.md)

**Reference:** [The Rust Programming Language — Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html).
