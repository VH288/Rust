# Trim lines and skip blanks

Start with `"  pear \n\n  \n café\n  apple  "` in a Rust program. Use `lines()` and iterator adapters to trim each line and discard lines that are empty after trimming, then collect the remaining borrowed slices into a vector without sorting them.

**Check:** Debug-print the vector. It should be `["pear", "café", "apple"]` in that order, with neither kind of blank line included.
