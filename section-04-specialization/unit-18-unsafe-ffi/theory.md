# Unit 18 — Unsafe Rust and FFI

**Prerequisites:** Unit 03 (exclusive borrows and slices), Unit 04 (`Option`), and Unit 10 (borrowed return values).

A safe wrapper takes on a proof: for every input a safe caller can supply, the wrapper must meet the requirements of each unsafe operation it performs. An `unsafe` block marks where the programmer makes that promise; it does not switch off the borrow checker or check the promise at runtime.

## Call the host C runtime

Run [checked_c_abs](src/bin/checked_c_abs.rs) from the workspace root:

```sh
cargo run -p rust-unit-18 --bin checked_c_abs
```

This foreign function interface (FFI) declaration describes C's `int abs(int)`. `extern "C"` selects the platform's C calling convention; `c_int` matches its `int` type. Rust 2024 requires `unsafe extern` on the declaration block because the compiler cannot check the signature against the C header.

Follow `-7` through the wrapper: its magnitude fits in a `c_int`, so the wrapper calls C and returns `Some(7)`. For `c_int::MIN`, the positive magnitude is one greater than `c_int::MAX`. C defines no behavior for `abs` when the result cannot be represented. Returning `None` **before** the call keeps that input out of C; checking the return value would be too late.

This call passes only an integer. When sharing a struct with C, field layout matters too. Rust's default struct layout need not follow declaration order. `#[repr(C)]` on a struct uses the target's C field order, alignment, and padding rules. The field types still have to match: the attribute does not turn a `String` into a C string pointer.

## Derive two exclusive borrows from one

Run [split_mut](src/bin/split_mut.rs) from the workspace root:

```sh
cargo run -p rust-unit-18 --bin split_mut
```

1. The wrapper rejects `mid > len` before doing pointer arithmetic or subtracting lengths. For the four-element array and `mid = 2`, the left half covers indices `0..2`, the right `2..4`. The end of a Rust range is excluded: index 2 belongs only to the right half.
2. A raw pointer does not carry a checked borrow. Here it comes from a live `&mut [T]`, so it is aligned, non-null, and has exclusive access to the slice's initialized elements. Both new slices stay within the original storage. Their lifetimes are tied to the input borrow, and no element can be written through both.
3. Writing `left[0]` and `right[1]` changes the original array, without copying, to `[10, 2, 3, 40]`. Once those borrows are no longer used, the program prints the array and tries index 5, which it reports as rejected.

At `mid = len`, the right pointer can be one past the last element: its slice has length zero and reads or writes nothing. Even an empty slice requires a non-null, aligned pointer; deriving it from the input preserves that. For a zero-sized type such as `()`, advancing by elements does not change the address. The two slices still describe disjoint index ranges and occupy no bytes.

**Common mistake:** Different starting pointers do not prove non-overlap. A left slice of length `len` would extend into a nonempty right half. Use the index ranges to justify *both* lengths. In production, use the standard `slice::split_at_mut_checked` method instead of reimplementing this proof.

## What Miri can check

Miri interprets Rust and can catch errors such as invalid pointer accesses on paths it executes. A passing run is not a proof for all indices or types. Miri cannot generally execute or inspect arbitrary native C code; a modeled foreign function does not test the host implementation. Use the normal `checked_c_abs` command above for the native call.

## Practice

1. [Audit the C boundary](questions/01-audit-ffi-boundary.md)
2. [Audit disjoint slices](questions/02-audit-disjoint-slices.md)

**References:** The Rust Book — [Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html); The Rust Reference — [The `C` Representation](https://doc.rust-lang.org/reference/type-layout.html#the-c-representation).
