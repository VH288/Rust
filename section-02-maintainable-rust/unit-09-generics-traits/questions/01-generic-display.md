# Practice 01 — Format values with a generic bound

In a scratch Rust program, write one generic function with a `Display` bound that accepts a value and prints it after `value=`. Call the same function first with the integer `7`, then with the `&str` value `"Rust"`.

You're done when the program prints `value=7` on the first line and `value=Rust` on the second, without converting either argument to a `String` before passing it in.
