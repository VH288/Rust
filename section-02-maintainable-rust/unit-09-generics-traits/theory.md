# Unit 09 — Generics and traits

**Prerequisites:** [Unit 04 — Structs, enums, and methods](../../section-01-fundamentals/unit-04-structs-enums-methods/theory.md) for `impl`, and [Unit 07 — Modules and crates](../unit-07-modules-crates/theory.md) for dependencies and the iterator example.

## Concrete types, bounds, and trait objects

A **trait** describes what a type can do. `ReportFormat` requires a `render` method, but each implementation decides what the report looks like. `TextFormat` and `JsonFormat` are different **concrete types** even though both implement the same trait.

A **generic** function uses a type parameter such as `T` rather than naming a concrete input type. A **trait bound** such as `T: Display` restricts callers to types that implement `Display` and lets the function format the value with `{}`. The compiler still knows the concrete type for each call. For a single argument, `value: impl Display` is shorthand for a generic argument with that bound.

In a return type, `impl Trait` means something different: the function chooses one concrete type and the caller can use it through the stated trait. Unit 07's [`matching_lines`](../unit-07-modules-crates/src/matching.rs) returns `impl Iterator`, so callers can iterate over the matches without naming the filter or closure type. Unit 10 covers the lifetime annotations in that signature.

`Box<dyn ReportFormat>` instead owns a **trait object**. The box can hold either formatter behind the same interface, and the call to `render` is dispatched at runtime to the stored formatter's implementation. Use a concrete type when there is only one implementation to call, or a generic bound when the caller chooses a type known at compile time.

**Common mistake:** Returning `impl ReportFormat` from a function whose `match` arms return `TextFormat` and `JsonFormat`. Both implement the trait, but a return-position `impl Trait` needs one concrete type across all arms. Use `Box<dyn ReportFormat>` here so either implementation can share the same result type.

## Standard traits: `Display` and `From`

`Display` describes how to format a value as text with `{}`. The example uses it to print a report string and to format the JSON value; implementing `ReportFormat` does not by itself make a formatter implement `Display`.

`From` describes an infallible conversion into a type. `String::from("Rust")` uses `From<&str> for String` to turn a borrowed string slice into an owned string. That implementation also lets callers use `"Rust".into()` when the destination type is known. Use `TryFrom` if a conversion can fail.

## Walk through the example

From the curriculum root:

```sh
cargo run -p rust-unit-09 --bin report_formats -- text
cargo run -p rust-unit-09 --bin report_formats -- json
cargo run -p rust-unit-09 --bin report_formats -- xml
```

1. [`report_formats`](src/bin/report_formats.rs) requires one argument. The `match` chooses a boxed concrete formatter for `text` or `json`; an unknown or missing format prints `expected text or json` to stderr and exits unsuccessfully.
2. `formatter.render(2)` calls the chosen implementation with a fixed count. The text formatter produces `matches=2`. The JSON formatter uses `serde_json`'s `json!` macro to build an object whose `matches` field is a number, then formats it as `{"matches":2}`. Unit 15 covers JSON and Serde in more detail.
3. The formatter includes its final newline; `print!` writes the returned string without adding another.

## Practice

1. [Format values with a generic bound](questions/01-generic-display.md)
2. [Add a CSV report formatter](questions/02-csv-report.md)

## References

- [The Rust Book: Traits](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [The Rust Book: Trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
